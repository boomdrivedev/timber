//! The policy's move end to end: the built binary, bound by a bindings
//! file, publishes a landed revision of a scratch repository on a plain
//! branch whose builds moon runs, which moves no channel, and then runs
//! `timber follow` as main's CI job runs it after its publish, which moves
//! the given `beta` to the version, signed by the host's key that the
//! policy names among `beta`'s promoters and recorded as asked by `ci`
//! (a-channel-move-is-signed-by-whoever-makes-it,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing). A host
//! whose key the policy lets claim provenance alone publishes the same
//! and moves nothing, refused naming the key and `beta`'s promoters. The
//! binary runs with its home, its configuration and its state in the
//! scratch directory, and none of the `SLUICE_*` or `MOON_*` variables of
//! a gate that may be running these tests. Needs moon, so it is in the
//! tools layer.

use crate::scratch;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use scratch::{git_command, moon_workspace, policy_file, Repo, Scratch, Task};
use serde_json::{json, Value};
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use timber::bindings::{self, For};
use timber::profiles::store::layout::Layout;
use timber_core::{channel, Channel};
use timber_seams::{
    channel_name, Asker, ChannelId, ChannelName, Claim, Digest, Promotion, SeamError, SignerId,
    Store,
};

/// The identity the host signs as.
const LAPTOP: &str = "laptop";

fn beta() -> ChannelId {
    ChannelId::new(None, ChannelName::new("beta"))
}

/// A host and its scratch repository: a plain branch with moon's task, a
/// policy whose `[signers]` names the host's key for the kinds `kinds`
/// gives and whose acceptance requires its provenance, its remote naming
/// `agentplot/follow`, and a home, a configuration directory binding a
/// layout, the branch and the key, and a state directory of its own,
/// which holds the drive's store.
struct Host {
    scratch: Scratch,
    home: PathBuf,
    config: PathBuf,
    state: PathBuf,
}

impl Host {
    fn new(kinds: &str) -> Host {
        let scratch = Scratch::new();
        scratch.named("agentplot/follow");
        let repo = &scratch.repo;
        // The shared history the version's name is claimed in
        // (the-version-is-derived-and-claimed-before-anything-is-packed).
        repo.git(&["config", "branch.main.remote", "origin"]);
        repo.git(&["config", "branch.main.merge", "refs/heads/main"]);

        let home = scratch.path().join("home");
        let config = scratch.path().join("config");
        let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
        let file = home.join(".config/timber/signing");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        key.write_openssh_file(&file, LineEnding::LF).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();

        moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
        policy_file(
            repo,
            &[("site", "web:build")],
            &format!(
                "\n[projections]\nsite = \"file\"\n\n\
                 [signers.{LAPTOP}]\nssh = \"{}\"\nkinds = {kinds}\n\n\
                 [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{LAPTOP}\"] }}]\n",
                key.public_key().to_openssh().unwrap()
            ),
        );

        let bindings = config.join("timber/config.toml");
        fs::create_dir_all(bindings.parent().unwrap()).unwrap();
        fs::write(
            &bindings,
            format!(
                "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
                 [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
                 [signing]\nsigner = \"{LAPTOP}\"\nkey = \"~/.config/timber/signing\"\n"
            ),
        )
        .unwrap();
        let state = scratch.path().join("state");
        Host {
            scratch,
            home,
            config,
            state,
        }
    }

    fn repo(&self) -> &Repo {
        &self.scratch.repo
    }

    fn layout(&self) -> Layout {
        Layout::open(self.home.join(".local/share/timber/layout"))
            .expect("the publish made the layout")
    }

    /// Everything written committed with `message` and pushed: landed on
    /// the plain branch; the commit.
    fn land(&self, message: &str) -> String {
        let revision = self.repo().commit(message);
        self.repo().push();
        revision
    }

    /// The built binary run in the repository with `args` and `--json`:
    /// its exit and the one JSON document it printed.
    fn timber(&self, args: &[&str]) -> (Option<i32>, Value) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
        for (name, _) in std::env::vars_os() {
            let name = name.to_string_lossy().to_string();
            if name.starts_with("SLUICE_") || name.starts_with("MOON_") {
                command.env_remove(&name);
            }
        }
        // git as the scratch repositories are made: none of the host's
        // configuration, a fixed author.
        for (name, value) in git_command().get_envs() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let out = command
            .args(args)
            .arg("--json")
            .current_dir(&self.repo().path)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("XDG_STATE_HOME", &self.state)
            .output()
            .expect("the binary runs");
        let json = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "timber {args:?} printed no JSON document ({e}): {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.code(), json)
    }

    /// The revision landed and published: the version offered and its
    /// index, with nothing in the publish's answer that moves a channel.
    fn published(&self, message: &str) -> (String, Digest) {
        let landed = self.land(message);
        let (code, json) = self.timber(&["publish", &landed]);
        assert_eq!(code, Some(0), "{json}");
        assert_eq!(json["answer"], "ok", "{json}");
        let components = json["value"]["components"].as_array().unwrap();
        assert_eq!(components.len(), 1, "{json}");
        let component = &components[0];
        assert_eq!(component["value"]["published"], "version", "{json}");
        assert!(component.get("gate").is_none(), "{json}");
        (
            component["value"]["version"].as_str().unwrap().to_string(),
            Digest::parse(component["value"]["index"].as_str().unwrap()).unwrap(),
        )
    }

    /// The host's binding for a verify, its keeper the drive `local`'s
    /// store in the host's state directory, as the binary's is.
    fn binding(&self) -> timber::Binding {
        bindings::bind_in(
            &self.config.join("timber/config.toml"),
            Some(&self.home),
            None,
            &self.repo().path,
            For::Verify,
            &timber::profiles::ledger::drive::open::local(),
            &bindings::KeeperPlace {
                state: self.state.join("timber"),
                accounts: None,
                start: std::sync::Arc::new(|| panic!("a test's read started a serving process")),
            },
        )
        .unwrap_or_else(|not| panic!("the host binds: {not}"))
    }

    /// Whether `beta`'s chain holds no promotion.
    fn beta_unmoved(&self) -> bool {
        matches!(
            self.binding().seams.ledger.chain(&beta()),
            Err(SeamError::Absent(_))
        )
    }
}

#[test]
fn a_publish_moves_nothing_and_follow_moves_beta_signed_by_its_promoter() {
    let host = Host::new("[\"provenance\", \"promotion\"]");
    let (version, index) = host.published("feat: the site");
    assert_eq!(version, "0.1.0");
    assert!(host.beta_unmoved(), "the publish moved beta");

    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["answer"], "ok", "{json}");
    assert_eq!(json["value"]["index"], index.as_str(), "{json}");
    let channels = json["value"]["channels"].as_array().unwrap();
    assert_eq!(channels.len(), 1, "{json}");
    assert_eq!(channels[0]["channel"], json!(beta()), "{json}");
    assert_eq!(channels[0]["value"]["after"], "promoted", "{json}");
    assert_eq!(channels[0]["value"]["promoted"], "moved", "{json}");
    assert_eq!(
        channels[0]["value"]["to"]["index"],
        index.as_str(),
        "{json}"
    );

    // beta's chain holds the one move, signed by the host's key as main's
    // CI job, read from the drive's store in the host's state directory.
    let binding = host.binding();
    let Ok(Channel::At { head, chain, .. }) = channel(binding.seams.ledger.as_ref(), &beta())
    else {
        panic!("beta's chain does not read")
    };
    assert_eq!(chain.len(), 1, "beta's chain");
    assert_eq!(head.to.index, index);
    assert_eq!(head.predecessor, None);
    assert_eq!(head.asked_by, SignerId::new(LAPTOP));
    assert_eq!(head.asker, Some(Asker::Ci));

    // The layout's name for beta is at the index, and the promotion on
    // it is the chain's head.
    let layout = host.layout();
    assert_eq!(layout.resolve(&channel_name(&beta())), Ok(index.clone()));
    let promoted: Vec<Promotion> = layout
        .claims_of(&index)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|c| Promotion::of(&c))
        .collect();
    assert_eq!(promoted, [head]);

    // Again: beta is there, and nothing is appended. The binding holds
    // the drive's store, so it goes before the binary runs.
    drop(binding);
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");
    let Ok(Channel::At { chain, .. }) = channel(host.binding().seams.ledger.as_ref(), &beta())
    else {
        panic!("beta's chain does not read")
    };
    assert_eq!(chain.len(), 1, "a second follow appended");
}

#[test]
fn a_host_whose_key_may_claim_provenance_alone_moves_nothing() {
    let host = Host::new("[\"provenance\"]");
    let (version, index) = host.published("feat: the site");

    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(1), "{json}");
    assert_eq!(json["answer"], "ok", "{json}");
    let channels = json["value"]["channels"].as_array().unwrap();
    assert_eq!(channels.len(), 1, "{json}");
    assert_eq!(channels[0]["channel"], json!(beta()), "{json}");
    assert_eq!(channels[0]["answer"], "refused", "{json}");
    assert_eq!(
        channels[0]["refused"]["why"]["not_promoter"],
        json!({ "channel": beta(), "signer": LAPTOP, "promoters": [] }),
        "{json}"
    );
    assert!(host.beta_unmoved(), "beta's chain holds a promotion");
    let promoted = host
        .layout()
        .claims_of(&index)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|c| Promotion::of(&c))
        .count();
    assert_eq!(promoted, 0, "a promotion was attached");
}
