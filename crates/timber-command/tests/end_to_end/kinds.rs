//! The two kinds that timber's Boomdrive plugin gives flume,
//! `timber/publish@1` and `timber/apply@1`: each package read as flume reads
//! it, by weir's one reader of a kind, and held to its form and its recorded
//! hash; and the words of each, taken from the package and filled with the path
//! of a launch's parameters, run by the built binary as flume runs them: in a
//! worktree on a branch of its own, in a terminal where nobody types. So a kind
//! and a command line that no longer agree fail here. No test starts flume. The
//! computer is `own_computer`'s, whose key the policy lists. Needs moon and
//! ssh-keygen, so it is in the tools layer.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use tempfile::TempDir;
use timber_command::profiles::drive_store::drive::client::Client;
use timber_seams::{ChannelId, ChannelName, DriveStore as _};
use weir_kinds::toml::{Table, Value};
use weir_kinds::weir_engine::{Guard, State, Test, Transition};
use weir_kinds::{read_package_dir, Identity, PackageKind};

use crate::own_computer::{command, Host, LAPTOP, STUDIO};
use crate::scratch::{build_outputs, moon_workspace, Task, POLICY_FILE};
use crate::starts;
use crate::terminal::Terminal;

/// A kind as this version of it is: its identity, its one stage, the words that
/// the stage runs, and the content hash of its package.
struct Recorded {
    identity: &'static str,
    stage: &'static str,
    words: &'static [&'static str],
    hash: &'static str,
}

const PUBLISH: Recorded = Recorded {
    identity: "timber/publish@1",
    stage: "publish",
    words: &["timber", "publish", "--params", "{{params}}"],
    hash: "sha256:e7c845f86b31bfaf72b92fc808831332f234e805685e0d56d9251fd2f852c34d",
};

const APPLY: Recorded = Recorded {
    identity: "timber/apply@1",
    stage: "apply",
    words: &["timber", "apply", "--yes", "--params", "{{params}}"],
    hash: "sha256:6438f42162e3b03f40ce9e78ff79c1a80c30c0f6b1ccb8e9416e8e36c6864576",
};

/// The folder that a computer names as flume's source `timber`.
fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/boomdrive/flume/kinds")
}

/// The names in `dir`, sorted.
fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

impl Recorded {
    /// The folder of its package, `<kind>@<version>` in the source.
    fn folder(&self) -> PathBuf {
        source().join(self.identity.strip_prefix("timber/").unwrap())
    }

    /// The transitions out of its stage, each beside the end of a run that it
    /// takes: the exit 0, and every other end.
    fn ends(&self) -> [(&'static str, Transition); 2] {
        let exit_0 = Guard::Evidence {
            ev: "stage.exit".into(),
            test: Test::Is(Value::Integer(0)),
        };
        [
            ("the exit 0", exit_0, "done"),
            ("failed", Guard::Final("failed".into()), "failed"),
        ]
        .map(|(end, when, to)| {
            let transition = Transition {
                when,
                to: to.into(),
                effects: Vec::new(),
                bump: None,
                enter: BTreeMap::new(),
                sections: Table::new(),
            };
            (end, transition)
        })
    }

    /// Each way in which the package in `dir` is not this version of the kind.
    fn wrong(&self, dir: &Path) -> Vec<String> {
        let at = dir.display();
        let held: Identity = self.identity.parse().unwrap();
        let package = match read_package_dir(dir, &held) {
            Ok(package) => package,
            Err(refusal) => return vec![format!("{at}: {refusal}")],
        };
        let mut wrong = Vec::new();
        if entries(dir) != ["kind.toml"] {
            wrong.push(format!("{at} holds other than kind.toml"));
        }
        let hash = package.hash.to_string();
        if hash != self.hash {
            wrong.push(format!(
                "{at}: {} has the hash {hash}, and {} is recorded for it: a change of a kind is a \
                 new version beside it",
                self.identity, self.hash
            ));
        }
        let PackageKind::Statechart(kind) = &package.kind else {
            wrong.push(format!("{at} is no statechart kind"));
            return wrong;
        };
        if kind.lands {
            wrong.push(format!("{at} lands its work"));
        }
        let regions = &kind.statechart.regions;
        let (Some(main), 1) = (regions.get("main"), regions.len()) else {
            wrong.push(format!("{at} has other than the one region main"));
            return wrong;
        };
        if main.initial != self.stage {
            wrong.push(format!("{at} starts in {}", main.initial));
        }
        for end in ["done", "failed"] {
            if !main.states.get(end).is_some_and(|state| state.is_final) {
                wrong.push(format!("{at} has no final state {end}"));
            }
        }
        for (name, state) in &main.states {
            if name == self.stage {
                wrong.extend(self.wrong_stage(state).map(|not| format!("{at}: {not}")));
            } else if !["done", "failed"].contains(&name.as_str()) {
                wrong.push(format!("{at}: the state {name} is none of the kind's"));
            }
        }
        wrong
    }

    /// Each way in which `state` is not the one command stage of the kind.
    fn wrong_stage<'a>(&'a self, state: &'a State) -> impl Iterator<Item = String> + 'a {
        let words = self.words.iter().map(|word| Value::from(*word)).collect();
        let params = Table::from_iter([("command".to_string(), Value::Array(words))]);
        let runs = state.machine.as_deref() == Some("command") && state.params == Some(params);
        let other = (!runs).then(|| format!("{} runs other words", self.stage));
        let ends = self.ends();
        let more = state.transitions.len() > ends.len();
        let more = more.then(|| format!("{} has another transition", self.stage));
        let untaken = ends
            .into_iter()
            .filter(|(_, takes)| !state.transitions.contains(takes))
            .map(|(end, _)| format!("nothing takes the end {end} of {}", self.stage));
        other.into_iter().chain(more).chain(untaken)
    }

    /// A copy of the package named `name` in `dir`, its text changed by
    /// `change`.
    fn copied(&self, dir: &TempDir, name: &str, change: impl Fn(&str) -> String) -> PathBuf {
        let copy = dir.path().join(name);
        fs::create_dir(&copy).unwrap();
        let text = fs::read_to_string(self.folder().join("kind.toml")).unwrap();
        let changed = change(&text);
        assert_ne!(changed, text, "the copy {name} is the package itself");
        fs::write(copy.join("kind.toml"), changed).unwrap();
        copy
    }

    /// The words that flume runs for a launch whose parameters lie in `file`,
    /// as the package gives them.
    fn filled(&self, file: &Path) -> Vec<String> {
        let held: Identity = self.identity.parse().unwrap();
        let package = read_package_dir(&self.folder(), &held).unwrap();
        let kind = package.kind.statechart().unwrap();
        let state = &kind.statechart.regions["main"].states[self.stage];
        let words = state.params.as_ref().unwrap()["command"].as_array();
        let file = file.to_str().unwrap();
        words
            .unwrap()
            .iter()
            .map(|word| word.as_str().unwrap().replace("{{params}}", file))
            .collect()
    }
}

// Requirement: timber gives flume two kinds, each one command
// Requirement: The plugin's kinds lie in flume's folder

#[test]
fn kinds_read_as_flume_reads_them_are_the_recorded_two() {
    assert_eq!(entries(&source()), ["apply@1", "publish@1"]);
    for lock in ["", "flume", "flume/kinds"] {
        let plugin = source().join("../..");
        assert!(!plugin.join(lock).join("flume.lock").exists());
    }
    for kind in [PUBLISH, APPLY] {
        assert_eq!(kind.wrong(&kind.folder()), Vec::<String>::new());
    }
}

/// The lines of `kind`'s check of a copy, that hold each of `named`.
fn refused_naming(wrong: &[String], copy: &Path, named: &[&str]) {
    let at = copy.display().to_string();
    let names = |line: &&String| line.contains(&at) && named.iter().all(|n| line.contains(n));
    assert!(
        wrong.iter().any(|line| names(&line)),
        "{named:?}: {wrong:?}"
    );
}

#[test]
fn kinds_read_with_a_stage_of_an_agent_are_refused_naming_the_state() {
    let dir = TempDir::new().unwrap();
    let copy = PUBLISH.copied(&dir, "publish-with-an-agent", |text| {
        text.to_string()
            + "\n[kinds.publish.regions.main.states.review]\nmachine = \"stage\"\n\
               params = { agents = [{ model = \"opus\" }], deliverables = [\"commits\"] }\n\
               transitions = [{ when = { final = \"passed\" }, to = \"done\" }]\n"
    });
    refused_naming(&PUBLISH.wrong(&copy), &copy, &["the state review"]);
}

// Requirement: Each kind takes every end of its command

#[test]
fn kinds_read_with_an_end_that_nothing_takes_are_refused_naming_it() {
    let dir = TempDir::new().unwrap();
    let taken = "  { when = { final = \"failed\" }, to = \"failed\" },\n";
    let copy = APPLY.copied(&dir, "apply-without-failed", |text| text.replace(taken, ""));
    let named = ["nothing takes the end failed of apply"];
    refused_naming(&APPLY.wrong(&copy), &copy, &named);
}

// Requirement: The bytes of a kind's version stay as they are

#[test]
fn kinds_read_with_one_more_comment_are_refused_naming_both_hashes() {
    let dir = TempDir::new().unwrap();
    let copy = APPLY.copied(&dir, "apply-with-a-comment", |text| {
        format!("# One more line.\n{text}")
    });
    let held: Identity = APPLY.identity.parse().unwrap();
    let hash = read_package_dir(&copy, &held).unwrap().hash.to_string();
    let wrong = APPLY.wrong(&copy);
    refused_naming(&wrong, &copy, &[APPLY.identity, &hash, APPLY.hash]);
    assert_eq!(wrong.len(), 1, "{wrong:?}");
}

/// The drive that each launch here names.
const DRIVE: &str = "d1";

/// The policy's one component, which the repository is.
const COMPONENT: &str = "repository";

/// A second installation of the policy, `staging`, beside `production`.
fn staging(folder: &Path) -> String {
    format!(
        "\n[installations.staging]\nchannel = \"beta\"\n\n\
         [installations.staging.target.folder]\npath = \"{}\"\n",
        folder.display()
    )
}

/// `policy` with the components `site` and `docs` in place of its one, the
/// first put live at `live` and the second at `staging`, each in the folder of
/// its installation's name in `root`.
fn two_components(policy: &str, root: &Path) -> String {
    let start = policy.find("[signers.").unwrap();
    let end = policy.find("[installations.").unwrap();
    let mut text = String::new();
    for name in ["site", "docs"] {
        text += &format!(
            "[[component]]\nname = \"{name}\"\noutputs = [\"{name}.txt\"]\n\
             paths = [\"{name}/**\"]\nprefix = \"{name}-v\"\n\
             projections = {{ \"{name}.txt\" = \"file\" }}\n\n"
        );
    }
    text += &policy[start..end];
    for (name, installation) in [("site", "live"), ("docs", "staging")] {
        text += &format!(
            "[installations.{name}.{installation}]\nchannel = \"beta\"\n\n\
             [installations.{name}.{installation}.target.folder]\npath = \"{}\"\n\n",
            root.join(installation).display()
        );
    }
    text + &build_outputs(&[("site.txt", "site:build"), ("docs.txt", "docs:build")])
}

/// `own_computer`'s computer, on which flume runs places.
struct Places {
    host: Host,
    staging: PathBuf,
}

impl Places {
    /// The computer with a first landing that no version holds.
    fn new() -> Places {
        let host = Host::new();
        host.signs_as(STUDIO);
        let staging_at = host.scratch.path().join("staging");
        let policy = host.scratch.repo.path.join(crate::scratch::POLICY_FILE);
        let text = fs::read_to_string(&policy).unwrap() + &staging(&staging_at);
        fs::write(policy, text).unwrap();
        host.land("feat: the site");
        Places {
            host,
            staging: staging_at,
        }
    }

    /// The computer with a first landing of two components, `site` and `docs`.
    fn of_two_components() -> Places {
        let host = Host::new();
        host.signs_as(STUDIO);
        let root = host.scratch.path();
        let repo = &host.scratch.repo;
        let tasks = ["site", "docs"].map(|name| {
            let file = format!("{name}.txt");
            Task::new(name, "build", &file, true, 0)
        });
        moon_workspace(repo, &tasks);
        let policy = fs::read_to_string(repo.path.join(POLICY_FILE)).unwrap();
        repo.write(POLICY_FILE, &two_components(&policy, &root));
        host.land("feat: the site and its docs");
        Places {
            staging: root.join("staging"),
            host,
        }
    }

    /// A launch of `kind` that carries `params`, run in the place `name`: a
    /// worktree cut from `main` on a branch of its own, in a terminal where
    /// nobody types. Its exit and what it showed; the branch holds no new
    /// commit after it.
    fn launch(
        &self,
        name: &str,
        kind: &Recorded,
        params: &serde_json::Value,
    ) -> (Option<i32>, String) {
        let root = self.host.scratch.path();
        let repo = &self.host.scratch.repo;
        let (place, branch) = (root.join(name), format!("place/{name}"));
        let at = place.to_str().unwrap();
        repo.git(&["worktree", "add", "-q", "-b", &branch, at, "main"]);
        let file = root.join(format!("{name}.json"));
        fs::write(&file, params.to_string()).unwrap();
        let words = kind.filled(&file);
        let (program, args) = words.split_first().unwrap();
        assert_eq!(program, "timber");
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let ended = Terminal::run(command(&root, &place, &args)).ended();
        let tip = repo.git(&["rev-parse", &branch]);
        assert_eq!(tip, repo.git(&["rev-parse", "main"]), "a commit was made");
        ended
    }

    /// The newest landing published by a launch of `timber/publish@1`.
    fn publishes(&self, name: &str) -> (Option<i32>, String) {
        let params = json!({ "drive": DRIVE, "branch": "main" });
        self.launch(name, &PUBLISH, &params)
    }

    /// `installation` of the policy's one component put live by a launch of
    /// `timber/apply@1`.
    fn applies(&self, name: &str, installation: &str) -> (Option<i32>, String) {
        self.applies_of(name, COMPONENT, installation)
    }

    /// `installation` of `component` put live by a launch of `timber/apply@1`.
    fn applies_of(&self, name: &str, component: &str, installation: &str) -> (Option<i32>, String) {
        let start = starts::started(&self.store(), component, installation);
        self.applies_under(name, (component, installation), &start)
    }

    /// The same under the start `start`.
    fn applies_under(
        &self,
        name: &str,
        (component, installation): (&str, &str),
        start: &str,
    ) -> (Option<i32>, String) {
        let params = json!({
            "drive": DRIVE,
            "component": component,
            "installation": installation,
            "start": start,
        });
        self.launch(name, &APPLY, &params)
    }

    /// The store of the drive [`DRIVE`], held until it is dropped.
    fn store(&self) -> Client {
        let scratch = &self.host.scratch;
        let state = scratch.path().join("state/timber");
        starts::store(&state, Some(DRIVE), &scratch.repo.path)
    }

    /// How many moves of `beta` the store of the drive [`DRIVE`] holds.
    fn moves(&self) -> usize {
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        self.store().chain(&beta).unwrap().claims.len()
    }

    /// The tags of the versions, in order.
    fn versions(&self) -> Vec<String> {
        let tags = self
            .host
            .scratch
            .repo
            .git(&["ls-remote", "--tags", "--refs", "origin"]);
        let names = tags.lines().filter_map(|line| line.rsplit('/').next());
        names.map(str::to_string).collect()
    }
}

// Requirement: The publish kind publishes the branch and makes the policy's
// moves

#[test]
fn kinds_publish_a_landing_into_the_files_drive_and_then_change_nothing() {
    let places = Places::new();
    let (code, shown) = places.publishes("first");
    assert_eq!(code, Some(0), "{shown}");
    for words in ["0.1.0", "beta moved", "drive d1"] {
        assert!(shown.contains(words), "no {words} in {shown}");
    }
    assert_eq!(
        (places.versions(), places.moves()),
        (vec!["v0.1.0".into()], 1)
    );
    let stores = places.host.scratch.path().join("state/timber/stores");
    assert!(stores.join("timber_d1").exists(), "{:?}", entries(&stores));
    assert!(
        !stores.join("timber_local").exists(),
        "another drive was opened"
    );

    let (code, shown) = places.publishes("again");
    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(
        (places.versions(), places.moves()),
        (vec!["v0.1.0".into()], 1)
    );
}

/// A landing that names no remote can't know the newest one: the run ends as
/// failed, its output holding why.
#[test]
fn kinds_publish_nothing_where_the_newest_landing_is_not_known() {
    let places = Places::new();
    let file = places.host.scratch.path().join("config/timber/config.toml");
    let text = fs::read_to_string(&file).unwrap();
    let bound = "branch = { remote = \"origin\" }";
    assert!(text.contains(bound), "{text}");
    fs::write(&file, text.replace(bound, "branch = {}")).unwrap();
    places
        .host
        .scratch
        .repo
        .git(&["config", "branch.main.remote", "origin"]);
    let (code, shown) = places.publishes("unknown");
    assert_eq!(code, Some(1), "{shown}");
    for words in ["names no remote", "remote = \"origin\""] {
        assert!(shown.contains(words), "no {words} in {shown}");
    }
    assert_eq!(places.versions(), Vec::<String>::new());
}

// Requirement: A kind names nothing of a computer or a repository

#[test]
fn kinds_apply_two_components_by_one_package_and_words_that_differ_in_the_path() {
    let places = Places::of_two_components();
    let (code, shown) = places.publishes("publish");
    assert_eq!(code, Some(0), "{shown}");
    let root = places.host.scratch.path();
    for (component, installation) in [("site", "live"), ("docs", "staging")] {
        let place = format!("{component}-{installation}");
        let (code, shown) = places.applies_of(&place, component, installation);
        assert_eq!(code, Some(0), "{shown}");
        let live = root.join(installation);
        let [file] = entries(&live).try_into().unwrap();
        let held = fs::read_to_string(live.join(file)).unwrap();
        assert_eq!(held, format!("{component}:build"));
    }
    let [site, docs] = ["site-live", "docs-staging"].map(|place| {
        let file = root.join(format!("{place}.json"));
        let mut words = APPLY.filled(&file);
        assert_eq!(words.pop(), Some(file.display().to_string()));
        words
    });
    assert_eq!(site, docs);
}

// Requirement: The apply kind puts one installation live and asks nobody

#[test]
fn kinds_apply_two_installations_and_hand_neither_a_version_twice() {
    let places = Places::new();
    assert_eq!(places.publishes("publish-1").0, Some(0));
    let (code, shown) = places.applies("production-1", "production");
    assert_eq!(code, Some(0), "{shown}");
    let older = places.host.runs();

    places.host.scratch.repo.write("web/more.txt", "more");
    places.host.land("feat: the site grows");
    assert_eq!(places.publishes("publish-2").0, Some(0));
    let start = starts::started(&places.store(), COMPONENT, "production");
    let production = (COMPONENT, "production");
    let (code, shown) = places.applies_under("production-2", production, &start);
    assert_eq!(code, Some(0), "{shown}");
    for words in [
        "0.2.0",
        ") applied",
        "report: sha256:",
        &format!("start {start}, run "),
    ] {
        assert!(shown.contains(words), "no {words} in {shown}");
    }
    assert!(!shown.contains("[y/N]"), "it asked: {shown}");
    let newer = places.host.runs();
    assert_ne!(newer, older);

    // The target's apply makes the folder again, and its read reads the state
    // beside it, so a folder that stays away was handed nothing. The start of
    // the run before has ended, so a launch under it changes nothing.
    fs::remove_dir_all(&places.host.folder).unwrap();
    let (code, shown) = places.applies_under("production-3", production, &start);
    assert_eq!(code, Some(0), "{shown}");
    assert!(shown.contains("nothing: "), "{shown}");
    assert!(!places.host.folder.exists(), "handed again: {shown}");
    assert_eq!(places.host.runs(), newer);

    let (code, shown) = places.applies("staging-1", "staging");
    assert_eq!(code, Some(0), "{shown}");
    let state = fs::read_to_string(places.staging.with_extension("state")).unwrap();
    assert_eq!(state.lines().next(), Some(newer.as_str()));
}

#[test]
fn kinds_apply_of_a_head_that_lacks_a_claim_exits_1_with_nothing_live() {
    let places = Places::new();
    assert_eq!(places.publishes("publish").0, Some(0));

    // `beta` moved before this lands, and no one rebuilt the version.
    let root = places.host.scratch.path();
    let policy = places
        .host
        .scratch
        .repo
        .path
        .join(crate::scratch::POLICY_FILE);
    let laptop = fs::read_to_string(root.join(LAPTOP).with_extension("pub")).unwrap();
    let rebuilt = format!(
        "\n[channels.beta]\nrequire = [{{ kind = \"rebuild\", signers = [\"{LAPTOP}\"] }}]\n\n\
         [signers.{LAPTOP}]\nssh = \"{}\"\nkinds = [\"rebuild\"]\n",
        laptop.trim()
    );
    let text = fs::read_to_string(&policy).unwrap() + &rebuilt;
    fs::write(&policy, text).unwrap();
    places.host.land("ci: each version is rebuilt");

    let (code, shown) = places.applies("refused", "production");
    assert_eq!(code, Some(1), "{shown}");
    assert!(shown.contains("rebuild"), "{shown}");
    assert!(!places.host.folder.exists(), "put live: {shown}");
}
