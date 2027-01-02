//! The target over a definition, its programs and git each answered by a
//! stand-in (timbers-unit-tests-answer-each-program-with-a-stand-in): its
//! reads and its applies.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::{json, Value};
use timber_fakes::FakeStore;
use timber_seams::{
    Artifact, ArtifactMeta, ChannelId, ChannelName, ComponentName, Ecosystem, EcosystemName, Given,
    IndexMeta, InstallationName, Manifest, OutputName, Revision, Secret, Version, FILE,
};

use super::code::{Applied, Code, Handed};
use super::definition::Typed;
use super::proof::proven;
use super::runs::Fill;
use super::*;
use crate::credentials::file::stand_in::given as handing;
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::run::{Call, Ran};
use crate::profiles::target::one_store;
use crate::profiles::tree::stand_in as tree;

const CHECKOUT: &str = "/work/checkout";
const COMPONENT: &str = "web";
const NAME: &str = "scripted";

/// A definition of `scripted` as the repository writes it.
fn definition(text: &str) -> Definition {
    definition::read(
        &toml::from_str(text).unwrap(),
        NAME,
        "the repository's .config/timber.toml",
    )
    .unwrap()
}

/// A definition that applies with `tool deploy {{state}}` and reads with
/// `tool read {{state}}`.
const READS: &str = "apply = [[\"tool\", \"deploy\", \"{{state}}\"]]\n\
                     [settings]\nstate = {}\n\
                     [read]\nrun = [[\"tool\", \"read\", \"{{state}}\"]]\n\
                     index = \"/timber/index\"\nat = \"/timber/at\"\n";

fn installation(settings: Value) -> Installation {
    Installation {
        name: InstallationName::new("production"),
        channel: ChannelId::new(
            Some(ComponentName::new(COMPONENT)),
            ChannelName::new("stable"),
        ),
        waits: false,
        settings,
    }
}

fn production() -> Installation {
    installation(json!({ "state": "the-state" }))
}

fn index(n: u8) -> Digest {
    Digest::of(&[b'i', n])
}

/// The checkout's repository, as the binding reads it from its remote.
fn repository() -> SeamResult<RepositoryName> {
    Ok(RepositoryName {
        owner: "acme".into(),
        name: "web".into(),
    })
}

/// A store and the target over `text`'s definition through it.
struct World {
    store: FakeStore,
    target: Adapter,
}

impl World {
    fn new(text: &str) -> World {
        World::of(text, repository())
    }

    /// The world of `text`'s definition in a checkout of `repository`.
    fn of(text: &str, repository: SeamResult<RepositoryName>) -> World {
        let store = FakeStore::new();
        let target = Adapter::new(
            definition(text),
            Path::new(CHECKOUT),
            repository,
            one_store(store.clone()),
        );
        World { store, target }
    }

    /// Version 1.2.0 of `web` published through the world's store, as
    /// [`publish`] publishes it.
    fn publish(&self, revision: Option<&str>, files: &[(&str, &str)], unheld: &[&str]) -> Verified {
        publish(&self.store, revision, files, unheld)
    }
}

/// Version 1.2.0 of `web` published at `revision`, each of `files` a
/// file artifact and its bytes, and some held by the store not at
/// all; the version verified.
pub(super) fn publish(
    store: &FakeStore,
    revision: Option<&str>,
    files: &[(&str, &str)],
    unheld: &[&str],
) -> Verified {
    publish_noted(store, revision, files, unheld, None)
}

/// Version 1.2.0 of `web` as [`publish`] publishes it, its index naming
/// `notes` as its notes where they are given.
pub(super) fn publish_noted(
    store: &FakeStore,
    revision: Option<&str>,
    files: &[(&str, &str)],
    unheld: &[&str],
    notes: Option<&[u8]>,
) -> Verified {
    let version = Version::new("1.2.0");
    let mut artifacts = Vec::new();
    let notes = notes.map(|bytes| (file_artifact::NOTES, COMPONENT, bytes));
    let files = files
        .iter()
        .map(|(name, text)| (FILE, *name, text.as_bytes()));
    for (ecosystem, name, bytes) in files.chain(notes) {
        let layer = store.put_bytes(bytes).unwrap().digest;
        let meta = ArtifactMeta::new(
            Ecosystem::new(ecosystem),
            EcosystemName::new(name),
            version.clone(),
        )
        .unwrap();
        let manifest = Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        };
        let digest = store.put_artifact(&manifest).unwrap().digest;
        artifacts.push(Artifact { digest, meta });
    }
    for name in unheld {
        let meta = ArtifactMeta::new(
            Ecosystem::new(FILE),
            EcosystemName::new(*name),
            version.clone(),
        )
        .unwrap();
        artifacts.push(Artifact {
            digest: Digest::of(name.as_bytes()),
            meta,
        });
    }
    let index = IndexMeta::new(ComponentName::new(COMPONENT), version.clone(), artifacts)
        .unwrap()
        .with(revision.map(Revision::new), None);
    let digest = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
    proven(Verified::new(
        digest,
        version,
        "web-v1.2.0",
        timber_seams::Source::new(timber_seams::Seam::Store, "fake"),
    ))
}

/// The reason an unreadable answer gives, and what it names.
fn unread<T: std::fmt::Debug>(answer: SeamResult<T>) -> (String, String) {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, Source::new(Seam::Target, NAME), "{u:?}");
            (u.what, u.said.unwrap_or_default())
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// The words of a refusal.
pub(super) fn refused<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Refused(r)) => r.said.unwrap_or_default(),
        other => panic!("answered {other:?}, not refused"),
    }
}

/// A stand-in for `tool` whose read prints `printed`.
fn reading(printed: impl Into<String>) -> StandIn {
    let printed = printed.into();
    StandIn::new("tool", move |_| Ok(Ran::exited(0, printed.clone(), "")))
}

/// A checkout on disk whose `folder` holds a `bun.lock`, so the packages of
/// the program there are installed, by the test's stand-in `bun`.
pub(super) fn locked(folder: &str) -> tempfile::TempDir {
    let checkout = tempfile::TempDir::new().unwrap();
    let folder = checkout.path().join(folder);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("bun.lock"), "{}").unwrap();
    checkout
}

/// Each file of `from`, where it is there, put in `to`, which is made.
fn copied(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).into_iter().flatten() {
        let from = entry.unwrap().path();
        let to = to.join(from.file_name().unwrap());
        match from.is_dir() {
            true => copied(&from, &to),
            false => drop(fs::copy(&from, &to).unwrap()),
        }
    }
}

/// That a run in `dir` was made in `folder` of a worktree of its apply's own.
pub(super) fn in_a_tree_of_its_own(dir: Option<&Path>, folder: &str) {
    let dir = dir.expect("a run is made in a folder");
    assert!(dir.ends_with(Path::new("checkout").join(folder)), "{dir:?}");
    let own = dir.to_string_lossy();
    let own = own.contains("/timber/worktrees/") && own.contains("/at-");
    assert!(own, "{dir:?} is in no worktree");
}

/// A stand-in for git, its checkout at `head`, its tracked files
/// changed as `status` says. A worktree that it makes holds what the
/// checkout's folder does.
pub(super) fn git_at(head: &'static str, status: &'static str) -> StandIn {
    let common = tempfile::TempDir::new().unwrap();
    StandIn::new("git", move |call| {
        let Some(args) = tree::asked(call) else {
            return Ok(Ran::exited(1, "", ""));
        };
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let printed = match args[2..] {
            ["rev-parse", .., "--git-common-dir"] => common.path().display().to_string(),
            ["rev-parse", "--is-inside-work-tree", "HEAD"] => format!("true\n{head}\n"),
            ["rev-parse", ..] => format!("{head}\n"),
            ["status", ..] => status.to_string(),
            ["worktree", "add", .., made, _] => {
                copied(Path::new(args[1]), Path::new(made));
                String::new()
            }
            ["cat-file" | "ls-tree", ..] | ["worktree", "remove", ..] => String::new(),
            ref other => panic!("git was asked {other:?}"),
        };
        Ok(Ran::exited(0, printed, ""))
    })
}

mod reads {
    use super::*;

    #[test]
    fn current_and_report_read_the_digest_and_the_time_at_the_pointers() {
        let printed = format!(
            "{{\"url\": \"https://example.com\", \"timber\": {{\"index\": \"{}\", \"at\": \
             \"2026-12-08T10:00:00Z\"}}}}",
            index(2)
        );
        let tool = reading(printed);
        let world = World::new(READS);
        assert_eq!(
            world.target.current(&production(), &Given::none()),
            Ok(index(2))
        );
        assert_eq!(
            world.target.report(&production(), &Given::none()),
            Ok(Running {
                digest: index(2),
                converged_at: "2026-12-08T10:00:00Z".into(),
                note: None,
            })
        );
        let call = tool.calls().remove(0);
        assert_eq!(call.args_text(), ["read", "the-state"]);
        assert_eq!(call.dir.as_deref(), Some(Path::new(CHECKOUT)));
    }

    /// The tool names the move that it last took, or none, and what is no
    /// digest is unread. A definition that names no `move` runs nothing.
    #[test]
    fn last_taken_reads_the_move_at_its_pointer() {
        let moves = format!("{READS}move = \"/timber/move\"\n");
        let taken = |read: &str, held: Value| {
            let answer = json!({ "timber": { "index": index(2), "at": "now", "move": held } });
            let tool = reading(answer.to_string());
            let world = World::new(read);
            let taken = world.target.last_taken(&production(), &Given::none());
            (taken, tool.calls().len())
        };
        assert_eq!(taken(&moves, json!(index(1))), (Ok(Some(index(1))), 1));
        assert_eq!(taken(&moves, Value::Null), (Ok(None), 1));
        assert_eq!(taken(READS, json!(index(1))), (Ok(None), 0));
        let (_, said) = unread(taken(&moves, json!("m1")).0);
        assert_eq!(
            said,
            "the read's answer holds \"m1\" at /timber/move, which is no digest"
        );
    }

    #[test]
    fn an_answer_that_is_no_json_is_unread() {
        let _tool = reading("Error: no stage\n");
        let (what, said) = unread(
            World::new(READS)
                .target
                .current(&production(), &Given::none()),
        );
        assert_eq!(what, "what installation production of web runs");
        assert!(
            said.starts_with("the read's last run printed no JSON document (")
                && said.ends_with("): Error: no stage"),
            "{said}"
        );
    }

    /// Of more than one document, the last is the answer, whatever an earlier one
    /// holds.
    #[test]
    fn a_last_document_that_is_no_record_is_unread() {
        let record = json!({ "timber": { "index": index(2), "at": "now" } });
        let _tool = reading(format!("{record}\n{{\"url\": \"https://example.com\"}}\n"));
        let world = World::new(READS);
        let (_, said) = unread(world.target.current(&production(), &Given::none()));
        assert!(said.contains("nothing at /timber/index"), "{said}");
    }

    /// The words of a tool that answers nothing are cut, and hold no key.
    #[test]
    fn what_is_printed_for_an_answer_is_said_cut_and_with_no_key() {
        let said = std::thread::spawn(|| {
            timber_seams::keep_out_of_words(b"the-token-1a2b");
            let _tool = reading(format!("sent the-token-1a2b\n{}", "word ".repeat(1000)));
            let world = World::new(READS);
            unread(world.target.current(&production(), &Given::none())).1
        });
        let said = said.join().unwrap();
        assert!(said.contains("): sent <secret>\nword "), "{said}");
        assert!(said.len() < 700, "{said}");
    }

    #[test]
    fn a_pointer_that_finds_nothing_is_unread_naming_it() {
        let _tool = reading("{\"url\": \"https://example.com\"}");
        let world = World::new(READS);
        for answer in [
            world
                .target
                .current(&production(), &Given::none())
                .map(|_| ()),
            world
                .target
                .report(&production(), &Given::none())
                .map(|_| ()),
        ] {
            let (_, said) = unread(answer);
            assert_eq!(
                said,
                "the read's answer holds nothing at /timber/index: {\"url\":\"https://example.com\"}"
            );
        }
    }

    #[test]
    fn a_value_that_is_no_digest_is_unread() {
        let _tool = reading("{\"timber\": {\"index\": \"i2\", \"at\": 3}}");
        let (_, said) = unread(
            World::new(READS)
                .target
                .current(&production(), &Given::none()),
        );
        assert_eq!(
            said,
            "the read's answer holds \"i2\" at /timber/index, which is no digest"
        );
    }
}

mod applies {
    use super::*;

    const AT_REVISION: &str = "at_revision = true\napply = [[\"tool\", \"deploy\"]]\n";

    #[test]
    fn the_versions_files_are_handed_to_the_runs_and_removed_after() {
        let seen: Rc<RefCell<Option<(PathBuf, BTreeMap<String, String>)>>> = Rc::default();
        let kept = seen.clone();
        let _tool = StandIn::new("tool", move |call| {
            let files = PathBuf::from(call.var("TIMBER_FILES").unwrap());
            let held = std::fs::read_dir(&files)
                .unwrap()
                .map(|entry| {
                    let path = entry.unwrap().path();
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    (name, std::fs::read_to_string(&path).unwrap())
                })
                .collect();
            *kept.borrow_mut() = Some((files, held));
            Ok(Ran::exited(0, "", ""))
        });
        let world = World::new("apply = [[\"tool\", \"deploy\", \"{{files}}\"]]\n");
        let version = world.publish(None, &[("worker", "the worker"), ("page", "the page")], &[]);
        world
            .target
            .apply(&installation(json!({})), &version, &Given::none())
            .unwrap();
        let (files, held) = seen.borrow().clone().expect("the run ran");
        assert_eq!(
            held,
            BTreeMap::from([
                ("page".to_string(), "the page".to_string()),
                ("worker".to_string(), "the worker".to_string()),
            ])
        );
        assert!(!files.exists(), "the version's files outlived the apply");
    }

    /// The folders that `tool` ran in, in order.
    fn folders(tool: &StandIn) -> Vec<PathBuf> {
        tool.calls().into_iter().map(|c| c.dir.unwrap()).collect()
    }

    /// The commits that git was asked to make a worktree of.
    fn made(git: &StandIn) -> Vec<String> {
        let asked = git.calls().into_iter();
        let asked = asked.filter_map(|call| tree::asked(&call));
        let made = asked.filter(|args| args[2..4] == ["worktree", "add"]);
        made.map(|args| args.last().unwrap().clone()).collect()
    }

    /// What the core asks of an apply, in its order; the folder of each run.
    fn read_applied_and_reported(head: &'static str, status: &'static str) -> Vec<PathBuf> {
        let printed = json!({ "timber": { "index": index(2), "at": "now" } }).to_string();
        let tool = reading(printed);
        let git = git_at(head, status);
        let world = World::new(&format!("at_revision = true\n{READS}"));
        let version = world.publish(Some("r2"), &[], &[]);
        let none = Given::none();
        world.target.starts(&production(), &version, &none).unwrap();
        world.target.current(&production(), &none).unwrap();
        world.target.apply(&production(), &version, &none).unwrap();
        world.target.report(&production(), &none).unwrap();
        world.target.ended();
        assert_eq!(made(&git), ["r2"], "one worktree for the whole apply");
        let dirs = folders(&tool);
        assert!(!dirs[1].exists(), "the worktree outlived the apply");
        world.target.current(&production(), &none).unwrap();
        assert_eq!(folders(&tool)[3], Path::new(CHECKOUT));
        dirs
    }

    /// The checkout is at another revision, or holds a change, and neither stops
    /// the deploy nor goes into it: the read before it, its runs and the report
    /// after are made in one worktree at the version's revision.
    #[test]
    fn an_apply_and_its_reads_run_in_a_worktree_at_the_versions_revision() {
        for (head, status) in [("r3", ""), ("r2", " M deploy.sh\n")] {
            let dirs = read_applied_and_reported(head, status);
            assert_eq!(dirs.len(), 3);
            for dir in &dirs {
                in_a_tree_of_its_own(Some(dir), ".");
                assert_eq!(dir, &dirs[0]);
            }
        }
    }

    #[test]
    fn a_checkout_as_the_version_landed_is_read_before_the_apply() {
        let dirs = read_applied_and_reported("r2", "");
        assert_eq!(dirs[0], Path::new(CHECKOUT));
        in_a_tree_of_its_own(Some(&dirs[1]), ".");
        assert_eq!(dirs[1..], [dirs[1].clone(), dirs[1].clone()]);
    }

    /// The person can commit at that moment, which takes the index's lock.
    #[test]
    fn the_checkouts_status_is_read_with_no_lock_on_its_index() {
        let _tool = reading("{}");
        let git = git_at("r2", "");
        let world = World::new(&format!("at_revision = true\n{READS}"));
        let version = world.publish(Some("r2"), &[], &[]);
        let started = world.target.starts(&production(), &version, &Given::none());
        started.unwrap();
        let asked: Vec<_> = git.calls().iter().map(|call| call.args_text()).collect();
        let status = asked.iter().find(|args| args.contains(&"status".into()));
        let status = status.expect("git is asked for the status");
        assert!(status.contains(&"--no-optional-locks".into()), "{status:?}");
        let head = |args: &&Vec<String>| args.contains(&"rev-parse".into());
        assert_eq!(asked.iter().filter(head).count(), 1, "{asked:?}");
    }

    /// A bare repository has no files of its own to read in, whatever its head is.
    #[test]
    fn a_bare_repository_at_the_versions_revision_is_read_in_a_worktree() {
        let tool = reading("{}");
        let common = tempfile::TempDir::new().unwrap();
        let _git = StandIn::new("git", move |call| {
            let args = call.args_text();
            let asks = |word: &str| args.iter().any(|arg| arg == word);
            Ok(match () {
                () if asks("status") => Ran::exited(
                    128,
                    "",
                    "fatal: this operation must be run in a work tree\n",
                ),
                () if asks("--is-inside-work-tree") => Ran::exited(0, "false\nr2\n", ""),
                () if asks("--git-common-dir") => {
                    Ran::exited(0, common.path().display().to_string(), "")
                }
                () if asks("rev-parse") => Ran::exited(0, "r2\n", ""),
                () => Ran::exited(0, "", ""),
            })
        });
        let world = World::new(&format!("at_revision = true\n{READS}"));
        let version = world.publish(Some("r2"), &[], &[]);
        let none = Given::none();
        world.target.starts(&production(), &version, &none).unwrap();
        let _ = world.target.current(&production(), &none);
        in_a_tree_of_its_own(tool.calls()[0].dir.as_deref(), ".");
    }

    /// With no read there is nothing to ask before the deploy, which makes the
    /// worktree itself.
    #[test]
    fn a_definition_that_reads_nothing_makes_no_worktree_to_read_in() {
        let git = git_at("r3", "");
        let world = World::new(AT_REVISION);
        let version = world.publish(Some("r2"), &[], &[]);
        let started = world
            .target
            .starts(&installation(json!({})), &version, &Given::none());
        started.unwrap();
        assert!(git.calls().is_empty());
    }

    #[test]
    fn a_worktree_goes_away_where_the_apply_fails() {
        let tool = StandIn::new("tool", |_| Ok(Ran::exited(1, "", "no such stage\n")));
        let _git = git_at("r3", "");
        let world = World::new(AT_REVISION);
        let version = world.publish(Some("r2"), &[], &[]);
        let applied = world
            .target
            .apply(&installation(json!({})), &version, &Given::none());
        assert!(unread(applied).1.starts_with("no such stage\n"));
        world.target.ended();
        let ran = folders(&tool).remove(0);
        in_a_tree_of_its_own(Some(&ran), ".");
        assert!(!ran.exists(), "the worktree outlived the apply");
    }

    /// A definition that does not ask for the version's revision runs in the
    /// checkout, where its program finds what is installed there.
    #[test]
    fn an_apply_that_asks_for_no_revision_makes_no_worktree() {
        let tool = StandIn::quiet("tool");
        let git = git_at("r3", "");
        let world = World::new("apply = [[\"tool\", \"deploy\"]]\n");
        let version = world.publish(Some("r2"), &[], &[]);
        world
            .target
            .apply(&installation(json!({})), &version, &Given::none())
            .unwrap();
        assert_eq!(tool.calls()[0].dir.as_deref(), Some(Path::new(CHECKOUT)));
        assert!(git.calls().is_empty());
    }

    #[test]
    fn a_checkout_given_at_another_revision_is_refused_naming_both() {
        let tool = StandIn::quiet("tool");
        let _git = git_at("r3", "");
        let world = World::new(AT_REVISION);
        world.target.run_in(Some(Path::new(CHECKOUT)));
        let version = world.publish(Some("r2"), &[], &[]);
        let said = refused(
            world
                .target
                .apply(&installation(json!({})), &version, &Given::none()),
        );
        assert!(
            said.starts_with("the checkout /work/checkout is at r3, and version 1.2.0 is of r2"),
            "{said}"
        );
        assert!(tool.calls().is_empty(), "a program was run");
    }

    #[test]
    fn a_checkout_given_that_holds_a_change_is_refused_naming_it() {
        let tool = StandIn::quiet("tool");
        let git = git_at("r2", " M workers/control-plane/alchemy.run.ts\n");
        let world = World::new(AT_REVISION);
        world.target.run_in(Some(Path::new(CHECKOUT)));
        let version = world.publish(Some("r2"), &[], &[]);
        let said = refused(
            world
                .target
                .apply(&installation(json!({})), &version, &Given::none()),
        );
        assert!(
            said.starts_with("the checkout /work/checkout holds a change to a tracked file"),
            "{said}"
        );
        assert!(tool.calls().is_empty(), "a program was run");
        let asked: Vec<Vec<String>> = git.calls().iter().filter_map(tree::asked).collect();
        assert_eq!(
            asked,
            [
                vec!["-C", CHECKOUT, "rev-parse", "HEAD"],
                vec![
                    "-C",
                    CHECKOUT,
                    "status",
                    "--porcelain",
                    "--untracked-files=no"
                ],
            ]
        );
    }

    #[test]
    fn an_index_naming_no_revision_is_refused_naming_it() {
        let tool = StandIn::quiet("tool");
        let git = git_at("r2", "");
        let world = World::new(AT_REVISION);
        let version = world.publish(None, &[], &[]);
        let said = refused(
            world
                .target
                .apply(&installation(json!({})), &version, &Given::none()),
        );
        assert_eq!(
            said,
            format!(
                "the index {} of version 1.2.0 names no revision, and the scripted adapter \
                 applies a version only in a checkout at its revision",
                version.index()
            )
        );
        assert!(tool.calls().is_empty() && git.calls().is_empty());
    }

    #[test]
    fn the_runs_run_in_order_and_the_first_that_fails_stops_the_apply() {
        let tool = StandIn::new("tool", |call| {
            Ok(match call.args_text()[0].as_str() {
                "first" => Ran::exited(1, "", "no such stage\n"),
                _ => Ran::exited(0, "", ""),
            })
        });
        let _git = git_at("r2", "");
        let world = World::new(
            "at_revision = true\napply = [[\"tool\", \"first\"], [\"tool\", \"second\"]]\n",
        );
        let version = world.publish(Some("r2"), &[], &[]);
        let (what, said) = unread(world.target.apply(
            &installation(json!({})),
            &version,
            &Given::none(),
        ));
        assert_eq!(what, "tool first");
        assert!(said.starts_with("no such stage\n"), "{said}");
        let ran: Vec<Vec<String>> = tool.calls().iter().map(|c| c.args_text()).collect();
        assert_eq!(ran, [vec!["first"]]);

        let tool = StandIn::quiet("tool");
        world
            .target
            .apply(&installation(json!({})), &version, &Given::none())
            .unwrap();
        let ran: Vec<Vec<String>> = tool.calls().iter().map(|c| c.args_text()).collect();
        assert_eq!(ran, [vec!["first"], vec!["second"]]);
    }
}

mod group {
    use std::cell::Cell;

    use timber_conformance::seams::adapters::{self, AdaptersRig};
    use timber_conformance::seams::target::{self, TargetRig};
    use timber_conformance::{run, Rig};
    use timber_seams::{BuildId, Envelope, Held, Name, Pushed, Put};

    use super::*;

    /// A store that answers a read of a digest it was told stands for
    /// another with what that other holds, so the target group can hand
    /// the target a version at a digest of its own choosing, as the core
    /// hands one after its verify.
    #[derive(Clone, Default)]
    struct Aliased {
        store: FakeStore,
        aliases: Rc<RefCell<BTreeMap<Digest, Digest>>>,
    }

    impl Store for Aliased {
        fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
            self.store.put_bytes(bytes)
        }
        fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
            self.store.put_artifact(manifest)
        }
        fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
            self.store.put_copy(manifest, digest)
        }
        fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
            self.store.attach(subject, attestation)
        }
        fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
            self.store.claims_of(digest)
        }
        fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
            self.store.name(name, to, expected)
        }
        fn resolve(&self, name: &Name) -> SeamResult<Digest> {
            self.store.resolve(name)
        }
        fn read(&self, digest: &Digest) -> SeamResult<Held> {
            let to = self.aliases.borrow().get(digest).cloned();
            self.store.read(to.as_ref().unwrap_or(digest))
        }
        fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
            let to = self.aliases.borrow().get(digest).cloned();
            self.store.bytes_of(to.as_ref().unwrap_or(digest))
        }
        fn versions(
            &self,
            ecosystem: &Ecosystem,
            name: &EcosystemName,
        ) -> SeamResult<Vec<Version>> {
            self.store.versions(ecosystem, name)
        }
        fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
            self.store.cache_entries()
        }
        fn remove_cache_entry(&self, build: &BuildId, listed: &Pushed) -> SeamResult<()> {
            self.store.remove_cache_entry(build, listed)
        }
    }

    impl Aliased {
        /// A version of one file published at `revision`, and read at `digest`
        /// as a store holds an index at its own.
        fn verified(&self, revision: Option<&str>, digest: &Digest) -> Verified {
            let files = [("worker", "the worker")];
            let published = publish(&self.store, revision, &files, &[]);
            self.aliases
                .borrow_mut()
                .insert(digest.clone(), published.index().clone());
            proven(Verified::new(
                digest.clone(),
                published.version().clone(),
                published.tag(),
                timber_seams::Source::new(timber_seams::Seam::Store, "fake"),
            ))
        }
    }

    /// What the stand-in `tool` keeps of each state it deployed: the
    /// index and the moment its apply handed it, as a program records
    /// them in its own system.
    type Marker = Rc<RefCell<BTreeMap<String, (String, String)>>>;

    /// A stand-in `tool` whose deploy keeps `TIMBER_INDEX` and `TIMBER_AT`
    /// under the state it is handed, and whose read prints them, where it
    /// keeps them, as `timber.index` and `timber.at`; a read of
    /// [`UNREACHABLE`] fails with [`WORDS`].
    fn marking() -> StandIn {
        let held: Marker = Rc::default();
        StandIn::new("tool", move |call| {
            let args = call.args_text();
            let state = args[1].clone();
            let var = |name| call.var(name).unwrap().to_string_lossy().into_owned();
            Ok(match args[0].as_str() {
                "deploy" => {
                    held.borrow_mut()
                        .insert(state, (var("TIMBER_INDEX"), var("TIMBER_AT")));
                    Ran::exited(0, "", "")
                }
                _ if state == UNREACHABLE => Ran::exited(1, "", WORDS),
                _ => match held.borrow().get(&state) {
                    Some((index, at)) => Ran::exited(
                        0,
                        json!({ "timber": { "index": index, "at": at } }).to_string(),
                        "",
                    ),
                    None => Ran::exited(1, "", format!("no state at {state}")),
                },
            })
        })
    }

    /// The state whose read fails, and the words it fails with.
    const UNREACHABLE: &str = "gone";
    const WORDS: &str = "dial tcp: lookup state.example.com: no such host";

    /// The target group's rig over an adapter whose runs are a stand-in
    /// `tool`: its apply keeps `TIMBER_INDEX` and `TIMBER_AT` under the
    /// installation's `state` in memory, and its read prints them as the
    /// definition's pointers find them, where the definition reads at
    /// all; the unreadable installation's state is one whose read fails
    /// with the rig's words, and the foreign settings add a `token`
    /// (timber-keeps-no-credential). Where the definition takes
    /// credentials, each installation names two, each in a variable of its
    /// own, as [`NAMED`] lists them.
    struct AdapterRig {
        store: Aliased,
        target: Adapter,
        marker: bool,
        installations: Cell<u32>,
        tool: StandIn,
    }

    /// Each variable an installation's credential is handed in, with the
    /// credential's name.
    const NAMED: [(&str, &str); 2] = [
        ("FIRST_TOKEN", "TOOL_FIRST"),
        ("SECOND_TOKEN", "TOOL_SECOND"),
    ];

    impl AdapterRig {
        fn new(text: &str) -> AdapterRig {
            let tool = marking();
            let store = Aliased::default();
            let target = Adapter::new(
                definition(text),
                Path::new(CHECKOUT),
                repository(),
                one_store(store.clone()),
            );
            AdapterRig {
                store,
                marker: target.definition().read.is_some(),
                target,
                installations: Cell::new(0),
                tool,
            }
        }

        fn next(&self, state: Option<&str>) -> Installation {
            self.installations.set(self.installations.get() + 1);
            let own = format!("state-{}", self.installations.get());
            let mut table = json!({ "state": state.unwrap_or(&own) });
            if self.target.definition().credentials.is_some() {
                table["credentials"] = json!(BTreeMap::from(NAMED));
            }
            installation(table)
        }
    }

    impl Rig for AdapterRig {
        fn profile(&self) -> String {
            NAME.into()
        }
    }

    impl TargetRig for AdapterRig {
        fn target(&self) -> &dyn Target {
            &self.target
        }

        /// A version of one file published, and read at `digest` as a
        /// store holds an index at its own: the suite stands in the
        /// core's place, which makes a `Verified` after its verify
        /// (a-reconciler-verifies-before-every-apply).
        fn verified(&self, digest: &Digest) -> Verified {
            self.store.verified(None, digest)
        }

        /// The adapter is pushed to, handed the head at desired, so
        /// `head` is left unread.
        fn installation(&self, _head: Option<&Digest>) -> Installation {
            self.next(None)
        }

        fn unreadable_installation(&self) -> (Installation, String) {
            if !self.marker {
                return (
                    self.next(None),
                    "the scripted adapter reads nothing of what runs, so it holds no marker of \
                     what it applied"
                        .into(),
                );
            }
            (self.next(Some(UNREACHABLE)), WORDS.into())
        }

        fn holds_marker(&self) -> bool {
            self.marker
        }

        fn foreign_settings(&self) -> (Installation, String) {
            let mut installation = self.next(None);
            installation.settings["token"] = json!("a credential");
            (installation, "token".into())
        }

        /// None: the scripted adapter's one setting is a string.
        fn output_settings(&self) -> (Installation, Vec<OutputSetting>) {
            (self.next(None), vec![])
        }

        fn given(&self, _installation: &Installation) -> Given {
            match self.target.definition().credentials {
                Some(_) => handing(&NAMED.map(|(_, name)| (name, name))),
                None => Given::none(),
            }
        }

        /// What the last run of the tool saw in each credential's variable.
        fn handed(&self) -> Option<BTreeMap<CredentialName, Secret>> {
            let calls = self.tool.calls();
            let seen = NAMED.into_iter().filter_map(|(variable, name)| {
                let value = calls.last()?.var(variable)?;
                let name = CredentialName::of(name).unwrap();
                Some((name, Secret::new(value.as_encoded_bytes().to_vec())))
            });
            Some(seen.collect())
        }
    }

    #[test]
    fn an_adapter_that_reads_what_runs_keeps_the_targets_contract() {
        run(target::GROUP, &target::scenarios(), &|| {
            Box::new(AdapterRig::new(READS))
        })
        .assert();
    }

    #[test]
    fn an_adapter_that_takes_credentials_keeps_the_targets_contract() {
        let text = format!("credentials = \"value\"\n{READS}");
        let report = run(target::GROUP, &target::scenarios(), &|| {
            Box::new(AdapterRig::new(&text))
        });
        report.assert();
        let not: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
        assert_eq!(not, ["applied where no marker is held"], "{report}");
    }

    #[test]
    fn an_adapter_with_no_read_keeps_the_targets_contract() {
        let report = run(target::GROUP, &target::scenarios(), &|| {
            Box::new(AdapterRig::new(
                "apply = [[\"tool\", \"deploy\", \"{{state}}\"]]\n[settings]\nstate = {}\n",
            ))
        });
        report.assert();
        let not: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
        assert_eq!(
            not,
            [
                "converged and reported",
                "handed the credentials it answered"
            ],
            "{report}"
        );
    }

    /// The adapters group's rig over the maker: its store an aliased one,
    /// its definitions run a stand-in `tool` keeping a marker in memory, each in
    /// a worktree that a stand-in `git` makes at the version's revision.
    struct MadeRig {
        store: Aliased,
        made: Made,
        states: Cell<u32>,
        _tool: StandIn,
        _git: StandIn,
    }

    impl MadeRig {
        fn new() -> MadeRig {
            let store = Aliased::default();
            let opened = store.clone();
            MadeRig {
                made: Made::new(
                    Box::new(move || Ok(one_store(opened.clone()))),
                    Path::new(CHECKOUT),
                    repository(),
                ),
                store,
                states: Cell::new(0),
                _tool: marking(),
                _git: git_at("r2", ""),
            }
        }
    }

    impl Rig for MadeRig {
        fn profile(&self) -> String {
            "adapter".into()
        }
    }

    impl AdaptersRig for MadeRig {
        fn adapters(&self) -> &dyn Adapters {
            &self.made
        }

        fn definition(&self) -> (TargetProfile, Value) {
            let written: toml::Table = toml::from_str(READS).unwrap();
            (
                TargetProfile::new(NAME),
                serde_json::to_value(written).unwrap(),
            )
        }

        fn foreign_definition(&self) -> (TargetProfile, Value, String) {
            let (name, mut definition) = self.definition();
            definition["command"] = json!("flyctl deploy");
            (name, definition, "command".into())
        }

        fn installation(&self) -> Installation {
            self.states.set(self.states.get() + 1);
            installation(json!({ "state": format!("state-{}", self.states.get()) }))
        }

        fn verified(&self, digest: &Digest) -> Verified {
            self.store.verified(Some("r2"), digest)
        }
    }

    #[test]
    fn the_maker_keeps_the_adapters_contract() {
        run(adapters::GROUP, &adapters::scenarios(), &|| {
            Box::new(MadeRig::new())
        })
        .assert();
    }
}

// Requirement: A target answers the credentials its installation names

/// A target over a definition that takes credentials answers the
/// name of each its installation's `credentials` maps a variable to, in
/// order by name; over one that takes none, a table naming credentials
/// is unreadable as desired is (timber-keeps-no-credential).
#[test]
fn credentials_are_the_installations_map_in_order() {
    let world = World::new(&format!("credentials = \"value\"\n{READS}"));
    let installation = installation(json!({
        "state": "the-state",
        "credentials": {
            "CLOUDFLARE_API_TOKEN": "CF_PRODUCTION",
            "AWS_SHARED_CREDENTIALS_FILE": "AWS_STAGING",
        },
    }));
    assert_eq!(
        world.target.credentials(&installation),
        Ok(vec![
            CredentialName::of("AWS_STAGING").unwrap(),
            CredentialName::of("CF_PRODUCTION").unwrap(),
        ])
    );
    assert_eq!(world.target.credentials(&production()), Ok(vec![]));

    let none = World::new(READS);
    let head = || Ok(index(1));
    assert_eq!(
        unread(none.target.credentials(&installation)),
        unread(none.target.desired(&installation, &head))
    );
}

/// A definition of `scripted` naming the `github_release` code, each of
/// its roles a run of `tool` naming the role, the one credential handed
/// by value in `TOOL_TOKEN`.
const CODED: &str = "code = \"github_release\"\n\
                     credentials = \"value\"\ncredential = \"TOOL_TOKEN\"\n\
                     [settings]\nfiles = { type = \"outputs\" }\n\
                     draft = { type = \"boolean\", default = false }\n\
                     proof = { type = \"boolean\", default = false }\n\
                     [runs]\n\
                     tag = [\"tool\", \"tag\", \"repos/{{repository}}/git/ref/tags/{{ref}}\"]\n\
                     tag_object = [\"tool\", \"tag_object\", \"{{object}}\"]\n\
                     latest = [\"tool\", \"latest\", \"{{repository}}\"]\n\
                     releases = [\"tool\", \"releases\"]\n\
                     tags = [\"tool\", \"tags\"]\n\
                     release = [\"tool\", \"release\", \"{{tag}}\"]\n\
                     create = [\"tool\", \"create\", \"{{tag}}\", \"{{notes}}\"]\n\
                     upload = [\"tool\", \"upload\", \"{{tag}}\", \"--clobber\", \"{{lacking}}\"]\n\
                     publish = [\"tool\", \"publish\", \"{{tag}}\"]\n\
                     write = [\"tool\", \"write\", \"{{tag}}\"]\n\
                     reference = [\"tool\", \"reference\", \"{{major}}\"]\n\
                     set = [\"tool\", \"set\", \"{{major}}\", \"{{repository_id}}\", \
                     \"{{before}}\", \"{{after}}\"]\n";

// Requirement: A code fills its own placeholders, a list as whole
// arguments

#[test]
fn a_roles_run_fills_a_list_as_arguments_and_answers_any_exit() {
    let tool = StandIn::new("tool", |call| {
        Ok(match call.args_text()[0].as_str() {
            "tag" => Ran::exited(1, "{}", "gh: Not Found (HTTP 404)\n"),
            _ => Ran::exited(0, "uploaded", ""),
        })
    });
    let definition = definition(CODED);
    let installation = installation(json!({ "files": [], "credential": "TOOL" }));
    let table = Table::read(&definition, &installation, &Source::new(Seam::Target, NAME)).unwrap();
    let given = handing(&[("TOOL", "a-token\n")]);
    let source = Source::new(Seam::Target, NAME);
    let runs = runs::Runs {
        definition: &definition,
        table: &table,
        installation: &installation,
        checkout: Path::new(CHECKOUT).to_path_buf(),
        repository: &repository(),
        given: &given,
        source: &source,
    };
    let operation = runs.begin().unwrap();
    let version = Verified::new(
        index(2),
        Version::new("1.2.0"),
        "web-v1.2.0",
        Source::new(Seam::Store, timber_fakes::PROFILE),
    );
    let applying = Applying {
        version: &version,
        files: Path::new("/tmp/the-files"),
        notes: None,
        proof: Path::new("/tmp/the-proof/proof.json"),
        asks: false,
    };
    let each = |items: &[&str]| Fill::Each(items.iter().map(|i| i.to_string()).collect());

    let two = operation
        .role(
            "upload",
            &[("lacking", each(&["/f/a.tar.gz", "/f/b.tar.gz"]))],
            Some(&applying),
        )
        .unwrap();
    let none = operation
        .role("upload", &[("lacking", each(&[]))], Some(&applying))
        .unwrap();
    let missing = operation
        .role("tag", &[("ref", Fill::One("v1".into()))], None)
        .unwrap();
    assert_eq!(two.ran.stdout, b"uploaded");
    assert_eq!(none.ran.code, Some(0));
    assert_eq!(missing.ran.code, Some(1));
    assert_eq!(missing.ran.stderr, b"gh: Not Found (HTTP 404)\n");
    let failed = format!("{:?}", missing.failed());
    assert!(
        failed.contains("tool tag repos/acme/web/git/ref/tags/v1")
            && failed.contains("gh: Not Found (HTTP 404)"),
        "{failed}"
    );
    let calls = tool.calls();
    let asked: Vec<Vec<String>> = calls.iter().map(|c| c.args_text()).collect();
    assert_eq!(
        asked,
        [
            vec![
                "upload",
                "web-v1.2.0",
                "--clobber",
                "/f/a.tar.gz",
                "/f/b.tar.gz"
            ],
            vec!["upload", "web-v1.2.0", "--clobber"],
            vec!["tag", "repos/acme/web/git/ref/tags/v1"],
        ]
    );
    for call in &calls {
        assert_eq!(
            call.var("TOOL_TOKEN"),
            Some(std::ffi::OsStr::new("a-token"))
        );
        assert_eq!(call.dir.as_deref(), Some(Path::new(CHECKOUT)));
    }
    assert_eq!(
        calls[0].var("TIMBER_AT"),
        calls[1].var("TIMBER_AT"),
        "one moment for each run of an apply"
    );
    assert_eq!(calls[2].var("TIMBER_AT"), None);
    let proofs = calls.iter().map(|call| call.var("TIMBER_PROOF"));
    let proof = Some(std::ffi::OsStr::new("/tmp/the-proof/proof.json"));
    assert_eq!(proofs.collect::<Vec<_>>(), [proof, proof, None]);
    assert_eq!(
        operation.handed("TOOL_TOKEN"),
        Some(std::ffi::OsStr::new("a-token"))
    );
}

// Requirement: A code answers current, report and apply through the
// definition's runs

/// A code of the test's own: current and report run `latest` and read
/// the index it prints, and the moment as `now`; apply runs `create`, then
/// `upload` with the file of each output `files` names, and keeps what
/// the notes' file held and what each operation was handed.
#[derive(Clone, Default)]
struct Own {
    seen: Rc<RefCell<Vec<String>>>,
}

impl Own {
    fn latest(&self, handed: &Handed<'_>) -> SeamResult<Digest> {
        self.seen.borrow_mut().push(format!(
            "{} in {}, files {:?}",
            handed.installation.name, handed.repository, handed.table.settings["files"]
        ));
        let answer = handed.roles.run("latest", &[])?;
        if answer.ran.code != Some(0) {
            return Err(answer.failed());
        }
        let printed = String::from_utf8_lossy(&answer.ran.stdout);
        Digest::parse(printed.trim()).map_err(|_| {
            SeamError::unreadable(
                handed.source,
                "what latest printed",
                Some(printed.to_string()),
            )
        })
    }
}

impl Code for Own {
    fn current(&self, handed: &Handed<'_>) -> SeamResult<Digest> {
        self.latest(handed)
    }

    fn report(&self, handed: &Handed<'_>) -> SeamResult<Running> {
        Ok(Running {
            digest: self.latest(handed)?,
            converged_at: "now".into(),
            note: None,
        })
    }

    fn apply(&self, handed: &Handed<'_>, applied: &Applied<'_>) -> SeamResult<Option<String>> {
        let notes = std::fs::read_to_string(handed.roles.notes().unwrap()).unwrap();
        self.seen.borrow_mut().push(format!(
            "apply of {} at {}, notes {notes:?}",
            applied.version.version(),
            applied.index.version()
        ));
        let created = handed.roles.run("create", &[])?;
        if created.ran.code != Some(0) {
            return Err(created.failed());
        }
        let Typed::Outputs(outputs) = &handed.table.settings["files"] else {
            panic!("files is a list of outputs")
        };
        let files = outputs
            .iter()
            .map(|output| applied.files.join(output.as_str()).display().to_string())
            .collect();
        handed
            .roles
            .run("upload", &[("lacking", Fill::Each(files))])
            .map(|_| None)
    }
}

#[test]
fn a_code_definitions_current_report_and_apply_are_its_codes() {
    let seen: Rc<RefCell<Vec<(Vec<String>, Option<String>)>>> = Rc::default();
    let kept = seen.clone();
    let tool = StandIn::new("tool", move |call| {
        let args = call.args_text();
        let held = match args[0].as_str() {
            "create" => std::fs::read_to_string(&args[2]).ok(),
            "upload" => std::fs::read_to_string(&args[3]).ok(),
            _ => None,
        };
        kept.borrow_mut().push((args.clone(), held));
        Ok(match args[0].as_str() {
            "latest" => Ran::exited(0, format!("{}\n", index(2)), ""),
            _ => Ran::exited(0, "", ""),
        })
    });
    let given = handing(&[("TOOL", "a-token\n")]);
    let store = FakeStore::new();
    let own = Own::default();
    let target = Adapter::new(
        definition(CODED),
        Path::new(CHECKOUT),
        repository(),
        one_store(store.clone()),
    )
    .with_code(Box::new(own.clone()));
    let installation = installation(json!({ "files": ["web.tar.gz"], "credential": "TOOL" }));

    assert_eq!(
        target.desired(&installation, &|| Ok(index(7))),
        Ok(index(7))
    );
    assert_eq!(
        target.credentials(&installation),
        Ok(vec![CredentialName::of("TOOL").unwrap()])
    );
    assert!(
        tool.calls().is_empty(),
        "desired or credentials ran a program"
    );

    assert_eq!(target.current(&installation, &given), Ok(index(2)));
    assert_eq!(
        target.report(&installation, &given),
        Ok(Running {
            digest: index(2),
            converged_at: "now".into(),
            note: None,
        })
    );
    let version = publish_noted(
        &store,
        None,
        &[("web.tar.gz", "the archive"), ("page", "the page")],
        &[],
        Some(b"## 1.2.0\n"),
    );
    target.apply(&installation, &version, &given).unwrap();

    let ran = seen.borrow().clone();
    let asked: Vec<&str> = ran.iter().map(|(args, _)| args[0].as_str()).collect();
    assert_eq!(asked, ["latest", "latest", "create", "upload"]);
    assert_eq!(ran[0].0, ["latest", "acme/web"]);
    assert_eq!(ran[2].0[1], "web-v1.2.0");
    assert_eq!(ran[2].1.as_deref(), Some("## 1.2.0\n"));
    assert_eq!(ran[3].0[..3], ["upload", "web-v1.2.0", "--clobber"]);
    assert!(ran[3].0[3].ends_with("/web.tar.gz"), "{:?}", ran[3].0);
    assert_eq!(ran[3].1.as_deref(), Some("the archive"));
    for call in tool.calls() {
        assert_eq!(
            call.var("TOOL_TOKEN"),
            Some(std::ffi::OsStr::new("a-token"))
        );
    }
    let outputs = "Outputs([OutputName(\"web.tar.gz\")])";
    assert_eq!(
        *own.seen.borrow(),
        [
            format!("production in acme/web, files {outputs}"),
            format!("production in acme/web, files {outputs}"),
            "apply of 1.2.0 at 1.2.0, notes \"## 1.2.0\\n\"".to_string(),
        ]
    );
}

// Requirement: An apply hands its runs the version's notes

#[test]
fn the_versions_notes_are_handed_to_the_runs_and_removed_after() {
    let seen: Rc<RefCell<Option<(PathBuf, String)>>> = Rc::default();
    let kept = seen.clone();
    let _tool = StandIn::new("tool", move |call| {
        let notes = PathBuf::from(&call.args_text()[1]);
        let text = std::fs::read_to_string(&notes).unwrap();
        *kept.borrow_mut() = Some((notes, text));
        Ok(Ran::exited(0, "", ""))
    });
    let world = World::new("apply = [[\"tool\", \"--notes-file\", \"{{notes}}\"]]\n");
    let notes = "## 1.2.0\n\n- web grows\n";
    let version = publish_noted(&world.store, None, &[], &[], Some(notes.as_bytes()));
    world
        .target
        .apply(&installation(json!({})), &version, &Given::none())
        .unwrap();
    let (file, text) = seen.borrow().clone().expect("the run ran");
    assert_eq!(text, notes);
    assert_eq!(file.file_name().unwrap(), "notes.md");
    assert!(!file.exists(), "the version's notes outlived the apply");
    assert!(
        !file.parent().unwrap().exists(),
        "the notes' folder outlived the apply"
    );
}

#[test]
fn a_version_with_no_notes_is_refused_where_the_definition_names_them() {
    let tool = StandIn::quiet("tool");
    let world = World::new("apply = [[\"tool\", \"--notes-file\", \"{{notes}}\"]]\n");
    let none = world.publish(None, &[], &[]);
    let said = refused(
        world
            .target
            .apply(&installation(json!({})), &none, &Given::none()),
    );
    assert_eq!(
        said,
        "version 1.2.0 of web names no notes artifact of web, so it carries no notes"
    );
    let unreadable = publish_noted(&world.store, None, &[], &[], Some(&[b'#', 0xff, b'\n']));
    let said = refused(
        world
            .target
            .apply(&installation(json!({})), &unreadable, &Given::none()),
    );
    assert!(
        said.starts_with("the notes of version 1.2.0 are not UTF-8"),
        "{said}"
    );
    assert!(tool.calls().is_empty(), "a program was run");

    // A definition that names no notes applies a version that has none.
    let world = World::new("apply = [[\"tool\", \"deploy\"]]\n");
    let none = world.publish(None, &[], &[]);
    world
        .target
        .apply(&installation(json!({})), &none, &Given::none())
        .unwrap();
    assert_eq!(tool.calls().len(), 1);
}

// Requirement: An apply refuses an output the version holds no file of

#[test]
fn an_output_the_version_holds_no_file_of_is_refused() {
    let tool = StandIn::quiet("tool");
    let world = World::new(
        "apply = [[\"tool\", \"deploy\", \"{{files}}\"]]\n\
         [settings]\narchives = { type = \"outputs\" }\n",
    );
    let version = world.publish(None, &[("worker", "the worker")], &[]);
    let refused_of = |archives: Value| {
        refused(world.target.apply(
            &installation(json!({ "archives": archives })),
            &version,
            &Given::none(),
        ))
    };
    assert_eq!(
        refused_of(json!(["worker", "web.tar.gz"])),
        "version 1.2.0 of web names no file artifact of the output web.tar.gz, so it carries \
         no file of it"
    );
    assert!(tool.calls().is_empty(), "a program was run");
    world
        .target
        .apply(
            &installation(json!({ "archives": ["worker"] })),
            &version,
            &Given::none(),
        )
        .unwrap();
    assert_eq!(tool.calls().len(), 1);
}

#[test]
fn one_output_the_version_holds_no_file_of_is_refused() {
    let tool = StandIn::quiet("tool");
    let world = World::new(
        "apply = [[\"tool\", \"unpack\", \"{{files}}/{{archive}}\"]]\n\
         [settings]\narchive = { type = \"output\", default = \"{{component}}.tar.gz\" }\n",
    );
    let version = world.publish(None, &[("worker", "the worker")], &[]);
    let said = refused(
        world
            .target
            .apply(&installation(json!({})), &version, &Given::none()),
    );
    assert_eq!(
        said,
        "version 1.2.0 of web names no file artifact of the output web.tar.gz, so it carries no \
         file of it"
    );
    assert!(tool.calls().is_empty(), "a program was run");
    world
        .target
        .apply(
            &installation(json!({ "archive": "worker" })),
            &version,
            &Given::none(),
        )
        .unwrap();
    let ran = tool.calls().remove(0).args_text();
    assert!(ran[1].ends_with("/worker"), "{ran:?}");
}

// Requirement: A target answers which of its settings name outputs

#[test]
fn the_settings_of_both_output_kinds_are_answered_in_order_by_key() {
    let tool = StandIn::quiet("tool");
    let world = World::new(
        "apply = [[\"tool\", \"deploy\", \"{{state}}\"]]\n\
         [settings]\nstate = {}\nfiles = { type = \"outputs\" }\n\
         archive = { type = \"output\", default = \"{{component}}.tar.gz\" }\n\
         draft = { type = \"boolean\", default = false }\n\
         zips = { type = \"outputs\", default = [] }\n",
    );
    let setting = |key: &str, required: bool, names: &[&str]| OutputSetting {
        key: key.into(),
        required,
        names: names.iter().map(|n| OutputName::new(*n)).collect(),
    };
    assert_eq!(
        world
            .target
            .outputs(&installation(json!({ "state": "s", "files": ["b", "a"] }))),
        Ok(vec![
            setting("archive", false, &["web.tar.gz"]),
            setting("files", true, &["b", "a"]),
            setting("zips", false, &[]),
        ])
    );
    assert_eq!(World::new(READS).target.outputs(&production()), Ok(vec![]));
    let (what, _) = unread(
        world
            .target
            .outputs(&installation(json!({ "state": "s", "files": "a" }))),
    );
    assert_eq!(what, "setting files of installation production of web");
    assert!(tool.calls().is_empty(), "a program was run");
}

// Requirement: The checkout's repository is given to every run

#[test]
fn the_checkouts_repository_is_given_to_every_run() {
    let tool = StandIn::new("tool", |call| {
        Ok(match call.args_text()[0].as_str() {
            "read" => Ran::exited(
                0,
                json!({ "timber": { "index": index(2).to_string(), "at": "now" } }).to_string(),
                "",
            ),
            _ => Ran::exited(0, "", ""),
        })
    });
    let world = World::new(
        "env = { REPOSITORY = \"{{repository}}\" }\n\
         apply = [[\"tool\", \"deploy\", \"--repo\", \"{{repository}}\", \"--owner\", \
         \"{{repository_owner}}\", \"--name\", \"{{repository_name}}\"]]\n\
         [read]\nrun = [[\"tool\", \"read\", \"{{repository}}\"]]\n\
         index = \"/timber/index\"\nat = \"/timber/at\"\n",
    );
    let version = world.publish(None, &[], &[]);
    world
        .target
        .apply(&installation(json!({})), &version, &Given::none())
        .unwrap();
    world
        .target
        .current(&installation(json!({})), &Given::none())
        .unwrap();
    let calls = tool.calls();
    assert_eq!(
        calls[0].args_text(),
        ["deploy", "--repo", "acme/web", "--owner", "acme", "--name", "web"]
    );
    assert_eq!(calls[1].args_text(), ["read", "acme/web"]);
    for call in &calls {
        assert_eq!(
            call.var("REPOSITORY"),
            Some(std::ffi::OsStr::new("acme/web"))
        );
    }
}

#[test]
fn an_unread_checkout_repository_stops_an_operation_that_names_it() {
    let reason = unread_repository();
    let tool = StandIn::quiet("tool");
    let world = World::of(
        "apply = [[\"tool\", \"deploy\"]]\n\
         [read]\nrun = [[\"tool\", \"read\", \"{{repository}}\"]]\n\
         index = \"/timber/index\"\nat = \"/timber/at\"\n",
        Err(reason.clone()),
    );
    let version = world.publish(None, &[], &[]);
    let installation = installation(json!({}));
    assert_eq!(
        world.target.current(&installation, &Given::none()),
        Err(reason.clone())
    );
    assert_eq!(
        world.target.report(&installation, &Given::none()),
        Err::<Running, _>(reason.clone())
    );
    assert_eq!(
        world.target.apply(&installation, &version, &Given::none()),
        Err(reason)
    );
    assert!(tool.calls().is_empty(), "a program was run");

    // A definition that names no part of it runs as it would.
    let world = World::of(
        "apply = [[\"tool\", \"deploy\"]]\n",
        Err(unread_repository()),
    );
    let version = world.publish(None, &[], &[]);
    world
        .target
        .apply(&installation, &version, &Given::none())
        .unwrap();
    assert_eq!(tool.calls().len(), 1);
}

/// The checkout's repository unread, as the binding answers it of a
/// checkout with no remote.
fn unread_repository() -> SeamError {
    SeamError::unreadable(
        &Source::new(Seam::Store, "the checkout"),
        "the repository of this checkout",
        Some("it has no remote origin".into()),
    )
}

// Requirement: An apply hands its runs the version's proof
// Requirement: An operation's folders are removed after it

/// What a run of `tool` saw: the file that `TIMBER_PROOF` names and what it
/// held, and the names in the folder that `TIMBER_FILES` names.
type Seen = Rc<RefCell<Vec<(PathBuf, Vec<u8>, Vec<String>)>>>;

/// A stand-in for `tool` that keeps what each run saw and exits `code`.
fn seeing(code: i32) -> (StandIn, Seen) {
    let seen: Seen = Rc::default();
    let kept = seen.clone();
    let tool = StandIn::new("tool", move |call| {
        let file = PathBuf::from(call.var("TIMBER_PROOF").unwrap());
        let files = fs::read_dir(call.var("TIMBER_FILES").unwrap()).unwrap();
        let names = files.map(|f| f.unwrap().file_name().to_string_lossy().into_owned());
        let held = fs::read(&file).unwrap();
        kept.borrow_mut().push((file, held, names.collect()));
        Ok(Ran::exited(code, "", ""))
    });
    (tool, seen)
}

/// A proof of `version`'s index as its bytes hash to it.
fn proof_of(store: &FakeStore, version: &Verified) -> timber_seams::Proof {
    let bytes = timber_seams::proof::Bytes(store.bytes_of(version.index()).unwrap());
    let indexes = BTreeMap::from([(version.index().clone(), bytes)]);
    timber_seams::Proof::new(indexes, Default::default(), vec![], vec![])
}

const TWO_RUNS: &str = "apply = [[\"tool\", \"plan\"], [\"tool\", \"deploy\"]]\n";

#[test]
fn proof_is_one_file_for_each_run_apart_from_the_files_and_removed_after() {
    let (_tool, seen) = seeing(0);
    let world = World::new(TWO_RUNS);
    let version = world.publish(None, &[("worker", "the worker")], &[]);
    let proof = proof_of(&world.store, &version);
    let version = version.with_proof(Ok(proof.clone()));
    let applied = world
        .target
        .apply(&installation(json!({})), &version, &Given::none());
    applied.unwrap();
    let seen = seen.take();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0], seen[1], "the runs saw two proofs");
    let (file, held, files) = &seen[0];
    assert!(file.is_absolute() && file.ends_with("proof.json"));
    let read: timber_seams::Proof = serde_json::from_slice(held).unwrap();
    assert_eq!(read, proof);
    assert_eq!(files, &["worker"], "the files' folder holds another file");
    assert!(!file.parent().unwrap().exists(), "the folder outlived it");
}

#[test]
fn proof_is_removed_after_an_apply_that_fails() {
    let (_tool, seen) = seeing(1);
    let world = World::new(TWO_RUNS);
    let version = world.publish(None, &[], &[]);
    let applied = world
        .target
        .apply(&installation(json!({})), &version, &Given::none());
    unread(applied);
    let seen = seen.take();
    assert_eq!(seen.len(), 1, "a run ran after the one that failed");
    assert!(!seen[0].0.parent().unwrap().exists());
}

// Requirement: An apply with no proof runs no program

#[test]
fn proof_not_read_or_not_there_runs_no_program() {
    let (tool, git) = (StandIn::quiet("tool"), git_at("r2", ""));
    let world = World::new("at_revision = true\napply = [[\"tool\", \"deploy\"]]\n");
    let proven = world.publish(Some("r2"), &[], &[]);
    let source = || Source::new(Seam::Store, "fake");
    let without = Verified::new(
        proven.index().clone(),
        proven.version().clone(),
        proven.tag(),
        source(),
    );
    let not = SeamError::unreadable(&source(), "the claims of worker", Some("503".into()));
    let unread_one = without.clone().with_proof(Err(not.clone()));
    for (version, words) in [
        (unread_one, not.to_string()),
        (without, "handed over with none".into()),
    ] {
        let applied = world
            .target
            .apply(&installation(json!({})), &version, &Given::none());
        let (what, said) = unread(applied);
        assert_eq!(what, "the proof of version 1.2.0");
        assert!(said.contains(&words), "{said}");
    }
    assert!(tool.calls().is_empty() && git.calls().is_empty());
}

// Requirement: A run sees the few, and what is named for it

/// The variables by which a job, or the computer, proves who it is or opens the
/// place of its keys.
const PROOFS: [&str; 26] = [
    "ACTIONS_ID_TOKEN_REQUEST_URL",
    "ACTIONS_ID_TOKEN_REQUEST_TOKEN",
    "ACTIONS_RUNTIME_TOKEN",
    "INPUT_CREDENTIALS",
    "GITHUB_TOKEN",
    "GH_TOKEN",
    "GH_ENTERPRISE_TOKEN",
    "GITHUB_ENTERPRISE_TOKEN",
    "GITHUB_ENV",
    "GITHUB_PATH",
    "SIGSTORE_ID_TOKEN",
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "AWS_PROFILE",
    "AWS_CONTAINER_CREDENTIALS_RELATIVE_URI",
    "AWS_CONTAINER_AUTHORIZATION_TOKEN",
    "AWS_WEB_IDENTITY_TOKEN_FILE",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "AZURE_CLIENT_SECRET",
    "OP_SERVICE_ACCOUNT_TOKEN",
    "BWS_ACCESS_TOKEN",
    "VAULT_TOKEN",
    "BAO_TOKEN",
    "TIMBER_SIGN_IN_TOKEN",
    AGENT,
];

/// The host's SSH agent, which Nix asks for a private input of a flake.
const AGENT: &str = "SSH_AUTH_SOCK";

/// The names among [`PROOFS`] that a run of each of timber's own definitions, its
/// installer among them, finds in its variables, where the host sets every one and
/// the core hands the runs `given`. None of them sees a variable that nobody named.
fn proofs_seen(given: &Given) -> Vec<(String, &'static str)> {
    const HOSTS: &str = "the host's";
    const UNNAMED: &str = "ACME_REGION";
    let host = PROOFS.iter().chain([&UNNAMED]);
    let host: Vec<(&str, &str)> = host.map(|name| (*name, HOSTS)).collect();
    let mut seen = Vec::new();
    for definition in crate::profiles::target::shipped().unwrap() {
        let settings = match definition.name.as_str() {
            "alchemy" => json!({ "stage": "preview" }),
            "cloudflare_workers" => json!({}),
            "github_release" => json!({ "credential": "RELEASES" }),
            "nix_cache" => json!({ "build": "packages", "list": "list" }),
            // It deploys nothing: `timber init` runs it, on a person's computer.
            "onepassword" => continue,
            other => panic!("{other} is not held to it"),
        };
        let (tool, bun) = (StandIn::quiet("tool"), StandIn::quiet("bun"));
        let source = Source::new(Seam::Target, definition.name.as_str());
        let installation = installation(settings);
        let table = Table::read(&definition, &installation, &source).unwrap();
        let checkout = locked(".");
        let runs = Runs {
            definition: &definition,
            table: &table,
            installation: &installation,
            checkout: checkout.path().to_path_buf(),
            repository: &Err(SeamError::absent(&source, "a remote")),
            given,
            source: &source,
        };
        crate::profiles::run::under_env(&host, || {
            let operation = runs.begin().unwrap();
            operation.install().unwrap();
            operation.run(&[vec!["tool".to_string()]], None).unwrap();
        });
        let calls = [bun.calls(), tool.calls()].concat();
        let expected = 1 + usize::from(definition.packages.is_some());
        assert_eq!(calls.len(), expected, "{}", definition.name);
        for call in &calls {
            assert_eq!(call.var(UNNAMED), None, "{}", definition.name);
        }
        for name in PROOFS {
            let sees = |call: &crate::profiles::run::Call| {
                assert!(call.var("PATH").is_some(), "{}", definition.name);
                call.var(name) == Some(OsStr::new(HOSTS))
            };
            let by: Vec<bool> = calls.iter().map(sees).collect();
            if by.contains(&true) {
                assert!(!by.contains(&false), "{} and {name}", definition.name);
                seen.push((definition.name.clone(), name));
            }
        }
    }
    seen
}

/// A definition serves every installation of it, so none of the variables that
/// prove who runs a deploy reaches a program by timber's own definitions, neither
/// the installer nor a run, whichever branch wrote the version.
#[test]
fn no_run_sees_what_its_definition_names() {
    let given = handing(&[("RELEASES", "the installation's")]);
    assert_eq!(proofs_seen(&given), []);
    let bolts = given.for_a_bolts_version(BTreeSet::new());
    assert_eq!(proofs_seen(&bolts), []);
}

/// What a person names for an installation reaches its runs, whichever branch
/// wrote the version, but a credential that the policy names for another reaches
/// no bolt's. What nobody names reaches none.
#[test]
fn what_an_installation_names_reaches_a_bolts_version_but_no_credential_of_another() {
    let others = CredentialName::of("FLAKE_RELEASES").unwrap();
    let bolts = Given::none().for_a_bolts_version(BTreeSet::from([others]));
    let both = json!({ "state": "a", "pass_env": ["FLAKE_RELEASES", "AWS_PROFILE"] });
    let none = json!({ "state": "a" });
    let host = ["FLAKE_RELEASES", "AWS_PROFILE"];
    for (settings, given, seen) in [
        (&both, Given::none(), [true, true]),
        (&both, bolts.clone(), [false, true]),
        (&none, Given::none(), [false, false]),
        (&none, bolts, [false, false]),
    ] {
        let (saw, line) = run_seeing(&definition(READS), settings, &given, host);
        assert_eq!(saw, seen, "{settings}");
        assert_eq!(line, None, "no definition named one");
    }
}

/// Which of `host`, each set on the host, a run of `definition` for an
/// installation of `settings` sees, and what timber says that it held back.
fn run_seeing<const N: usize>(
    definition: &Definition,
    settings: &Value,
    given: &Given,
    host: [&str; N],
) -> ([bool; N], Option<String>) {
    let tool = StandIn::quiet("tool");
    let source = Source::new(Seam::Target, NAME);
    let installation = installation(settings.clone());
    let table = Table::read(definition, &installation, &source).unwrap();
    let runs = Runs {
        definition,
        table: &table,
        installation: &installation,
        checkout: CHECKOUT.into(),
        repository: &repository(),
        given,
        source: &source,
    };
    let line = crate::profiles::run::under_env(&host.map(|name| (name, "the host's")), || {
        runs.begin().unwrap().run(&definition.apply, None).unwrap();
        runs.held_back().line()
    });
    let call = tool.calls().pop().unwrap();
    (host.map(|name| call.var(name).is_some()), line)
}

/// A definition serves the live installation and the preview alike. So none of the
/// five names that it asks for reaches a version, a made-up one as little as
/// a role: timber says which it held back and where to name them, and the installation's
/// own table passes the one that it names.
#[test]
fn a_version_sees_none_of_what_a_definition_names_but_by_its_installations_table() {
    const ASKED: [&str; 5] = [
        "AWS_ROLE_ARN",
        "NIX_CONFIG",
        "SSH_AUTH_SOCK",
        "SOPS_AGE_KEY_FILE",
        "ACME_MADE_UP",
    ];
    let pass_env = json!([&ASKED[..], &["ACME_UNSET", "LANG"]].concat());
    let definition = definition(&format!("pass_env = {pass_env}\n{READS}"));
    let bolts = || Given::none().for_a_bolts_version(BTreeSet::new());
    let (none, named) = (
        json!({ "state": "a" }),
        json!({ "state": "a", "pass_env": ["ACME_MADE_UP"] }),
    );

    let live = run_seeing(&definition, &none, &Given::none(), ASKED);
    assert_eq!(live.0, [false; 5]);
    assert!(live.1.unwrap().contains("from the version on"));

    let (saw, line) = run_seeing(&definition, &none, &bolts(), ASKED);
    assert_eq!(saw, [false; 5]);
    let line = line.unwrap();
    let all = format!("held back {} from", ASKED.join(", "));
    let table = format!("pass_env of [installations.{COMPONENT}.production.target.scripted]");
    for words in [&all, &table] {
        assert!(line.contains(words), "{words}: {line}");
    }
    assert!(!line.contains("the host's"), "a value is told: {line}");

    let (saw, line) = run_seeing(&definition, &named, &bolts(), ASKED);
    assert_eq!(saw, [false, false, false, false, true]);
    let line = line.unwrap();
    let rest = format!("held back {} from", ASKED[..4].join(", "));
    assert!(line.contains(&rest), "{line}");
}

// Requirement: A run sees a few of the host's variables and those that are named

/// A setup of proto's keeps its tools in a folder that this names, and nothing else
/// says where. A version that proto is told of by a variable is no pin of the
/// version's own.
#[test]
fn a_run_sees_the_folder_of_protos_tools_and_no_other_word_to_proto() {
    let bolts = Given::none().for_a_bolts_version(BTreeSet::new());
    let host = [
        "PROTO_HOME",
        "PROTO_BUILTIN_REGISTRY_NAMESPACE",
        "PROTO_BUN_VERSION",
        "DEVENV_ROOT",
    ];
    for given in [Given::none(), bolts] {
        let none = json!({ "state": "a" });
        let (saw, _) = run_seeing(&definition(READS), &none, &given, host);
        assert_eq!(saw, [true, true, false, false]);
    }
}

// Requirement: timber says what it held back from a deploy's program

/// Each terminal sets them, so a line of them would stand beside every deploy.
#[test]
fn what_every_terminal_sets_is_held_back_with_no_word() {
    const TERMINALS: [&str; 5] = ["TERM", "COLORTERM", "NO_COLOR", "USER", "ACME_MADE_UP"];
    let named = |names: &[&str]| definition(&format!("pass_env = {}\n{READS}", json!(names)));
    let none = json!({ "state": "a" });
    let says = |names: &[&str]| run_seeing(&named(names), &none, &Given::none(), TERMINALS);
    assert_eq!(says(&TERMINALS[..4]), ([false; 5], None));
    let (saw, line) = says(&TERMINALS);
    assert_eq!(saw, [false; 5]);
    let line = line.unwrap();
    assert!(line.contains("held back ACME_MADE_UP from"), "{line}");
}

/// The tree's attributes pick the filters that git runs, so git sees of a bolt's
/// version what its programs see, and of the default branch's what it did, where it
/// writes the version's tree and where it reads the status of one it is handed.
#[test]
fn git_writes_and_reads_a_bolts_tree_seeing_what_its_programs_see() {
    let _tool = StandIn::quiet("tool");
    let git = git_at("r2", "");
    let world = World::new("at_revision = true\napply = [[\"tool\", \"deploy\"]]\n");
    let version = world.publish(Some("r2"), &[], &[]);
    let installation = installation(json!({ "pass_env": ["ACME_NAMED"] }));
    let host = [("ACME_NAMED", "theirs"), ("ACME_REGION", "theirs")];
    let bolts = Given::none().for_a_bolts_version(BTreeSet::new());
    for (handed, act) in [(None, "add"), (Some(Path::new(CHECKOUT)), "status")] {
        world.target.run_in(handed);
        for (given, seen) in [
            (Given::none(), [true, true]),
            (bolts.clone(), [true, false]),
        ] {
            crate::profiles::run::under_env(&host, || {
                let applied = world.target.apply(&installation, &version, &given);
                applied.unwrap();
                world.target.ended();
            });
            let calls = git.calls();
            let is = |call: &&Call| call.args_text().iter().any(|arg| arg == act);
            let call = calls.iter().rev().find(is).unwrap();
            assert_eq!(
                host.map(|(name, _)| call.var(name).is_some()),
                seen,
                "{act}"
            );
        }
    }
}

// Requirement: A deploy's program that fails is answered with pass_env beside it

/// The program's words come first, whole; timber's are one line after them, which
/// names what was held back.
#[test]
fn a_failing_programs_words_have_pass_env_and_its_page_once_beside_them() {
    let _tool = StandIn::new("tool", |_| Ok(Ran::exited(1, "", "no such stage\n")));
    let world = World::new(&format!("pass_env = [\"AWS_PROFILE\"]\n{READS}"));
    let version = world.publish(None, &[], &[]);
    let bolts = Given::none().for_a_bolts_version(BTreeSet::new());
    for given in [Given::none(), bolts] {
        let applied = crate::profiles::run::under_env(&[("AWS_PROFILE", "theirs")], || {
            let installation = installation(json!({ "state": "a" }));
            world.target.apply(&installation, &version, &given)
        });
        let (_, said) = unread(applied);
        let (words, timbers) = said.split_once('\n').unwrap();
        assert_eq!(words, "no such stage");
        assert_eq!(timbers.lines().count(), 1, "{said}");
        assert_eq!(timbers.matches("pass_env").count(), 1, "{said}");
        assert!(timbers.ends_with(held_back::PAGE), "{said}");
        assert!(timbers.contains("held back AWS_PROFILE"), "{said}");
    }
}

// Requirement: A read that fails names what was held back

/// Before the deploy and after it. Where nothing was held back its words stand alone.
#[test]
fn a_failing_read_names_what_was_held_back() {
    let _tool = StandIn::new("tool", |_| Ok(Ran::exited(1, "", "no such stage\n")));
    let world = World::new(&format!("pass_env = [\"AWS_PROFILE\"]\n{READS}"));
    let (production, none) = (production(), Given::none());
    let read = || {
        let current = world.target.current(&production, &none);
        let report = world.target.report(&production, &none);
        [unread(current).1, unread(report).1]
    };
    for said in crate::profiles::run::under_env(&[("AWS_PROFILE", "theirs")], read) {
        assert!(said.starts_with("no such stage\n"), "{said}");
        assert!(said.contains("held back AWS_PROFILE"), "{said}");
    }
    let world = World::new(READS);
    let read = world.target.current(&production, &none);
    assert_eq!(unread(read).1, "no such stage");
}

// Requirement: timber's own definitions make a place, a key and a sign-in

#[test]
fn a_place_is_no_target() {
    let coffer = crate::profiles::setup::making::tests::coffer();
    let source = Source::new(Seam::Target, &coffer.name);
    let not = Table::read(&coffer, &production(), &source).unwrap_err();
    assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
    let said = not.to_string();
    for words in ["production", "it names coffer", "deploys nothing"] {
        assert!(said.contains(words), "{words}: {said}");
    }
}

// Requirement: Each open branch's preview goes out from its own revision

#[test]
fn a_checkout_in_place_of_the_bound_one_is_let_go_again() {
    let checkout = super::Checkout::of(Path::new("/work/checkout"));
    checkout.run_in(Some(Path::new("/work/at-x")));
    assert_eq!(checkout.now(), Path::new("/work/at-x"));
    checkout.run_in(None);
    assert_eq!(checkout.now(), Path::new("/work/checkout"));
}

// Requirement: A repository's own adapter runs at the version's revision

/// The repository's own definition `text`, made as an apply makes it, over a store
/// that holds a version made at `revision`.
fn repositorys_own(text: &str, revision: Option<&str>) -> (Box<dyn Target>, Verified) {
    let store = FakeStore::new();
    let version = publish(&store, revision, &[], &[]);
    let made = Made::new(
        Box::new(move || Ok(one_store(store.clone()))),
        Path::new(CHECKOUT),
        repository(),
    );
    let written: toml::Table = toml::from_str(text).unwrap();
    let written = serde_json::to_value(written).unwrap();
    let target = made.defined(&TargetProfile::new(NAME), &written).unwrap();
    (target, version)
}

const KEYED: &str = "credentials = \"value\"\n";

/// Whatever the definition says and with a key or none, and also where the checkout
/// is at the version's revision, since a file there that git does not track is none
/// of the version's. The installation's own `pass_env` can name a key too.
#[test]
fn a_repositorys_own_adapter_reads_and_runs_in_the_versions_files() {
    let says = ["", "at_revision = false\n", "at_revision = true\n", KEYED];
    for (text, head) in says
        .into_iter()
        .flat_map(|says| [(says, "r2"), (says, "r3")])
    {
        let printed = json!({ "timber": { "index": index(2), "at": "now" } }).to_string();
        let tool = reading(printed);
        let _git = git_at(head, "");
        let (target, version) = repositorys_own(&format!("{text}{READS}"), Some("r2"));
        let none = Given::none();
        let production = installation(json!({ "state": "a", "pass_env": ["FLY_API_TOKEN"] }));
        target.starts(&production, &version, &none).unwrap();
        target.current(&production, &none).unwrap();
        target.apply(&production, &version, &none).unwrap();
        target.report(&production, &none).unwrap();
        let calls = tool.calls();
        assert_eq!(calls.len(), 3);
        for call in calls {
            in_a_tree_of_its_own(call.dir.as_deref(), ".");
        }
    }
}

/// One that names where its program keeps state needs no `at_revision` for it.
#[test]
fn a_repositorys_own_adapter_may_name_its_state_alone() {
    let _tool = reading("{}".to_string());
    let _git = git_at("r2", "");
    let (target, version) = repositorys_own(&format!("state = \"kept\"\n{READS}"), Some("r2"));
    target
        .apply(&production(), &version, &Given::none())
        .unwrap();
}

/// Refused before the first read: a version that
/// names no revision, and a checkout given for it that is at another.
#[test]
fn a_repositorys_own_adapter_reads_nothing_where_the_versions_files_are_not_there() {
    for (revision, given, words) in [
        (None, None, "names no revision"),
        (Some("r2"), Some(Path::new("/work/given")), "is at r3"),
    ] {
        let tool = reading("{}".to_string());
        let _git = git_at("r3", "");
        let (target, version) = repositorys_own(READS, revision);
        target.run_in(given);
        let started = target.starts(&production(), &version, &Given::none());
        let said = refused(started);
        assert!(said.contains(words), "{said}");
        assert!(tool.calls().is_empty());
    }
}

/// Its program may have read a file that git ignores, or a package installed beside
/// it, neither of which is in the version's folder: so each failure there says what
/// the folder holds, before the deploy as at it. The words come after the program's.
#[test]
fn a_repositorys_own_program_that_fails_is_answered_with_what_its_folder_holds() {
    let _tool = StandIn::new("tool", |_| Ok(Ran::exited(1, "", "no .env here\n")));
    let _git = git_at("r2", "");
    let (target, version) = repositorys_own(READS, Some("r2"));
    let (production, none) = (production(), Given::none());
    target.starts(&production, &version, &none).unwrap();
    let read = unread(target.current(&production, &none)).1;
    let applied = unread(target.apply(&production, &version, &none)).1;
    for said in [read, applied] {
        let mut lines = said.lines();
        assert_eq!(lines.next(), Some("no .env here"));
        let folder = lines.next().unwrap_or_default();
        for words in ["what git tracks alone", "git ignores", "packages = \"bun\""] {
            assert!(folder.contains(words), "{words}: {said}");
        }
    }
    // Another's definition runs in no folder of the version's.
    let world = World::new(READS);
    let read = world.target.current(&production, &none);
    assert_eq!(unread(read).1, "no .env here");
}

/// A script that git ignores cannot start there. A program that no `PATH` has is
/// missing from no folder of the version's.
#[test]
fn a_repositorys_own_script_that_is_not_there_is_answered_with_what_its_folder_holds() {
    for (program, says) in [("./ship", true), ("ship", false)] {
        let _missing = StandIn::missing(program);
        let _git = git_at("r2", "");
        let (target, version) =
            repositorys_own(&format!("apply = [[\"{program}\"]]\n"), Some("r2"));
        let applied = target.apply(&installation(json!({})), &version, &Given::none());
        let said = unread(applied).1;
        assert!(said.starts_with("No such file"), "{said}");
        assert_eq!(said.contains("git ignores"), says, "{said}");
    }
}
