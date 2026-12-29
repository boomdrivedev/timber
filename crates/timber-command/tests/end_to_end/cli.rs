//! The policy command's main path over the policy file read with git, and
//! the built binary naming its revision and its build and printing its usage
//! as text. Each command's
//! answers asked through `run` over the fakes are the unit tests'
//! (`src/commands/command_line.rs`), each refusal of the host's bindings
//! file one case of its table (`src/bindings/wrong/`), and every other
//! command's main path through the built binary its own module's here.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::scratch::{git_command, ssh_keygen, Scratch};
use clap::Parser;
use serde_json::Value;
use tempfile::TempDir;
use timber_command::profiles::policy::file::PolicyFile;
use timber_command::{run, Binding, Cli};
use timber_core::{answer_json, in_force, History, InForceAsk};
use timber_fakes::Fakes;
use timber_seams::{
    Audience, Branch, Ecosystem, OutputName, Report, Required, Revision, Seam, SignerId, Source,
};

/// The store as the host's bindings name it, which the record keeps.
fn store() -> Source {
    Source::new(Seam::Store, "layout /srv/timber/layout")
}

/// The one component of the repository, its one output packed in `eco`.
const POLICY: &str = "outputs = [\"site\"]\n\n[projections]\nsite = \"eco\"\n";

/// The address the scratch repository's `origin` names it by, git
/// reading it from the bare shared history beside it.
const NAMED: &str = "https://example.com/agentplot/site.git";

/// A repository on `main` whose shared history is a bare one beside it,
/// its remote's address naming `agentplot/site`, with the policy and one
/// feature committed, and the fakes bound to publish its head.
struct Host {
    _root: TempDir,
    repo: PathBuf,
    fakes: Fakes,
}

impl Host {
    fn new() -> Host {
        let root = TempDir::new().unwrap();
        git2::Repository::init_opts(
            root.path().join("shared.git"),
            git2::RepositoryInitOptions::new()
                .bare(true)
                .initial_head("main"),
        )
        .unwrap();
        let repo = root.path().join("repo");
        // Made in the test's own process: a clone of the empty shared
        // history on `main`, following it, with the policy and one
        // feature committed by the fixed author.
        let cloned = git2::build::RepoBuilder::new()
            .clone(root.path().join("shared.git").to_str().unwrap(), &repo)
            .unwrap();
        cloned.set_head("refs/heads/main").unwrap();
        cloned.remote_set_url("origin", NAMED).unwrap();
        let mut config = cloned.config().unwrap();
        config
            .set_str(
                &format!("url.{}.insteadOf", root.path().join("shared.git").display()),
                NAMED,
            )
            .unwrap();
        config.set_str("branch.main.remote", "origin").unwrap();
        config
            .set_str("branch.main.merge", "refs/heads/main")
            .unwrap();
        fs::create_dir_all(repo.join(".config")).unwrap();
        fs::write(repo.join(".config/timber.toml"), POLICY).unwrap();
        fs::create_dir_all(repo.join("site")).unwrap();
        fs::write(repo.join("site/index.html"), "<p>hello</p>").unwrap();
        let mut index = cloned.index().unwrap();
        for file in [".config/timber.toml", "site/index.html"] {
            index.add_path(Path::new(file)).unwrap();
        }
        index.write().unwrap();
        let tree = cloned.find_tree(index.write_tree().unwrap()).unwrap();
        let author = git2::Signature::now("A. Uthor", "author@example.com").unwrap();
        let made = cloned
            .commit(
                Some("HEAD"),
                &author,
                &author,
                "feat: the site\n",
                &tree,
                &[],
            )
            .unwrap();
        let fakes = fakes_at(&Revision::new(made.to_string()));
        Host {
            _root: root,
            repo,
            fakes,
        }
    }

    /// Every tracked file's change committed with `message` by the fixed
    /// author, in the test's own process; answers the commit.
    fn commit_all(&self, message: &str) -> Revision {
        let repo = git2::Repository::open(&self.repo).unwrap();
        let mut index = repo.index().unwrap();
        index.update_all(["*"], None).unwrap();
        index.write().unwrap();
        let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let parent = repo.head().unwrap().peel_to_commit().unwrap();
        let author = git2::Signature::now("A. Uthor", "author@example.com").unwrap();
        let message = git2::message_prettify(message, None).unwrap();
        let made = repo
            .commit(Some("HEAD"), &author, &author, &message, &tree, &[&parent])
            .unwrap();
        Revision::new(made.to_string())
    }
}

/// The fakes bound to publish `head`: landed on `main`, its one output
/// built and passing, the host's identity at hand, and acceptance
/// requiring nothing.
fn fakes_at(head: &Revision) -> Fakes {
    let mut fakes = Fakes::new();
    fakes.landing.land(&Branch::new("main"), head);
    fakes.signer.hold(&SignerId::new("host"));
    fakes.projection(&Ecosystem::new("eco"));
    fakes.build.made(
        head,
        &OutputName::new("site"),
        Report {
            build: timber_seams::BuildId::new("site-build"),
            outcome: timber_seams::Outcome::Pass,
            files: vec!["dist/site.tar".into()],
        },
    );
    fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance { claims: vec![] },
    );
    fakes.policy.declares(policy_declared());
    fakes
}

/// What [`POLICY`] declares, as the fake policy answers it: the one
/// component, its output `site` packed in `eco`.
fn policy_declared() -> timber_seams::Declarations {
    let mut one = timber_seams::Declarations::one_component();
    one.components[0].outputs = vec![OutputName::new("site")];
    one.projections.insert(
        timber_seams::ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
        std::collections::BTreeMap::from([(OutputName::new("site"), Ecosystem::new("eco"))]),
    );
    one
}

// Requirement: Policy shows the policy in force

/// `args` asked through `run` over `binding`: the exit code and what it
/// printed.
fn run_over(host: &Host, binding: Binding, args: &[&str]) -> (i32, String) {
    let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
        .expect("the arguments parse");
    let mut out = Vec::new();
    let code = run(&cli, &Ok(binding), &host.repo, &mut out);
    (code, String::from_utf8(out).unwrap())
}

/// The host's fakes with the policy file of its repository in place of
/// the fake policy.
fn over_the_file(host: &Host) -> Binding {
    let mut seams = host.fakes.seams();
    seams.policy = Box::new(PolicyFile::new(&host.repo));
    Binding {
        drive: timber_command::profiles::drive_store::drive::open::local(),
        seams,
        store: store(),
        signer: None,
        trust: Vec::new(),
        upstreams: Default::default(),
        shared: std::sync::Arc::new(timber_fakes::FakeSharedHistory),
        merges: std::sync::Arc::new(timber_fakes::FakeTreeMerge::default()),
    }
}

#[test]
fn policy_through_the_command_line_prints_the_givens_beside_a_line_value_for_value() {
    let host = Host::new();
    fs::write(
        host.repo.join(".config/timber.toml"),
        format!(
            "{POLICY}\n[signers.ci]\nssh = \"ssh-ed25519 CCCC\"\nkinds = [\"provenance\", \"promotion\"]\n\n\
             [signers.verifier]\nssh = \"ssh-ed25519 VVVV\"\nkinds = [\"rebuild\"]\n\n\
             [acceptance]\nrequire = []\n\n\
             [channels.stable]\nrequire = [\n  {{ kind = \"provenance\", signers = [\"ci\"] }},\n  \
             {{ kind = \"rebuild\", signers = [\"verifier\"] }},\n]\n"
        ),
    )
    .unwrap();
    let head = host.commit_all("chore: the policy");
    host.fakes.landing.land(&Branch::new("main"), &head);

    let (code, printed) = run_over(&host, over_the_file(&host), &["policy", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let history = History::open(&host.repo).unwrap();
    let core = in_force(
        &over_the_file(&host).seams,
        &history,
        &InForceAsk {
            branch: Branch::new("main"),
        },
    );
    assert_eq!(printed, answer_json(&core));

    let value = &printed["value"];
    assert_eq!(value["revision"], head.as_str());
    let channels = value["channels"]["value"]["in_force"]
        .as_array()
        .expect("the channels");
    let beta = &channels[0];
    assert_eq!(
        (
            &beta["channel"]["name"],
            &beta["policy"],
            beta.get("promotes_from")
        ),
        (&Value::from("beta"), &Value::from("auto"), None)
    );
    let stable = &channels[1];
    assert_eq!(stable["channel"]["name"], "stable");
    assert_eq!(
        (&stable["policy"], &stable["promotes_from"]),
        (&Value::from("manual"), &Value::from("beta"))
    );
    let policy = &stable["required"]["value"]["channel"];
    assert_eq!(policy["promotes_from"], "beta");
    // A given channel is promoted by every signer the file lets claim a
    // promotion, and its line's claims are its policy's alone.
    assert_eq!(policy["promoted_by"][0]["id"], "ci");
    let claims = &policy["claims"];
    let kinds: Vec<&str> = claims
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["provenance", "rebuild"]);
    assert_eq!(claims[0]["signers"][0]["id"], "ci");
    assert!(claims[0].get("asked_of").is_none(), "{claims}");
    assert_eq!(claims[1]["asked_of"], "built", "{claims}");
    assert_eq!(channels.len(), 2, "{printed}");
}

// Requirement: The binary names its revision and its build

#[test]
fn the_binary_names_its_tree_and_its_build() {
    let out = Command::new(crate::program::timber())
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!(
            "timber tree {}, built by {}\n",
            crate::program::TREE,
            crate::program::BUILT_BY
        )
    );
}

// Requirement: A command line that does not read prints its usage as text

#[test]
fn error_form_usage_is_text_with_json() {
    let out = Command::new(crate::program::timber())
        .args(["status", "--json", "--colour"])
        .output()
        .unwrap();
    let said = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(2), "{said}");
    assert!(out.stdout.is_empty(), "{:?}", out.stdout);
    assert!(said.contains("--colour"), "{said}");
    assert!(said.contains("Usage: timber status"), "{said}");
    assert!(serde_json::from_str::<Value>(&said).is_err(), "{said}");
}

/// The identity the host of the test below publishes as.
const PUBLISHER: &str = "publisher";

/// A signer listed by a key that no signer profile the host binds reads,
/// among those acceptance names at the branch's landed head, which is the
/// version's revision, ends the built binary's verify unreadable, naming
/// the signer and its listing
/// (a-listed-signer-that-cannot-be-read-is-unreadable). The repository
/// lands on its plain branch and declares no outputs, so its version's
/// notes alone carry a claim.
#[test]
fn verify_names_a_listing_that_no_bound_profile_reads() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    repo.git(&["config", "branch.main.remote", "origin"]);
    repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
    scratch.named("agentplot/plain");

    let (home, config, state) = (
        scratch.path().join("home"),
        scratch.path().join("config"),
        scratch.path().join("state"),
    );
    let key = home.join(".config/timber/signing");
    fs::create_dir_all(key.parent().unwrap()).unwrap();
    let made = Command::new(ssh_keygen())
        .args([
            "-q",
            "-t",
            "ed25519",
            "-N",
            "",
            "-C",
            "host@publisher",
            "-f",
        ])
        .arg(&key)
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");
    fs::set_permissions(&key, fs::Permissions::from_mode(0o600)).unwrap();
    let public = fs::read_to_string(key.with_extension("pub")).unwrap();
    fs::create_dir_all(config.join("timber")).unwrap();
    fs::write(
        config.join("timber/config.toml"),
        format!(
            "[store]\nlayout = {:?}\n\n\
             [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"{PUBLISHER}\"\nkey = \"~/.config/timber/signing\"\n",
            scratch.path().join("layout").display().to_string()
        ),
    )
    .unwrap();

    repo.write(
        ".config/timber.toml",
        &format!(
            "[signers.{PUBLISHER}]\nssh = \"{}\"\nkinds = [\"provenance\"]\n\n\
             [signers.x]\nkms = \"hello\"\nkinds = [\"provenance\"]\n\n\
             [acceptance]\nrequire = [{{ kind = \"provenance\", \
             signers = [\"{PUBLISHER}\", \"x\"] }}]\n",
            public.trim()
        ),
    );
    let landed = repo.commit("feat: a feature");
    repo.push();

    let timber = |args: &[&str]| -> (Option<i32>, Value) {
        let mut command = Command::new(crate::program::timber());
        for (name, _) in std::env::vars_os() {
            let name = name.to_string_lossy().to_string();
            if name.starts_with("SLUICE_") || name.starts_with("MOON_") {
                command.env_remove(&name);
            }
        }
        for (name, value) in git_command().get_envs() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let out = command
            .args(args)
            .current_dir(&repo.path)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", &config)
            .env("XDG_STATE_HOME", &state)
            .output()
            .expect("the binary runs");
        let printed = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("timber {args:?} printed no JSON document ({e}): {out:?}"));
        (out.status.code(), printed)
    };
    let (code, published) = timber(&["publish", &landed, "--json"]);
    assert_eq!(code, Some(0), "{published}");
    let version = &published["value"]["components"][0]["value"];
    assert_eq!(version["revision"], landed.as_str(), "{published}");
    let version = version["version"].as_str().expect("a version");

    let (code, verified) = timber(&["verify", version, "--json"]);
    assert_eq!(code, Some(3), "{verified}");
    assert_eq!(verified["error"]["kind"], "unreadable", "{verified}");
    let words = verified.to_string();
    assert!(words.contains("hello"), "{verified}");
    assert!(words.contains("signer x"), "{verified}");
}
