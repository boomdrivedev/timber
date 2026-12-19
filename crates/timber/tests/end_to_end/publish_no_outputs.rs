//! A repository that declares no outputs publishes on a host with no
//! moon: its one component, the repository, has no output to make, so
//! the publish asks the build nothing, makes no checkout of the revision,
//! and offers the version with its notes (a-publish-runs-no-build-tool).
//! The repository has no policy file and lands on its plain branch, its
//! `origin` named `agentplot/plain` so the drive store keeps its records by
//! that name (timbers-records-are-events-of-its-store-for-each-drive); the
//! built binary runs with a `PATH` of git alone, the one program a
//! publish runs, and a home, a configuration directory and a state
//! directory in the scratch directory. Needs ssh-keygen, so it is in the
//! tools layer.

use crate::scratch;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use scratch::{git_command, ssh_keygen, Scratch};
use serde_json::Value;

/// The identity the publisher signs as.
const PUBLISHER: &str = "publisher";

#[test]
fn a_repository_that_declares_no_outputs_publishes_with_no_moon() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    repo.git(&["config", "branch.main.remote", "origin"]);
    repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
    scratch.named("agentplot/plain");
    repo.write("src/feature.txt", "a feature");
    let landed = repo.commit("feat: a feature");
    repo.push();

    let (home, config, state) = (
        scratch.path().join("home"),
        scratch.path().join("config"),
        scratch.path().join("state"),
    );
    let key = home.join(".config/timber/signing");
    fs::create_dir_all(key.parent().unwrap()).unwrap();
    let out = Command::new(ssh_keygen())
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
    assert!(out.status.success(), "{out:?}");
    fs::set_permissions(&key, fs::Permissions::from_mode(0o600)).unwrap();
    let bindings = config.join("timber/config.toml");
    fs::create_dir_all(bindings.parent().unwrap()).unwrap();
    fs::write(
        &bindings,
        format!(
            "[store]\nlayout = {:?}\n\n\
             [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"{PUBLISHER}\"\nkey = \"~/.config/timber/signing\"\n",
            scratch.path().join("layout").display().to_string()
        ),
    )
    .unwrap();

    let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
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
        .args(["publish", &landed, "--json"])
        .current_dir(&repo.path)
        .env("PATH", scratch.path_of("publisher-path", &["git"]))
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", &config)
        .env("XDG_STATE_HOME", &state)
        .output()
        .expect("the binary runs");
    let published: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "timber publish printed no JSON document ({e}): {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    assert_eq!(out.status.code(), Some(0), "{published}");
    assert_eq!(published["answer"], "ok", "{published}");
    let components = published["value"]["components"].as_array().unwrap();
    assert_eq!(components.len(), 1, "{published}");
    let component = &components[0];
    assert_eq!(component["answer"], "ok", "{published}");
    let version = &component["value"];
    assert!(version["version"].is_string(), "{published}");
    assert!(version["notes"].is_object(), "{published}");
    assert_eq!(version["artifacts"], serde_json::json!([]), "{published}");
    assert!(
        !repo.path.join(".git/timber/builds").exists(),
        "the publish made a checkout of the revision"
    );
}
