//! What a program is run with, how often a state is tried and what is said
//! of one never taken, over stand-ins and a clock that only waits move.

use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use timber_fakes::{FakeStore, OneStore};
use timber_seams::{
    Artifact, ArtifactMeta, ChannelName, ComponentName, CredentialName, Deploy, DeployState,
    Ecosystem, EcosystemName, Ended, Failure, Fingerprint, Given, IndexMeta, InstallationAddress,
    InstallationId, InstallationName, IntegrationName, Manifest, RepositoryName, Seam, SeamError,
    Secret, Source, Step, Store, TargetProfile, ToolTold, Tools, Verified, Version, FILE,
};

use super::tries::{tries, Clock, Limits};
use super::{run_address, Apart, Bound, Tellers};
use crate::credentials::file::stand_in::held;
use crate::profiles::run::stand_in::{at_terminal, StandIn};
use crate::profiles::run::{under_env, Ran};

/// A clock that runs only as it is waited on, or as a test moves it.
#[derive(Clone, Default)]
pub(crate) struct Paused {
    now: Rc<Cell<Duration>>,
    waited: Rc<RefCell<Vec<u64>>>,
}

impl Paused {
    pub(crate) fn runs(&self, on: Duration) {
        self.now.set(self.now.get() + on);
    }

    /// Each wait asked, in seconds.
    pub(crate) fn waited(&self) -> Vec<u64> {
        self.waited.borrow().clone()
    }
}

impl Clock for Paused {
    fn now(&self) -> Duration {
        self.now.get()
    }

    fn wait(&self, wait: Duration) {
        self.waited.borrow_mut().push(wait.as_secs());
        self.runs(wait);
    }
}

/// A maker over `store` on a paused clock, with the lines it says.
pub(crate) fn tellers(store: &FakeStore) -> (Tellers, Paused, Rc<RefCell<Vec<String>>>) {
    let (bound, clock, lines) = bound(store);
    (Tellers::new(bound), clock, lines)
}

/// What [`tellers`] binds its maker with.
pub(crate) fn bound(store: &FakeStore) -> (Bound, Paused, Rc<RefCell<Vec<String>>>) {
    let (clock, lines) = (Paused::default(), Rc::new(RefCell::new(Vec::new())));
    let said = lines.clone();
    let bound = Bound {
        drive: "drv_home".into(),
        checkout: "/work/site".into(),
        repository: Ok(RepositoryName {
            owner: "acme".into(),
            name: "site".into(),
        }),
        github: super::GITHUB.to_string(),
        stores: apart(store),
        run: None,
        limits: Limits::default(),
        clock: Box::new(clock.clone()),
        says: Box::new(move |line| said.borrow_mut().push(line.to_string())),
    };
    (bound, clock, lines)
}

/// What `store` holds as each read begins, opened by the thread that reads.
fn apart(store: &FakeStore) -> Apart {
    let store = store.clone();
    Box::new(move || {
        let held = store.contents();
        Box::new(move || Box::new(OneStore(FakeStore::holding(held))))
    })
}

/// `1.2.0` of `site`, holding one file, in `store`.
fn version(store: &FakeStore) -> Verified {
    let meta = ArtifactMeta::new(
        Ecosystem::new(FILE),
        EcosystemName::new("site.tar.gz"),
        Version::new("1.2.0"),
    )
    .unwrap();
    let layer = store.put_bytes(b"the site").unwrap().digest;
    let manifest = Manifest::Artifact {
        meta: meta.clone(),
        layers: vec![layer],
    };
    let digest = store.put_artifact(&manifest).unwrap().digest;
    let index = IndexMeta::new(
        ComponentName::new("site"),
        Version::new("1.2.0"),
        vec![Artifact { digest, meta }],
    )
    .unwrap();
    Verified::new(
        store.put_artifact(&Manifest::Index(index)).unwrap().digest,
        Version::new("1.2.0"),
        "site-v1.2.0",
        Source::new(Seam::Store, "fake"),
    )
}

/// The deploy of [`version`] to `site/production`, at an address.
pub(crate) fn deploy(store: &FakeStore) -> Deploy {
    Deploy {
        installation: InstallationId {
            component: Some(ComponentName::new("site")),
            name: InstallationName::new("production"),
        },
        channel: ChannelName::new("stable"),
        address: Some(InstallationAddress::new("https://acme.example")),
        version: version(store),
    }
}

/// `tracker`, told by `tell`.
fn tracker(tell: serde_json::Value) -> ToolTold {
    ToolTold {
        integration: IntegrationName::new("tracker"),
        adapter: TargetProfile::new("tracker"),
        credential: None,
        definition: Some(tell),
        installations: vec![],
    }
}

const KEY: &str = "tracker-key-9a8b7c";

/// [`KEY`] with a line's end, as a place holds it, under the name `TRACKER`.
fn key() -> Given {
    Given::none().with(
        CredentialName::of("TRACKER").unwrap(),
        Secret::new(format!("{KEY}\n").into_bytes()),
        Fingerprint::new("a fingerprint"),
    )
}

/// The deploy failed: the target's apply exited 3, whose words no tool is
/// told.
fn failed() -> DeployState {
    let not = SeamError::unreadable(
        &Source::new(Seam::Target, "a profile"),
        "deploy --key key-4f5a6b",
        Some("401 for key-4f5a6b".into()),
    );
    let installation = InstallationId {
        component: Some(ComponentName::new("site")),
        name: InstallationName::new("production"),
    };
    let not = not.ended(Some(Ended::Code(3)));
    DeployState::Failed {
        why: Failure::at(&installation, Step::Apply, &not),
    }
}

// Requirement: timber tries for a minute to tell a tool of a state

#[test]
fn tries_end_at_the_first_that_is_taken() {
    let clock = Paused::default();
    let mut tried = 0;
    let told = tries(&Limits::default(), &clock, |_| {
        tried += 1;
        if tried == 2 {
            Ok(())
        } else {
            Err("503".into())
        }
    });
    assert_eq!((told, tried, clock.waited()), (Ok(()), 2, vec![1]));
}

#[test]
fn tries_wait_longer_each_time_and_answer_the_last_words() {
    let clock = Paused::default();
    let mut tried = 0;
    let told = tries(&Limits::default(), &clock, |_| {
        tried += 1;
        Err(format!("{tried}"))
    });
    assert_eq!(told, Err("6".into()));
    assert_eq!(clock.waited(), [1, 2, 4, 8, 16]);
}

/// Each try takes ten seconds: the fourth ends at 47, and a wait of 8 leaves
/// a fifth 5 seconds, after which no wait of 16 fits.
#[test]
fn tries_are_given_what_is_left_of_the_minute_and_none_starts_after_it() {
    let clock = Paused::default();
    let mut left = Vec::new();
    let told = tries(&Limits::default(), &clock, |has| {
        left.push(has().as_secs());
        clock.runs(Duration::from_secs(10).min(has()));
        Err("it hangs".into())
    });
    assert_eq!(told, Err("it hangs".into()));
    assert_eq!(left, [60, 49, 37, 23, 5]);
    assert_eq!(clock.waited(), [1, 2, 4, 8]);
}

#[test]
fn tries_of_one_state_not_taken_leave_the_next_its_own_minute() {
    let store = FakeStore::new();
    let (tools, clock, _) = tellers(&store);
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let program = StandIn::new("tracker", move |_| {
        count.set(count.get() + 1);
        Ok(match count.get() {
            1..=6 => Ran::exited(1, "", "warming\n503\n"),
            _ => Ran::exited(0, "", ""),
        })
    });
    let tool = tracker(json!({ "program": ["tracker"] }));
    let mut telling = tools
        .open(&tool, &deploy(&store), &|| Ok(Given::none()))
        .unwrap();
    assert_eq!(telling.tell(&DeployState::Started), Err("503".into()));
    assert_eq!(telling.tell(&DeployState::Succeeded), Ok(()));
    assert_eq!(program.calls().len(), 7);
    let limits: Vec<Option<u64>> = program
        .calls()
        .iter()
        .map(|call| call.limit.map(|limit| limit.as_secs()))
        .collect();
    assert_eq!(limits[0], Some(60));
    assert_eq!(limits[6], Some(60), "the next state had less than a minute");
    assert_eq!(clock.waited(), [1, 2, 4, 8, 16]);
}

// Requirement: The version's files are read before the tool's minute

/// [`apart`] of `store`, each read of which waits until `gate` answers.
fn held_back(store: &FakeStore, gate: Receiver<()>) -> Apart {
    let (open, gate) = (apart(store), Arc::new(Mutex::new(gate)));
    Box::new(move || {
        let (open, gate) = (open(), gate.clone());
        Box::new(move || {
            // An error is a gate that the test let go, which holds no read.
            let _ = gate.lock().unwrap().recv();
            open()
        })
    })
}

/// A read that does not end holds the apply for its limit and no longer, the
/// tool is not run with no time left, and the words name the files. The next
/// state waits for the same read, and then has all of its own time.
#[test]
fn files_that_are_not_read_in_time_are_named_and_awaited_by_the_next_state() {
    let store = FakeStore::new();
    let (lets, gate) = std::sync::mpsc::channel();
    let (bound, ..) = bound(&store);
    let tools = Tellers::new(Bound {
        stores: held_back(&store, gate),
        limits: Limits {
            limit: Duration::from_millis(50),
            ..Limits::default()
        },
        ..bound
    });
    let program = StandIn::quiet("tracker");
    let tool = tracker(json!({ "program": ["tracker"] }));
    let deploy = deploy(&store);
    let none = || Ok(Given::none());
    let mut telling = tools.open(&tool, &deploy, &none).unwrap();
    let why = telling.tell(&DeployState::Started).unwrap_err();
    assert_eq!(why, "the files of version 1.2.0 were not read in time");
    assert!(program.calls().is_empty(), "it was run with no files");

    // One read alone is let through, so a second one would never end.
    lets.send(()).unwrap();
    let mut told = telling.tell(&DeployState::Succeeded);
    for _ in 0..100 {
        if told.is_ok() {
            break;
        }
        told = telling.tell(&DeployState::Succeeded);
    }
    assert_eq!(told, Ok(()));
    let call = program.calls().remove(0);
    assert_eq!(call.limit, Some(Duration::from_millis(50)));
}

/// Files that took most of a minute leave the tool the whole of its own.
#[test]
fn files_that_take_long_spend_none_of_the_tools_minute() {
    let store = FakeStore::new();
    let (tools, clock, _) = tellers(&store);
    let open = apart(&store);
    let slow = clock.clone();
    let tools = Tellers::new(Bound {
        stores: Box::new(move || {
            slow.runs(Duration::from_secs(55));
            open()
        }),
        ..tools.0
    });
    let program = StandIn::quiet("tracker");
    let tool = tracker(json!({ "program": ["tracker"] }));
    let none = || Ok(Given::none());
    let mut telling = tools.open(&tool, &deploy(&store), &none).unwrap();
    telling.tell(&DeployState::Started).unwrap();
    assert_eq!(program.calls()[0].limit, Some(Duration::from_secs(60)));
}

/// A read that is refused is tried again as a state is, and its words are
/// the tool's last ones where it never comes through.
#[test]
fn files_that_are_refused_are_read_again_within_their_minute() {
    let store = FakeStore::new();
    let empty = FakeStore::new();
    let deploy = deploy(&store);
    for (refused, waits) in [(1, 1), (usize::MAX, 5)] {
        let (tools, clock, _) = tellers(&store);
        let (none, whole) = (apart(&empty), apart(&store));
        let reads = Cell::new(0);
        let tools = Tellers::new(Bound {
            stores: Box::new(move || {
                reads.set(reads.get() + 1);
                match reads.get() <= refused {
                    true => none(),
                    false => whole(),
                }
            }),
            ..tools.0
        });
        let program = StandIn::quiet("tracker");
        let tool = tracker(json!({ "program": ["tracker"] }));
        let key = || Ok(Given::none());
        let mut telling = tools.open(&tool, &deploy, &key).unwrap();
        let told = telling.tell(&DeployState::Started);
        assert_eq!(told.is_ok(), refused == 1, "{told:?}");
        assert_eq!(program.calls().len(), usize::from(refused == 1));
        assert_eq!(clock.waited().len(), waits);
        if let Err(why) = told {
            assert!(why.contains("the index of version 1.2.0"), "{why}");
        }
    }
}

// Requirement: A tool's program gets the deploy in variables

#[test]
fn program_is_run_as_written_in_the_checkout_with_no_terminal() {
    let store = FakeStore::new();
    let (tools, ..) = tellers(&store);
    let program = StandIn::quiet("tracker");
    let tool = tracker(json!({ "program": ["tracker", "{{version}}", "two words", "$HOME"] }));
    let mut telling = tools
        .open(&tool, &deploy(&store), &|| Ok(Given::none()))
        .unwrap();
    at_terminal(|| telling.tell(&DeployState::Started)).unwrap();
    let call = program.calls().remove(0);
    assert_eq!(call.args_text(), ["{{version}}", "two words", "$HOME"]);
    assert_eq!(call.dir.as_deref(), Some(Path::new("/work/site")));
    assert!(!call.terminal && call.input.is_none());
}

#[test]
fn program_sees_the_deploy_and_none_of_the_hosts_own_timber_variables() {
    let store = FakeStore::new();
    let (tools, ..) = tellers(&store);
    let tools = Tellers::new(Bound {
        run: Some("https://github.com/acme/site/actions/runs/7".into()),
        ..tools.0
    });
    let program = StandIn::quiet("tracker");
    let deploy = deploy(&store);
    let tool = tracker(json!({ "program": ["tracker"] }));
    let host = [("TIMBER_WHY", "the host's"), ("TIMBER_HOME", "/home/a")];
    under_env(&host, || {
        let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
        telling.tell(&DeployState::Succeeded).unwrap();
        telling.tell(&failed()).unwrap();
    });
    let calls = program.calls();
    let index = deploy.version.index().to_string();
    for (variable, value) in [
        ("TIMBER_INDEX", index.as_str()),
        ("TIMBER_VERSION", "1.2.0"),
        ("TIMBER_TAG", "site-v1.2.0"),
        ("TIMBER_AT", "2026-12-03T12:34:56Z"),
        ("TIMBER_DRIVE", "drv_home"),
        ("TIMBER_INSTALLATION", "site/production"),
        ("TIMBER_CHANNEL", "stable"),
        ("TIMBER_STATE", "succeeded"),
        ("TIMBER_ADDRESS", "https://acme.example"),
        ("TIMBER_RUN", "https://github.com/acme/site/actions/runs/7"),
    ] {
        assert_eq!(
            calls[0].var(variable),
            Some(OsStr::new(value)),
            "{variable}"
        );
    }
    assert_eq!(calls[0].var("TIMBER_WHY"), None);
    assert_eq!(calls[0].var("TIMBER_HOME"), None);
    assert!(calls[0].var("PATH").is_some(), "the host's others are gone");
    assert_eq!(calls[1].var("TIMBER_STATE"), Some(OsStr::new("failed")));
    assert_eq!(
        calls[1].var("TIMBER_WHY"),
        Some(OsStr::new(
            "the target's apply ended with exit code 3 (site/production)"
        ))
    );
}

#[test]
fn program_sees_no_variable_that_has_no_value() {
    let store = FakeStore::new();
    let (tools, ..) = tellers(&store);
    let program = StandIn::quiet("tracker");
    let mut deploy = deploy(&store);
    deploy.address = None;
    deploy.installation.component = None;
    let tool = tracker(json!({ "program": ["tracker"] }));
    under_env(&[("TIMBER_RUN", "the host's")], || {
        let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
        telling.tell(&DeployState::Started).unwrap();
    });
    let call = program.calls().remove(0);
    for variable in ["TIMBER_ADDRESS", "TIMBER_RUN", "TIMBER_WHY"] {
        assert_eq!(call.var(variable), None, "{variable}");
    }
    let installation = call.var("TIMBER_INSTALLATION");
    assert_eq!(installation, Some(OsStr::new("repository/production")));
}

#[test]
fn program_finds_the_versions_files_written_once_for_each_state() {
    let store = FakeStore::new();
    let (tools, ..) = tellers(&store);
    let found = Rc::new(RefCell::new(Vec::new()));
    let seen = found.clone();
    let program = StandIn::new("tracker", move |call| {
        let folder = Path::new(call.var("TIMBER_FILES").unwrap());
        let file = std::fs::read_to_string(folder.join("site.tar.gz")).unwrap();
        seen.borrow_mut().push((folder.to_path_buf(), file));
        Ok(Ran::exited(0, "", ""))
    });
    let tool = tracker(json!({ "program": ["tracker"] }));
    let mut telling = tools
        .open(&tool, &deploy(&store), &|| Ok(Given::none()))
        .unwrap();
    telling.tell(&DeployState::Started).unwrap();
    telling.tell(&DeployState::Succeeded).unwrap();
    drop((telling, program));
    let found = found.take();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], found[1], "the files were written again");
    assert_eq!(found[0].1, "the site");
    assert!(!found[0].0.exists(), "the folder outlived the telling");
}

#[test]
fn program_is_handed_its_key_as_text_or_as_a_file_and_in_no_argument() {
    let store = FakeStore::new();
    for how in ["value", "path"] {
        let (tools, ..) = tellers(&store);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let kept = seen.clone();
        let program = StandIn::new("tracker", move |call| {
            let handed = call.var("TRACKER_TOKEN").unwrap().to_os_string();
            kept.borrow_mut().push((held(&handed), handed));
            Ok(Ran::exited(0, "", ""))
        });
        let tool = tracker(json!({
            "program": ["tracker", "deploys", "add"],
            "credentials": how,
            "credential": "TRACKER_TOKEN",
        }));
        under_env(&[("TRACKER", "the host's own")], || {
            let mut telling = tools.open(&tool, &deploy(&store), &|| Ok(key())).unwrap();
            telling.tell(&DeployState::Started).unwrap();
        });
        let (file, handed) = seen.take().remove(0);
        match how {
            "value" => assert_eq!(handed, KEY),
            _ => assert_eq!(file, Some(format!("{KEY}\n").into_bytes())),
        }
        let call = program.calls().remove(0);
        assert_eq!(call.args_text(), ["deploys", "add"]);
        assert_eq!(call.var("TRACKER"), None, "the host's own is seen");
    }
}

#[test]
fn program_that_fails_answers_its_last_words_without_its_key() {
    let store = FakeStore::new();
    let answers: [(Ran, &str); 3] = [
        (
            Ran::exited(1, "", format!("trying\n401 for {KEY}\n\n")),
            "401 for (its key)",
        ),
        (Ran::exited(1, "printed\n", ""), "printed"),
        (Ran::exited(7, "", ""), "exit status: 7"),
    ];
    for (ran, words) in answers {
        let (tools, ..) = tellers(&store);
        let _program = StandIn::new("tracker", move |_| Ok(ran.clone()));
        let tool = tracker(json!({
            "program": ["tracker"],
            "credentials": "value",
            "credential": "TRACKER_TOKEN",
        }));
        let mut telling = tools.open(&tool, &deploy(&store), &|| Ok(key())).unwrap();
        assert_eq!(telling.tell(&DeployState::Started), Err(words.into()));
    }
}

#[test]
fn program_that_is_not_there_answers_so() {
    let store = FakeStore::new();
    let (tools, ..) = tellers(&store);
    let _missing = StandIn::missing("tracker");
    let tool = tracker(json!({ "program": ["tracker"] }));
    let mut telling = tools
        .open(&tool, &deploy(&store), &|| Ok(Given::none()))
        .unwrap();
    let why = telling.tell(&DeployState::Started).unwrap_err();
    assert!(why.starts_with("tracker: No such file"), "{why}");
}

#[test]
fn program_is_given_the_address_of_a_github_run_alone() {
    let job = |name: &str| {
        let value = match name {
            "GITHUB_ACTIONS" => "true",
            "GITHUB_SERVER_URL" => "https://github.com",
            "GITHUB_REPOSITORY" => "acme/site",
            "GITHUB_RUN_ID" => "7",
            _ => return None,
        };
        Some(value.to_string())
    };
    let address = "https://github.com/acme/site/actions/runs/7";
    assert_eq!(run_address(job).as_deref(), Some(address));
    let host = |name: &str| job(name).filter(|_| name != "GITHUB_ACTIONS");
    assert_eq!(run_address(host), None);
}

// Requirement: The binding tells a tool of a deploy

/// `github` is told by timber's own code, by a run of `gh`, and by its
/// program where the repository defines it.
#[test]
fn bound_github_is_told_by_timbers_code_unless_the_repository_defines_it() {
    let store = FakeStore::new();
    let (tools, ..) = tellers(&store);
    let gh = StandIn::new("gh", |_| Ok(Ran::exited(0, r#"{"id":1}"#, "")));
    let own = StandIn::quiet("announce");
    let github = |definition| ToolTold {
        integration: IntegrationName::new("github"),
        adapter: TargetProfile::new("github"),
        definition,
        ..tracker(json!(null))
    };
    let told = |tool: &ToolTold| {
        let mut telling = tools.open(tool, &deploy(&store), &|| Ok(key())).unwrap();
        telling.tell(&DeployState::Started).unwrap();
    };
    told(&github(None));
    assert_eq!((gh.calls().len(), own.calls().len()), (2, 0));
    let token = gh.calls()[0].var("GH_TOKEN").map(OsStr::to_os_string);
    assert_eq!(token.as_deref(), Some(OsStr::new(KEY)));
    told(&github(Some(json!({ "program": ["announce"] }))));
    assert_eq!((gh.calls().len(), own.calls().len()), (2, 1));
}

#[test]
fn bound_maker_tells_no_adapter_that_nothing_defines() {
    let store = FakeStore::new();
    let (tools, ..) = tellers(&store);
    let tool = ToolTold {
        definition: None,
        ..tracker(json!(null))
    };
    let opened = tools.open(&tool, &deploy(&store), &|| Ok(Given::none()));
    assert_eq!(opened.err().unwrap(), "timber tells no tracker of a deploy");
}
