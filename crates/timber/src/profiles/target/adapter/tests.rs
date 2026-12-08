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
    Artifact, ArtifactMeta, ChannelId, ChannelName, ComponentName, Ecosystem, EcosystemName,
    EnvironmentName, IndexMeta, Manifest, Revision, Version,
};

use super::*;
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::run::Ran;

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

fn environment(settings: Value) -> Environment {
    Environment {
        name: EnvironmentName::new("production"),
        channel: ChannelId::new(
            Some(ComponentName::new(COMPONENT)),
            ChannelName::new("stable"),
        ),
        waits: false,
        settings,
    }
}

fn production() -> Environment {
    environment(json!({ "state": "the-state" }))
}

fn index(n: u8) -> Digest {
    Digest::of(&[b'i', n])
}

/// A store and the target over `text`'s definition through it.
struct World {
    store: FakeStore,
    target: Adapter,
}

impl World {
    fn new(text: &str) -> World {
        let store = FakeStore::new();
        let target = Adapter::new(
            definition(text),
            Path::new(CHECKOUT),
            Box::new(store.clone()),
            &Credentials::default(),
        );
        World { store, target }
    }

    /// Version 1.2.0 of `web` published at `revision`, each of `files` a
    /// file artifact and its bytes, and some held by the store not at
    /// all; the version verified.
    fn publish(&self, revision: Option<&str>, files: &[(&str, &str)], unheld: &[&str]) -> Verified {
        let version = Version::new("1.2.0");
        let mut artifacts = Vec::new();
        for (name, text) in files {
            let layer = self.store.put_bytes(text.as_bytes()).unwrap().digest;
            let meta = ArtifactMeta::new(
                Ecosystem::new(FILE),
                EcosystemName::new(*name),
                version.clone(),
            )
            .unwrap();
            let manifest = Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![layer],
            };
            let digest = self.store.put_artifact(&manifest).unwrap().digest;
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
        let digest = self
            .store
            .put_artifact(&Manifest::Index(index))
            .unwrap()
            .digest;
        Verified::new(digest, version, "web-v1.2.0")
    }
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
fn refused<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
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

/// A stand-in for git, its checkout at `head`, its tracked files
/// changed as `status` says.
fn git_at(head: &'static str, status: &'static str) -> StandIn {
    StandIn::new("git", move |call| {
        let args = call.args_text();
        let printed = match args.get(2).map(String::as_str) {
            Some("rev-parse") => format!("{head}\n"),
            Some("status") => status.to_string(),
            other => panic!("git was asked {other:?}"),
        };
        Ok(Ran::exited(0, printed, ""))
    })
}

mod reads {
    use super::*;

    #[test]
    fn desired_is_the_head_handed_and_no_program_is_run() {
        let tool = StandIn::quiet("tool");
        let world = World::new(READS);
        assert_eq!(
            world.target.desired(&production(), &|| Ok(index(2))),
            Ok(index(2))
        );
        assert!(tool.calls().is_empty(), "a program was run");
    }

    #[test]
    fn current_and_report_read_the_digest_and_the_time_at_the_pointers() {
        let printed = format!(
            "{{\"url\": \"https://example.com\", \"timber\": {{\"index\": \"{}\", \"at\": \
             \"2026-12-08T10:00:00Z\"}}}}",
            index(2)
        );
        let tool = reading(printed);
        let world = World::new(READS);
        assert_eq!(world.target.current(&production()), Ok(index(2)));
        assert_eq!(
            world.target.report(&production()),
            Ok(Running {
                digest: index(2),
                converged_at: "2026-12-08T10:00:00Z".into(),
            })
        );
        let call = tool.calls().remove(0);
        assert_eq!(call.args_text(), ["read", "the-state"]);
        assert_eq!(call.dir.as_deref(), Some(Path::new(CHECKOUT)));
    }

    #[test]
    fn an_answer_that_is_no_json_is_unread() {
        let _tool = reading("Error: no stage\n");
        let (what, said) = unread(World::new(READS).target.current(&production()));
        assert_eq!(what, "what environment production of web runs");
        assert!(
            said.starts_with("the read's last run printed no JSON document (")
                && said.ends_with("): Error: no stage"),
            "{said}"
        );
    }

    #[test]
    fn a_pointer_that_finds_nothing_is_unread_naming_it() {
        let _tool = reading("{\"url\": \"https://example.com\"}");
        let world = World::new(READS);
        for answer in [
            world.target.current(&production()).map(|_| ()),
            world.target.report(&production()).map(|_| ()),
        ] {
            let (_, said) = unread(answer);
            assert_eq!(said, "the read's answer holds nothing at /timber/index");
        }
    }

    #[test]
    fn a_value_that_is_no_digest_is_unread() {
        let _tool = reading("{\"timber\": {\"index\": \"i2\", \"at\": 3}}");
        let (_, said) = unread(World::new(READS).target.current(&production()));
        assert_eq!(
            said,
            "the read's answer holds \"i2\" at /timber/index, which is no digest"
        );
    }

    #[test]
    fn a_read_that_fails_carries_its_words() {
        let _tool = StandIn::new("tool", |_| {
            Ok(Ran::exited(
                1,
                "",
                "no state at control-plane/production/output\n",
            ))
        });
        let (what, said) = unread(World::new(READS).target.current(&production()));
        assert_eq!(what, "tool read the-state");
        assert_eq!(said, "no state at control-plane/production/output");
    }

    #[test]
    fn a_definition_with_no_read_holds_no_marker() {
        let tool = StandIn::quiet("tool");
        let world = World::new("apply = [[\"tool\", \"deploy\"]]\n");
        let environment = environment(json!({}));
        for answer in [
            world.target.current(&environment).map(|_| ()),
            world.target.report(&environment).map(|_| ()),
        ] {
            let (_, said) = unread(answer);
            assert_eq!(
                said,
                "the scripted adapter reads nothing of what runs, so it holds no marker of what \
                 it applied"
            );
        }
        assert!(tool.calls().is_empty(), "a program was run");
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
            .apply(&environment(json!({})), &version)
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

    #[test]
    fn a_store_lacking_an_artifact_runs_no_program() {
        let tool = StandIn::quiet("tool");
        let world = World::new("apply = [[\"tool\", \"deploy\"]]\n");
        let version = world.publish(None, &[("worker", "the worker")], &["page"]);
        let (what, said) = unread(world.target.apply(&environment(json!({})), &version));
        assert!(what.starts_with("the file page@1.2.0"), "{what}");
        assert!(said.starts_with("the store holds no sha256:"), "{said}");
        assert!(tool.calls().is_empty(), "a program was run");
    }

    #[test]
    fn a_checkout_at_another_revision_is_refused_naming_both() {
        let tool = StandIn::quiet("tool");
        let _git = git_at("r3", "");
        let world = World::new(AT_REVISION);
        let version = world.publish(Some("r2"), &[], &[]);
        let said = refused(world.target.apply(&environment(json!({})), &version));
        assert!(
            said.starts_with("the checkout /work/checkout is at r3, and version 1.2.0 is of r2"),
            "{said}"
        );
        assert!(tool.calls().is_empty(), "a program was run");
    }

    #[test]
    fn a_checkout_holding_a_change_is_refused_naming_it() {
        let tool = StandIn::quiet("tool");
        let git = git_at("r2", " M workers/control-plane/alchemy.run.ts\n");
        let world = World::new(AT_REVISION);
        let version = world.publish(Some("r2"), &[], &[]);
        let said = refused(world.target.apply(&environment(json!({})), &version));
        assert!(
            said.starts_with("the checkout /work/checkout holds a change to a tracked file"),
            "{said}"
        );
        assert!(tool.calls().is_empty(), "a program was run");
        let asked: Vec<Vec<String>> = git.calls().iter().map(|c| c.args_text()).collect();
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
        let said = refused(world.target.apply(&environment(json!({})), &version));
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
        let (what, said) = unread(world.target.apply(&environment(json!({})), &version));
        assert_eq!(
            (what.as_str(), said.as_str()),
            ("tool first", "no such stage")
        );
        let ran: Vec<Vec<String>> = tool.calls().iter().map(|c| c.args_text()).collect();
        assert_eq!(ran, [vec!["first"]]);

        let tool = StandIn::quiet("tool");
        world
            .target
            .apply(&environment(json!({})), &version)
            .unwrap();
        let ran: Vec<Vec<String>> = tool.calls().iter().map(|c| c.args_text()).collect();
        assert_eq!(ran, [vec!["first"], vec!["second"]]);
    }
}
