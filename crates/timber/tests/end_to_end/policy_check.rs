//! `timber check` as the built binary, on a host that binds nothing: a
//! scratch repository, an empty `PATH`, no variable but its home's and an
//! empty home, which it leaves empty. It reads the working tree's policy,
//! so an edit not yet committed is what it refuses
//! (a-plugins-check-is-a-program-that-its-project-pins-and-runs).

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::scratch::{git, HOME_ENV, MAIN, POLICY_FILE};

const POLICY: &str = "\
[installations.live]
channel = \"stable\"
runs = { ci = \"github-actions\" }

[installations.live.target.cloudflare_workers]
folder = \"site\"
";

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
    fs::create_dir_all(repo.join(".config")).unwrap();
    fs::create_dir_all(&home).unwrap();
    git(&repo, &["init", "-q", "-b", MAIN]);
    fs::write(repo.join(POLICY_FILE), POLICY).unwrap();
    git(&repo, &["add", "--", POLICY_FILE]);
    git(&repo, &["commit", "-q", "-m", "chore: the policy"]);

    let read = check(&repo, &home);
    let printed = String::from_utf8_lossy(&read.stdout);
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    assert!(printed.contains("live: cloudflare_workers"), "{printed}");

    let broken = POLICY.replace("github-actions", "jenkins");
    fs::write(repo.join(POLICY_FILE), broken).unwrap();
    let refused = check(&repo, &home);
    let printed = String::from_utf8_lossy(&refused.stdout);
    assert_eq!(refused.status.code(), Some(3), "{refused:?}");
    assert!(
        printed.starts_with(".config/timber.toml: [installations.live]"),
        "{printed}"
    );

    let held: Vec<_> = fs::read_dir(&home).unwrap().collect();
    assert!(held.is_empty(), "the home holds {held:?}");
}
