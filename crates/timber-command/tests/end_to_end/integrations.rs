//! The installations that the policy file declares by an integration's
//! release table, read with git at three revisions of a scratch repository:
//! one landed with the table of before, `[installations.cli.github]` and its
//! `assets`; the landed head, which moved to the release table and lists one
//! more file; and a branch's, which turns on a second integration that has
//! not landed (the-policy-is-read-from-a-landed-revision). The reader's
//! judgment of each table is its unit tests'.
//!
//! And the built binary telling a tool of its deploys: a repository whose
//! policy defines `tracker`, a program that writes the variables it was
//! handed to a file for each state, over the installation, the store and
//! the job of [`credentials`](crate::credentials). Needs moon.

use serde_json::{json, Value};
use timber_command::profiles::policy::file::PolicyFile;
use timber_seams::{InstallationName, Policy, Revision};

use crate::credentials::{World, FILES, NAME, VALUE};
use crate::scratch::{Scratch, MAIN, POLICY_FILE};

const CLI: &str = "\
[[component]]
name = \"cli\"
outputs = [\"cli-linux.tar.gz\", \"cli-darwin.tar.gz\"]
paths = [\"cli/**\"]
prefix = \"v\"

";

const OLD: &str = "\
[installations.cli.github]
channel = \"stable\"
runs = { ci = \"github-actions\" }
target.github_release = { credential = \"CLI_RELEASES\", assets = [\"cli-linux.tar.gz\"] }
";

const NEW: &str = "\
[integrations.github.releases.cli]
channel = \"stable\"
files = [\"cli-linux.tar.gz\", \"cli-darwin.tar.gz\"]
";

const SECOND: &str = "
[integrations.mirror]
adapter = \"github\"

[integrations.mirror.releases.cli]
channel = \"beta\"
";

/// Each installation that `policy` declares at `revision`, with its target
/// and the files it lists.
fn declared(policy: &dyn Policy, revision: &str) -> Vec<(InstallationName, String, Value)> {
    let read = policy.installations(&Revision::new(revision)).unwrap();
    read.into_iter()
        .map(|installation| {
            let component = installation.channel.component.as_ref();
            assert_eq!(component.map(|c| c.as_str()), Some("cli"));
            let target = installation.target.expect("each names a target");
            let files = target.settings["files"].clone();
            (installation.name, target.profile.to_string(), files)
        })
        .collect()
}

#[test]
fn a_release_is_read_at_each_landed_revision_and_a_branchs_is_not_the_heads() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    let commit = |tables: &str| {
        repo.write(POLICY_FILE, &format!("{CLI}{tables}"));
        repo.commit("feat: a policy")
    };
    let before = commit(OLD);
    let head = commit(NEW);
    repo.push();
    repo.git(&["checkout", "-q", "-b", "mirror"]);
    let branch = commit(&format!("{NEW}{SECOND}"));
    let landed = repo.git(&["rev-parse", &format!("origin/{MAIN}")]);
    assert_eq!(landed, head);

    let policy = PolicyFile::new(&repo.path);
    let release = |name: &str, files: Value| {
        (
            InstallationName::new(name),
            "github_release".to_string(),
            files,
        )
    };
    let linux = json!(["cli-linux.tar.gz"]);
    let both = json!(["cli-linux.tar.gz", "cli-darwin.tar.gz"]);
    let first = [release("github", linux)];
    assert_eq!(declared(&policy, &before), first);
    assert_eq!(declared(policy.older().as_ref(), &before), first);
    assert_eq!(
        declared(&policy, &landed),
        [release("github", both.clone())]
    );
    assert_eq!(
        declared(&policy, &branch),
        [release("github", both), release("mirror", Value::Null)]
    );
}

/// `tracker` told of each deploy of `live` alone, with a key.
const TRACKER: &str = "
[integrations.tracker]
deployments = { only = [\"repository/live\"] }
credential = \"TRACKER\"

[adapters.tracker.tells.deployment]
program = [\"sh\", \"tracker.sh\", \"{{version}}\"]
credentials = \"value\"
credential = \"TRACKER_TOKEN\"
";

/// The tracker: its variables and its one argument kept by the state.
const TELL: &str = "env > \"SCRATCH/told.$TIMBER_STATE\"
echo \"argument $1\" >> \"SCRATCH/told.$TIMBER_STATE\"
";

const TOKEN: &str = "trk_5c6d7e";

/// The variables that a job of GitHub Actions gives its run's address by.
const RUN: [(&str, &str); 3] = [
    ("GITHUB_SERVER_URL", "https://github.com"),
    ("GITHUB_REPOSITORY", "acme/site"),
    ("GITHUB_RUN_ID", "7"),
];

/// The world of a repository that turned `tracker` on, whose place holds
/// the target's key and `more`.
fn tracked(more: &str) -> World {
    let world = World::with(Some(FILES), &[], TRACKER, &[("tracker.sh", TELL)]);
    world.holds("live", &format!("{NAME}={VALUE}\n{more}"));
    world
}

/// What `tracker` was handed for `state`, a line for each variable; none
/// where it was not told it.
fn told(world: &World, state: &str) -> Option<Vec<String>> {
    let text = world.read(&format!("told.{state}"));
    (!text.is_empty()).then(|| text.lines().map(str::to_string).collect())
}

#[test]
fn tells_a_tool_that_a_deploy_started_and_succeeded() {
    let world = tracked(&format!("TRACKER={TOKEN}\n"));
    let (code, applied, said) = world.applied("live", &RUN);
    assert_eq!(code, Some(0), "{applied}{said}");
    let version = applied["value"]["version"].as_str().unwrap();
    for state in ["started", "succeeded"] {
        let told = told(&world, state).unwrap_or_else(|| panic!("not told {state}: {said}"));
        for line in [
            format!("TIMBER_STATE={state}"),
            format!("TIMBER_VERSION={version}"),
            "TIMBER_INSTALLATION=repository/live".into(),
            "TIMBER_CHANNEL=beta".into(),
            "TIMBER_RUN=https://github.com/acme/site/actions/runs/7".into(),
            format!("TRACKER_TOKEN={TOKEN}"),
            "argument {{version}}".into(),
        ] {
            assert!(told.contains(&line), "no {line} in {told:?}");
        }
        assert!(told.iter().any(|line| line.starts_with("TIMBER_DRIVE=")));
        assert!(!told.iter().any(|line| line.contains(VALUE)), "{told:?}");
    }
    assert_eq!(told(&world, "failed"), None);
    assert!(!said.contains("timber apply:"), "{said}");
    let handed = world.read("live.variables");
    assert!(
        !handed.contains(TOKEN),
        "the target was handed the tool's key"
    );
}

/// The deploy's state file is a folder, so the target's program fails.
#[test]
fn tells_a_tool_that_a_deploy_failed_and_why() {
    let world = tracked(&format!("TRACKER={TOKEN}\n"));
    std::fs::create_dir(world.at.join("live")).unwrap();
    let (code, answered, said) = world.applied("live", &RUN);
    assert_ne!(code, Some(0), "{answered}");
    assert!(told(&world, "started").is_some(), "{said}");
    assert_eq!(told(&world, "succeeded"), None);
    let failed = told(&world, "failed").unwrap_or_else(|| panic!("not told failed: {said}"));
    let why = failed.iter().find(|line| line.starts_with("TIMBER_WHY="));
    let why = why.unwrap_or_else(|| panic!("no TIMBER_WHY in {failed:?}"));
    assert!(why.contains("deploy.sh"), "{why}");
}

/// `filed`, an installation whose adapter hands its program the key by a
/// path, and `tracker` told of it and of `live`, which is handed the value.
const FILED: &str = "
[adapters.filed]
credentials = \"path\"
apply = [[\"sh\", \"deploy.sh\", \"{{state}}\"]]

[adapters.filed.settings]
state = {}

[adapters.filed.read]
run = [[\"sh\", \"read.sh\", \"{{state}}\"]]
index = \"/timber/index\"
at = \"/timber/at\"

[installations.filed]
channel = \"beta\"

[installations.filed.target.filed]
state = \"filed.state\"
credentials = { DEPLOY_TOKEN = \"SITE_TOKEN\" }
";

/// A deploy that fails and says its key first, by its value or from its
/// file, among a terminal's codes and a carriage return.
const LEAKS: &str = "key=$DEPLOY_TOKEN
[ ! -r \"$key\" ] || key=$(cat \"$key\")
printf '\\033[31mrefused\\033[0m %s\\rtwice\\nand a trace\\n' \"$key\" >&2
exit 1
";

#[test]
fn tells_a_tool_why_without_a_key_that_the_target_printed() {
    let tables = TRACKER.replace(
        "\"repository/live\"",
        "\"repository/live\", \"repository/filed\"",
    );
    let files = [("tracker.sh", TELL), ("deploy.sh", LEAKS)];
    let world = World::with(Some(FILES), &[], &format!("{tables}{FILED}"), &files);
    for installation in ["live", "filed"] {
        let keys = format!("{NAME}={VALUE}\nTRACKER={TOKEN}\n");
        world.holds(installation, &keys);
        let (code, answered, said) = world.applied(installation, &RUN);
        assert_ne!(code, Some(0), "{answered}");
        let failed = told(&world, "failed").unwrap_or_else(|| panic!("not told failed: {said}"));
        let of = format!("TIMBER_INSTALLATION=repository/{installation}");
        assert!(failed.contains(&of), "{failed:?}");
        assert!(!failed.concat().contains(VALUE), "{failed:?}");
        let why = failed.iter().find(|line| line.starts_with("TIMBER_WHY="));
        let why = why.unwrap_or_else(|| panic!("no TIMBER_WHY in {failed:?}"));
        assert!(
            why.ends_with("[31mrefused [0m (SITE_TOKEN) twice"),
            "{why:?}"
        );
    }
}

#[test]
fn tells_no_tool_whose_key_is_in_no_place_and_deploys() {
    let world = tracked("");
    let (code, applied, said) = world.applied("live", &RUN);
    assert_eq!(code, Some(0), "{applied}{said}");
    assert_eq!(applied["value"]["applied"], true, "{applied}");
    for state in ["started", "succeeded", "failed"] {
        assert_eq!(told(&world, state), None, "told {state}");
    }
    let named: Vec<&str> = said
        .lines()
        .filter(|line| line.starts_with("timber apply: tracker"))
        .collect();
    let [line] = named.as_slice() else {
        panic!("named {} times: {said}", named.len())
    };
    assert!(
        line.contains("repository/live") && line.contains("TRACKER"),
        "{line}"
    );
}
