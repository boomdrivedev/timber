//! The one host end to end, the built binary bound by a bindings file
//! over a scratch repository on a plain branch whose builds moon runs.
//! Two landings, each followed by one `timber publish`, which moves no
//! channel, and one `timber follow`, as main's CI job runs it after its
//! publish, move nothing: the host's key, `beta`'s promoter, signs in no
//! run of main's workflow, so each move is refused naming the first
//! artifact's build record, and nothing is appended
//! (a-channel-move-is-signed-by-whoever-makes-it, offering-is-never-trusting,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing). Where
//! the policy names two publishers and no promoter, the publish offers
//! the version, `timber follow` is refused naming `beta`'s promoters, and
//! no channel moves. A publish signs its link to its landing, which the
//! layout holds beside the index and verify tells
//! (every-publish-signs-a-link-to-its-landing). The binary runs with its
//! home, its configuration and
//! its state in the scratch directory, and none of the `SLUICE_*` or
//! `MOON_*` variables of a gate that may be running these tests. Needs
//! moon, so it is in the tools layer.

use crate::scratch;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use scratch::{git_command, moon_workspace, policy_file, Repo, Scratch, Task};
use serde_json::Value;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use timber::bindings::{self, For};
use timber::profiles::store::layout::Layout;
use timber_core::{channel, Channel};
use timber_seams::{channel_name, ChannelId, ChannelName, Claim, Digest, Promotion, Store};

/// The identity the one host signs as.
const LAPTOP: &str = "laptop";

fn beta() -> ChannelId {
    ChannelId::new(None, ChannelName::new("beta"))
}

/// The one host: a scratch repository on a plain branch with moon's
/// task, a policy naming the host's key for provenance and promotion and
/// the given `beta` following each publish, its remote naming
/// `agentplot/one-host`, and a home, a configuration directory binding a
/// layout, the branch and the key, and a state directory of its own,
/// which holds the drive's store.
struct OneHost {
    scratch: Scratch,
    home: PathBuf,
    config: PathBuf,
    state: PathBuf,
}

impl OneHost {
    fn new() -> OneHost {
        OneHost::under(|laptop| {
            format!(
                "[signers.{LAPTOP}]\nssh = \"{laptop}\"\nkinds = [\"provenance\", \"promotion\"]\n\n\
                 [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{LAPTOP}\"] }}]\n"
            )
        })
    }

    /// The one host as [`OneHost::new`] makes it, its policy's signers,
    /// audiences and channels the tables `policy` writes given the host
    /// key's public line.
    fn under(policy: impl Fn(&str) -> String) -> OneHost {
        let scratch = Scratch::new();
        scratch.named("agentplot/one-host");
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
                "\n[projections]\nsite = \"file\"\n\n{}",
                policy(&key.public_key().to_openssh().unwrap())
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
        OneHost {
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

    /// `timber <args> --json` by the built binary in the repository: its
    /// exit and the one JSON document it printed.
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

    /// The ledger refs the repository and its remote hold, which no
    /// command writes.
    fn ledger_refs(&self) -> (String, String) {
        let remote = Repo {
            path: self.scratch.remote.clone(),
        };
        (
            self.repo().git(&["for-each-ref", "refs/timber/ledger"]),
            remote.git(&["for-each-ref", "refs/timber/ledger"]),
        )
    }
}

/// The one component's offered version in publish's answer: the version
/// and its index, the answer naming no gate.
fn offered(json: &Value) -> (String, Digest) {
    assert_eq!(json["answer"], "ok", "{json}");
    let components = json["value"]["components"].as_array().unwrap();
    assert_eq!(components.len(), 1, "{json}");
    let component = &components[0];
    assert_eq!(component["answer"], "ok", "{json}");
    assert_eq!(component["value"]["published"], "version", "{json}");
    assert!(component.get("gate").is_none(), "{json}");
    (
        component["value"]["version"].as_str().unwrap().to_string(),
        Digest::parse(component["value"]["index"].as_str().unwrap()).unwrap(),
    )
}

#[test]
fn two_landings_on_the_one_host_each_published_and_followed_move_nothing() {
    let host = OneHost::new();
    for (message, grows, version) in [
        ("feat: the site", "", "0.1.0"),
        ("feat: the site grows", "# it grows\n", "0.2.0"),
    ] {
        if !grows.is_empty() {
            let moon = host.repo().path.join("web/moon.yml");
            let mut text = fs::read_to_string(&moon).unwrap();
            text.push_str(grows);
            fs::write(&moon, text).unwrap();
        }
        let landed = host.land(message);
        let (code, json) = host.timber(&["publish", &landed]);
        assert_eq!(code, Some(0), "{json}");
        let (offered_as, index) = offered(&json);
        assert_eq!(offered_as, version, "{json}");
        let first = json["value"]["components"][0]["value"]["artifacts"][0]["digest"].clone();

        let (code, json) = host.timber(&["follow", version]);
        assert_eq!(code, Some(1), "{json}");
        let channels = json["value"]["channels"].as_array().unwrap();
        assert_eq!(channels.len(), 1, "{json}");
        assert_eq!(
            channels[0]["channel"],
            serde_json::json!({ "component": null, "name": "beta" }),
            "{json}"
        );
        assert_eq!(channels[0]["answer"], "refused", "{json}");
        assert_eq!(
            channels[0]["refused"]["why"]["build_record"],
            serde_json::json!({
                "artifact": first,
                "branch": "main",
                "revision": landed,
                "why": { "no_run": { "signer": LAPTOP } },
            }),
            "{json}"
        );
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
    assert!(
        matches!(
            channel(host.binding().seams.ledger.as_ref(), &beta()),
            Ok(Channel::Empty { .. })
        ),
        "beta's chain holds a promotion"
    );
    assert_eq!(
        host.ledger_refs(),
        (String::new(), String::new()),
        "a ledger ref was written"
    );
    assert!(
        host.layout().resolve(&channel_name(&beta())).is_err(),
        "the layout names beta"
    );
}

// A policy file that names several publishers and no signer that may
// claim a promotion names no promoter of `beta`, so no move of it counts.

#[test]
fn where_the_policy_names_two_publishers_and_no_promoter_follow_moves_nothing() {
    let desk = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
    let desk = desk.public_key().to_openssh().unwrap();
    let host = OneHost::under(|laptop| {
        format!(
            "[signers.{LAPTOP}]\nssh = \"{laptop}\"\nkinds = [\"provenance\"]\n\n\
             [signers.desk]\nssh = \"{desk}\"\nkinds = [\"provenance\"]\n\n\
             [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{LAPTOP}\"] }}]\n"
        )
    });
    let landed = host.land("feat: the site");
    let (code, json) = host.timber(&["publish", &landed]);
    assert_eq!(code, Some(0), "{json}");
    let (version, index) = offered(&json);
    assert_eq!(version, "0.1.0", "{json}");
    let (code, json) = host.timber(&["follow", &version]);
    let channels = json["value"]["channels"].as_array().unwrap();
    assert_eq!(channels.len(), 1, "{json}");
    assert_eq!(channels[0]["answer"], "refused", "{json}");
    assert_eq!(
        channels[0]["refused"]["why"]["not_promoter"],
        serde_json::json!({
            "channel": { "component": null, "name": "beta" },
            "signer": LAPTOP,
            "promoters": [],
        }),
        "{json}"
    );
    assert_eq!(code, Some(1), "{json}");
    let promoted = host
        .layout()
        .claims_of(&index)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|c| Promotion::of(&c))
        .count();
    assert_eq!(promoted, 0, "a promotion was attached");
    assert_eq!(
        host.ledger_refs(),
        (String::new(), String::new()),
        "a ledger ref was written"
    );
    assert!(
        matches!(
            host.binding().seams.ledger.chain(&beta()),
            Err(timber_seams::SeamError::Absent(_))
        ),
        "beta's chain holds a promotion"
    );
}

// Each publish records in the drive's store the policy its landing
// declares (timbers-records-are-events-of-its-store-for-each-drive).

#[test]
fn a_publish_records_the_policy_its_landing_declares() {
    let host = OneHost::under(|laptop| {
        format!(
            "[signers.{LAPTOP}]\nssh = \"{laptop}\"\nkinds = [\"provenance\", \"promotion\"]\n\n\
             [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{LAPTOP}\"] }}]\n\n\
             [installations.site]\nchannel = \"beta\"\nruns = {{ kind = \"timber/apply\" }}\n"
        )
    });
    let landed = host.land("feat: the site");
    let (code, json) = host.timber(&["publish", &landed]);
    assert_eq!(code, Some(0), "{json}");
    let (version, _) = offered(&json);
    assert_eq!(version, "0.1.0", "{json}");
    let policy = &json["value"]["policy"];
    assert_eq!(policy["answer"], "ok", "{json}");
    assert_eq!(policy["value"]["revision"], landed.as_str(), "{json}");
    assert_eq!(policy["value"]["branch"], "main", "{json}");
    assert_eq!(
        policy["value"]["installations"],
        serde_json::json!([{
            "component": "repository",
            "installation": "site",
            "channel": "beta",
            "applied_by": { "kind": "timber/apply" },
        }]),
        "{json}"
    );
    let held = host
        .binding()
        .seams
        .ledger
        .policies()
        .unwrap_or_else(|not| panic!("the drive's store holds no policy: {not}"));
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(
        serde_json::to_value(&held[0]).unwrap(),
        policy["value"],
        "the drive's store holds another policy than the answer names"
    );
}

// Each publish signs a link to its landing, attached beside the index,
// and verify tells it with the index's claims
// (every-publish-signs-a-link-to-its-landing).

#[test]
fn a_publish_signs_its_link_and_the_store_holds_it() {
    let host = OneHost::new();
    let landed = host.land("feat: the site");
    let (code, json) = host.timber(&["publish", &landed]);
    assert_eq!(code, Some(0), "{json}");
    let (version, index) = offered(&json);
    let link = &json["value"]["components"][0]["value"]["link"];
    assert_eq!(link["kind"], "link", "{json}");
    assert_eq!(link["signer"], LAPTOP, "{json}");
    assert_eq!(link["on"], index.as_str(), "{json}");
    let envelope = Digest::parse(link["envelope"].as_str().expect("the link's envelope"))
        .unwrap_or_else(|bad| panic!("the link's envelope is no digest: {bad}"));
    let beside: Vec<Digest> = host
        .layout()
        .claims_of(&index)
        .unwrap()
        .iter()
        .map(timber_seams::Envelope::digest)
        .collect();
    assert!(
        beside.contains(&envelope),
        "the store holds no envelope {envelope} beside the index: {beside:?}"
    );

    let (code, verified) = host.timber(&["verify", &version]);
    assert_eq!(verified["answer"], "ok", "{verified}");
    assert_eq!(code, Some(0), "{verified}");
    let claims = verified["value"]["claims"]
        .as_array()
        .expect("verify's claims");
    let told: Vec<&Value> = claims.iter().filter(|c| c["kind"] == "link").collect();
    assert_eq!(told.len(), 1, "{verified}");
    assert_eq!(told[0]["made_by"], LAPTOP, "{verified}");
    assert_eq!(told[0]["envelope"], envelope.as_str(), "{verified}");
    assert_eq!(told[0]["on"], index.as_str(), "{verified}");
}
