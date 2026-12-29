//! A repository that declares no outputs publishes on a host with no
//! moon: its one component, the repository, has no output to make, so
//! the publish asks the build nothing, makes no checkout of the revision,
//! and offers the version with its notes (a-publish-runs-no-build-tool).
//! The repository has no policy file and lands on its plain branch, its
//! `origin` named `agentplot/plain` so the drive store keeps its records by
//! that name (timbers-records-are-events-of-its-store-for-each-drive); the
//! built binary runs with a `PATH` of git and the shell that runs git's ssh, the programs
//! that a publish runs, and a home, a configuration directory and a state
//! directory in the scratch directory. A revision whose policy file holds a key that timber
//! does not know publishes once a later one has mended the file, naming the
//! key (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
//! One whose channel's table cannot be read publishes with the policy
//! reported beside its version
//! (a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
//! Needs ssh-keygen, so it is in the
//! tools layer.

use crate::scratch;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use scratch::{git_command, ssh_keygen, Scratch};
use serde_json::Value;

/// The identity the publisher signs as.
const PUBLISHER: &str = "publisher";

/// A scratch repository, its `origin` named `agentplot/plain`, and a host
/// that publishes from it as [`PUBLISHER`].
struct Host {
    scratch: Scratch,
    /// The programs on its `PATH`: git, and the shell that runs its ssh.
    path: PathBuf,
}

impl Host {
    fn new() -> Host {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        repo.git(&["config", "branch.main.remote", "origin"]);
        repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
        scratch.named("agentplot/plain");
        let path = scratch.path_of("publisher-path", &["git", "sh"]);
        let host = Host { scratch, path };
        let key = host.dir("home").join(".config/timber/signing");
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
        let bindings = host.dir("config").join("timber/config.toml");
        fs::create_dir_all(bindings.parent().unwrap()).unwrap();
        fs::write(
            &bindings,
            format!(
                "[store]\nlayout = {:?}\n\n\
                 [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
                 [signing]\nsigner = \"{PUBLISHER}\"\nkey = \"~/.config/timber/signing\"\n",
                host.dir("layout").display().to_string()
            ),
        )
        .unwrap();
        host
    }

    fn dir(&self, name: &str) -> PathBuf {
        self.scratch.path().join(name)
    }

    /// The built binary with `args` and `--json` in the repository: its
    /// exit code and its document.
    fn timber(&self, args: &[&str]) -> (Option<i32>, Value) {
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
            .arg("--json")
            .current_dir(&self.scratch.repo.path)
            .env("PATH", &self.path)
            .env("HOME", self.dir("home"))
            .env("XDG_CONFIG_HOME", self.dir("config"))
            .env("XDG_STATE_HOME", self.dir("state"))
            .output()
            .expect("the binary runs");
        let printed = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "timber {args:?} printed no JSON document ({e}): {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.code(), printed)
    }
}

#[test]
fn a_repository_that_declares_no_outputs_publishes_with_no_moon() {
    let host = Host::new();
    let repo = &host.scratch.repo;
    repo.write("src/feature.txt", "a feature");
    let landed = repo.commit("feat: a feature");
    repo.push();

    let (code, published) = host.timber(&["publish", &landed]);
    assert_eq!(code, Some(0), "{published}");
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

/// `aprovers` committed in the policy, which `timber check` refuses in the
/// checkout and a publish of that head answers it could not read, for the
/// policy and for the declarations, and exits 3; its mending committed
/// after it: both revisions publish, the older naming the key and the
/// mended one naming none.
#[test]
fn unknown_key_in_an_older_policy_is_named_by_its_publish() {
    let host = Host::new();
    let repo = &host.scratch.repo;
    let words = "[channels.stable] names aprovers, which timber does not know: \
                 write approvers in its place";
    repo.write(
        scratch::POLICY_FILE,
        "[channels.stable]\naprovers = [\"@release\"]\n",
    );
    let (code, checked) = host.timber(&["check"]);
    assert_eq!(code, Some(3), "{checked}");
    assert!(checked.to_string().contains(words), "{checked}");

    let older = repo.commit("feat: a channel");
    repo.push();
    let (code, refused) = host.timber(&["publish", &older]);
    assert_eq!(code, Some(3), "{refused}");
    let what = format!("{} at {older}", scratch::POLICY_FILE);
    let unread = serde_json::json!({"error": {
        "kind": "unreadable",
        "message": format!("the policy (policy file) could not read {what}\n{words}"),
        "next": [],
        "source": {"seam": "policy", "profile": "policy file"},
        "what": what,
        "said": words,
    }});
    assert_eq!(refused["answer"], "ok", "{refused}");
    assert_eq!(
        refused["value"],
        serde_json::json!({"policy": unread, "declarations": unread, "components": []}),
        "{refused}"
    );

    repo.write(
        scratch::POLICY_FILE,
        "[channels.stable]\napprovers = [\"@release\"]\n",
    );
    let mended = repo.commit("fix: the channel's approvers");
    repo.push();
    let (code, published) = host.timber(&["publish", &older]);
    assert_eq!(code, Some(0), "{published}");
    assert_eq!(
        published["value"]["unknown_keys"],
        serde_json::json!([{
            "revision": older,
            "table": "[channels.stable]",
            "key": "aprovers",
            "instead": "approvers",
        }]),
        "{published}"
    );
    let (code, published) = host.timber(&["publish", &mended]);
    assert_eq!(code, Some(0), "{published}");
    assert_eq!(published["value"].get("unknown_keys"), None, "{published}");
}

/// A channel that promotes from one that the policy lacks, which leaves every channel
/// and installation of the file unreadable: the version is published, and the
/// policy is reported beside it.
#[test]
fn a_channels_table_that_cannot_be_read_stops_no_version() {
    let host = Host::new();
    let repo = &host.scratch.repo;
    repo.write(
        scratch::POLICY_FILE,
        "[channels.stable]\npromotes_from = \"nowhere\"\n",
    );
    let landed = repo.commit("feat: a channel");
    repo.push();
    let (code, published) = host.timber(&["publish", &landed]);
    assert_eq!(code, Some(3), "{published}");
    let value = &published["value"];
    let unread = &value["policy"]["error"];
    assert_eq!(unread["kind"], "unreadable", "{published}");
    let said = unread["said"].as_str().unwrap_or_default();
    assert!(said.contains("nowhere"), "{published}");
    assert_eq!(value["components"][0]["answer"], "ok", "{published}");
    assert!(
        value["components"][0]["value"]["version"].is_string(),
        "{published}"
    );
}
