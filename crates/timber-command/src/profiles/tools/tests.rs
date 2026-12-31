//! What a program is run with, how often a state is tried and what is said
//! of one never taken, over stand-ins and a clock that only waits move.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use serde_json::json;
use timber_fakes::{FakeStore, OneStore, StoreOp};
use timber_seams::proof::Bytes;
use timber_seams::{
    AppliedBy, Artifact, ArtifactMeta, Before, ChannelName, ComponentName, CredentialName, Deploy,
    DeployState, Digest, Ecosystem, EcosystemName, Ended, Failure, Fingerprint, Given, IndexMeta,
    InstallationAddress, InstallationId, InstallationName, IntegrationName, IssueKey, Manifest,
    Proof, RepositoryName, Revision, Seam, SeamError, SeamResult, Secret, Source, Step, Store,
    Stores, TargetProfile, ToolTold, Tools, Untold, Verified, Version, FILE,
};

use super::tries::{tries, Clock, Limits};
use super::{run_address, run_gives_credential, Bound, Folder, Folders, Tellers, Within};
use crate::credentials::file::stand_in::held;
use crate::profiles::jira::Client;
use crate::profiles::run::stand_in::{at_terminal, StandIn};
use crate::profiles::run::{under_env, Ran};
use crate::profiles::target::adapter::proof::proven;

/// What follows the last words of a program that found no file or no package: neither
/// an installed package nor a file that git ignores is in its folder.
const FOLDER: &str = "; it ran in a folder of the version's commit, which holds what git tracks \
                      alone, so no installed package is there and no file that git ignores";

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
        folders: Box::new(|revision, _| {
            Ok(Folder {
                at: Path::new("/work/trees").join(revision.as_str()),
                made: None,
            })
        }),
        repository: Ok(RepositoryName {
            owner: "acme".into(),
            name: "site".into(),
        }),
        github: super::GITHUB.to_string(),
        jira: Client::new(),
        stores: Box::new({
            let store = store.clone();
            move |_| Box::new(OneStore(store.clone()))
        }),
        run: None,
        limits: Limits::default(),
        clock: Box::new(clock.clone()),
        says: Box::new(move |line| said.borrow_mut().push(line.to_string())),
    };
    (bound, clock, lines)
}

/// Openers of `store` whose reads take as many seconds of `clock` as `takes`
/// says in turn, the last one again after, and are over in the time that they
/// are given; and that time, in seconds, for each.
pub(crate) fn slow<const N: usize>(
    store: &FakeStore,
    clock: &Paused,
    takes: [u64; N],
) -> (Within, Rc<RefCell<Vec<u64>>>) {
    let given = Rc::new(RefCell::new(Vec::new()));
    let (store, clock, gives) = (store.clone(), clock.clone(), given.clone());
    let within = Box::new(move |limit: Duration| {
        let nth = gives.borrow().len().min(N - 1);
        gives.borrow_mut().push(limit.as_secs());
        let takes = Duration::from_secs(takes[nth]);
        clock.runs(takes.min(limit));
        // One that is over before it read anything finds nothing.
        let read = if takes <= limit {
            store.clone()
        } else {
            FakeStore::new()
        };
        Box::new(OneStore(read)) as Box<dyn Stores>
    });
    (within, given)
}

/// `1.2.0` of `site`, holding one file, made at `revision`, in `store`.
fn version_at(store: &FakeStore, revision: Option<&str>) -> Verified {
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
    .unwrap()
    .with(revision.map(Revision::new), None);
    Verified::new(
        store.put_artifact(&Manifest::Index(index)).unwrap().digest,
        Version::new("1.2.0"),
        "site-v1.2.0",
        Source::new(Seam::Store, "fake"),
    )
}

/// [`version_at`] the revision `r2`.
fn version(store: &FakeStore) -> Verified {
    version_at(store, Some("r2"))
}

/// The deploy of [`version`] to `site/production`, at an address.
pub(crate) fn deploy(store: &FakeStore) -> Deploy {
    Deploy {
        installation: InstallationId {
            component: Some(ComponentName::new("site")),
            name: InstallationName::new("production"),
        },
        channel: ChannelName::new("stable"),
        number: 1,
        address: Some(InstallationAddress::new("https://acme.example")),
        version: version(store),
    }
}

/// `tracker`, told by `tell`.
pub(crate) fn tracker(tell: serde_json::Value) -> ToolTold {
    ToolTold {
        integration: IntegrationName::new("tracker"),
        adapter: TargetProfile::new("tracker"),
        credential: None,
        definition: Some(tell),
        settings: Default::default(),
        pass_env: Vec::new(),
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
    let said = telling.tell(&DeployState::Started);
    assert_eq!(said, Err("503".into()));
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

/// A read that takes longer than the minute is ended by it: the tool is not
/// run, and the words say what it was not told. The next state reads the
/// files again, and the tool then has a minute of its own.
#[test]
fn files_not_read_in_a_minute_are_read_again_for_the_next_state() {
    let store = FakeStore::new();
    let (bound, clock, _) = bound(&store);
    let (stores, given) = slow(&store, &clock, [70, 0]);
    let tools = Tellers::new(Bound { stores, ..bound });
    let program = StandIn::quiet("tracker");
    let tool = tracker(json!({ "program": ["tracker"] }));
    let none = || Ok(Given::none());
    let mut telling = tools.open(&tool, &deploy(&store), &none).unwrap();
    assert_eq!(
        telling.tell(&DeployState::Started).unwrap_err(),
        "it was told nothing of this state, since the version's files were not read in a minute"
    );
    assert!(program.calls().is_empty(), "it was run with no files");
    assert_eq!(clock.now(), Duration::from_secs(60));
    telling.tell(&DeployState::Succeeded).unwrap();
    assert_eq!(program.calls()[0].limit, Some(Duration::from_secs(60)));
    assert_eq!(given.take(), [60, 60], "each read had a minute");
}

/// Files that take 40 seconds leave the tool the whole of its minute, and are
/// kept for the state after.
#[test]
fn files_that_take_long_spend_none_of_the_tools_minute() {
    let store = FakeStore::new();
    let (bound, clock, _) = bound(&store);
    let (stores, given) = slow(&store, &clock, [40]);
    let tools = Tellers::new(Bound { stores, ..bound });
    let program = StandIn::quiet("tracker");
    let tool = tracker(json!({ "program": ["tracker"] }));
    let none = || Ok(Given::none());
    let mut telling = tools.open(&tool, &deploy(&store), &none).unwrap();
    telling.tell(&DeployState::Started).unwrap();
    telling.tell(&DeployState::Succeeded).unwrap();
    for call in program.calls() {
        assert_eq!(call.limit, Some(Duration::from_secs(60)));
    }
    assert_eq!(given.take(), [60], "the files were read again");
}

/// A read that is refused is tried again as a state is, and its words follow
/// what the tool was not told where it never comes through.
#[test]
fn files_that_are_refused_are_read_again_within_their_minute() {
    let store = FakeStore::new();
    let deploy = deploy(&store);
    for (refused, waits) in [(1, 1), (usize::MAX, 5)] {
        let (bound, clock, _) = bound(&store);
        let (empty, whole) = (FakeStore::new(), store.clone());
        let reads = Cell::new(0);
        let tools = Tellers::new(Bound {
            stores: Box::new(move |_| {
                reads.set(reads.get() + 1);
                let held = if reads.get() <= refused {
                    &empty
                } else {
                    &whole
                };
                Box::new(OneStore(held.clone()))
            }),
            ..bound
        });
        let program = StandIn::quiet("tracker");
        let tool = tracker(json!({ "program": ["tracker"] }));
        let none = || Ok(Given::none());
        let mut telling = tools.open(&tool, &deploy, &none).unwrap();
        let told = telling.tell(&DeployState::Started);
        assert_eq!(told.is_ok(), refused == 1, "{told:?}");
        assert_eq!(program.calls().len(), usize::from(refused == 1));
        assert_eq!(clock.waited().len(), waits);
        if let Err(why) = told {
            let words = "since the version's files were not read: ";
            assert!(
                why.contains(words) && why.contains("the index of version 1.2.0"),
                "{why}"
            );
        }
    }
}

// Requirement: The run names what a tool never took

/// A tool that took `started` and not how the deploy ended is said to show
/// it as started still, and one that took neither is not.
#[test]
fn untold_end_says_that_the_tool_still_shows_the_deploy_as_started() {
    let store = FakeStore::new();
    let still = "; it still shows the deploy as started";
    for (takes, end, words) in [
        (1, DeployState::Succeeded, still),
        (1, failed(), still),
        (0, DeployState::Succeeded, ""),
    ] {
        let (tools, ..) = tellers(&store);
        let ran = Cell::new(0);
        let _program = StandIn::new("tracker", move |_| {
            ran.set(ran.get() + 1);
            Ok(match ran.get() <= takes {
                true => Ran::exited(0, "", ""),
                false => Ran::exited(1, "", "503"),
            })
        });
        let tool = tracker(json!({ "program": ["tracker"] }));
        let none = || Ok(Given::none());
        let mut telling = tools.open(&tool, &deploy(&store), &none).unwrap();
        assert_eq!(telling.tell(&DeployState::Started).is_ok(), takes == 1);
        assert_eq!(telling.tell(&end), Err(format!("503{words}")));
    }
}

/// Each line of a key of several lines is taken out by itself, but for one
/// too short to say a key.
#[test]
fn untold_words_hold_no_line_of_a_key_of_three_lines() {
    let store = FakeStore::new();
    let lines = ["-----BEGIN KEY-----", "MHcCAQEEIBx9a8b7c", "end"];
    let key = || {
        let name = CredentialName::of("TRACKER").unwrap();
        let text = format!("{}\r\n", lines.join("\r\n"));
        let secret = Secret::new(text.into_bytes());
        Ok(Given::none().with(name, secret, Fingerprint::new("a fingerprint")))
    };
    for how in ["value", "path"] {
        for (line, shown) in [
            (lines[0], "bad key: (its key)"),
            (lines[1], "bad key: (its key)"),
            (lines[2], "bad key: end"),
        ] {
            let (tools, ..) = tellers(&store);
            let said = format!("bad key: {line}\n");
            let _program = StandIn::new("tracker", move |_| Ok(Ran::exited(1, "", said.clone())));
            let tool = tracker(json!({
                "program": ["tracker"],
                "credentials": how,
                "credential": "TRACKER_TOKEN",
            }));
            let mut telling = tools.open(&tool, &deploy(&store), &key).unwrap();
            let said = telling.tell(&DeployState::Started);
            assert_eq!(said, Err(shown.into()));
        }
    }
}

// Requirement: A tool's program gets the deploy in variables

#[test]
fn program_is_run_as_written_with_no_terminal() {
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
    assert!(!call.terminal && call.input.is_none());
}

// Requirement: A tool's program runs in the version's folder

/// Never in the checkout, which can be at any commit; and one folder serves every
/// state, `inactive` among them.
#[test]
fn program_runs_in_one_folder_of_the_versions_for_each_state() {
    let store = FakeStore::new();
    let (bound, ..) = bound(&store);
    let made = Rc::new(RefCell::new(Vec::new()));
    let asked = made.clone();
    let folders: Folders = Box::new(move |revision, named| {
        asked
            .borrow_mut()
            .push((revision.to_string(), named.to_vec()));
        Ok(Folder {
            at: "/work/trees/r2".into(),
            made: None,
        })
    });
    let tools = Tellers::new(Bound { folders, ..bound });
    let program = StandIn::quiet("tracker");
    let tool = ToolTold {
        pass_env: vec!["TRACKER_SITE".into()],
        ..tracker(json!({ "program": ["tracker"] }))
    };
    let none = || Ok(Given::none());
    let mut telling = tools.open(&tool, &deploy(&store), &none).unwrap();
    for state in [
        DeployState::Started,
        DeployState::Succeeded,
        inactive(Ok(vec![])),
    ] {
        telling.tell(&state).unwrap();
    }
    let ran: Vec<_> = program
        .calls()
        .into_iter()
        .map(|c| c.dir.unwrap())
        .collect();
    assert_eq!(ran, [Path::new("/work/trees/r2"); 3]);
    let named = vec!["TRACKER_SITE".to_string()];
    assert_eq!(made.take(), [("r2".to_string(), named)]);
}

#[test]
fn program_of_a_version_with_no_revision_or_no_folder_is_not_run() {
    let store = FakeStore::new();
    for revision in [None, Some("r2")] {
        let (bound, ..) = bound(&store);
        let not = SeamError::unreadable(&Source::new(Seam::Host, "git"), "the commit r2", None);
        let folders: Folders = Box::new(move |_, _| Err(not.clone()));
        let tools = Tellers::new(Bound { folders, ..bound });
        let program = StandIn::quiet("tracker");
        let tool = tracker(json!({ "program": ["tracker"] }));
        let deploy = Deploy {
            version: version_at(&store, revision),
            ..deploy(&store)
        };
        let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
        let why = telling.tell(&DeployState::Started).unwrap_err();
        let words = match revision {
            None => "names no revision",
            Some(_) => "the commit r2",
        };
        assert!(
            why.contains("the version's folder was not made") && why.contains(words),
            "{why}"
        );
        assert!(
            program.calls().is_empty(),
            "it ran in no folder of the version's"
        );
    }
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
    assert!(calls[0].var("PATH").is_some(), "it cannot find a program");
    assert_eq!(calls[1].var("TIMBER_STATE"), Some(OsStr::new("failed")));
    assert_eq!(
        calls[1].var("TIMBER_WHY"),
        Some(OsStr::new(
            "the target's apply ended with exit code 3 (site/production)"
        ))
    );
}

#[test]
fn program_sees_of_the_hosts_the_few_and_what_its_integration_names() {
    let store = FakeStore::new();
    let (tools, ..) = tellers(&store);
    let program = StandIn::quiet("tracker");
    let tool = ToolTold {
        pass_env: vec!["TRACKER_SITE".into()],
        ..tracker(json!({ "program": ["tracker"] }))
    };
    let host = [("TRACKER_SITE", "acme"), ("TRACKER_OTHER", "theirs")];
    under_env(&host, || {
        let deploy = deploy(&store);
        let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
        telling.tell(&DeployState::Started).unwrap();
    });
    let call = program.calls().remove(0);
    assert!(call.var("PATH").is_some() && call.var("HOME").is_some());
    assert_eq!(call.var("TRACKER_SITE"), Some(OsStr::new("acme")));
    assert_eq!(call.var("TRACKER_OTHER"), None);
}

/// The version's own files are the bolt's, so neither its program nor the git that
/// writes them sees a credential that the policy names for something else.
#[test]
fn program_of_a_bolts_version_sees_no_credential_that_its_integration_names() {
    let store = FakeStore::new();
    let (bound, ..) = bound(&store);
    let made = Rc::new(RefCell::new(Vec::new()));
    let asked = made.clone();
    let folders: Folders = Box::new(move |_, named| {
        asked.borrow_mut().push(named.to_vec());
        Ok(Folder {
            at: "/work/trees/r2".into(),
            made: None,
        })
    });
    let tools = Tellers::new(Bound { folders, ..bound });
    let program = StandIn::quiet("tracker");
    let names = ["TRACKER_SITE", "FLAKE_RELEASES"];
    let tool = ToolTold {
        pass_env: names.map(String::from).to_vec(),
        ..tracker(json!({ "program": ["tracker"] }))
    };
    let others = BTreeSet::from([CredentialName::of("FLAKE_RELEASES").unwrap()]);
    let bolts = Given::none().for_a_bolts_version(others);
    for (given, sees) in [(Given::none(), [true, true]), (bolts, [true, false])] {
        under_env(&names.map(|name| (name, "the host's")), || {
            let deploy = deploy(&store);
            let mut telling = tools.open(&tool, &deploy, &|| Ok(given.clone())).unwrap();
            telling.tell(&DeployState::Started).unwrap();
        });
        let call = program.calls().pop().unwrap();
        assert_eq!(names.map(|name| call.var(name).is_some()), sees);
        let passed = made.take().pop().unwrap();
        let passed = names.map(|name| passed.iter().any(|it| it == name));
        assert_eq!(passed, sees, "git's");
    }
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
        let said = telling.tell(&DeployState::Started);
        assert_eq!(said, Err(words.into()));
    }
}

/// A runtime says in a line before its last one what it did not find. What a service
/// answered has nothing to do with the folder, nor has a program that no `PATH` has.
#[test]
fn program_that_finds_no_file_is_answered_with_what_its_folder_holds() {
    let node = "Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'left-pad'\n\nNode.js v24\n";
    for (stdout, stderr, last, says) in [
        ("", node, "Node.js v24", true),
        (
            "",
            "cat: .env: No such file or directory\n",
            "cat: .env: No such file or directory",
            true,
        ),
        ("ENOENT: .env\n", "", "ENOENT: .env", true),
        ("ENOENT: .env\n", "503\n", "503", false),
        ("", "404 Not Found\n", "404 Not Found", false),
        (
            "",
            "env: bun: No such file or directory\n",
            "env: bun: No such file or directory",
            false,
        ),
    ] {
        let store = FakeStore::new();
        let (tools, ..) = tellers(&store);
        let _program = StandIn::new("tracker", move |_| Ok(Ran::exited(1, stdout, stderr)));
        let tool = tracker(json!({ "program": ["tracker"] }));
        let none = || Ok(Given::none());
        let mut telling = tools.open(&tool, &deploy(&store), &none).unwrap();
        let folder = if says { FOLDER } else { "" };
        let said = telling.tell(&DeployState::Started);
        assert_eq!(said, Err(format!("{last}{folder}")));
    }
}

/// A script that git ignores is not in the version's folder, and a program that no
/// `PATH` has is missing from no folder.
#[test]
fn program_that_is_not_there_answers_so() {
    for (program, says) in [("tracker", false), ("./tracker", true)] {
        let store = FakeStore::new();
        let (tools, ..) = tellers(&store);
        let _missing = StandIn::missing(program);
        let tool = tracker(json!({ "program": [program] }));
        let mut telling = tools
            .open(&tool, &deploy(&store), &|| Ok(Given::none()))
            .unwrap();
        let why = telling.tell(&DeployState::Started).unwrap_err();
        let start = format!("{program}: No such file");
        assert!(why.starts_with(&start), "{why}");
        assert_eq!(why.contains("git ignores"), says, "{why}");
    }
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

// Requirement: A tool's program gets the version's issues

/// The `TIMBER_ISSUES` that a program sees at `started` and at `succeeded`
/// of a version with `issues`, where the host has one of its own, and the
/// lines that the run says.
fn issues_seen(issues: SeamResult<Vec<IssueKey>>) -> (Vec<Option<String>>, Vec<String>) {
    let store = FakeStore::new();
    let (tools, _, lines) = tellers(&store);
    let program = StandIn::quiet("tracker");
    let mut deploy = deploy(&store);
    deploy.version = deploy.version.with_issues(issues);
    let tool = tracker(json!({ "program": ["tracker"] }));
    under_env(&[("TIMBER_ISSUES", "OWN-1")], || {
        let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
        telling.tell(&DeployState::Started).unwrap();
        telling.tell(&DeployState::Succeeded).unwrap();
    });
    let calls = program.calls();
    let seen = calls.iter().map(|call| call.var("TIMBER_ISSUES"));
    let seen = seen.map(|issues| Some(issues?.to_str()?.to_string()));
    (seen.collect(), lines.take())
}

#[test]
fn program_issues_are_in_order_with_one_space_between_them() {
    let issues = ["SHOP-9", "SHOP-142"].map(|key| key.parse().unwrap());
    let (seen, lines) = issues_seen(Ok(issues.to_vec()));
    assert_eq!(
        seen,
        [
            Some("SHOP-9 SHOP-142".into()),
            Some("SHOP-9 SHOP-142".into())
        ]
    );
    assert!(lines.is_empty(), "{lines:?}");
}

#[test]
fn program_issues_of_a_version_with_none_are_not_set() {
    let (seen, lines) = issues_seen(Ok(vec![]));
    assert_eq!(seen, [None, None]);
    assert!(lines.is_empty(), "{lines:?}");
}

#[test]
fn program_issues_that_cannot_be_read_are_not_set_and_said_once() {
    let history = Source::new(Seam::History, "git");
    let not = SeamError::unreadable(&history, "commit 4f2a", None);
    let (seen, lines) = issues_seen(Err(not));
    assert_eq!(seen, [None, None]);
    let [line] = lines.as_slice() else {
        panic!("{lines:?}");
    };
    assert!(
        line.starts_with("timber apply: tracker was told no issues of 1.2.0: "),
        "{line}"
    );
    assert!(line.contains("commit 4f2a"), "{line}");
}

// Requirement: A tool's program gets the version's proof

/// One file for each state of the deploy, gone once the telling is, and
/// nothing asked of the store beside the version's files.
#[test]
fn program_proof_is_one_file_for_each_state_and_gone_after() {
    let store = FakeStore::new();
    let mut deploy = deploy(&store);
    let index = deploy.version.index().clone();
    let bytes = Bytes(store.bytes_of(&index).unwrap());
    let proof = Proof::new([(index, bytes)].into(), Default::default(), vec![], vec![]);
    deploy.version = deploy.version.with_proof(Ok(proof.clone()));
    let (tools, _, lines) = tellers(&store);
    let found = Rc::new(RefCell::new(Vec::new()));
    let seen = found.clone();
    let program = StandIn::new("tracker", move |call| {
        let file = Path::new(call.var("TIMBER_PROOF").unwrap());
        let held: Proof = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        seen.borrow_mut().push((file.to_path_buf(), held));
        Ok(Ran::exited(0, "", ""))
    });
    let tool = tracker(json!({ "program": ["tracker"] }));
    let none = || Ok(Given::none());
    let mut telling = tools.open(&tool, &deploy, &none).unwrap();
    let before = store.calls().len();
    for state in [DeployState::Started, DeployState::Succeeded, failed()] {
        telling.tell(&state).unwrap();
    }
    let asked = store.calls()[before..].to_vec();
    assert!(!asked
        .iter()
        .any(|c| matches!(c.op, StoreOp::BytesOf | StoreOp::ClaimsOf)));
    drop((telling, program));
    let found = found.take();
    assert_eq!(found.len(), 3);
    assert!(found.iter().all(|one| *one == found[0]), "written again");
    assert_eq!(found[0].1, proof);
    assert!(found[0].0.is_absolute());
    assert!(!found[0].0.parent().unwrap().exists(), "the folder stayed");
    assert!(lines.borrow().is_empty(), "{lines:?}");
}

// Requirement: A tool is told of a deploy that has no proof

/// The `TIMBER_PROOF` that a program sees at each of `states` of a version
/// with `proof`, where the host has one of its own, and the run's lines.
fn proofs_seen(
    proof: Option<SeamError>,
    states: &[DeployState],
) -> (Vec<Option<String>>, Vec<String>) {
    let store = FakeStore::new();
    let (tools, _, lines) = tellers(&store);
    let program = StandIn::quiet("tracker");
    let mut deploy = deploy(&store);
    if let Some(not) = proof {
        deploy.version = deploy.version.with_proof(Err(not));
    }
    let tool = tracker(json!({ "program": ["tracker"] }));
    under_env(&[("TIMBER_PROOF", "/the/hosts")], || {
        let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
        for state in states {
            telling.tell(state).unwrap();
        }
    });
    let calls = program.calls();
    let seen = calls.iter().map(|call| call.var("TIMBER_PROOF"));
    let seen = seen.map(|proof| Some(proof?.to_str()?.to_string()));
    (seen.collect(), lines.take())
}

#[test]
fn program_proof_that_cannot_be_read_is_not_set_and_said_once() {
    let store = Source::new(Seam::Store, "fake");
    let not = SeamError::unreadable(&store, "the claims of site.tar.gz", Some("503".into()));
    let states = [DeployState::Started, DeployState::Succeeded];
    let (seen, lines) = proofs_seen(Some(not), &states);
    assert_eq!(seen, [None, None]);
    let [line] = lines.as_slice() else {
        panic!("{lines:?}");
    };
    let words = "timber apply: tracker was given no proof of 1.2.0: ";
    assert!(line.starts_with(words) && line.contains("503"), "{line}");
}

/// An apply that ended before it gathered one.
#[test]
fn program_proof_of_a_version_with_none_is_not_set_and_nothing_is_said() {
    let (seen, lines) = proofs_seen(None, &[failed()]);
    assert_eq!(seen, [None]);
    assert!(lines.is_empty(), "{lines:?}");
}

// Requirement: The state inactive names the version before

/// `1.1.0` of `site` replaced, its commits naming `issues`.
pub(crate) fn inactive(issues: SeamResult<Vec<IssueKey>>) -> DeployState {
    let before = Before {
        version: Version::new("1.1.0"),
        index: Digest::of(b"the index of 1.1.0"),
        tag: "site-v1.1.0".into(),
        issues,
    };
    DeployState::Inactive {
        before: Box::new(before),
    }
}

/// The version's own variables are those of the version before, its files
/// are none, and the others are as at `succeeded`.
#[test]
fn program_inactive_names_the_version_before_and_nothing_of_the_new_one() {
    let store = FakeStore::new();
    let (tools, _, lines) = tellers(&store);
    let program = StandIn::quiet("tracker");
    let mut deploy = deploy(&store);
    deploy.version = deploy
        .version
        .with_issues(Ok(vec!["SHOP-142".parse().unwrap()]));
    let new = deploy.version.index().to_string();
    let tool = tracker(json!({ "program": ["tracker"] }));
    let state = inactive(Ok(vec!["SHOP-9".parse().unwrap()]));
    deploy.version = proven(deploy.version);
    let host = [
        ("TIMBER_FILES", "/the/hosts"),
        ("TIMBER_PROOF", "/the/hosts"),
    ];
    under_env(&host, || {
        let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
        telling.tell(&DeployState::Succeeded).unwrap();
        telling.tell(&state).unwrap();
    });
    let calls = program.calls();
    let [succeeded, inactive] = calls.as_slice() else {
        panic!("{calls:?}")
    };
    let index = Digest::of(b"the index of 1.1.0").to_string();
    for (variable, value) in [
        ("TIMBER_STATE", "inactive"),
        ("TIMBER_VERSION", "1.1.0"),
        ("TIMBER_TAG", "site-v1.1.0"),
        ("TIMBER_INDEX", index.as_str()),
        ("TIMBER_ISSUES", "SHOP-9"),
        ("TIMBER_INSTALLATION", "site/production"),
    ] {
        let is = inactive.var(variable);
        assert_eq!(is, Some(OsStr::new(value)), "{variable}");
    }
    assert!(succeeded.var("TIMBER_PROOF").is_some());
    for variable in ["TIMBER_FILES", "TIMBER_PROOF", "TIMBER_WHY"] {
        assert_eq!(inactive.var(variable), None, "{variable}");
    }
    for variable in [
        "TIMBER_AT",
        "TIMBER_DRIVE",
        "TIMBER_CHANNEL",
        "TIMBER_ADDRESS",
        "TIMBER_RUN",
    ] {
        let (is, was) = (inactive.var(variable), succeeded.var(variable));
        assert_eq!(is, was, "{variable}");
    }
    let own = inactive.env.iter();
    let own: Vec<_> = own
        .filter(|(name, _)| name.to_string_lossy().starts_with("TIMBER_"))
        .collect();
    let all = format!("{own:?}");
    for of_the_new in ["1.2.0", new.as_str(), "SHOP-142"] {
        assert!(!all.contains(of_the_new), "{of_the_new} in {all}");
    }
    assert!(lines.borrow().is_empty(), "{lines:?}");
}

/// A store whose later reads would take longer than the minute is not asked again.
#[test]
fn program_inactive_reads_no_file() {
    let store = FakeStore::new();
    let (bound, clock, _) = bound(&store);
    let (stores, given) = slow(&store, &clock, [0, 70]);
    let tools = Tellers::new(Bound { stores, ..bound });
    let program = StandIn::quiet("tracker");
    let tool = tracker(json!({ "program": ["tracker"] }));
    let none = || Ok(Given::none());
    let mut telling = tools.open(&tool, &deploy(&store), &none).unwrap();
    telling.tell(&DeployState::Succeeded).unwrap();
    telling.tell(&inactive(Ok(vec![]))).unwrap();
    assert_eq!(given.take().len(), 1, "a file was read");
    assert_eq!(program.calls()[1].var("TIMBER_ISSUES"), None);
}

/// Said once, though the program is run again.
#[test]
fn program_inactive_says_once_that_issues_were_not_read() {
    let store = FakeStore::new();
    let (tools, _, lines) = tellers(&store);
    let ran = Cell::new(0);
    let program = StandIn::new("tracker", move |_| {
        ran.set(ran.get() + 1);
        Ok(Ran::exited(i32::from(ran.get() == 1), "", "503"))
    });
    let tool = tracker(json!({ "program": ["tracker"] }));
    let none = || Ok(Given::none());
    let mut telling = tools.open(&tool, &deploy(&store), &none).unwrap();
    let not = SeamError::unreadable(&Source::new(Seam::History, "git"), "commit 4f2a", None);
    telling.tell(&inactive(Err(not))).unwrap();
    assert_eq!(program.calls().len(), 2);
    assert_eq!(program.calls()[1].var("TIMBER_ISSUES"), None);
    let lines = lines.take();
    let [line] = lines.as_slice() else {
        panic!("{lines:?}")
    };
    let words = "timber apply: tracker was told no issues of 1.1.0: ";
    assert!(line.starts_with(words) && line.contains("4f2a"), "{line}");
}

/// The tool took `started` and `succeeded`, so it shows no deploy as started.
#[test]
fn program_inactive_that_is_not_taken_is_said_with_the_version_before() {
    let store = FakeStore::new();
    let (tools, clock, lines) = tellers(&store);
    let _program = StandIn::new("tracker", |call| {
        Ok(
            match call.var("TIMBER_STATE") == Some(OsStr::new("inactive")) {
                true => Ran::exited(1, "", "503"),
                false => Ran::exited(0, "", ""),
            },
        )
    });
    let tool = tracker(json!({ "program": ["tracker"] }));
    let deploy = deploy(&store);
    let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
    telling.tell(&DeployState::Started).unwrap();
    telling.tell(&DeployState::Succeeded).unwrap();
    let state = inactive(Ok(vec![]));
    assert_eq!(telling.tell(&state), Err("503".into()));
    assert_eq!(clock.waited(), [1, 2, 4, 8, 16], "it had no minute");
    let untold = |state, why: &str| Untold {
        integration: tool.integration.clone(),
        installation: deploy.installation.clone(),
        version: deploy.version.version().clone(),
        state,
        why: why.into(),
    };
    tools.untold(&untold(Some(state), "503"));
    tools.before_unread(&untold(None, "the drive store is away"));
    assert_eq!(
        lines.take(),
        [
            "timber apply: tracker was not told that 1.1.0 is inactive on site/production: 503",
            "timber apply: tracker was not told which version 1.2.0 replaced on site/production: \
             the drive store is away",
        ]
    );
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

// Requirement: A told tool says what credential the run of a deploy gives it

/// An integration `github` whose table names no credential, with `definition` as the
/// repository's own.
fn github(definition: Option<serde_json::Value>) -> ToolTold {
    ToolTold {
        integration: IntegrationName::new("github"),
        adapter: TargetProfile::new("github"),
        definition,
        ..tracker(json!(null))
    }
}

/// timber's own `github` is given the job's token by GitHub Actions alone,
/// timber's own `jira` nothing, and a program of the repository's own nothing,
/// whatever its name.
#[test]
fn run_gives_githubs_own_telling_the_jobs_token_and_no_other() {
    let job = AppliedBy::Ci("github-actions".into());
    let own = github(None);
    assert_eq!(
        run_gives_credential(&own, Some(&job)),
        Ok(CredentialName::of("TIMBER_GITHUB_TOKEN").ok())
    );
    for runs in [
        None,
        Some(AppliedBy::Kind("github-actions".into())),
        Some(AppliedBy::Ci("builds".into())),
    ] {
        assert_eq!(
            run_gives_credential(&own, runs.as_ref()),
            Ok(None),
            "{runs:?}"
        );
    }
    let jira = ToolTold {
        adapter: TargetProfile::new("jira"),
        ..github(None)
    };
    let programs = github(Some(json!({ "program": ["announce"] })));
    for tool in [jira, programs] {
        assert_eq!(
            run_gives_credential(&tool, Some(&job)),
            Ok(None),
            "{tool:?}"
        );
    }
}

/// A tool that nothing defines is refused as the policy that names it is,
/// whatever runs the deploy, and never told that its run gives none.
#[test]
fn run_gives_no_answer_of_a_tool_that_nothing_defines() {
    let tool = ToolTold {
        definition: None,
        ..tracker(json!(null))
    };
    for runs in [None, Some(AppliedBy::Ci("github-actions".into()))] {
        let Err(SeamError::Unreadable(not)) = run_gives_credential(&tool, runs.as_ref()) else {
            panic!("it was answered")
        };
        assert_eq!(not.what, ".config/timber.toml");
        assert_eq!(
            not.said.as_deref(),
            Some(
                "[integrations.tracker] names the adapter tracker, which neither \
                 .config/timber.toml defines, as [adapters.tracker], nor timber gives: timber \
                 gives github, jira"
            )
        );
    }
}
