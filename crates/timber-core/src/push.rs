//! `timber push`: the step after a landing, run in the checkout that ran
//! its checks, that writes to the store the cache entry of each build
//! identity that both the landing's passing verdicts and the build's
//! `left` of that checkout name, packed with the files `left` names, so any
//! host whose build identity matches replays it
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks;
//! `a-host-pushes-only-the-cache-entries-of-its-own-tasks`). On a sluice host
//! that checkout is the candidate's place, and the branch's `[tests] release`
//! command runs the push there once the landing is made. The landing is asked
//! first, and a revision its branch has not landed is refused before anything
//! else is read. Each build identity is answered on its own: one the
//! checkout's run did not leave with a pass is absent naming the checkout, an
//! entry whose name the store holds already is answered held at the digest it
//! names, unmoved and with nothing retried
//! (a-name-moves-only-from-the-digest-it-is-expected-at), and one whose
//! archive is not on this host is absent; an absent one refuses nothing.
//!
//! `timber push --left` is the push before a landing, run in the
//! checkout a check job's run left, as a pool's run job does on a runner
//! that keeps nothing: it asks the build what that checkout's run left
//! and writes the cache entry of each build identity that passed, asking
//! nothing of the landing, which has decided nothing yet
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks). Each build
//! identity is answered on its own, as after a landing.
//!
//! `timber push <folder>` is the push that ends a run of the merge queue:
//! it writes each file of the folder, the copy of one build's archive, to
//! an entry named by the build's identity and the file's digest
//! (a-run-ends-with-the-push-of-its-cache-entries). It asks the store
//! alone: no landing, no build and no projection.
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
    Branch, BuildId, Check, Digest, Held, Outcome, Output, OutputName, Revision, Seam, SeamError,
    SeamResult, Seams, Source, Store, Why,
};

use crate::{answer_json, cache, Landed, BOUND};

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

/// What a push of a run's folder answers, per file of the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushedFolder {
    pub folder: String,
    /// The build identity of each file, in the order of the files' names,
    /// with what its write answered.
    pub entries: Vec<(BuildId, SeamResult<Stored>)>,
}

/// An entry that the store holds, and whether it did before the push.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Stored {
    pub digest: Digest,
    pub held_already: bool,
}

impl Serialize for PushedFolder {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        json!({
            "folder": self.folder,
            "entries": entries_json(&self.entries),
        })
        .serialize(serializer)
    }
}

/// Each file of `folder` written to `store` as the cache entry of the
/// build that `identity` reads in the file's name. A link, a folder or a
/// name that is no build identity is refused, naming it, before anything
/// is written; one file's answer never stops the next.
pub fn push_folder(
    store: &dyn Store,
    folder: &Path,
    identity: impl Fn(&str) -> Option<BuildId>,
) -> SeamResult<PushedFolder> {
    let entries = files(folder, identity)?
        .into_iter()
        .map(|(build, file)| {
            let stored = fs::read(&file)
                .map_err(|e| unreadable(&file, &e))
                .and_then(|bytes| keep(store, &build, &bytes));
            (build, stored)
        })
        .collect();
    Ok(PushedFolder {
        folder: folder.display().to_string(),
        entries,
    })
}

/// The files of `folder` in the order of their names, each with the build
/// identity its name bears; refused naming the first that is no regular
/// file or bears none.
fn files(
    folder: &Path,
    identity: impl Fn(&str) -> Option<BuildId>,
) -> SeamResult<Vec<(BuildId, PathBuf)>> {
    let mut entries = fs::read_dir(folder)
        .and_then(|entries| entries.collect::<io::Result<Vec<_>>>())
        .map_err(|e| unreadable(folder, &e))?;
    entries.sort_by_key(fs::DirEntry::file_name);
    let mut files = Vec::new();
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        // The entry's own type: a link is not followed.
        let kind = entry
            .file_type()
            .map_err(|e| unreadable(&entry.path(), &e))?;
        let refused = |why: &str| {
            let said = format!("{name} {why}, so nothing of the folder was pushed");
            SeamError::refused(&Source::host(folder), Why::Said, Some(said))
        };
        if !kind.is_file() {
            return Err(refused("is no regular file"));
        }
        let build = identity(&name).ok_or_else(|| refused("is named by no build identity"))?;
        files.push((build, entry.path()));
    }
    Ok(files)
}

fn unreadable(path: &Path, e: &io::Error) -> SeamError {
    let what = path.display().to_string();
    SeamError::unreadable(&Source::host(path), what, Some(e.to_string()))
}

/// `bytes` held as the cache entry of `build` at their digest, an entry
/// there already left as it is, and answered only once the entry's name
/// gives those bytes back.
fn keep(store: &dyn Store, build: &BuildId, bytes: &[u8]) -> SeamResult<Stored> {
    let digest = Digest::of(bytes);
    let name = cache::cache_name_at(build, &digest);
    store.put_bytes(bytes)?;
    let held_already = match store.name(&name, &digest, None) {
        Ok(()) => false,
        Err(SeamError::Refused(r))
            if r.why
                == (Why::NameAt {
                    at: Some(digest.clone()),
                }) =>
        {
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
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks). The landing's
/// verdicts name checks, not the outputs the policy declares, so each
/// entry is packed as an output named for the first passing verdict's
/// check, carrying the files the build says the checkout's run left. A
/// passing build identity the checkout's run did not leave with a pass is
/// absent naming the checkout, and nothing is packed for it
/// (`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). A build
/// identity named only by verdicts that did not pass is not written: an
/// entry carries no outcome. One build identity's answer never stops the
/// next; a `left` that cannot be read is the whole answer.
pub fn push(seams: &Seams, ask: &PushAsk) -> SeamResult<Push> {
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let mut builds: Vec<(BuildId, Check)> = Vec::new();
    for verdict in seams.landing.verdicts_of(landed.revision())?.verdicts {
        if verdict.outcome == Outcome::Pass && !builds.iter().any(|(b, _)| *b == verdict.build) {
            builds.push((verdict.build, verdict.check));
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
