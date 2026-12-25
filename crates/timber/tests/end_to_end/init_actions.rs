//! `timber init actions` as the built binary, over a scratch repository
//! with no commit, whose landing is its own `main`, under a sealed home:
//! the policy file, in the working tree alone, declares a channel pattern
//! and an installation run by `github-actions` whose GitHub release target
//! names its credential, and `[secrets]` with one sign-in. The workflow
//! written is one the shell's actionlint passes, naming the address of the
//! dispatch's installation's place and that sign-in, and giving the GitHub
//! release's credential as the job's own token, which the command
//! says; a second run leaves its bytes; and once both files are committed
//! in one commit and the working tree's policy alone names a second
//! pattern, a run leaves the file naming its line and `--force` writes it
//! again, while `timber policy` names no channel that is not landed
//! (every-merge-and-each-deploy-runs-one-timber-workflow,
//! the-policy-is-read-from-a-landed-revision). The program
//! writes no line of its own into the file.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::scratch::{git, on_path, HOME_ENV, MAIN, POLICY_FILE};

/// Where timber writes the workflow, under the checkout's root.
const WORKFLOW: &str = ".github/workflows/timber.yml";

/// The policy a new repository writes: the pattern `alpha/*` moved by
/// each `bolt/*`, the keys' store and the sign-in that opens it, and
/// `github`, applied by `github-actions`, its release's
/// token the credential `GH_RELEASE`.
const POLICY: &str = "\
[secrets]
store = \"vault://kv/{installation}\"
sign_in = [\"access_token\"]

[channels.\"alpha/*\"]
branches = \"bolt/*\"
prereleases = true

[installations.github]
channel = \"stable\"
runs = { ci = \"github-actions\" }

[installations.github.target.github_release]
credential = \"GH_RELEASE\"
files = []
";

/// A repository on `main` with no commit, whose policy is in its working
/// tree alone, and a host's file naming its own branches as the landing,
/// each under a scratch directory of the test's own.
struct Host {
    root: TempDir,
    repo: PathBuf,
}

impl Host {
    fn new() -> Host {
        let root = TempDir::new().unwrap();
        let repo = root.path().join("repo");
        fs::create_dir_all(repo.join(".config")).unwrap();
        git(&repo, &["init", "-q", "-b", MAIN]);
        let host = Host { root, repo };
        host.write(POLICY);
        let file = host.root.path().join("config/timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "[landing]\nbranch = {}\n").unwrap();
        host
    }

    /// `policy` written in the working tree, committed nowhere.
    fn write(&self, policy: &str) {
        fs::write(self.repo.join(POLICY_FILE), policy).unwrap();
    }

    /// The policy and the workflow committed on `main` in one commit,
    /// which lands both.
    fn land_both(&self) {
        git(&self.repo, &["add", "--", POLICY_FILE, WORKFLOW]);
        git(
            &self.repo,
            &["commit", "-q", "-m", "chore: timber's policy and workflow"],
        );
    }

    /// The built binary run in the repository, its home and its
    /// configuration, state, cache and data folders in the scratch
    /// directory.
    fn timber(&self, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
        command.args(args).current_dir(&self.repo);
        for (name, dir) in HOME_ENV {
            let at = self.root.path().join(dir);
            fs::create_dir_all(&at).unwrap();
            command.env(name, at);
        }
        command
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("the binary runs")
    }

    fn workflow(&self) -> PathBuf {
        self.repo.join(WORKFLOW)
    }
}

/// The exit code and what the run printed, both streams.
fn ran(out: &Output) -> (i32, String) {
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// The shell's actionlint over `path`, passing.
fn actionlint_passes(path: &Path) {
    let out = Command::new(on_path("actionlint"))
        .arg("-no-color")
        .arg(path)
        .output()
        .expect("actionlint runs");
    assert!(
        out.status.success(),
        "actionlint refused {}:\n{}{}\n{}",
        path.display(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
        fs::read_to_string(path).unwrap_or_default()
    );
}

#[test]
fn init_actions_writes_and_keeps_the_workflow() {
    let host = Host::new();

    let (code, printed) = ran(&host.timber(&["init", "actions"]));
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.starts_with(&format!(
            "wrote {WORKFLOW}: from the policy in this checkout\n"
        )),
        "{printed}"
    );
    assert!(
        printed
            .lines()
            .any(|l| l == "  github: GH_RELEASE is the job's own token, which no place holds"),
        "{printed}"
    );
    let first = fs::read_to_string(host.workflow()).unwrap();
    assert!(
        first.starts_with("# Written by `timber init actions` from the policy beside it:\n"),
        "{first}"
    );
    for line in [
        "    branches: [main, 'bolt/**']",
        "      name: ${{ inputs.environment && format('{0}-{1}', inputs.component || 'repository', inputs.environment) || '' }}", // boom: allow environment
        "      SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}",
        "      TIMBER_SIGN_IN_ACCESS_TOKEN: ${{ secrets.TIMBER_SIGN_IN_ACCESS_TOKEN }}",
        "      GH_RELEASE: ${{ github.token }}",
    ] {
        assert!(
            first.lines().any(|l| l == line),
            "{line} is not in\n{first}"
        );
    }
    assert_eq!(
        first.matches("GH_RELEASE").count(),
        1,
        "the GitHub release's credential is named once, as the job's token\n{first}"
    );
    assert!(
        !first.contains("OP_SERVICE_ACCOUNT_TOKEN") && !first.contains("vault"),
        "a provider or its variable is named\n{first}"
    );
    actionlint_passes(&host.workflow());

    let (code, printed) = ran(&host.timber(&["init", "actions"]));
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.starts_with(&format!(
            "{WORKFLOW} is as timber writes it, left as it is: from the policy in this checkout\n"
        )),
        "{printed}"
    );
    assert_eq!(fs::read_to_string(host.workflow()).unwrap(), first);

    host.land_both();
    host.write(&format!(
        "{POLICY}\n[channels.\"lts/*\"]\nbranches = \"release/*\"\n\n\
         [channels.nightly]\nrequire = []\npolicy = \"manual\"\n"
    ));
    let line = first
        .lines()
        .position(|l| l == "    branches: [main, 'bolt/**']")
        .unwrap()
        + 1;
    let (code, printed) = ran(&host.timber(&["init", "actions"]));
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.starts_with(&format!(
            "left {WORKFLOW} as it is: line {line} holds \"    branches: [main, 'bolt/**']\""
        )),
        "{printed}"
    );
    assert_eq!(fs::read_to_string(host.workflow()).unwrap(), first);

    let (code, printed) = ran(&host.timber(&["init", "actions", "--force"]));
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.starts_with(&format!("wrote {WORKFLOW}: from the policy")),
        "{printed}"
    );
    let rewritten = fs::read_to_string(host.workflow()).unwrap();
    assert!(
        rewritten
            .lines()
            .any(|l| l == "    branches: [main, 'bolt/**', 'release/**']"),
        "{rewritten}"
    );
    actionlint_passes(&host.workflow());

    let (code, printed) = ran(&host.timber(&["policy"]));
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.contains("stable"),
        "timber policy names no landed channel: {printed}"
    );
    assert!(
        !printed.contains("nightly") && !printed.contains("lts"),
        "timber policy names a channel the working tree alone declares: {printed}"
    );
}

/// Two components, each with a release of GitHub's that names no
/// credential.
const RELEASES: &str = "\
[[component]]
name = \"cli\"
outputs = []
paths = [\"cli/**\"]
prefix = \"cli-v\"

[[component]]
name = \"web\"
outputs = []
paths = [\"web/**\"]
prefix = \"web-v\"

[integrations.github.releases.cli]
channel = \"stable\"

[integrations.github.releases.web]
channel = \"beta\"
";

/// The job sets its own token once by timber's name for both releases,
/// actionlint passes the file, and `timber check` passes the policy and the
/// workflow beside it.
#[test]
fn init_actions_two_releases_that_name_no_credential() {
    let host = Host::new();
    host.write(RELEASES);
    let (code, printed) = ran(&host.timber(&["init", "actions"]));
    assert_eq!(code, 0, "{printed}");
    for component in ["cli", "web"] {
        let line = printed
            .lines()
            .find(|l| l.contains("TIMBER_GITHUB_TOKEN") && l.contains(component));
        assert!(line.is_some(), "no line for {component}: {printed}");
    }
    let written = fs::read_to_string(host.workflow()).unwrap();
    let set = "      TIMBER_GITHUB_TOKEN: ${{ github.token }}";
    assert_eq!(
        written.lines().filter(|l| *l == set).count(),
        1,
        "{written}"
    );
    assert_eq!(
        written.matches("TIMBER_GITHUB_TOKEN").count(),
        1,
        "{written}"
    );
    actionlint_passes(&host.workflow());

    let (code, printed) = ran(&host.timber(&["check"]));
    assert_eq!(code, 0, "{printed}");
}

/// The working tree's policy file is not well formed: the command exits 3
/// naming the file and the checkout, with the parser's words, and writes
/// nothing, though the policy at the landed head reads well.
#[test]
fn init_actions_a_policy_file_not_well_formed_writes_nothing() {
    let host = Host::new();
    git(&host.repo, &["add", "--", POLICY_FILE]);
    git(
        &host.repo,
        &["commit", "-q", "-m", "chore: timber's policy"],
    );
    let text = "[channels\n";
    host.write(text);
    let (code, printed) = ran(&host.timber(&["init", "actions"]));
    assert_eq!(code, 3, "{printed}");
    assert!(
        printed.contains(&format!("{POLICY_FILE} in the checkout")),
        "{printed}"
    );
    let parser = toml::from_str::<toml::Table>(text).unwrap_err();
    assert!(printed.contains(parser.message()), "{printed}");
    assert!(!host.repo.join(".github").exists());
}
