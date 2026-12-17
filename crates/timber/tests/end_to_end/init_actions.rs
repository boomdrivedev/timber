//! `timber init actions` as the built binary, over a scratch repository
//! whose landing is its own `main`, under a sealed home: the policy file
//! at the landed head declares a channel pattern and an installation run
//! by `github-actions` whose GitHub release target names its credential,
//! and the workflow written is one the shell's actionlint passes, left as
//! it is on a second run, and written again by `--force` with the
//! repository's own step kept once the policy lands a change
//! (every-merge-and-each-deploy-runs-one-timber-workflow).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::scratch::{git, on_path, HOME_ENV, MAIN, POLICY_FILE};

/// Where timber writes the workflow, under the checkout's root.
const WORKFLOW: &str = ".github/workflows/timber.yml";

/// The policy at the first landed head: the pattern `alpha/*` moved by
/// each `bolt/*`, and `github`, applied by `github-actions`, its release's
/// token the host's credential `gh-release`.
const POLICY: &str = "\
[channels.\"alpha/*\"]
branches = \"bolt/*\"
prereleases = true

[installations.github]
channel = \"stable\"
runs = { ci = \"github-actions\" }

[installations.github.target.github_release]
credential = \"gh-release\"
assets = []
";

/// One step of the repository's own, its action at a full commit.
const OWN_STEP: &str = "      - uses: 1password/load-secrets-action@8d0f2d5c1b7e4a6f9c3b2a1d0e9f8a7b6c5d4e3f # v2\n        with:\n          export-env: true\n        env:\n          OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}\n          TIMBER_GH_RELEASE: op://ci/gh-release/token\n";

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
        printed.starts_with(&format!("wrote {WORKFLOW}")),
        "{printed}"
    );
    let first = fs::read_to_string(host.workflow()).unwrap();
    assert!(
        first
            .lines()
            .any(|l| l == "    branches: [main, 'bolt/**']"),
        "{first}"
    );
    assert!(
        first.lines().any(|l| l
            == "            ${{ (inputs.environment == 'github') && format('gh-release={0}', env.TIMBER_GH_RELEASE || secrets.TIMBER_GH_RELEASE) || '' }}"), // boom: allow environment
        "{first}"
    );
    actionlint_passes(&host.workflow());

    let (code, printed) = ran(&host.timber(&["init", "actions"]));
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("is as timber writes it"), "{printed}");
    assert_eq!(fs::read_to_string(host.workflow()).unwrap(), first);

    let open = "      # timber: your own step, before timber's action\n";
    fs::write(
        host.workflow(),
        first.replacen(open, &format!("{open}{OWN_STEP}"), 1),
    )
    .unwrap();
    host.land(
        &format!("{POLICY}\n[channels.\"lts/*\"]\nbranches = \"release/*\"\n"),
        "chore: an lts channel for each release branch",
    );
    let (code, printed) = ran(&host.timber(&["init", "actions"]));
    assert_eq!(code, 1, "{printed}");
    let (code, printed) = ran(&host.timber(&["init", "actions", "--force"]));
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.starts_with(&format!("wrote {WORKFLOW}, with the repository's own step")),
        "{printed}"
    );
    let rewritten = fs::read_to_string(host.workflow()).unwrap();
    assert!(
        rewritten
            .lines()
            .any(|l| l == "    branches: [main, 'bolt/**', 'release/**']"),
        "{rewritten}"
    );
    assert!(
        rewritten.contains(&format!(
            "{open}{OWN_STEP}      # timber: end of your own step\n"
        )),
        "{rewritten}"
    );
    actionlint_passes(&host.workflow());
}
