//! Status's and rebuild's main paths in two checkouts on one drive with
//! one answer: a checkout that never published answers status as the one
//! that promoted, on the command line and on its page alike, writing
//! nothing; and the drive's store deleted, the record rebuilt and each
//! chain brought back by its next move; over real profiles: a bare
//! remote, its address naming `agentplot/site`; machine A, a clone bound
//! by a file of its own to a plain branch landing, an OCI layout and a
//! host key, which signs each version's provenance, and which asks each
//! person's move through `timber_command::run`, `chuck`, the owner of the
//! host's own trust domain, signing the answered statement with a
//! plain key in the test and `timber promote --signed` recording it,
//! the repository pinning that domain, whose ledger holds the host key as
//! machine A's, so each move counts for good with its record and is
//! attached in the layout, where a deleted store's chain is read back from
//! (a-release-moves-only-on-a-yes-that-counts-for-good); and machine B, a second clone on a host with
//! no bindings file, bound to the givens
//! (a-host-with-no-bindings-file-is-bound-to-the-givens); both keeping
//! their records in the one drive's store of a state directory between
//! them (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
//! The landing read as last fetched is the landing group's and the
//! branch landing's copy's, and each installation's line the core's and
//! the command line's unit tests'. Runs git, so it is in the binary tier.

use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::person::{host_ledger, Person};
use crate::scratch;
use crate::scratch::{free, Repo, Scratch, MAIN, POLICY_FILE};
use clap::Parser;
use serde_json::Value;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use timber_command::bindings::{self, For};
use timber_command::commands::serve::host::{find_or_start, name, Host};
use timber_command::commands::serve::page::escape;
use timber_command::commands::serve::{serve_with, Started};
use timber_command::profiles::store::layout::Layout;
use timber_command::{run, Binding, Cli};
use timber_core::{History, RepositoryName};
use timber_seams::domain::KeyLine;
use timber_seams::{
    channel_name, ChannelId, ChannelName, Claim, ClaimKind, ComponentName, Digest, IndexMeta,
    Manifest, Name, Revision, SeamResult, SignerId, Store as _, Version,
};

/// The identity machine A signs as: a host key at the desk.
const DESK: &str = "desk";

/// `args` asked through `timber_command::run` in the repository at `at` over
/// `binding`: the exit and what it printed.
fn ask(binding: &SeamResult<Binding>, at: &Path, args: &[&str]) -> (i32, String) {
    let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
        .expect("the arguments parse");
    let mut out = Vec::new();
    let code = run(&cli, binding, at, &mut out);
    (code, String::from_utf8(out).unwrap())
}

/// `timber status --json` in the repository at `at` over `binding`.
fn status(binding: &SeamResult<Binding>, at: &Path) -> Value {
    let (code, printed) = ask(binding, at, &["status", "--json"]);
    assert_eq!(code, 0, "{printed}");
    serde_json::from_str(&printed).unwrap()
}

/// `value` with the moment asked set to 0.
fn unasked(mut value: Value) -> Value {
    value["value"]["asked_at"] = Value::from(0);
    value
}

/// The channel named `name` in status's answer `value`.
fn channel<'a>(value: &'a Value, name: &str) -> &'a Value {
    value["value"]["channels"]["value"]["channels"]
        .as_array()
        .unwrap_or_else(|| panic!("no channels answered: {value}"))
        .iter()
        .find(|c| c["channel"]["name"] == name)
        .unwrap_or_else(|| panic!("no channel {name}: {value}"))
}

/// Every file under `dir`, with git's directory left out where `git` is
/// false.
fn files(dir: &Path, git: bool) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    if !dir.exists() {
        return all;
    }
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(at) = dirs.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if git || path.file_name().is_none_or(|n| n != ".git") {
                    dirs.push(path);
                }
            } else {
                all.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    all.sort();
    all
}

/// The scratch remote; machine A, which put two versions of the one
/// component in its layout, each index carrying the desk's provenance,
/// and moved `rc`, which moves by a promotion alone, to the first, then
/// the second, each a person's move `chuck` signed, `beta` and `stable`
/// left empty; and machine B, a clone of the remote with no bindings file
/// and an empty home; the state directory whose drive's store both keep
/// their records in; and `chuck`, the owner of its ledger's domain.
struct Two {
    scratch: Scratch,
    person: Person,
    a: Repo,
    a_binding: PathBuf,
    a_home: PathBuf,
    b: Repo,
    b_home: PathBuf,
    nowhere: PathBuf,
    state: PathBuf,
}

impl Two {
    /// The desk's key the policy's for provenance and promotion and a
    /// machine's in the host's own domain, `chuck` a
    /// member of the host's own domain that may claim a promotion, and
    /// each channel requiring the desk's provenance.
    fn new() -> Two {
        let scratch = Scratch::new();
        scratch.named("agentplot/site");
        let state = scratch.path().join("state");
        let person = Person::owning(&host_ledger(&state), 1);
        let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
        let desk = KeyLine::new(key.public_key().to_openssh().unwrap());
        person.adds_machine(&host_ledger(&state), DESK, &desk);
        let a = scratch.repo.clone();
        a.write(
            POLICY_FILE,
            &format!(
                "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n\
                 {}[signers.{DESK}]\nssh = \"{}\"\nkinds = [\"provenance\", \"promotion\"]\n\n\
                 [channels.beta]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n\n\
                 [channels.stable]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n\n\
                 [channels.rc]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n\n",
                person.listed("chuck"),
                key.public_key().to_openssh().unwrap()
            ),
        );
        a.write("site/index.html", "<p>hello</p>");
        let first = Revision::new(a.commit("feat: the site"));
        a.write("site/index.html", "<p>hello again</p>");
        let second = Revision::new(a.commit("feat: the site grows"));
        a.git(&["tag", "v0.1.0", first.as_str()]);
        a.git(&["tag", "v0.2.0", second.as_str()]);
        a.git(&["push", "-q", "origin", MAIN, "v0.1.0", "v0.2.0"]);

        let dir = scratch.path().join("a");
        let a_home = dir.join("home");
        let layout = dir.join("layout");
        Layout::create(&layout).unwrap();
        let signing = a_home.join(".config/timber/signing");
        fs::create_dir_all(signing.parent().unwrap()).unwrap();
        key.write_openssh_file(&signing, LineEnding::LF).unwrap();
        fs::set_permissions(&signing, fs::Permissions::from_mode(0o600)).unwrap();
        let a_binding = bindings::path(Some(dir.join("config").as_os_str()), None).unwrap();
        fs::create_dir_all(a_binding.parent().unwrap()).unwrap();
        fs::write(
            &a_binding,
            format!(
                "[store]\nlayout = {:?}\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n\n\
                 [signing]\nsigner = \"{DESK}\"\nkey = \"~/.config/timber/signing\"\n",
                layout.display().to_string()
            ),
        )
        .unwrap();
        let b = scratch.clone_as("b");
        scratch::named_origin(&b, &scratch.remote, "agentplot/site");
        let two = Two {
            person,
            b,
            b_home: scratch.path().join("b-host/home"),
            nowhere: scratch.path().join("b-host/config/timber/config.toml"),
            state,
            scratch,
            a,
            a_binding,
            a_home,
        };
        fs::create_dir_all(&two.b_home).unwrap();

        let binding = two.bind_a(For::Publish).expect("machine A binds to sign");
        for (version, revision) in [("0.1.0", &first), ("0.2.0", &second)] {
            let meta = IndexMeta::new(
                ComponentName::new("repository"),
                Version::new(version),
                vec![],
            )
            .unwrap();
            let store = &binding.seams.store;
            let index = store.put_artifact(&Manifest::Index(meta)).unwrap().digest;
            store
                .name(&Name::new(format!("v{version}")), &index, None)
                .unwrap();
            let provenance = Claim {
                subject: index.clone(),
                kind: ClaimKind::Provenance,
                revision: revision.clone(),
                build: None,
                body: serde_json::json!({
                 "buildDefinition": { "buildType": "https://example.com/build/v1", "resolvedDependencies": [timber_seams::catalogue::source(revision)] },
                 "version": version,
                }),
            };
            let envelope = binding.seams.signers[0]
                .sign(&provenance, &SignerId::new(DESK))
                .expect("the desk's key signs");
            store.attach(&index, &envelope).unwrap();
        }
        drop(binding);
        for args in [
            &["promote", "0.1.0", "--to", "rc"][..],
            &["promote", "0.2.0", "--to", "rc", "--from", "0.1.0"][..],
        ] {
            let (code, printed) = two.moves(args);
            assert_eq!(code, 0, "{args:?}: {printed}");
            assert!(printed.contains("it counts for good"), "{printed}");
        }
        two
    }

    /// The person's move `args` asks on machine A, signed with `chuck`'s
    /// key in the test, and recorded with `timber promote --signed`:
    /// the record's exit and what it printed.
    fn moves(&self, args: &[&str]) -> (i32, String) {
        let binding = self.bind_a(For::Promote);
        let asked: Vec<&str> = args.iter().copied().chain(["--json"]).collect();
        let (code, printed) = ask(&binding, &self.a.path, &asked);
        assert_eq!(code, 0, "{args:?}: {printed}");
        let answer: Value = serde_json::from_str(&printed).unwrap();
        let statement = answer["value"]["statement"]["payload"]
            .as_str()
            .unwrap_or_else(|| panic!("{args:?} asked no move to sign: {answer}"));
        let text = self.person.signs(statement.as_bytes()).to_string();
        let path = self
            .scratch
            .path()
            .join(format!("yes-{}.json", Digest::of(text.as_bytes()).hex()));
        fs::write(&path, text).unwrap();
        ask(
            &binding,
            &self.a.path,
            &["promote", "--signed", path.to_str().unwrap()],
        )
    }

    /// The drive store's place: the drive's store in the state directory
    /// both machines share.
    fn place(&self) -> bindings::DriveStorePlace {
        bindings::DriveStorePlace {
            state: self.state.join("timber"),
            accounts: None,
            job: None,
            start: std::sync::Arc::new(|| panic!("a test started a serving process")),
            cloud: None,
            run_registry: None,
        }
    }

    /// Machine A's binding for `command`; its drive store holds the drive's
    /// store from its first operation until it is dropped, as a command
    /// does.
    fn bind_a(&self, command: For) -> SeamResult<Binding> {
        bindings::bind_in(
            &self.a_binding,
            Some(&self.a_home),
            Some(self.state.as_os_str()),
            &self.a.path,
            command,
            &timber_command::profiles::drive_store::drive::open::local(),
            &self.place(),
        )
    }

    /// Machine B's binding: a bindings file's path that is not there,
    /// and the empty home.
    fn bind_b(&self) -> SeamResult<Binding> {
        assert!(!self.nowhere.exists());
        bindings::bind_in(
            &self.nowhere,
            Some(&self.b_home),
            None,
            &self.b.path,
            For::Status,
            &timber_command::profiles::drive_store::drive::open::local(),
            &self.place(),
        )
    }

    /// Machine B as its serving process reads the host, leading the
    /// drive's store of the state directory both machines share.
    fn b_host(&self) -> Host {
        Host {
            state: self.state.join("timber"),
            config: self.nowhere.clone(),
            home: Some(self.b_home.clone()),
            data: None,
            cloud: None,
        }
    }
}

/// `GET path` at `address`: the body.
fn body(address: SocketAddr, path: &str) -> String {
    use std::io::{Read, Write};
    let mut stream = TcpStream::connect(address).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answered = String::new();
    stream.read_to_string(&mut answered).unwrap();
    let (_, body) = answered.split_once("\r\n\r\n").unwrap();
    body.to_string()
}

/// `GET path` at `address`: the body as JSON.
fn get(address: SocketAddr, path: &str) -> Value {
    serde_json::from_str(&body(address, path)).unwrap()
}

/// B's serving process, named `o/r`, answering at a port of its own.
fn serve_b(two: &Two) -> SocketAddr {
    let host = two.b_host();
    let repository = RepositoryName {
        owner: "o".into(),
        name: "r".into(),
    };
    name(
        &host,
        &repository,
        &two.b.path,
        &timber_command::profiles::drive_store::drive::open::local(),
    )
    .unwrap();
    let address = free();
    std::thread::spawn(move || {
        let bound = host.clone();
        serve_with(
            address,
            &host,
            Duration::from_secs(30),
            &Started::default(),
            Arc::new(move |checkout: &Path, command| bound.bind_for(checkout, command)),
        )
    });
    find_or_start(address, || Ok(())).expect("B's process answers");
    address
}

#[test]
fn a_machine_that_never_published_answers_every_channel_as_the_one_that_promoted() {
    let two = Two::new();
    let ours = status(&two.bind_a(For::Status), &two.a.path);

    // Machine B, bound with nothing written, answers the same channels.
    let b_tree = files(&two.b.path, false);
    let theirs = status(&two.bind_b(), &two.b.path);
    let rc = channel(&theirs, "rc");
    assert_eq!(rc["at"]["answer"], "ok", "{theirs}");
    assert_eq!(rc["at"]["value"]["head"]["to"]["version"], "0.2.0");
    assert_eq!(rc["at"]["value"]["chain"].as_array().map(Vec::len), Some(2));
    assert_eq!(rc["at"], channel(&ours, "rc")["at"], "{theirs}");
    for empty in ["beta", "stable"] {
        assert_eq!(
            channel(&theirs, empty)["at"]["value"]["state"],
            "empty",
            "{theirs}"
        );
    }
    // Beside each channel, the same notes of every version its chain
    // moved it to, rendered from the history B fetched
    // (a-versions-notes-are-rendered-by-the-version-rules-tool).
    let notes = rc["notes"].as_array().expect("rc's notes");
    assert_eq!(notes.len(), 2, "{theirs}");
    for (logged, (version, feature)) in notes
        .iter()
        .zip([("0.1.0", "The site"), ("0.2.0", "The site grows")])
    {
        assert_eq!(logged["version"], version, "{theirs}");
        assert_eq!(logged["notes"]["answer"], "ok", "{theirs}");
        let text = logged["notes"]["value"].as_str().unwrap();
        assert!(text.contains(&format!("- {feature}\n")), "{text}");
    }
    for name in ["beta", "rc", "stable"] {
        assert_eq!(
            channel(&theirs, name)["notes"],
            channel(&ours, name)["notes"],
            "{name}: {theirs}"
        );
    }
    assert_eq!(
        theirs["value"]["channels"]["value"]["revision"],
        ours["value"]["channels"]["value"]["revision"]
    );
    assert_eq!(
        theirs["value"]["published"]["error"]["kind"], "absent",
        "{theirs}"
    );
    // The policy declares no installation: an empty list on both.
    assert_eq!(
        theirs["value"]["installations"]["value"]["installations"],
        serde_json::json!([]),
        "{theirs}"
    );
    assert_eq!(
        theirs["value"]["installations"],
        ours["value"]["installations"]
    );
    assert_eq!(files(&two.b_home, true), [], "B's home was written");
    assert!(!two.nowhere.exists(), "a bindings file was made");
    assert_eq!(files(&two.b.path, false), b_tree, "B's tree was written");
    assert!(
        !History::open(&two.b.path)
            .unwrap()
            .common_dir()
            .join("timber")
            .exists(),
        "B's common git directory was written"
    );
    let refs = two
        .b
        .git(&["for-each-ref", "--format=%(refname)", "refs/timber"]);
    assert!(
        refs.lines().all(|r| r.starts_with("refs/timber/fetched/")
            || r.starts_with("refs/timber/landing/")),
        "{refs}"
    );

    // The page's JSON for B is B's status answer.
    let address = serve_b(&two);
    let page = get(address, "/o/r/status.json");
    assert_eq!(unasked(page), unasked(status(&two.bind_b(), &two.b.path)));
    // And B's page shows each promotion's notes.
    let html = body(address, "/o/r/status");
    for logged in notes {
        let text = logged["notes"]["value"].as_str().unwrap();
        assert!(
            html.contains(&format!("<pre>{}</pre></li>", escape(text))),
            "{html}"
        );
    }
}

#[test]
fn everything_kept_deleted_answers_the_same_record_once_rebuilt_and_each_chain_at_its_next_move() {
    let two = Two::new();
    let (code, printed) = ask(&two.bind_a(For::Rebuild), &two.a.path, &["rebuild"]);
    assert_eq!(code, 0, "{printed}");
    let ours = status(&two.bind_a(For::Status), &two.a.path);
    assert_eq!(ours["value"]["published"]["answer"], "ok", "{ours}");
    let held = channel(&ours, "rc")["at"]["value"]["chain"].clone();
    assert_eq!(held.as_array().map(Vec::len), Some(2), "{ours}");

    // The drive's store deleted: the record is gone, and each channel's
    // chain with it.
    fs::remove_dir_all(two.state.join("timber/stores/timber_local")).unwrap();
    let unrebuilt = status(&two.bind_a(For::Status), &two.a.path);
    assert_eq!(unrebuilt["value"]["published"]["error"]["kind"], "absent");
    assert_eq!(
        channel(&unrebuilt, "rc")["at"]["value"]["state"],
        "empty",
        "{unrebuilt}"
    );

    // Rebuilt, the record is as it was; the rebuild appends no promotion.
    let (code, printed) = ask(&two.bind_a(For::Rebuild), &two.a.path, &["rebuild"]);
    assert_eq!(code, 0, "{printed}");
    let rebuilt = status(&two.bind_a(For::Status), &two.a.path);
    assert_eq!(rebuilt["value"]["published"], ours["value"]["published"]);
    assert_eq!(channel(&rebuilt, "rc")["at"]["value"]["state"], "empty");

    // The next move of rc, a person's move chuck signed, brings back its
    // chain from the claims attached in the store, then appends after it. It
    // counts for good under a head of the rebuilt store, though the ledger
    // holds heads of the one deleted, so the layout's name moves.
    let (code, printed) = two.moves(&["promote", "0.1.0", "--to", "rc", "--from", "0.2.0"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("it counts for good"), "{printed}");
    let after = status(&two.bind_b(), &two.b.path);
    let head = &channel(&after, "rc")["at"]["value"]["head"]["to"];
    assert_eq!(head["version"], "0.1.0", "{after}");
    let rc = ChannelId::new(None, ChannelName::new("rc"));
    let layout = Layout::open(two.scratch.path().join("a/layout")).unwrap();
    let named = layout.resolve(&channel_name(&rc)).unwrap();
    assert_eq!(head["index"], named.to_string(), "{after}");
    let chain = channel(&after, "rc")["at"]["value"]["chain"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| panic!("{after}"));
    assert_eq!(chain.len(), 3, "{after}");
    // The chain is answered oldest first: the two it held before, then
    // the new promotion.
    assert_eq!(serde_json::json!(chain[..2]), held, "{after}");
}
