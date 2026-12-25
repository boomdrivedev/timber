//! The Cargo projection's proof as one loop: a publisher's family crates,
//! `fam-a` depending by path on `fam-b`, packed by the Cargo projection
//! at four versions and put in a layout store as a publish writes them,
//! each index but one carrying the promotion a member's move of `beta`
//! attached, signed on the member's device beside a keyless stand-in, and
//! the one carrying only the promotion the promoter's host key signed,
//! made in no run; the consumer's policy requires a promotion by either,
//! and counts each only as each apply counts its move
//! (a-given-layout-admits-what-a-counted-move-reached); the host's one serving process
//! run in the test at an address of the test's own over the test's host
//! state; and a consumer checkout with no lockfile, synced against that
//! process and built by Cargo, which resolves, downloads and writes its
//! lockfile from the process alone; then synced and built again from the lockfile Cargo wrote
//! (the-core-closes-a-layout-through-the-projection-and-the-store,
//! sync-renders-each-ecosystems-own-layout-under-the-policy,
//! a-layout-holds-only-versions-its-policy-satisfies,
//! one-serving-process-answers-a-host,
//! an-address-a-client-records-names-no-host-and-no-owner). cargo runs
//! under a `CARGO_HOME` and `HOME` of the test's own. Needs cargo, so it
//! is in the tools layer.

use crate::keyless::member::{self, Device};
use crate::keyless::StandIn;
use crate::scratch;

use std::cell::RefCell;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use scratch::{sealed_cargo, Repo, Scratch, POLICY_FILE};
use serde_json::Value;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use timber_command::bindings::For;
use timber_command::commands::serve::host::{find_or_start, name, Host};
use timber_command::commands::serve::{serve_on, Started};
use timber_command::commands::sync::{run_on, SyncArgs};
use timber_command::profiles::projection::cargo::{CargoProjection, ECOSYSTEM};
use timber_command::profiles::signer::host_key::HostKey;
use timber_command::profiles::store::layout::Layout;
use timber_core::{paths_hold, RepositoryName};
use timber_seams::{
    artifact_name, Artifact, Asker, BuildId, Cause, ChannelName, Claim, Component, ComponentName,
    Digest, Ecosystem, Envelope, IndexMeta, Manifest, Moved, Output, OutputName, PackAt,
    Projection, Promotion, Refusal, Revision, Satisfied, SeamError, Signer, SignerId, Store,
    Version,
};

/// The publisher's served Cargo address, which its workspace's cargo
/// configuration names `timber`, so every packed crate names its
/// family dependencies at a served Cargo address.
const PUBLISHER: &str = "sparse+http://127.0.0.1:7420/agentplot/family/cargo/";

/// The versions the publisher packs, and the one whose index no counted
/// move of a channel reached: it carries the promoter's host key's move
/// alone.
const VERSIONS: [&str; 4] = ["1.0.0", "1.1.0", "1.2.0", "2.0.0"];
const UNPROMOTED: &str = "1.2.0";

/// The newest version of `1` and of `fam-a` 1.1.0's `fam-b` a counted
/// move of a channel reached.
const HELD: &str = "1.1.0";

/// A signer the consumer's policy file lists for a promotion by a host
/// key, as a laptop that moves a channel with its own key is: a `ci` move
/// it signs is made in no run, so it counts for nothing.
const PROMOTER: &str = "ci";

/// The member whose yes moves a channel, as the consumer's policy file
/// names them, and the member id the stand-in's authority certifies their
/// device as.
const MEMBER: &str = "chuck";
const MEMBER_ID: &str = "mbr_7Q2";

/// Where the consumer commits the stand-in's trusted root.
const ROOT: &str = ".config/timber/roots/acme.json";

/// The family crates, in the order the publisher's component declares
/// their outputs.
const CRATES: [&str; 2] = ["fam-a", "fam-b"];

/// The publisher's workspace manifest, which holds the version its
/// crates inherit.
const WORKSPACE: &str = "[workspace]\n\
resolver = \"2\"\n\
members = [\"crates/*\"]\n\
\n\
[workspace.package]\n\
version = \"0.0.0\" # the tag's, written at publish\n\
edition = \"2021\"\n\
license = \"MIT\"\n";

const FAM_A: &str = "[package]\n\
name = \"fam-a\"\n\
version.workspace = true\n\
edition.workspace = true\n\
license.workspace = true\n\
description = \"a family crate\"\n\
\n\
[dependencies]\n\
fam-b = { path = \"../fam-b\", version = \"0.0.0\", registry = \"timber\" }\n";

const FAM_B: &str = "[package]\n\
name = \"fam-b\"\n\
version.workspace = true\n\
edition.workspace = true\n\
license.workspace = true\n\
description = \"a family crate\"\n";

/// The consumer's manifest, declaring the family crate by its
/// requirement and no lockfile beside it.
const CONSUMER: &str = "[package]\n\
name = \"consumer\"\n\
version = \"0.1.0\"\n\
edition = \"2021\"\n\
\n\
[dependencies]\n\
fam-a = { version = \"1\", registry = \"timber\" }\n";

/// The publisher: its workspace committed in a scratch repository, every
/// crate's packaging task's crate file made, and cargo sealed under a home
/// of the test's own.
struct Publisher {
    scratch: Scratch,
    cargo: PathBuf,
}

impl Publisher {
    fn new() -> Publisher {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        repo.write("Cargo.toml", WORKSPACE);
        repo.write(
            ".cargo/config.toml",
            &format!("[registries.timber]\nindex = \"{PUBLISHER}\"\n"),
        );
        repo.write("crates/fam-a/Cargo.toml", FAM_A);
        repo.write(
            "crates/fam-a/src/lib.rs",
            "pub fn hello() -> &'static str {\n    fam_b::hello()\n}\n",
        );
        repo.write("crates/fam-b/Cargo.toml", FAM_B);
        repo.write(
            "crates/fam-b/src/lib.rs",
            "pub fn hello() -> &'static str {\n    \"hello\"\n}\n",
        );
        repo.commit("feat: the family crates");
        let cargo = sealed_cargo(&scratch.path());
        let publisher = Publisher { scratch, cargo };
        publisher.packaging_task();
        publisher
    }

    fn repo(&self) -> &Repo {
        &self.scratch.repo
    }

    /// The build's packaging task, stood in for: every crate of the
    /// workspace packed by cargo outside the tree.
    fn packaging_task(&self) {
        let ran = Command::new(&self.cargo)
            .current_dir(&self.repo().path)
            .args([
                "package",
                "--workspace",
                "--no-verify",
                "--offline",
                "--exclude-lockfile",
                "--registry",
                "timber",
                "--target-dir",
            ])
            .arg(self.build())
            .output()
            .unwrap();
        assert!(
            ran.status.success(),
            "the packaging task failed: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
    }

    fn build(&self) -> PathBuf {
        self.scratch.path().join("build")
    }

    /// The component `fam`, whose paths hold `crates/`, and both crates'
    /// packaging outputs.
    fn fam(&self) -> (Component, Vec<Output>) {
        let outputs: Vec<Output> = CRATES
            .iter()
            .map(|name| Output {
                name: OutputName::new(*name),
                files: vec![self
                    .build()
                    .join(format!("package/{name}-0.0.0.crate"))
                    .display()
                    .to_string()],
            })
            .collect();
        let component = Component {
            name: ComponentName::new("fam"),
            outputs: outputs.iter().map(|o| o.name.clone()).collect(),
            paths: vec!["crates/".into()],
            prefix: "fam-v".into(),
        };
        (component, outputs)
    }

    /// Each crate of `fam` packed at `version` and put in `layout` as a
    /// publish puts it: its bytes, its artifact, the version's index
    /// naming both, and each crate's `artifact/cargo/<name>@<version>` at
    /// the index; and the promotion of `beta` to it, signed by `mover`,
    /// attached to the index as the move attaches it. The bytes packed,
    /// by crate.
    fn publish(&self, layout: &Layout, mover: &Mover<'_>, version: &str) -> Vec<Vec<u8>> {
        let projection = CargoProjection::new(&self.repo().path, Box::new(layout.clone()))
            .cargo_program(&self.cargo);
        let (component, outputs) = self.fam();
        let holds = paths_hold(&component.paths).unwrap();
        let version = Version::new(version);
        let mut artifacts = Vec::new();
        let mut packed = Vec::new();
        for output in &outputs {
            let crate_ = projection
                .pack(
                    output,
                    &BuildId::new("b7e1"),
                    Some(&PackAt {
                        version: &version,
                        component: &component,
                        outputs: &outputs,
                        holds: &holds,
                    }),
                )
                .unwrap_or_else(|not| panic!("{} at {version}: {not}", output.name));
            let meta = crate_.meta.unwrap();
            let layer = layout.put_bytes(&crate_.bytes).unwrap().digest;
            let digest = layout
                .put_artifact(&Manifest::Artifact {
                    meta: meta.clone(),
                    layers: vec![layer],
                })
                .unwrap()
                .digest;
            artifacts.push(Artifact { digest, meta });
            packed.push(crate_.bytes);
        }
        let index =
            IndexMeta::new(component.name.clone(), version.clone(), artifacts.clone()).unwrap();
        let index = layout.put_artifact(&Manifest::Index(index)).unwrap().digest;
        for artifact in &artifacts {
            let name = artifact_name(&Ecosystem::new(ECOSYSTEM), artifact.meta.name(), &version);
            layout.name(&name, &index, None).unwrap();
        }
        let revision = Revision::new(self.repo().head());
        let by_key = matches!(mover, Mover::HostKey(_));
        let promotion = Promotion {
            channel: ChannelName::new("beta"),
            component: component.name.clone(),
            to: Moved {
                version: version.clone(),
                index: index.clone(),
            },
            from: None,
            predecessor: None,
            asked_by: by_key.then(|| SignerId::new(PROMOTER)),
            asker: Some(if by_key { Asker::Ci } else { Asker::Person }),
            cause: by_key.then(|| Cause::Publish {
                revision: revision.clone(),
                index: index.clone(),
            }),
            policy: Satisfied {
                revision: revision.clone(),
                claims: vec![],
            },
            at: 1_793_000_000,
        };
        let envelope = mover.signs(&promotion.claim(revision));
        layout.attach(&index, &envelope).unwrap();
        packed
    }
}

/// Who signs a version's promotion: the member, as a person's move signed
/// on their device, or the promoter's host key, as a `ci` move made in no
/// run.
enum Mover<'a> {
    Member(&'a MemberDevice),
    HostKey(&'a HostKey),
}

impl Mover<'_> {
    /// `claim` signed as this mover signs it.
    fn signs(&self, claim: &Claim) -> Envelope {
        match self {
            Mover::Member(device) => device.signs(claim),
            Mover::HostKey(key) => key.sign(claim, &SignerId::new(PROMOTER)).unwrap(),
        }
    }
}

/// The member's device beside the stand-in instance whose root the
/// consumer commits, as `promote.rs` holds one.
struct MemberDevice {
    stand_in: StandIn,
    device: RefCell<Device>,
}

impl MemberDevice {
    /// The stand-in instance started, and the member's device made on it.
    fn new() -> MemberDevice {
        let stand_in = StandIn::start();
        let device = RefCell::new(stand_in.device(MEMBER_ID));
        MemberDevice { stand_in, device }
    }

    /// The trusted root's text, as the consumer commits it.
    fn root(&self) -> String {
        String::from_utf8(self.stand_in.root_bytes()).unwrap()
    }

    /// `claim` signed on the device as the member's yes, carried as
    /// timber carries one.
    fn signs(&self, claim: &Claim) -> Envelope {
        let bundle = self
            .stand_in
            .yes(&mut self.device.borrow_mut(), &claim.payload());
        member::envelope(&bundle, MEMBER)
    }
}

/// The promoter's key, made in `dir`, as the host key profile signs with
/// it, and its public half as a policy lists it.
fn promoter_key(dir: &Path) -> (HostKey, String) {
    fs::create_dir_all(dir).unwrap();
    let path = dir.join(PROMOTER);
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    key.write_openssh_file(&path, LineEnding::LF).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let public = key.public_key().to_openssh().unwrap();
    (HostKey::new(SignerId::new(PROMOTER), &path), public)
}

/// The test's host: a state directory, which holds the drive's store, a
/// bindings file binding the layout store and the plain branch landing
/// on `origin`, a home and a data directory, all under `dir`.
fn host_in(dir: &Path, layout: &Path) -> Host {
    let host = Host {
        state: dir.join("state/timber"),
        config: dir.join("config/timber/config.toml"),
        home: Some(dir.join("home")),
        data: Some(dir.join("data")),
    };
    fs::create_dir_all(host.config.parent().unwrap()).unwrap();
    fs::write(
        &host.config,
        format!(
            "[store]\nlayout = {:?}\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n",
            layout.display().to_string()
        ),
    )
    .unwrap();
    host
}

/// A port for one test's process, never the core's: below the range the
/// system hands to connections, and above every port the other tests'
/// processes take. Each test takes one of its own.
fn free() -> SocketAddr {
    use std::sync::atomic::{AtomicU16, Ordering};
    static NEXT: AtomicU16 = AtomicU16::new(0);
    let base = 30_000 + (std::process::id() % 400) as u16 * 2;
    let port = base + NEXT.fetch_add(1, Ordering::SeqCst);
    SocketAddr::from(([127, 0, 0, 1], port))
}

/// `GET` of `path` asked of the process at `address`: the status and the
/// body.
fn get(address: SocketAddr, path: &str) -> (u16, Vec<u8>) {
    let mut stream = TcpStream::connect(address).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answered = Vec::new();
    stream.read_to_end(&mut answered).unwrap();
    let split = answered
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("a head and a body");
    let head = String::from_utf8_lossy(&answered[..split]).to_string();
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .expect("a status");
    (status, answered[split + 4..].to_vec())
}

/// The consumer: a checkout of `agentplot/consumer` with no lockfile,
/// whose landed policy names the stand-in's root `acme`, the member under
/// it and the promoter by its host key, and requires of every version
/// laid out a promotion by either, a move of a channel that reached it;
/// and whose cargo configuration names `timber` at the test's process.
struct Consumer {
    scratch: Scratch,
    cargo: PathBuf,
}

impl Consumer {
    fn new(address: SocketAddr, promoter: &str, root: &str) -> Consumer {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        repo.write("Cargo.toml", CONSUMER);
        repo.write(
            "src/lib.rs",
            "pub fn greeting() -> &'static str {\n    fam_a::hello()\n}\n",
        );
        repo.write(
            ".cargo/config.toml",
            &format!(
                "[registries.timber]\nindex = \"sparse+http://{address}/agentplot/consumer/cargo/\"\n"
            ),
        );
        repo.write(
            POLICY_FILE,
            &format!(
                "[roots.acme]\ntrusted_root = \"{ROOT}\"\n\n\
                 [signers.{MEMBER}]\npasskey = \"{MEMBER_ID}@acme\"\nkinds = [\"promotion\"]\n\n\
                 [signers.{PROMOTER}]\nssh = \"{promoter}\"\nkinds = [\"promotion\"]\n\n\
                 [layout]\nrequire = [{{ kind = \"promotion\", signers = [\"{MEMBER}\", \"{PROMOTER}\"] }}]\n"
            ),
        );
        repo.write(ROOT, root);
        repo.commit("feat: a consumer of the family");
        repo.push();
        // The remote's address names the repository; git reads it from
        // the scratch remote.
        let named = "https://example.com/agentplot/consumer.git";
        repo.git(&["remote", "set-url", "origin", named]);
        repo.git(&[
            "config",
            &format!("url.{}.insteadOf", scratch.remote.display()),
            named,
        ]);
        let cargo = sealed_cargo(&scratch.path());
        Consumer { scratch, cargo }
    }

    fn at(&self) -> &Path {
        &self.scratch.repo.path
    }

    /// `timber sync --json` over `host`'s binding for sync, its serving
    /// process found at `address` and none started: the exit and the
    /// answer.
    fn sync(&self, host: &Host, address: SocketAddr) -> (i32, Value) {
        let args = SyncArgs {
            revision: None,
            branch: "main".into(),
            json: true,
        };
        let mut out = Vec::new();
        let code = run_on(
            &args,
            &host.bind_for(self.at(), For::Sync),
            self.at(),
            &mut out,
            &Ok(host.clone()),
            address,
            || panic!("sync started a process of its own"),
        );
        (code, serde_json::from_slice(&out).unwrap())
    }

    /// `cargo build` with `args` in the checkout, its target outside the
    /// tree.
    fn build(&self, args: &[&str]) {
        let ran = Command::new(&self.cargo)
            .current_dir(self.at())
            .env("CARGO_TARGET_DIR", self.scratch.path().join("target"))
            .arg("build")
            .args(args)
            .output()
            .unwrap();
        assert!(
            ran.status.success(),
            "cargo build {args:?} failed: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
    }

    fn lockfile(&self) -> String {
        fs::read_to_string(self.at().join("Cargo.lock")).unwrap()
    }
}

/// The Cargo layout's answer in sync's `answer`, rendered now.
fn refreshed(answer: &Value) -> &Value {
    let layout = answer["value"]["layouts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["ecosystem"] == ECOSYSTEM)
        .unwrap_or_else(|| panic!("no layout of cargo: {answer}"));
    assert_eq!(layout["answer"], "ok", "{layout}");
    &layout["value"]["refreshed"]
}

/// The refusal `answer` gives, as the answer a person reads.
fn refusal(answer: &Value) -> SeamError {
    assert_eq!(answer["error"]["kind"], "refused", "{answer}");
    SeamError::Refused(serde_json::from_value::<Refusal>(answer["error"].clone()).unwrap())
}

/// The versions the index file at `path` lists, as Cargo reads its lines.
fn listed(address: SocketAddr, path: &str) -> Vec<String> {
    let (status, body) = get(address, &format!("/agentplot/consumer/cargo/{path}"));
    let body = String::from_utf8(body).unwrap();
    assert_eq!(status, 200, "{body}");
    body.lines()
        .map(|line| {
            let line: Value = serde_json::from_str(line).unwrap();
            line["vers"].as_str().unwrap().to_string()
        })
        .collect()
}

/// The `[[package]]` tables of `lockfile`, by name.
fn packages(lockfile: &str) -> Vec<toml::Table> {
    let lock: toml::Table = toml::from_str(lockfile).unwrap();
    lock["package"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_table().unwrap().clone())
        .collect()
}

fn checksum(bytes: &[u8]) -> String {
    Digest::of(bytes)
        .as_str()
        .strip_prefix("sha256:")
        .unwrap()
        .to_string()
}

#[test]
fn a_consumer_with_no_lockfile_builds_from_the_hosts_process_holding_the_newest_crates_a_move_reached(
) {
    let publisher = Publisher::new();
    let dir = publisher.scratch.path();
    let layout_at = dir.join("layout");
    let layout = Layout::create(&layout_at).unwrap();
    let (promoter, promoter_public) = promoter_key(&dir.join("keys"));
    let device = MemberDevice::new();
    let mut packed = Vec::new();
    for version in VERSIONS {
        let mover = if version == UNPROMOTED {
            Mover::HostKey(&promoter)
        } else {
            Mover::Member(&device)
        };
        packed.push(publisher.publish(&layout, &mover, version));
    }
    let held = &packed[VERSIONS.iter().position(|v| *v == HELD).unwrap()];

    let host = host_in(&dir.join("host"), &layout_at);
    let address = free();
    let process = host.clone();
    thread::spawn(move || {
        serve_on(
            address,
            &process,
            Duration::from_secs(60),
            &Started::default(),
        )
    });
    find_or_start(address, || Ok(())).expect("the test's process answers");

    let consumer = Consumer::new(address, &promoter_public, &device.root());
    let repository = RepositoryName {
        owner: "agentplot".into(),
        name: "consumer".into(),
    };
    name(
        &host,
        &repository,
        consumer.at(),
        &timber_command::profiles::drive_store::drive::open::local(),
    )
    .unwrap();
    assert!(!consumer.at().join("Cargo.lock").exists());

    // The ranges: fam-a's from the manifest, and fam-b's from fam-a
    // 1.1.0, each held at 1.1.0, which the member moved, with 1.2.0,
    // which the host key moved alone, refused.
    let (code, answer) = consumer.sync(&host, address);
    assert_eq!(code, 0, "{answer:#}");
    assert_eq!(answer["serving"]["answer"], "ok", "{answer:#}");
    let layout_answer = refreshed(&answer);
    assert_eq!(
        layout_answer["pins"],
        serde_json::json!([]),
        "{layout_answer:#}"
    );
    let ranges: Vec<(Value, Value, Value, Value)> = layout_answer["ranges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["name"].clone(),
                r["range"].clone(),
                r["by"].clone(),
                r["value"].clone(),
            )
        })
        .collect();
    assert_eq!(
        ranges,
        [
            ("fam-a".into(), "1".into(), Value::Null, HELD.into()),
            (
                "fam-b".into(),
                HELD.into(),
                serde_json::json!({ "name": "fam-a", "version": HELD }),
                HELD.into()
            ),
        ],
        "{layout_answer:#}"
    );
    let asked = layout_answer["asked"].as_array().unwrap();
    let refused: Vec<(&str, &str)> = asked
        .iter()
        .filter(|a| a["error"]["kind"] == "refused")
        .map(|a| (a["name"].as_str().unwrap(), a["version"].as_str().unwrap()))
        .collect();
    assert_eq!(
        refused,
        [("fam-a", UNPROMOTED), ("fam-b", UNPROMOTED)],
        "{layout_answer:#}"
    );
    let wanting: Vec<SeamError> = asked
        .iter()
        .filter(|a| a["error"]["kind"] == "refused")
        .map(refusal)
        .collect();
    for not in &wanting {
        let said = not.to_string();
        assert!(
            said.contains("wants a claim of promotion")
                && said.contains(&format!("signers checked: {MEMBER}, {PROMOTER}")),
            "the refusal names no claim found wanting: {said}"
        );
        assert!(
            said.contains(&format!("{PROMOTER}'s move was made in no run")),
            "the refusal does not name the host key's move as made in no run: {said}"
        );
    }

    // What the process serves: the configuration's downloads under the
    // test's own address, each index file listing 1.1.0 alone, and the
    // refused crate's download its refusal in the same words.
    let (status, config) = get(address, "/agentplot/consumer/cargo/config.json");
    assert_eq!(status, 200);
    let config: Value = serde_json::from_slice(&config).unwrap();
    assert_eq!(
        config["dl"],
        format!("http://{address}/agentplot/consumer/cargo/crates/{{crate}}/{{version}}/download")
    );
    assert_eq!(listed(address, "fa/m-/fam-a"), [HELD]);
    assert_eq!(listed(address, "fa/m-/fam-b"), [HELD]);
    let (status, body) = get(
        address,
        &format!("/agentplot/consumer/cargo/crates/fam-a/{UNPROMOTED}/download"),
    );
    let body = String::from_utf8(body).unwrap();
    assert_eq!(status, 403, "{body}");
    assert_eq!(body, format!("{}\n", wanting[0]));

    // Cargo resolves, downloads and writes the lockfile from the process.
    consumer.build(&[]);
    let lockfile = consumer.lockfile();
    let source = format!("sparse+http://{address}/agentplot/consumer/cargo/");
    let mut family: Vec<(String, String, String, String)> = packages(&lockfile)
        .into_iter()
        .filter(|p| p["name"].as_str() != Some("consumer"))
        .map(|p| {
            let field = |key: &str| {
                p.get(key)
                    .and_then(|v| v.as_str())
                    .unwrap_or_else(|| panic!("{key} missing from {p}"))
                    .to_string()
            };
            (
                field("name"),
                field("version"),
                field("source"),
                field("checksum"),
            )
        })
        .collect();
    family.sort();
    assert_eq!(
        family,
        CRATES
            .iter()
            .zip(held)
            .map(|(name, bytes)| (
                name.to_string(),
                HELD.to_string(),
                source.clone(),
                checksum(bytes)
            ))
            .collect::<Vec<_>>(),
        "{lockfile}"
    );
    assert!(!lockfile.contains("path"), "{lockfile}");

    // Synced again, both are pins held; built locked, the lockfile is as
    // Cargo wrote it.
    let (code, answer) = consumer.sync(&host, address);
    assert_eq!(code, 0, "{answer:#}");
    let layout_answer = refreshed(&answer);
    let pins: Vec<(&str, &str, &str)> = layout_answer["pins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str().unwrap(),
                p["version"].as_str().unwrap(),
                p["answer"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        pins,
        [("fam-a", HELD, "ok"), ("fam-b", HELD, "ok")],
        "{layout_answer:#}"
    );
    consumer.build(&["--locked"]);
    assert_eq!(consumer.lockfile(), lockfile);
}

// Requirement: Cargo builds crates.io's crates through the host's serving
// process (timber-reads-public-packages-through-a-pull-through-cache)

/// A public crate the consumer's lockfile pins at crates.io, under a
/// name crates.io holds none of, so no build reads it from anywhere but
/// the host's serving process.
const PUBLIC: &str = "timber-pull-through-probe";
const PUBLIC_VERSION: &str = "0.1.0";

/// The host's own signer, which signs each fetch.
const BOX: &str = "box";

/// The public crate packed by cargo in a directory of its own under
/// `dir`, as crates.io would serve it: its bytes.
fn public_crate(dir: &Path, cargo: &Path) -> Vec<u8> {
    let at = dir.join("public");
    fs::create_dir_all(at.join("src")).unwrap();
    fs::write(
        at.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{PUBLIC}\"\nversion = \"{PUBLIC_VERSION}\"\nedition = \"2021\"\n\
             license = \"MIT\"\ndescription = \"a public crate\"\n\n[workspace]\n"
        ),
    )
    .unwrap();
    fs::write(
        at.join("src/lib.rs"),
        "pub fn probe() -> &'static str {\n    \"probe\"\n}\n",
    )
    .unwrap();
    let target = dir.join("public-target");
    let ran = Command::new(cargo)
        .current_dir(&at)
        .args([
            "package",
            "--no-verify",
            "--offline",
            "--allow-dirty",
            "--exclude-lockfile",
            "--target-dir",
        ])
        .arg(&target)
        .output()
        .unwrap();
    assert!(
        ran.status.success(),
        "cargo package of the public crate failed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    fs::read(target.join(format!("package/{PUBLIC}-{PUBLIC_VERSION}.crate"))).unwrap()
}

/// A host as [`host_in`] makes one, its file naming `[signing]` for
/// [`BOX`] by a host key made under `dir`, its public half beside it, and
/// `[cache.cargo]` at `upstream`.
fn fetching_host_in(dir: &Path, layout: &Path, upstream: &str) -> Host {
    let host = host_in(dir, layout);
    let keys = dir.join("keys");
    fs::create_dir_all(&keys).unwrap();
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let path = keys.join("signing");
    key.write_openssh_file(&path, LineEnding::LF).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(
        keys.join("signing.pub"),
        format!("{} {BOX}@host\n", key.public_key().to_openssh().unwrap()),
    )
    .unwrap();
    let mut file = fs::read_to_string(&host.config).unwrap();
    file.push_str(&format!(
        "\n[signing]\nsigner = \"{BOX}\"\nkey = {:?}\n\n[cache.cargo]\nupstream = {upstream:?}\n",
        path.display().to_string()
    ));
    fs::write(&host.config, file).unwrap();
    host
}

#[test]
fn cargo_builds_a_crates_io_crate_through_the_pull_through_cache() {
    let scratch = Scratch::new();
    let dir = scratch.path();
    let cargo = sealed_cargo(&dir);
    let layout_at = dir.join("layout");
    Layout::create(&layout_at).unwrap();

    // A sparse upstream on the loopback serving the public crate, which
    // the test packs.
    let bytes = public_crate(&dir, &cargo);
    let cksum = checksum(&bytes);
    let upstream = crate::upstream::Served::start();
    let origin = upstream.address().to_string();
    upstream.serve(
        "/index/config.json",
        serde_json::to_vec(&serde_json::json!({ "dl": format!("{origin}/api/v1/crates") }))
            .unwrap(),
    );
    upstream.serve(
        "/index/ti/mb/timber-pull-through-probe",
        serde_json::json!({
            "name": PUBLIC, "vers": PUBLIC_VERSION, "deps": [], "cksum": cksum,
            "features": {}, "yanked": false,
        })
        .to_string(),
    );
    let download = format!("/api/v1/crates/{PUBLIC}/{PUBLIC_VERSION}/download");
    upstream.serve(&download, bytes.clone());

    let host = fetching_host_in(
        &dir.join("host"),
        &layout_at,
        &format!("sparse+{origin}/index/"),
    );
    let address = free();
    let process = host.clone();
    thread::spawn(move || {
        serve_on(
            address,
            &process,
            Duration::from_secs(60),
            &Started::default(),
        )
    });
    find_or_start(address, || Ok(())).expect("the test's process answers");

    // The consumer: its cargo configuration naming the registry timber and
    // replacing crates-io with a source at the same served address, its
    // Cargo.lock pinning the public crate at crates.io, and no policy
    // file, so the crate is judged under the given for upstream packages.
    let consumer = Scratch::new();
    let repo = &consumer.repo;
    repo.write(
        "Cargo.toml",
        &format!(
            "[package]\nname = \"consumer\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [dependencies]\n{PUBLIC} = \"{PUBLIC_VERSION}\"\n"
        ),
    );
    repo.write(
        "src/lib.rs",
        "pub fn probed() -> &'static str {\n    timber_pull_through_probe::probe()\n}\n",
    );
    let served = format!("sparse+http://{address}/agentplot/consumer/cargo/");
    repo.write(
        ".cargo/config.toml",
        &format!(
            "[registries.timber]\nindex = \"{served}\"\n\n\
             [source.crates-io]\nreplace-with = \"timber-public\"\n\n\
             [source.timber-public]\nregistry = \"{served}\"\n"
        ),
    );
    let lock = format!(
        "# This file is automatically @generated by Cargo.\n\
         # It is not intended for manual editing.\n\
         version = 4\n\n\
         [[package]]\nname = \"consumer\"\nversion = \"0.1.0\"\ndependencies = [\n \"{PUBLIC}\",\n]\n\n\
         [[package]]\nname = \"{PUBLIC}\"\nversion = \"{PUBLIC_VERSION}\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"{cksum}\"\n"
    );
    repo.write("Cargo.lock", &lock);
    repo.write(".gitignore", "target/\n");
    repo.commit("feat: a consumer of a crates.io crate");
    repo.push();
    let named = "https://example.com/agentplot/consumer.git";
    repo.git(&["remote", "set-url", "origin", named]);
    repo.git(&[
        "config",
        &format!("url.{}.insteadOf", consumer.remote.display()),
        named,
    ]);
    let at = repo.path.clone();
    name(
        &host,
        &RepositoryName {
            owner: "agentplot".into(),
            name: "consumer".into(),
        },
        &at,
        &timber_command::profiles::drive_store::drive::open::local(),
    )
    .unwrap();

    let args = SyncArgs {
        revision: None,
        branch: "main".into(),
        json: true,
    };
    let mut out = Vec::new();
    let code = run_on(
        &args,
        &host.bind_for(&at, For::Sync),
        &at,
        &mut out,
        &Ok(host.clone()),
        address,
        || panic!("sync started a process of its own"),
    );
    let answer: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(code, 0, "{answer:#}");
    let pins = &refreshed(&answer)["pins"];
    assert_eq!(pins[0]["name"], PUBLIC, "{answer:#}");
    assert_eq!(pins[0]["answer"], "ok", "{answer:#}");
    assert_eq!(
        pins[0]["fetched"],
        format!("sparse+{origin}/index/"),
        "{answer:#}"
    );
    let asked = upstream.asked();

    // cargo build --locked, crates.io replaced by the served address and no
    // other registry reachable, builds from the host's serving process,
    // the Cargo.lock as it was, the crate's source still crates.io's with
    // its checksum.
    let ran = Command::new(&cargo)
        .current_dir(&at)
        .env("CARGO_TARGET_DIR", consumer.path().join("target"))
        .args(["build", "--locked"])
        .output()
        .unwrap();
    assert!(
        ran.status.success(),
        "cargo build --locked failed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(fs::read_to_string(at.join("Cargo.lock")).unwrap(), lock);
    assert_eq!(
        upstream.asked(),
        asked,
        "cargo's build asked the upstream past the host's serving process"
    );
}
