//! `timber init actions` as the built binary, over a scratch repository
//! whose landing is its own `main`, under a sealed home: the policy file
//! at the landed head declares a channel pattern and an installation run
//! by `github-actions` whose GitHub release target names its credential,
//! and `[secrets]` with one sign-in. The workflow written is one the
//! shell's actionlint passes, naming the address of the dispatch's
//! installation's place and that sign-in, and giving the GitHub release's credential as the job's own token, which the command
//! says; a second run leaves its bytes; and once the policy lands a second pattern, a run leaves the
//! file naming its line and `--force` writes it again
//! (every-merge-and-each-deploy-runs-one-timber-workflow). The program
//! writes no line of its own into the file.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::scratch::{git, on_path, HOME_ENV, MAIN, POLICY_FILE};

/// Where timber writes the workflow, under the checkout's root.
const WORKFLOW: &str = ".github/workflows/timber.yml";

/// The policy at the first landed head: the pattern `alpha/*` moved by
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
assets = []
";

/// A repository on `main` whose policy is landed, and a host's file naming
/// its own branches as the landing, each under a scratch directory of the
/// test's own.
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
        host.land(POLICY, "chore: the policy");
        let file = host.root.path().join("config/timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "[landing]\nbranch = {}\n").unwrap();
        host
    }

    /// `policy` committed on `main`, which lands it.
    fn land(&self, policy: &str, message: &str) {
        fs::write(self.repo.join(POLICY_FILE), policy).unwrap();
        git(&self.repo, &["add", "--", POLICY_FILE]);
        git(&self.repo, &["commit", "-q", "-m", message]);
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
            "wrote {WORKFLOW}: from the policy at main's landed head"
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
    assert!(printed.contains("is as timber writes it"), "{printed}");
    assert_eq!(fs::read_to_string(host.workflow()).unwrap(), first);

    host.land(
        &format!("{POLICY}\n[channels.\"lts/*\"]\nbranches = \"release/*\"\n"),
        "chore: an lts channel for each release branch",
    );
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
}
