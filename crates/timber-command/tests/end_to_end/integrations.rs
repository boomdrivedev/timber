//! The installations that the policy file declares by an integration's
//! release table, read with git at three revisions of a scratch repository:
//! one that declares the release as `[installations.cli.github]`, with a target
//! of its own; the landed head, whose release table lists one more file; and a branch's, which turns on a second integration that has
//! not landed (the-policy-is-read-from-a-landed-revision). The reader's
//! judgment of each table is its unit tests'.
//!
//! And the built binary telling a tool of its deploys: a repository whose
//! policy defines `tracker`, a program that writes the variables it was
//! handed to a file for each state, over the installation, the store and
//! the job of [`credentials`](crate::credentials). Needs moon.

use serde_json::{json, Value};
use timber_command::profiles::policy::file::PolicyFile;
use timber_seams::{DriveStore as _, InstallationName, Policy, Revision, SeamError};

use crate::credentials::{World, FILES, NAME, VALUE};
use crate::scratch::{Scratch, MAIN, POLICY_FILE};

const CLI: &str = "\
[[component]]
name = \"cli\"
outputs = [\"cli-linux.tar.gz\", \"cli-darwin.tar.gz\"]
paths = [\"cli/**\"]
prefix = \"v\"

";

const TARGETED: &str = "\
[installations.cli.github]
channel = \"stable\"
runs = { ci = \"github-actions\" }
target.github_release = { credential = \"CLI_RELEASES\", files = [\"cli-linux.tar.gz\"] }
";

const RELEASED: &str = "\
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
    let before = commit(TARGETED);
    let head = commit(RELEASED);
    repo.push();
    repo.git(&["checkout", "-q", "-b", "mirror"]);
    let branch = commit(&format!("{RELEASED}{SECOND}"));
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

/// The checkout stands at a later landing, whose script says another thing and
/// is handed no key: the one of the version's commit tells the tool.
#[test]
fn tells_a_tool_by_the_script_of_the_versions_own_commit() {
    let world = tracked(&format!("TRACKER={TOKEN}\n"));
    let later = format!("env > '{}'\n", world.at.join("later").display());
    world.moves_on("tracker.sh", &later);
    let (code, applied, said) = world.applied("live", &RUN);
    assert_eq!(code, Some(0), "{applied}{said}");
    for state in ["started", "succeeded"] {
        assert!(told(&world, state).is_some(), "not told {state}: {said}");
    }
    assert_eq!(world.read("later"), "", "the later landing's script ran");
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
    let line = "the target's apply ended with exit code 1 (repository/live)";
    assert_eq!(why, &format!("TIMBER_WHY={line}"));
}

/// `tracker` and GitHub told of an installation of each kind of target that
/// is handed a key: a definition of the repository's by `value` and by
/// `path`, and each of timber's own.
const KINDS: &str = "
[integrations.tracker]
deployments = { only = [ONLY] }
credential = \"TRACKER\"

[integrations.github]
deployments = { only = [ONLY] }
credential = \"GITHUB_DEPLOYS\"

[adapters.tracker.tells.deployment]
program = [\"sh\", \"tracker.sh\"]
credentials = \"value\"
credential = \"TRACKER_TOKEN\"

[adapters.filed]
credentials = \"path\"
apply = [[\"sh\", \"deploy.sh\"]]
";

/// Each installation's name, and its target.
const TARGETS: [(&str, &str); 7] = [
    (
        "valued",
        "scripted = { state = \"none\", credentials = { DEPLOY_TOKEN = \"SITE_TOKEN\" } }",
    ),
    (
        "filed",
        "filed = { credentials = { DEPLOY_TOKEN = \"SITE_TOKEN\" } }",
    ),
    (
        "alchemy",
        "alchemy = { stage = \"live\", stack = \"site\", credentials = { CLOUDFLARE_API_TOKEN = \"SITE_TOKEN\" } }",
    ),
    (
        "workers",
        "cloudflare_workers = { archive = \"site\", credentials = { CLOUDFLARE_API_TOKEN = \"SITE_TOKEN\" } }",
    ),
    (
        "cache",
        "nix_cache = { cachix = \"acme\", build = \"packages\", list = \"site\", credentials = { CACHIX_AUTH_TOKEN = \"SITE_TOKEN\" } }",
    ),
    ("release", "github_release = { credential = \"SITE_TOKEN\" }"),
    (
        "dashboards",
        "dash0 = { api = \"https://api.acme.example\", dataset = \"live\", credential = \"SITE_TOKEN\", dashboards = [\"site\"] }",
    ),
];

/// Says the key that it is handed, as text or in a file, on the first line
/// of its standard error, plain and in base64, among a terminal's codes and
/// a carriage return, and fails.
const LEAK: &str = "key=$1
[ ! -r \"$key\" ] || key=$(cat \"$key\")
printf '\\033[31mrefused\\033[0m %s\\r%s\\nand a trace\\n' \"$key\" \"$(printf %s \"$key\" | base64)\" >&2
exit 3
";

/// [`VALUE`] in base64.
const ENCODED: &str = "dG9rXzFmMmUzZA==";

/// The programs of timber's own targets, each saying the key that it is
/// handed, but an install of packages, whose variables are kept, and `tar`, and GitHub's deployments, whose statuses are kept.
const PROGRAMS: [(&str, &str); 5] = [
    (
        "bun",
        "[ \"$1\" != install ] || { env >> 'SCRATCH/installer'; exit 0; }
leak \"$CLOUDFLARE_API_TOKEN\"
",
    ),
    ("tar", "exit 0\n"),
    (
        "sh",
        "[ \"$3\" != nix_cache ] || leak \"$CACHIX_AUTH_TOKEN\"\nexec /bin/sh \"$@\"\n",
    ),
    (
        "dash0",
        "while [ $# -gt 0 ]; do
  [ \"$1\" != --auth-token-file ] || leak \"$2\"
  shift
done
echo '[{\"path\": \"0.yaml\", \"changes\": [{\"op\": \"apply\", \"kind\": \"Dashboard\", \"name\": \"one\", \"originOrId\": \"one\"}]}]'
",
    ),
    (
        "gh",
        "for last; do :; done
case \"$*\" in
*'deployments('*) echo '{\"data\": {\"repository\": {\"deployments\": {\"nodes\": []}}}}' ;;
*/statuses*) { cat \"$last\"; echo; } >> 'SCRATCH/asked' && echo '{\"id\": 1}' ;;
*/deployments*) { cat \"$last\"; echo; } >> 'SCRATCH/asked' && echo '{\"id\": 7}' ;;
*) leak \"$GH_TOKEN\" ;;
esac
",
    ),
];

/// A target of any kind that says its key has `<secret>` in the answer in the place
/// of each form of it. No variable of a tool's program, no request to GitHub and no
/// end in the store holds it either.
#[test]
fn tells_no_word_of_a_target_of_any_kind_that_is_handed_a_key() {
    let names = TARGETS.map(|(name, _)| format!("\"repository/{name}\""));
    let mut tables = KINDS.replace("ONLY", &names.join(", "));
    for (name, target) in TARGETS {
        tables.push_str(&format!(
            "\n[installations.{name}]\nchannel = \"beta\"\n\
             address = \"https://{name}.acme.example\"\ntarget.{target}\n"
        ));
    }
    let deploy = "exec /bin/sh 'SCRATCH/leak.sh' \"$DEPLOY_TOKEN\"\n";
    let files = [
        ("tracker.sh", TELL),
        ("deploy.sh", deploy),
        ("bun.lock", "{}\n"),
    ];
    let world = World::with(Some(FILES), &[], &tables, &files);
    let scratch = world.at.display().to_string();
    world.program("leak.sh", LEAK);
    for (name, text) in PROGRAMS {
        let leak = format!("leak() {{ exec /bin/sh '{scratch}/leak.sh' \"$1\"; }}\n");
        let text = format!("{leak}{}", text.replace("SCRATCH", &scratch));
        world.program(&format!("bin/{name}"), &text);
    }
    let mut wrong = Vec::new();
    for (name, _) in TARGETS {
        let keys = format!("{NAME}={VALUE}\nTRACKER={TOKEN}\nGITHUB_DEPLOYS=ghp_4b5c6d\n");
        world.holds(name, &keys);
        let (code, answered, said) = world.applied(name, &RUN);
        assert_ne!(code, Some(0), "{answered}");
        let answer = answered["error"]["said"].as_str().unwrap_or_default();
        let whole = "\u{1b}[31mrefused\u{1b}[0m <secret>\r<secret>\nand a trace";
        // timber's lines on the folder and on `pass_env` follow a program's words.
        let timbers = answer.strip_prefix(whole);
        assert!(
            timbers.is_some_and(|after| after.is_empty() || after.starts_with('\n')),
            "{name}: {answered}{said}"
        );
        let holds = |text: &str| text.contains(VALUE) || text.contains(ENCODED);
        assert!(!holds(&answered.to_string()), "{name}: {answered}");
        let failed = told(&world, "failed").unwrap_or_else(|| panic!("{name}: not told: {said}"));
        let of = format!("TIMBER_INSTALLATION=repository/{name}");
        assert!(failed.contains(&of), "{name}: {failed:?}");
        let why = failed.iter().find(|line| line.starts_with("TIMBER_WHY="));
        let asked = world.read("asked");
        let last: Value = serde_json::from_str(asked.lines().last().unwrap()).unwrap();
        assert_eq!(last["state"], "failure", "{name}: {asked}");
        let line = format!("the target's apply ended with exit code 3 (repository/{name})");
        if holds(&failed.concat())
            || holds(&asked)
            || why != Some(&format!("TIMBER_WHY={line}"))
            || last["description"] != line
        {
            wrong.push(format!("{name}: {why:?}, {}", last["description"]));
        }
    }
    // Nor does the store, whose ends the cloud and a status show. A program that
    // failed is no refusal, so the store holds none.
    let store = world.store();
    let events = store.apply_events(None).unwrap().events;
    let ends = events.iter().filter(|e| e.name == "v1.ApplyFinished");
    let ends: Vec<String> = ends.map(|end| end.args["answer"].to_string()).collect();
    assert_eq!(ends.len(), TARGETS.len(), "{ends:?}");
    for end in &ends {
        assert!(end.contains("exit code 3"), "{end}");
        assert!(!end.contains(VALUE) && !end.contains(ENCODED), "{end}");
    }
    let refusals = store.refusals();
    assert!(
        matches!(refusals, Err(SeamError::Absent(_))),
        "{refusals:?}"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let installer = world.read("installer");
    assert!(!installer.is_empty(), "no packages were installed");
    assert!(!installer.contains(VALUE), "the installer was handed a key");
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
