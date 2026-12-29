//! `timber push <folder>`, an absolute path, is the push that ends each run
//! of the merge queue, the command that `.config/sluice.toml` names as
//! `[cache] push = "timber push {folder}"`: it writes each file of the
//! folder, the run's signed result last, stops at the first that is not
//! held, and exits 0 only once each is held
//! (a-run-ends-with-the-push-of-its-cache-entries). The other two forms are
//! run by hand, in the checkout that ran the checks
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks): `timber push
//! [revision]`, by default for the local branch's head, writes the cache
//! entry of each build identity both the landing's passing verdicts and the
//! build's account of what this working tree's run left name, and answers
//! every other passing one absent, naming the working tree; and `timber
//! push --left`, taking no revision and asking no landing, writes the cache
//! entry of each build identity that the checkout's run left with a pass.
//! Each offers, signs and keeps nothing
//! (only-a-publish-makes-an-artifact-of-a-cache-entry).

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::cache::Written;
use timber_core::{
    push, push_folder, push_left, LeftAsk, Push, PushAsk, PushedFolder, PushedLeft, LOCAL,
};
use timber_seams::{printable, Branch, BuildId, SeamError, SeamResult, Source};

use crate::{profiles, render, Binding};

#[derive(Debug, Args)]
pub struct PushArgs {
    /// The landed revision whose builds are pushed, any name git reads
    /// for a commit; by default the local branch's head. Only the builds
    /// this working tree's own run left are written. An absolute path is
    /// a folder instead, each file of which is a build's archive, named by
    /// the build's identity, and signed-result.json the run's signed
    /// result, written last: the push stops at the first that is not held,
    /// and no landing is asked.
    #[arg(value_name = "REVISION|FOLDER")]
    pub revision: Option<String>,
    /// The branch that landed it.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// Push what this checkout's own run of the build left, before the
    /// landing: no revision is taken and no landing is asked.
    #[arg(long, conflicts_with_all = ["revision", "branch"])]
    pub left: bool,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

impl PushArgs {
    /// The folder the push is of; no revision begins as an absolute path.
    pub fn folder(&self) -> Option<&Path> {
        let given = self.revision.as_deref().map(Path::new);
        given.filter(|path| path.is_absolute())
    }
}

pub fn run(args: &PushArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    if let Some(folder) = args.folder() {
        let answer = ask_folder(binding, folder);
        let _ = if args.json {
            render::json(out, &answer)
        } else {
            text_folder(out, &mut io::stderr(), &answer)
        };
        return match &answer {
            Err(not) => render::code(not),
            Ok(pushed) => {
                let entries = pushed.entries.iter().map(|(_, entry)| entry);
                render::worst(entries.chain(&pushed.result).map(render::exit))
            }
        };
    }
    if args.left {
        let answer = ask_left(binding, at);
        let _ = if args.json {
            render::json(out, &answer)
        } else {
            text_left(out, &answer)
        };
        return match &answer {
            Err(not) => render::code(not),
            Ok(pushed) => worst(&pushed.entries),
        };
    }
    let answer = ask(args, binding, at);
    let _ = if args.json {
        render::json(out, &answer)
    } else {
        text(out, &answer)
    };
    match &answer {
        Err(not) => render::code(not),
        Ok(push) => worst(&push.entries),
    }
}

fn ask(args: &PushArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Push> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    let revision = match &args.revision {
        Some(text) => history.resolve(text)?,
        None => history.head(&branch)?,
    };
    let at = working_tree(&history, at)?;
    push(
        &binding.seams,
        &PushAsk {
            branch,
            revision,
            at,
        },
    )
}

/// The push of what the working tree of the repository at `at` left, the
/// moon cache projection's root, so each entry is packed from the
/// archives the build named.
fn ask_left(binding: &SeamResult<Binding>, at: &Path) -> SeamResult<PushedLeft> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let ask = LeftAsk {
        at: working_tree(&history, at)?,
    };
    push_left(&binding.seams, &ask)
}

/// The push of the files in `folder`, each named by a build identity of
/// the bound build profile.
fn ask_folder(binding: &SeamResult<Binding>, folder: &Path) -> SeamResult<PushedFolder> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let store = binding.seams.store.as_ref();
    push_folder(store, folder, profiles::build::identity_of)
}

/// The working tree of the repository at `at`, whose run a push writes,
/// as the build is given it; absent naming it where there is none.
fn working_tree(history: &timber_core::History, at: &Path) -> SeamResult<String> {
    let tree = history.workdir().ok_or_else(|| {
        SeamError::absent(
            &Source::history(LOCAL),
            format!("working tree at {}, whose run is pushed", at.display()),
        )
    })?;
    Ok(tree.display().to_string())
}

/// The worst of the entries' refused and unreadable answers, an archive
/// not on the host counting as an answer.
fn worst(entries: &[(BuildId, SeamResult<Written>)]) -> i32 {
    render::worst(entries.iter().map(|(_, entry)| match entry {
        Ok(_) | Err(SeamError::Absent(_)) => render::OK,
        Err(not) => render::code(not),
    }))
}

fn text(out: &mut dyn Write, answer: &SeamResult<Push>) -> io::Result<()> {
    let push = match answer {
        Ok(push) => push,
        Err(not) => return render::not(out, "", not),
    };
    if push.entries.is_empty() {
        writeln!(out, "no passing verdict of {} names a build", push.revision)?;
    }
    lines(out, &push.entries)
}

fn text_left(out: &mut dyn Write, answer: &SeamResult<PushedLeft>) -> io::Result<()> {
    let pushed = match answer {
        Ok(pushed) => pushed,
        Err(not) => return render::not(out, "", not),
    };
    if pushed.entries.is_empty() {
        writeln!(out, "the run in {} left no build that passed", pushed.at)?;
    }
    lines(out, &pushed.entries)
}

/// One line per file, the signed result's with the hash that a landing
/// commit names it by, and what was not pushed on `err`, whose words the
/// merge queue gives as the run's outcome.
fn text_folder(
    out: &mut dyn Write,
    err: &mut dyn Write,
    answer: &SeamResult<PushedFolder>,
) -> io::Result<()> {
    let pushed = match answer {
        Ok(pushed) => pushed,
        Err(not) => return render::not(err, "", not),
    };
    if pushed.entries.is_empty() {
        writeln!(out, "{} holds no file", pushed.folder)?;
    }
    let builds = pushed.entries.iter();
    let builds = builds.map(|(build, entry)| (printable(build.as_str()), entry));
    let result = pushed.result.iter();
    let result = result.map(|entry| ("the signed result".to_string(), entry));
    for (what, entry) in builds.chain(result) {
        match entry {
            Ok(e) if e.held_already => writeln!(out, "{what} held already at {}", e.digest)?,
            Ok(e) => writeln!(out, "{what} pushed, {}", e.digest)?,
            Err(not) => {
                render::not(err, &format!("{what}: "), not)?;
                writeln!(err, "the push stops at the first file that is not held")?;
            }
        }
    }
    Ok(())
}

/// One line per build identity: pushed with its digest, held already,
/// absent, or why not.
fn lines(out: &mut dyn Write, entries: &[(BuildId, SeamResult<Written>)]) -> io::Result<()> {
    for (build, entry) in entries {
        let build = printable(build.as_str());
        match entry {
            Ok(written) => match &written.held_at {
                None => writeln!(out, "{build} pushed, {}", written.entry.digest)?,
                Some(at) => writeln!(out, "{build} held already at {at}")?,
            },
            Err(SeamError::Absent(a)) => writeln!(out, "{build} absent: {}", printable(&a.what))?,
            Err(not) => render::not(out, &format!("{build}: "), not)?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use timber_core::Stored;
    use timber_seams::{Digest, Seam, Why};

    use super::*;

    /// A build's name is what a run's record gives, and its line is one line
    /// however its answer goes.
    #[test]
    fn a_build_whose_name_breaks_a_line_is_told_on_one() {
        let source = Source::new(Seam::Store, "registry");
        for not in [
            SeamError::absent(&source, "a\n::error::b"),
            SeamError::unreadable(&source, "a\n::error::b", None),
        ] {
            let mut out = Vec::new();
            lines(&mut out, &[(BuildId::new("::warning::c\r"), Err(not))]).unwrap();
            let said = String::from_utf8(out).unwrap();
            assert_eq!(said.matches(['\n', '\r']).count(), 1, "{said:?}");
            assert!(said.starts_with(":\\u{3a}warning::c"), "{said}");
            let begins = |line: &str| line.trim_start().starts_with("::");
            assert!(!said.lines().any(begins), "{said}");
        }
    }

    /// sluice gives a failed push by what it said on standard error alone.
    #[test]
    fn a_file_not_pushed_is_said_on_standard_error_with_the_stores_words() {
        let said = Some("quota exceeded".into());
        let refused = SeamError::refused(&Source::new(Seam::Store, "registry"), Why::Said, said);
        let stored = Stored {
            digest: Digest::of(b"one"),
            held_already: false,
        };
        let answer = Ok(PushedFolder {
            folder: "/run/files".into(),
            entries: vec![
                (BuildId::new("aa"), Ok(stored)),
                (BuildId::new("bb"), Err(refused)),
            ],
            result: None,
        });
        let (mut out, mut err) = (Vec::new(), Vec::new());
        text_folder(&mut out, &mut err, &answer).unwrap();
        let (out, err) = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        assert!(out.starts_with("aa pushed, sha256:") && out.lines().count() == 1);
        assert!(err.starts_with("bb: ") && err.contains("quota exceeded"));
    }

    #[test]
    fn the_signed_results_hash_is_a_line_and_a_member_of_the_json() {
        let stored = |bytes: &[u8]| Stored {
            digest: Digest::of(bytes),
            held_already: false,
        };
        let mut pushed = PushedFolder {
            folder: "/run/files".into(),
            entries: vec![(BuildId::new("aa"), Ok(stored(b"one")))],
            result: Some(Ok(stored(b"signed"))),
        };
        let hash = Digest::of(b"signed");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        text_folder(&mut out, &mut err, &Ok(pushed.clone())).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert_eq!(
            out.lines().last(),
            Some(format!("the signed result pushed, {hash}").as_str())
        );
        assert!(err.is_empty());

        let json = serde_json::to_value(&pushed).unwrap();
        assert_eq!(json["entries"].as_array().unwrap().len(), 1);
        assert_eq!(json["result"]["value"]["digest"], hash.as_str());
        assert_eq!(json["result"]["value"]["held_already"], false);
        pushed.result = None;
        let json = serde_json::to_value(&pushed).unwrap();
        assert!(json.get("result").is_none(), "{json}");
    }
}
