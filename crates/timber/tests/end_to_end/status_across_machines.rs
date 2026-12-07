//! Channel status on two machines with one answer: a machine that never
//! published answers as the one that promoted, the same once everything
//! it keeps is deleted, and from what it keeps once cut off from its
//! remote; and status on a host with nothing written; over real profiles:
//! a bare remote; machine A, a clone bound by a file of its own to a
//! plain branch landing, an OCI layout, a host key and the git ref ledger
//! on `origin`, which promotes through `timber::run`; and machine B, a
//! second clone on a host with no bindings file, bound to the givens
//! (a-host-with-no-bindings-file-is-bound-to-the-givens); and machine B
//! cut off from that remote, its landing read from the host's copy of the
//! branch as last fetched and each chain as last read, each saying when
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). Runs
//! git, so it is in the binary tier.

use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::scratch;
use crate::scratch::{Repo, Scratch, MAIN, POLICY_FILE};
use clap::Parser;
use serde_json::Value;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use timber::bindings::{self, For};
use timber::commands::serve::host::{find_or_start, name, Host};
use timber::commands::serve::page::escape;
use timber::commands::serve::serve_on;
use timber::profiles::store::layout::Layout;
use timber::{run, Binding, Cli};
use timber_core::{History, Kept, Reported, ReportsCopy, RepositoryName};
use timber_seams::{
    ChannelId, ChannelName, Claim, ClaimKind, ComponentName, Digest, EnvironmentName, IndexMeta,
    Manifest, Name, Revision, SeamResult, SignerId, Version,
};

const GATE: &str = "gate";

/// `args` asked through `timber::run` in the repository at `at` over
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
/// component in its layout, each index carrying the gate's acceptance,
/// and promoted `rc`, which moves by a promotion alone, to the first,
/// then the second, `beta` and `stable` left empty; and machine B, a
/// clone of the remote with no bindings file and an empty home.
struct Two {
    scratch: Scratch,
    a: Repo,
    a_binding: PathBuf,
    a_home: PathBuf,
    b: Repo,
    b_home: PathBuf,
    nowhere: PathBuf,
}

impl Two {
    fn new() -> Two {
        Two::with("\"acceptance\", \"promotion\"", "")
    }

    /// The same, the gate's `kinds` the policy's `kinds`, and the policy
    /// declaring `environments` after its channels.
    fn with(kinds: &str, environments: &str) -> Two {
        let scratch = Scratch::new();
        let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
        let a = scratch.repo.clone();
        a.write(
            POLICY_FILE,
            &format!(
                "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n\
                 [signers.{GATE}]\nssh = \"{}\"\nkinds = [{kinds}]\n\n\
                 [channels.beta]\nrequire = [{{ kind = \"acceptance\", signers = [\"{GATE}\"] }}]\n\n\
                 [channels.stable]\nrequire = [{{ kind = \"acceptance\", signers = [\"{GATE}\"] }}]\n\n\
                 [channels.rc]\nrequire = [{{ kind = \"acceptance\", signers = [\"{GATE}\"] }}]\n\n\
                 {environments}",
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
                 [ledger]\ngit_ref = {{ remote = \"origin\" }}\n\n\
                 [signing]\nsigner = \"{GATE}\"\nkey = \"~/.config/timber/signing\"\n",
                layout.display().to_string()
            ),
        )
        .unwrap();
        let two = Two {
            b: scratch.clone_as("b"),
            b_home: scratch.path().join("b-host/home"),
            nowhere: scratch.path().join("b-host/config/timber/config.toml"),
            scratch,
            a,
            a_binding,
            a_home,
        };
        fs::create_dir_all(&two.b_home).unwrap();

        let binding = two.bind_a(For::Promote).expect("machine A binds");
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
            let acceptance = Claim {
                subject: index.clone(),
                kind: ClaimKind::Acceptance,
                revision: revision.clone(),
                build: None,
                body: serde_json::json!({ "version": version }),
            };
            let envelope = binding.seams.signers[0]
                .sign(&acceptance, &SignerId::new(GATE))
                .expect("the gate's key signs");
            store.attach(&index, &envelope).unwrap();
        }
        let promote = Ok(binding);
        for args in [
            &["promote", "0.1.0", "--to", "rc"][..],
            &["promote", "0.2.0", "--to", "rc", "--from", "0.1.0"][..],
        ] {
            let (code, printed) = ask(&promote, &two.a.path, args);
            assert_eq!(code, 0, "{args:?}: {printed}");
        }
        two
    }

    fn bind_a(&self, command: For) -> SeamResult<Binding> {
        bindings::bind(
            &self.a_binding,
            Some(&self.a_home),
            None,
            &self.a.path,
            command,
        )
    }

    /// Machine B's binding: a bindings file's path that is not there,
    /// and the empty home.
    fn bind_b(&self) -> SeamResult<Binding> {
        assert!(!self.nowhere.exists());
        bindings::bind(
            &self.nowhere,
            Some(&self.b_home),
            None,
            &self.b.path,
            For::Status,
        )
    }

    /// Machine B as its serving process reads the host.
    fn b_host(&self) -> Host {
        Host {
            state: self.scratch.path().join("b-host/state/timber"),
            config: self.nowhere.clone(),
            home: Some(self.b_home.clone()),
            data: None,
        }
    }
}

/// A port for one test's process, never the core's: below the range the
/// system hands to connections, one of its own per test, and never
/// bound to see it free (see `serve.rs`).
fn free() -> SocketAddr {
    use std::sync::atomic::{AtomicU16, Ordering};
    static NEXT: AtomicU16 = AtomicU16::new(0);
    let port = 29_000 + (std::process::id() % 300) as u16 * 3 + NEXT.fetch_add(1, Ordering::SeqCst);
    SocketAddr::from(([127, 0, 0, 1], port))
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
        &timber::profiles::ledger::drive::open::local(),
    )
    .unwrap();
    let address = free();
    std::thread::spawn(move || serve_on(address, &host, Duration::from_secs(30)));
    find_or_start(address, || Ok(())).expect("B's process answers");
    address
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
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
    assert_eq!(theirs["value"]["published"]["answer"], "absent", "{theirs}");
    // The policy declares no environment: an empty list on both.
    assert_eq!(
        theirs["value"]["environments"]["value"]["environments"],
        serde_json::json!([]),
        "{theirs}"
    );
    assert_eq!(
        theirs["value"]["environments"],
        ours["value"]["environments"]
    );
    assert_eq!(files(&two.b_home, true), [], "B's home was written");
    assert!(!two.nowhere.exists(), "a bindings file was made");
    assert_eq!(files(&two.b.path, false), b_tree, "B's tree was written");
    let record = Kept::at(&History::open(&two.b.path).unwrap())
        .dir()
        .to_path_buf();
    assert!(!record.exists(), "B's record was made");
    let refs = two
        .b
        .git(&["for-each-ref", "--format=%(refname)", "refs/timber"]);
    assert!(
        refs.lines().all(|r| r.starts_with("refs/timber/ledger/")
            || r.starts_with("refs/timber/fetched/")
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
fn everything_kept_deleted_answers_the_same_channels_and_the_same_record_once_rebuilt() {
    let two = Two::new();
    let a = two.bind_a(For::Rebuild);
    let (code, printed) = ask(&a, &two.a.path, &["rebuild"]);
    assert_eq!(code, 0, "{printed}");
    let a_status = two.bind_a(For::Status);
    let ours = status(&a_status, &two.a.path);
    assert_eq!(ours["value"]["published"]["answer"], "ok", "{ours}");
    let theirs = status(&two.bind_b(), &two.b.path);

    // B's copies of the ledger and A's record deleted.
    for line in two
        .b
        .git(&["for-each-ref", "--format=%(refname)", "refs/timber"])
        .lines()
    {
        two.b.git(&["update-ref", "-d", line]);
    }
    let record = Kept::at(&History::open(&two.a.path).unwrap())
        .dir()
        .to_path_buf();
    fs::remove_dir_all(&record).unwrap();

    let again = status(&two.bind_b(), &two.b.path);
    assert_eq!(
        again["value"]["channels"], theirs["value"]["channels"],
        "B answers other channels with its copies deleted"
    );
    let unrebuilt = status(&a_status, &two.a.path);
    assert_eq!(unrebuilt["value"]["published"]["answer"], "absent");
    assert_eq!(unrebuilt["value"]["channels"], ours["value"]["channels"]);
    let (code, printed) = ask(&a, &two.a.path, &["rebuild"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(unasked(status(&a_status, &two.a.path)), unasked(ours));
}

/// Machine B, cut off from the one remote holding its branch and its
/// ledger, shows every channel from the ledger's chain as last read, the
/// landing of its head from the host's copy as last fetched, each saying
/// when and with git's words, on the command line, in its JSON and on
/// the page alike
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
#[test]
fn a_machine_cut_off_from_its_remote_shows_every_channel_and_says_when() {
    let two = Two::new();
    let promote = two.bind_a(For::Promote);
    let (code, printed) = ask(&promote, &two.a.path, &["promote", "0.1.0", "--to", "beta"]);
    assert_eq!(code, 0, "{printed}");
    let before = now();
    let ours = status(&two.bind_b(), &two.b.path);
    let after = now();
    assert_eq!(
        ours["value"]["channels"]["value"]["landing"], "source",
        "{ours}"
    );
    fs::remove_dir_all(&two.scratch.remote).unwrap();
    let words = scratch::git_fails(&two.b.path, &["ls-remote", "origin", "refs/heads/*"]);

    let theirs = status(&two.bind_b(), &two.b.path);
    let when = |read: &Value, what: &str| -> u64 {
        let at = read["kept"]["at"]
            .as_u64()
            .unwrap_or_else(|| panic!("{what} does not say when: {theirs}"));
        assert!((before..=after).contains(&at), "{what} fetched at {at}");
        assert_eq!(read["kept"]["said"], words.as_str(), "{what}: {theirs}");
        at
    };
    let channels = &theirs["value"]["channels"];
    assert_eq!(channels["answer"], "ok", "{theirs}");
    let landed = when(&channels["value"]["landing"], "the landing");
    assert_eq!(
        channels["value"]["revision"], ours["value"]["channels"]["value"]["revision"],
        "{theirs}"
    );
    let mut chains = Vec::new();
    for name in ["beta", "rc"] {
        let at = &channel(&theirs, name)["at"];
        assert_eq!(at["answer"], "ok", "{name}: {theirs}");
        chains.push((name, when(&at["value"]["read"], name)));
        let first = &channel(&ours, name)["at"]["value"];
        assert_eq!(at["value"]["head"], first["head"], "{name}");
        assert_eq!(at["value"]["chain"], first["chain"], "{name}");
    }

    let (code, text) = ask(&two.bind_b(), &two.b.path, &["status"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.contains(&format!(
            "  landing: as last fetched {}\n",
            timber::render::utc(landed)
        )),
        "{text}"
    );
    for (name, at) in chains {
        assert!(
            text.lines().any(|l| l.starts_with(&format!("  {name} "))
                && l.ends_with(&format!(", as last read {}", timber::render::utc(at)))),
            "{name}: {text}"
        );
    }

    let address = serve_b(&two);
    let served = get(address, "/o/r/status.json");
    assert_eq!(unasked(served), unasked(status(&two.bind_b(), &two.b.path)));
    let page = body(address, "/o/r/status");
    assert!(
        page.contains(&format!(
            "landing: as last fetched {}",
            timber::render::utc(landed)
        )),
        "{page}"
    );
}

/// Environment status, one store read from two machines: machine A
/// reports `srv` running 0.1.0 while `rc`, which it follows, is at 0.2.0,
/// the report signed by the gate's key, which the policy lets claim a
/// report, and attached to 0.1.0's index in A's layout. Machine B, which
/// never published, its bindings file naming that layout and nothing
/// else, shows `srv` behind with the notes of 0.2.0 as A shows it, keeps
/// the report in its own copy and writes nothing else
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// status-reads-what-an-environment-runs-from-its-reports,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
#[test]
fn a_machine_that_never_published_reads_the_same_environments_from_one_store() {
    let two = Two::with(
        "\"acceptance\", \"promotion\", \"report\"",
        "[environments.srv]\nchannel = \"rc\"\n",
    );
    let a_status = two.bind_a(For::Status);
    let first = status(&a_status, &two.a.path);
    let srv = &first["value"]["environments"]["value"]["environments"][0];
    assert_eq!(srv["runs"]["answer"], "absent", "{first}");
    let to = &channel(&first, "rc")["at"]["value"]["chain"][0][1]["to"];
    assert_eq!(to["version"], "0.1.0", "{first}");
    let index = Digest::parse(to["index"].as_str().unwrap()).unwrap();
    let report = Reported {
        environment: EnvironmentName::new("srv"),
        component: ComponentName::new("repository"),
        channel: ChannelName::new("rc"),
        version: Version::new("0.1.0"),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2026-11-05T09:00:00Z".into(),
        at: now(),
    };
    let revision = Revision::new(two.a.git(&["rev-parse", "v0.1.0^{commit}"]));
    let a = two.bind_a(For::Promote).expect("machine A binds");
    let envelope = a.seams.signers[0]
        .sign(&report.claim(revision), &SignerId::new(GATE))
        .expect("the gate's key signs");
    a.seams.store.attach(&index, &envelope).unwrap();

    let ours = status(&a_status, &two.a.path);
    let srv = &ours["value"]["environments"]["value"]["environments"][0];
    assert_eq!(srv["state"]["value"], "behind", "{ours}");
    assert_eq!(srv["runs"]["value"]["version"], "0.1.0", "{ours}");
    assert_eq!(srv["runs"]["value"]["signer"], GATE, "{ours}");
    assert_eq!(srv["runs"]["value"]["read"], "source", "{ours}");
    assert_eq!(srv["should"]["value"]["version"], "0.2.0", "{ours}");
    let versions = &srv["between"]["value"]["versions"];
    assert_eq!(versions.as_array().map(Vec::len), Some(1), "{ours}");
    assert_eq!(versions[0]["version"], "0.2.0", "{ours}");
    let notes = versions[0]["notes"]["value"]
        .as_str()
        .expect("0.2.0's notes");
    assert!(notes.contains("- The site grows\n"), "{notes}");

    // Machine B, bound to A's layout alone, the rest given.
    let layout = two.scratch.path().join("a/layout");
    let b_file = two
        .scratch
        .path()
        .join("b-host/one-store/timber/config.toml");
    fs::create_dir_all(b_file.parent().unwrap()).unwrap();
    fs::write(
        &b_file,
        format!("[store]\nlayout = {:?}\n", layout.display().to_string()),
    )
    .unwrap();
    let b_tree = files(&two.b.path, false);
    let b = bindings::bind(&b_file, Some(&two.b_home), None, &two.b.path, For::Status);
    let theirs = status(&b, &two.b.path);
    assert_eq!(
        theirs["value"]["environments"], ours["value"]["environments"],
        "{theirs}"
    );
    assert_eq!(files(&two.b_home, true), [], "B's home was written");
    assert_eq!(files(&two.b.path, false), b_tree, "B's tree was written");
    let copy = ReportsCopy::at(&History::open(&two.b.path).unwrap()).path(
        &EnvironmentName::new("srv"),
        &ChannelId::new(None, ChannelName::new("rc")),
    );
    let kept: Value = serde_json::from_slice(&fs::read(&copy).unwrap()).unwrap();
    assert_eq!(
        kept["reports"],
        serde_json::json!([{ "index": index.as_str(), "envelope": envelope }]),
        "{kept}"
    );

    let (code, text) = ask(&b, &two.b.path, &["status"]);
    assert_eq!(code, 0, "{text}");
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("  srv  "))
        .unwrap_or_else(|| panic!("no line for srv: {text}"));
    assert!(
        lines[at].starts_with(&format!(
            "  srv  behind on repository/rc: runs 0.1.0 ({index}) since 2026-11-05T09:00:00Z; \
             should run 0.2.0 ("
        )),
        "{text}"
    );
    let shown: Vec<String> = notes
        .lines()
        .map(|l| format!("           {l}").trim_end().to_string())
        .collect();
    assert_eq!(lines[at + 3..at + 3 + shown.len()], shown, "{text}");
}
