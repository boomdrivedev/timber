//! `timber check` as the built binary, on a host that binds nothing: a
//! scratch repository, an empty `PATH`, no variable but its home's and an
//! empty home, which it leaves empty. It reads the working tree's policy,
//! its `.config/sluice.toml` and its `timber.yml`, so an edit not yet
//! committed is what it refuses
//! (a-plugins-check-is-a-program-that-its-project-pins-and-runs).

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::scratch::{git, HOME_ENV, MAIN, POLICY_FILE};

/// The queue's policy, as sluice reads it.
const SLUICE_FILE: &str = ".config/sluice.toml";

/// A policy that breaks no rule of a release beside [`GATES`]: one output,
/// packed as a file by a task whose verdict the acceptance asks for.
const POLICY: &str = "\
[[component]]
name = \"web\"
outputs = [\"web.tar.gz\"]
paths = [\"site/**\"]
prefix = \"web-v\"
projections = { \"web.tar.gz\" = \"file\" }

[build.outputs.\"web.tar.gz\"]
task = \"web:dist\"

[signers.main]
workflow = \"https://github.com/acme/web/.github/workflows/timber.yml\"
kinds = [\"provenance\", \"promotion\"]

[signers.sluice]
ssh = \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv sluice@laptop\"
kinds = [\"verdict\"]

[acceptance]
require = [
  { kind = \"provenance\", signers = [\"main\"] },
  { kind = \"verdict\", check = \"web:dist\", signers = [\"sluice\"] },
]

[installations.web.live]
channel = \"stable\"
runs = { ci = \"github-actions\" }

[installations.web.live.target.cloudflare_workers]
folder = \"site\"
";

const GATES: &str = "\
[branches.\"bolt/*\"]
required = [\"web:dist\"]

[branches.main]
required = [\"web:dist\"]
";

/// `repo` on `main` with [`POLICY`] and [`GATES`] landed, and the
/// `timber.yml` that `timber init actions` writes from them there.
fn landed(repo: &Path) {
    fs::create_dir_all(repo.join(".config")).unwrap();
    git(repo, &["init", "-q", "-b", MAIN]);
    fs::write(repo.join(POLICY_FILE), POLICY).unwrap();
    fs::write(repo.join(SLUICE_FILE), GATES).unwrap();
    git(repo, &["add", "--", POLICY_FILE, SLUICE_FILE]);
    git(repo, &["commit", "-q", "-m", "chore: the policy"]);

    let host = TempDir::new().unwrap();
    let file = host.path().join("config/timber/config.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "[landing]\nbranch = {}\n").unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
    command.args(["init", "actions"]).current_dir(repo);
    for (name, dir) in HOME_ENV {
        command.env(name, host.path().join(dir));
    }
    let written = command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("the binary runs");
    assert!(written.status.success(), "{written:?}");
}

/// The built binary's `check` in `repo`, every folder of its home under
/// `home`.
fn check(repo: &Path, home: &Path) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
    command.arg("check").current_dir(repo).env_clear();
    for (name, dir) in HOME_ENV {
        command.env(name, home.join(dir));
    }
    command
        .env("HOME", home)
        .env("PATH", "")
        .output()
        .expect("the binary runs")
}

#[test]
fn a_policy_is_read_on_a_host_that_binds_nothing_and_refused_once_it_is_broken() {
    let root = TempDir::new().unwrap();
    let (repo, home) = (root.path().join("repo"), root.path().join("home"));
    fs::create_dir_all(&home).unwrap();
    landed(&repo);

    let read = check(&repo, &home);
    let printed = String::from_utf8_lossy(&read.stdout);
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    assert!(
        printed.contains("live of web: cloudflare_workers"),
        "{printed}"
    );

    let broken = POLICY.replace("github-actions", "jenkins");
    fs::write(repo.join(POLICY_FILE), broken).unwrap();
    let refused = check(&repo, &home);
    let printed = String::from_utf8_lossy(&refused.stdout);
    assert_eq!(refused.status.code(), Some(3), "{refused:?}");
    assert!(
        printed.starts_with(".config/timber.toml: [installations.web.live]"),
        "{printed}"
    );

    let held: Vec<_> = fs::read_dir(&home).unwrap().collect();
    assert!(held.is_empty(), "the home holds {held:?}");
}

#[test]
fn a_gate_that_lacks_an_outputs_task_is_refused_on_a_host_that_binds_nothing() {
    let root = TempDir::new().unwrap();
    let (repo, home) = (root.path().join("repo"), root.path().join("home"));
    fs::create_dir_all(&home).unwrap();
    landed(&repo);
    fs::write(
        repo.join(SLUICE_FILE),
        GATES.replacen("web:dist", "web:check", 1),
    )
    .unwrap();

    let refused = check(&repo, &home);
    let printed = String::from_utf8_lossy(&refused.stdout);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert_eq!(printed.lines().count(), 1, "{printed}");
    assert!(printed.starts_with(".config/sluice.toml: "), "{printed}");
    assert!(printed.contains("web:dist"), "{printed}");

    let held: Vec<_> = fs::read_dir(&home).unwrap().collect();
    assert!(held.is_empty(), "the home holds {held:?}");
}
