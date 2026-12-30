//! `timber push`, which writes builds' archives to the store as cache
//! entries. It has three forms.
//!
//! `timber push <folder>` is the push that ends each run of the merge queue,
//! the command that `[cache] push` names in `.config/sluice.toml`, as
//! `timber push {folder}`: it writes each file of the folder, the copy of
//! one build's archive, to an entry named by the build's identity and the
//! file's digest (a-run-ends-with-the-push-of-its-cache-entries), and last
//! of all the run's signed result, the file [`SIGNED_RESULT`], under the
//! digest of its bytes. It stops at the first file that is not held, so a
//! result in the store never stands without the files that it names. It asks
//! the store alone: no landing, no build and no projection.
//!
//! The other two are run by hand, in the checkout that ran the checks
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks). `timber push
//! <revision>`, after the landing, writes the cache entry of each build
//! identity that both the landing's passing verdicts and the build's `left`
//! of that checkout name, packed with the files `left` names, so any host
//! whose build identity matches replays it. The landing is asked first, and
//! a revision its branch has not landed is refused before anything else is
//! read. Each build identity is answered on its own: one the checkout's run
//! did not leave with a pass is absent naming the checkout, an entry whose
//! name the store holds already is answered held at the digest it names,
//! unmoved and with nothing retried
//! (a-name-moves-only-from-the-digest-it-is-expected-at), and one whose
//! archive is not on this host is absent; an absent one refuses nothing.
//! `timber push --left` needs no landing: it asks the build what that
//! checkout's run left and writes the cache entry of each build identity
//! that passed, each answered on its own, as after a landing.
//!
//! No push offers anything: it puts no manifest, attaches no claim,
//! signs nothing, asks no policy and moves no name but each entry's own
//! (only-a-publish-makes-an-artifact-of-a-cache-entry). It keeps nothing
//! either: which entries a landing became is what its verdicts and the store
//! answer, so no file of the host's record is written and no other file is
//! kept.

use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    result_name, Branch, BuildId, Check, Digest, Held, LandedResults, Name, Outcome, Output,
    OutputName, Revision, Seam, SeamError, SeamResult, Seams, Source, Store, Why,
};

use crate::{answer_json, cache, names, results, Landed, Recorded, BOUND};

/// What a push is asked: the landed revision whose archives it writes,
/// the branch that landed it, and the checkout it runs in, whose run
/// left what it writes, as the build is given it
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PushAsk {
    pub branch: Branch,
    pub revision: Revision,
    pub at: String,
}

/// What a push answers, per build identity a passing verdict names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Push {
    pub branch: Branch,
    pub revision: Revision,
    /// Each build identity a passing verdict names, once, in the order
    /// the verdicts name them, with what its write answered.
    pub entries: Vec<(BuildId, SeamResult<cache::Written>)>,
}

/// Each build identity's answer as a program reads it, the build
/// identity beside it.
fn entries_json<T: Serialize>(entries: &[(BuildId, SeamResult<T>)]) -> Vec<Value> {
    entries
        .iter()
        .map(|(build, answer)| {
            let mut value = answer_json(answer);
            value["build"] = json!(build);
            value
        })
        .collect()
}

impl Serialize for Push {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        json!({
            "branch": self.branch,
            "revision": self.revision,
            "entries": entries_json(&self.entries),
        })
        .serialize(serializer)
    }
}

/// What a push before a landing is asked: the checkout whose run it
/// writes, as the build is given it
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LeftAsk {
    pub at: String,
}

/// What a push before a landing answers, per build identity that passed
/// of those the checkout's run left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushedLeft {
    pub at: String,
    /// Each build identity that passed, once, in the order the build
    /// names them, with what its write answered.
    pub entries: Vec<(BuildId, SeamResult<cache::Written>)>,
}

impl Serialize for PushedLeft {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        json!({
            "at": self.at,
            "entries": entries_json(&self.entries),
        })
        .serialize(serializer)
    }
}

/// The file of a run's folder that is the run's signed result; no build
/// identity has a name like it.
pub const SIGNED_RESULT: &str = "signed-result.json";

/// What a push of a run's folder answers, per file of the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushedFolder {
    pub folder: String,
    /// The build identity of each file, in the order of the files' names,
    /// with what its write answered; none after the first that is not held.
    pub entries: Vec<(BuildId, SeamResult<Stored>)>,
    /// What the write of the signed result answered; none where the folder
    /// has no result, or where a file before it is not held.
    pub result: Option<SeamResult<Stored>>,
}

/// An entry that the store holds, and whether it did before the push.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Stored {
    pub digest: Digest,
    pub held_already: bool,
}

impl Serialize for PushedFolder {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut value = json!({
            "folder": self.folder,
            "entries": entries_json(&self.entries),
        });
        if let Some(result) = &self.result {
            value["result"] = answer_json(result);
        }
        value.serialize(serializer)
    }
}

/// Each file of `folder` written to `store` as the cache entry of the
/// build that `identity` reads in the file's name, and then its signed
/// result, where it has one, under the digest of the result's bytes. A link,
/// a folder, a name that is no build identity, or a result with no file
/// beside it is refused, naming it, before anything is written. The push
/// stops at the first file that is not held.
pub fn push_folder(
    store: &dyn Store,
    folder: &Path,
    identity: impl Fn(&str) -> Option<BuildId>,
) -> SeamResult<PushedFolder> {
    let files = files(folder, identity)?;
    let mut pushed = PushedFolder {
        folder: folder.display().to_string(),
        entries: Vec::new(),
        result: None,
    };
    for (build, file) in files.builds {
        let name = |digest: &Digest| cache::cache_name_at(&build, digest);
        let stored = keep(store, &file, name);
        let held = stored.is_ok();
        pushed.entries.push((build, stored));
        if !held {
            return Ok(pushed);
        }
    }
    pushed.result = files.result.map(|file| keep(store, &file, result_name));
    Ok(pushed)
}

/// The files of a run's folder.
struct Files {
    /// Each build's archive, in the order of the files' names.
    builds: Vec<(BuildId, PathBuf)>,
    /// The signed result.
    result: Option<PathBuf>,
}

/// The files of `folder` in the order of their names, each with the build
/// identity its name bears, and the signed result apart; refused naming the
/// first that is no regular file or bears none, or the result where it is
/// alone.
fn files(folder: &Path, identity: impl Fn(&str) -> Option<BuildId>) -> SeamResult<Files> {
    let mut entries = fs::read_dir(folder)
        .and_then(|entries| entries.collect::<io::Result<Vec<_>>>())
        .map_err(|e| unreadable(folder, &e))?;
    entries.sort_by_key(fs::DirEntry::file_name);
    let refused = |why: String| {
        let said = format!("{why}, so nothing of the folder was pushed");
        SeamError::refused(&Source::host(folder), Why::Said, Some(said))
    };
    let mut files = Files {
        builds: Vec::new(),
        result: None,
    };
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        // The entry's own type: a link is not followed.
        let kind = entry
            .file_type()
            .map_err(|e| unreadable(&entry.path(), &e))?;
        if !kind.is_file() {
            return Err(refused(format!("{name} is no regular file")));
        }
        if name == SIGNED_RESULT {
            files.result = Some(entry.path());
            continue;
        }
        let build = identity(&name)
            .ok_or_else(|| refused(format!("{name} is named by no build identity")))?;
        files.builds.push((build, entry.path()));
    }
    if files.result.is_some() && files.builds.is_empty() {
        return Err(refused(format!(
            "{SIGNED_RESULT} is there with no file that its run made"
        )));
    }
    Ok(files)
}

fn unreadable(path: &Path, e: &io::Error) -> SeamError {
    let what = path.display().to_string();
    SeamError::unreadable(&Source::host(path), what, Some(e.to_string()))
}

/// The bytes of `file` held under the name that `name` gives their digest,
/// and answered only once that name gives those bytes back. A name that is
/// at them already is made there again, so its keeping time starts again
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn keep(store: &dyn Store, file: &Path, name: impl Fn(&Digest) -> Name) -> SeamResult<Stored> {
    let bytes = fs::read(file).map_err(|e| unreadable(file, &e))?;
    let digest = Digest::of(&bytes);
    let name = name(&digest);
    store.put_bytes(&bytes)?;
    let held_already = match store.name(&name, &digest, None) {
        Ok(()) => false,
        Err(SeamError::Refused(r))
            if r.why
                == (Why::NameAt {
                    at: Some(digest.clone()),
                }) =>
        {
            store.name(&name, &digest, Some(&digest))?;
            true
        }
        Err(not) => return Err(not),
    };
    match store.read(&store.resolve(&name)?)? {
        Held::Bytes(held) if held == bytes => Ok(Stored {
            digest,
            held_already,
        }),
        _ => Err(SeamError::refused(
            &Source::new(Seam::Store, BOUND),
            Why::Said,
            Some(format!("{name} gives other bytes than those pushed")),
        )),
    }
}

/// The cache entry of each build identity `ask.revision`'s passing
/// verdicts name that the checkout at `ask.at` left with a pass, written
/// by [`cache::write`] once each in the verdicts' order
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks). Where the
/// landing names signed results, they are the builds that those give, read
/// from the store. The landing's
/// verdicts name checks, not the outputs the policy declares, so each
/// entry is packed as an output named for the first passing verdict's
/// check, carrying the files the build says the checkout's run left. A
/// passing build identity the checkout's run did not leave with a pass is
/// absent naming the checkout, and nothing is packed for it
/// (`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). A build
/// identity named only by verdicts that did not pass is not written: an
/// entry carries no outcome. One build identity's answer never stops the
/// next; a `left` that cannot be read is the whole answer. So is a landing
/// whose merge queue is too old for its results to be read: an answer with no
/// entry would read as a push that is done
/// (absent-refused-and-unreadable-are-three-answers). And so is a result that
/// is of another repository, or names none
/// (each-claim-that-timber-signs-names-its-repository-and-its-component).
pub fn push(seams: &Seams, ask: &PushAsk) -> SeamResult<Push> {
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let mut builds: Vec<(BuildId, Check)> = Vec::new();
    let at = (landed.branch(), landed.revision());
    let passed: Vec<(BuildId, Check)> = match seams.landing.results_of(at.1, None)? {
        LandedResults::Named(named) => {
            let own = names::own(seams);
            let (landing, store) = (seams.landing.as_ref(), seams.store.as_ref());
            let said = results::all(landing, store, &own, at, &named)?;
            let checks = named.into_iter().map(|one| one.check);
            said.into_iter()
                .map(|said| said.build)
                .zip(checks)
                .collect()
        }
        LandedResults::Before => {
            let recorded = seams.landing.verdicts_of(at.1)?;
            if let Some(lacking) = recorded.lacking {
                return Err(lacking);
            }
            let mut passes = recorded.verdicts;
            passes.retain(|verdict| verdict.outcome == Outcome::Pass);
            let own = names::own(seams);
            for pass in &passes {
                if let Some(misnamed) = Recorded::from(pass).misnamed(&own)? {
                    let why = Why::Misnamed(misnamed);
                    let landing = Source::new(Seam::Landing, BOUND);
                    return Err(SeamError::refused(&landing, why, None));
                }
            }
            passes
                .into_iter()
                .map(|verdict| (verdict.build, verdict.check))
                .collect()
        }
        LandedResults::Silent { earlier } => return Err(results::silent(at.1, earlier)),
        LandedResults::LaterEntry { later } => return Err(results::before_the_last(at.1, later)),
        LandedResults::OfOthers => Vec::new(),
        LandedResults::Unread { why, .. } => return Err(why),
    };
    for (build, check) in passed {
        if !builds.iter().any(|(b, _)| *b == build) {
            builds.push((build, check));
        }
    }
    let left = seams.build.left(&ask.at)?;
    let entries = builds
        .into_iter()
        .map(|(build, check)| {
            let Some(made) = left
                .iter()
                .find(|l| l.build == build && l.outcome == Outcome::Pass)
            else {
                let absent = SeamError::absent(
                    &Source::new(Seam::Build, BOUND),
                    format!(
                        "the build {build} in what the run in the checkout {} left with a pass",
                        ask.at
                    ),
                );
                return (build, Err(absent));
            };
            let output = Output {
                name: OutputName::new(check.as_str()),
                files: made.files.clone(),
            };
            let answer = cache::write(seams, &output, &build);
            (build, answer)
        })
        .collect();
    Ok(Push {
        branch: ask.branch.clone(),
        revision: ask.revision.clone(),
        entries,
    })
}

/// The cache entry of each build identity the checkout at `ask.at` left
/// with a pass, as the build answers what its run left, written by
/// [`cache::write`] once each in the order the build names them, packed
/// as an output named for its first task with the files the build says
/// are there (a-host-pushes-only-the-cache-entries-of-its-own-tasks). A
/// build identity that did not pass is not written. Nothing is asked of
/// the landing, so it runs before the landing is decided; one build
/// identity's answer never stops the next.
pub fn push_left(seams: &Seams, ask: &LeftAsk) -> SeamResult<PushedLeft> {
    let mut entries: Vec<(BuildId, SeamResult<cache::Written>)> = Vec::new();
    for left in seams.build.left(&ask.at)? {
        if left.outcome != Outcome::Pass || entries.iter().any(|(b, _)| *b == left.build) {
            continue;
        }
        let task = left
            .tasks
            .first()
            .map_or(left.build.as_str(), String::as_str);
        let output = Output {
            name: OutputName::new(task),
            files: left.files,
        };
        let answer = cache::write(seams, &output, &left.build);
        entries.push((left.build, answer));
    }
    Ok(PushedLeft {
        at: ask.at.clone(),
        entries,
    })
}
