//! A person's move, and a channel read from the drive's store alone, over
//! real profiles in two checkouts on one drive: a bare remote, and two
//! clones of it in a scratch directory, each with a bindings file of its
//! own and one state directory between them, which holds the drive's
//! store. The repository commits the stand-in instance's trusted root
//! under `.config/timber/roots/`, and its policy lists `chuck` and `dana`
//! as members under it. Checkout A lands on a plain branch, holds an OCI
//! layout and the desk's host key, which signs each version's provenance;
//! through `timber::run` it asks each move, the stand-in member's device
//! signs the answered statement as `mbr_7Q2` in the test, and
//! `timber promote --signed` records it. Checkout B, bound to an empty
//! layout, reads the channel from the drive's store alone. A move the
//! desk's host key signed for a person is refused at its record. And a
//! promote with no signing written records a member's move into the
//! drive's store, reading and making no host key and pushing nothing to
//! `origin`. Needs git alone, so it is in the fast layer.

use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::keyless::member::Device;
use crate::keyless::StandIn;
use crate::scratch;
use crate::scratch::{Repo, Scratch, MAIN, POLICY_FILE};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use clap::Parser;
use serde_json::{json, Value};
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use timber::bindings::{self, For};
use timber::profiles::store::layout::Layout;
use timber::{run, Binding, Cli};
use timber_core::{channel, Channel};
use timber_seams::{
    channel_name, Asker, ChannelId, ChannelName, Claim, ClaimKind, ComponentName, Digest, Envelope,
    IndexMeta, Manifest, Name, Promotion, Read, Revision, SeamError, SeamResult, Signature,
    SignerId, Store, Version,
};

const DESK: &str = "desk";

/// The member id the stand-in's authority certifies `chuck`'s device as,
/// which a recorded move names as its signer.
const CHUCK: &str = "mbr_7Q2";

/// Where the repository commits the stand-in's trusted root.
const ROOT: &str = ".config/timber/roots/acme.json";

/// A channel declared by hand, moving by a promotion alone, whose
/// `require` asks the desk's provenance.
fn rc() -> ChannelId {
    ChannelId::new(None, ChannelName::new("rc"))
}

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

/// The policy file's root and members: `[roots.acme]` naming the root at
/// [`ROOT`], and `chuck` and `dana`, members under it that may claim a
/// promotion.
fn members() -> String {
    format!(
        "[roots.acme]\ntrusted_root = \"{ROOT}\"\n\n\
         [signers.chuck]\npasskey = \"{CHUCK}@acme\"\nkinds = [\"promotion\"]\n\n\
         [signers.dana]\npasskey = \"mbr_9K4@acme\"\nkinds = [\"promotion\"]\n\n"
    )
}

/// A machine: its clone of the remote, its layout, and its bindings file
/// and home under a directory of its own, and the state directory that
/// holds its drive's store.
struct Machine {
    repo: Repo,
    dir: PathBuf,
    state: PathBuf,
}

impl Machine {
    /// `repo`, bound to a layout made empty in `dir`, a plain branch
    /// landing on `origin`, and the desk's key, held where `key` is given,
    /// its drive's store in the state directory `state`.
    fn new(repo: Repo, dir: PathBuf, key: Option<&PrivateKey>, state: PathBuf) -> Machine {
        let machine = Machine { repo, dir, state };
        Layout::create(machine.layout()).unwrap();
        let signing = match key {
            Some(key) => {
                let file = machine.home().join(".config/timber/signing");
                fs::create_dir_all(file.parent().unwrap()).unwrap();
                key.write_openssh_file(&file, LineEnding::LF).unwrap();
                fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
                format!("\n[signing]\nsigner = \"{DESK}\"\nkey = \"~/.config/timber/signing\"\n")
            }
            None => String::new(),
        };
        let file = machine.bindings_file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            format!(
                "[store]\nlayout = {:?}\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n{signing}",
                machine.layout().display().to_string()
            ),
        )
        .unwrap();
        machine
    }

    fn home(&self) -> PathBuf {
        self.dir.join("home")
    }

    fn layout(&self) -> PathBuf {
        self.dir.join("layout")
    }

    fn bindings_file(&self) -> PathBuf {
        bindings::path(Some(self.dir.join("config").as_os_str()), None).unwrap()
    }

    fn bind(&self, command: For) -> SeamResult<Binding> {
        self.bind_with(None, command)
    }

    /// The machine's binding for `command`, its given data directory
    /// `data` where one is given, its keeper the drive `local`'s store in
    /// its state directory, as the binary's is; the keeper holds the store
    /// from its first operation until the binding is dropped.
    fn bind_with(&self, data: Option<&Path>, command: For) -> SeamResult<Binding> {
        bindings::bind_in(
            &self.bindings_file(),
            Some(&self.home()),
            data.map(Path::as_os_str),
            &self.repo.path,
            command,
            &timber::profiles::ledger::drive::open::local(),
            &bindings::KeeperPlace {
                state: self.state.join("timber"),
                accounts: None,
                start: std::sync::Arc::new(|| panic!("a test started a serving process")),
            },
        )
    }

    /// `args` asked through `timber::run` over `binding`: the exit and
    /// what it printed.
    fn run(&self, binding: &SeamResult<Binding>, args: &[&str]) -> (i32, String) {
        let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
            .expect("the arguments parse");
        let mut out = Vec::new();
        let code = run(&cli, binding, &self.repo.path, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// The statement of the move `args` asks over `binding`, as the ask
    /// prints it with `--json`; a panic where the ask answers no move.
    fn asked(&self, binding: &SeamResult<Binding>, args: &[&str]) -> String {
        let ask: Vec<&str> = args.iter().copied().chain(["--json"]).collect();
        let (code, printed) = self.run(binding, &ask);
        assert_eq!(code, 0, "{args:?}: {printed}");
        let answer: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(answer["value"]["asked"], "move", "{answer}");
        answer["value"]["statement"]["payload"]
            .as_str()
            .expect("the statement to sign")
            .to_string()
    }

    /// `bundle` written into the machine's directory and recorded over
    /// `binding` with `timber promote --signed`: the exit and what it
    /// printed.
    fn record(&self, binding: &SeamResult<Binding>, bundle: &Value) -> (i32, String) {
        let digest = Digest::of(bundle.to_string().as_bytes());
        let path = self.dir.join(format!("yes-{}.sigstore.json", digest.hex()));
        fs::write(&path, bundle.to_string()).unwrap();
        self.run(binding, &["promote", "--signed", path.to_str().unwrap()])
    }
}

/// A member's device beside the stand-in instance whose root the
/// repository commits.
struct Member {
    stand_in: StandIn,
    device: RefCell<Device>,
}

impl Member {
    /// The stand-in instance started, and `chuck`'s device made on it.
    fn new() -> Member {
        let stand_in = StandIn::start();
        let device = RefCell::new(stand_in.device(CHUCK));
        Member { stand_in, device }
    }

    /// The trusted root's text, as the repository commits it.
    fn root(&self) -> String {
        String::from_utf8(self.stand_in.root_bytes()).unwrap()
    }

    /// The move `args` asks on `machine` over `binding`, signed on the
    /// member's device in the test, and recorded with `--signed`: the
    /// record's exit and what it printed.
    fn moves(
        &self,
        machine: &Machine,
        binding: &SeamResult<Binding>,
        args: &[&str],
    ) -> (i32, String) {
        let statement = machine.asked(binding, args);
        let bundle = self
            .stand_in
            .yes(&mut self.device.borrow_mut(), statement.as_bytes());
        machine.record(binding, &bundle)
    }
}

/// Every file under `dir` with its contents, to tell a layout untouched.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(at) = dirs.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                all.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    all.sort();
    all
}

/// The scratch remote, machine A with two versions of the repository's
/// one component landed, tagged and put in its layout, each index
/// carrying the desk's provenance, and machine B, a second clone with an
/// empty layout and no key; the policy file naming the desk with `kinds`,
/// the stand-in's root and its members, and holding `channels`; and the
/// member's device.
struct Two {
    scratch: Scratch,
    a: Machine,
    b: Machine,
    member: Member,
    indexes: [Digest; 2],
}

fn two() -> Two {
    two_with(
        "[\"provenance\"]",
        &format!(
            "[channels.rc]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n"
        ),
    )
}

fn two_with(kinds: &str, channels: &str) -> Two {
    let scratch = Scratch::new();
    scratch.named("agentplot/promote");
    let member = Member::new();
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
    let repo = scratch.repo.clone();
    repo.write(
        POLICY_FILE,
        &format!(
            "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n\
             [signers.{DESK}]\nssh = \"{}\"\nkinds = {kinds}\n\n{}{channels}",
            key.public_key().to_openssh().unwrap(),
            members()
        ),
    );
    repo.write(ROOT, &member.root());
    repo.write("site/index.html", "<p>hello</p>");
    let first = Revision::new(repo.commit("feat: the site"));
    repo.write("site/index.html", "<p>hello again</p>");
    let second = Revision::new(repo.commit("feat: the site grows"));
    repo.git(&["tag", "v0.1.0", first.as_str()]);
    repo.git(&["tag", "v0.2.0", second.as_str()]);
    repo.git(&["push", "-q", "origin", MAIN, "v0.1.0", "v0.2.0"]);

    let state = scratch.path().join("state");
    let a = Machine::new(repo, scratch.path().join("a"), Some(&key), state.clone());
    let binding = a.bind(For::Publish).expect("machine A binds");
    let mut indexes = Vec::new();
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
            body: serde_json::json!({ "version": version }),
        };
        let envelope = binding.seams.signers[0]
            .sign(&provenance, &SignerId::new(DESK))
            .expect("the desk's key signs");
        store.attach(&index, &envelope).unwrap();
        indexes.push(index);
    }
    drop(binding);
    let clone = scratch.clone_as("b");
    scratch::named_origin(&clone, &scratch.remote, "agentplot/promote");
    let b = Machine::new(clone, scratch.path().join("b"), None, state);
    Two {
        scratch,
        a,
        b,
        member,
        indexes: indexes.try_into().unwrap(),
    }
}

fn at_of(channel: SeamResult<Channel>) -> (timber_seams::Promotion, Vec<Digest>, Read) {
    match channel {
        Ok(Channel::At { head, chain, read }) => {
            (head, chain.into_iter().map(|(d, _)| d).collect(), read)
        }
        other => panic!("the channel answered {other:?}"),
    }
}

#[test]
fn a_promotion_in_one_checkout_is_read_in_another_from_the_drives_store_alone() {
    let Two {
        scratch,
        a,
        b,
        member,
        indexes: [first, second],
    } = two();
    let binding = a.bind(For::Promote);
    for args in [
        &["promote", "0.1.0", "--to", "rc"][..],
        &["promote", "0.2.0", "--to", "rc", "--from", "0.1.0"][..],
        &["promote", "--back", "--to", "rc"][..],
    ] {
        let (code, printed) = member.moves(&a, &binding, args);
        assert_eq!(code, 0, "{args:?}: {printed}");
        assert!(printed.contains("the store followed"), "{printed}");
        assert!(printed.contains(&format!("signed by {CHUCK}")), "{printed}");
    }
    let layout = Layout::open(a.layout()).unwrap();
    assert_eq!(layout.resolve(&channel_name(&rc())), Ok(first.clone()));
    let on = |index: &Digest| {
        layout
            .claims_of(index)
            .unwrap()
            .iter()
            .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Promotion))
            .count()
    };
    assert_eq!((on(&first), on(&second)), (2, 1));

    let ours = at_of(channel(
        binding.as_ref().unwrap().seams.ledger.as_ref(),
        &rc(),
    ));
    assert_eq!(ours.0.to.index, first);
    assert_eq!(ours.0.from.as_ref().map(|f| &f.index), Some(&second));
    assert_eq!(ours.1.len(), 3);
    // Checkout A's command ends, and lets the store go.
    drop(binding);

    let untouched = files(&b.layout());
    let theirs = b.bind(For::Verify).expect("machine B binds");
    let read = at_of(channel(theirs.seams.ledger.as_ref(), &rc()));
    assert_eq!(read.0, ours.0, "machine B read another head");
    assert_eq!(read.1, ours.1, "machine B read another chain");
    assert_eq!(read.2, Read::Source);
    assert_eq!(
        files(&b.layout()),
        untouched,
        "machine B's layout was touched"
    );

    // The chain is the drive's store's, never the remote's: with the
    // remote gone, it reads the same from its source.
    fs::remove_dir_all(&scratch.remote).unwrap();
    let kept = at_of(channel(theirs.seams.ledger.as_ref(), &rc()));
    assert_eq!(kept, (ours.0, ours.1, Read::Source));
    assert_eq!(
        b.repo.git(&["for-each-ref", "refs/timber/ledger"]),
        "",
        "a ledger ref was written"
    );
    assert_eq!(
        files(&b.layout()),
        untouched,
        "machine B's layout was touched"
    );
}

#[test]
fn a_promotion_found_wanting_on_real_profiles_writes_nothing() {
    // The scratch directory is kept for as long as the machines are.
    let Two {
        scratch: _kept, a, ..
    } = two();
    let binding = a.bind(For::Promote);
    let (code, printed) = a.run(&binding, &["promote", "0.3.0", "--to", "stable"]);
    assert_eq!(code, 4, "{printed}");
    assert!(printed.contains("v0.3.0"), "{printed}");
    let (code, printed) = a.run(&binding, &["promote", "0.2.0", "--to", "edge"]);
    assert_eq!(code, 4, "{printed}");
    assert!(printed.contains("channel edge"), "{printed}");
    assert_eq!(
        a.repo.git(&["for-each-ref", "refs/timber/ledger"]),
        "",
        "a ledger ref was written"
    );
    let layout = Layout::open(a.layout()).unwrap();
    assert!(matches!(
        layout.resolve(&channel_name(&rc())),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_given_stable_is_moved_by_a_member_with_no_channels_written() {
    // The members may claim a promotion, and the file writes no channel.
    let Two {
        scratch: _kept,
        a,
        member,
        indexes: [first, _],
        ..
    } = two_with("[\"provenance\"]", "");
    let binding = a.bind(For::Promote);
    let (code, printed) = a.run(&binding, &["promote", "0.1.0", "--to", "stable"]);
    assert_eq!(code, 1, "{printed}");
    assert!(printed.contains("stable is bound to beta"), "{printed}");
    for args in [
        &["promote", "0.1.0", "--to", "beta"][..],
        &["promote", "0.1.0", "--to", "stable"][..],
    ] {
        let (code, printed) = member.moves(&a, &binding, args);
        assert_eq!(code, 0, "{args:?}: {printed}");
    }
    let (head, chain, _) = at_of(channel(
        binding.as_ref().unwrap().seams.ledger.as_ref(),
        &stable(),
    ));
    assert_eq!(head.to.index, first);
    assert_eq!(head.asked_by, Some(SignerId::new(CHUCK)));
    assert_eq!(head.asker, Some(Asker::Person));
    assert_eq!(chain.len(), 1);
    let claim = binding
        .as_ref()
        .unwrap()
        .seams
        .ledger
        .chain(&stable())
        .unwrap()
        .claims[0]
        .clone();
    assert_eq!(claim.sole().unwrap().signer, SignerId::new(CHUCK));
    let made = Promotion::of(&Claim::from_envelope(&claim).unwrap()).unwrap();
    assert_eq!(made.channel, ChannelName::new("stable"));
    assert_eq!(made.asked_by, None, "a member's move names who asked");
    assert_eq!(
        a.repo
            .git(&["for-each-ref", "--format=%(refname)", "refs/timber/ledger"]),
        "",
        "a ledger ref was written"
    );
    let layout = Layout::open(a.layout()).unwrap();
    assert_eq!(layout.resolve(&channel_name(&stable())), Ok(first));
}

/// A person's move of `rc`, which names no approvers, signed by the
/// desk's host key, which the policy lets claim a promotion and so lists
/// among `rc`'s promoters: refused at its record naming the desk and the
/// members who may sign, saying a person's move is signed by a member.
#[test]
fn a_persons_move_the_desks_host_key_signed_is_refused_at_its_record() {
    let Two {
        scratch: _kept, a, ..
    } = two_with(
        "[\"provenance\", \"promotion\"]",
        &format!(
            "[channels.rc]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n"
        ),
    );
    let binding = a.bind(For::Promote);
    let statement = a.asked(&binding, &["promote", "0.1.0", "--to", "rc"]);
    let unsigned = Envelope::signed(
        timber_seams::IN_TOTO,
        statement.as_bytes().to_vec(),
        Signature {
            signer: SignerId::new(DESK),
            keyid: String::new(),
            sig: vec![],
            material: None,
        },
    );
    let claim = Claim::from_envelope(&unsigned).expect("the statement holds a claim");
    let signing = a.bind(For::Publish).expect("machine A binds to sign");
    let signed = signing.seams.signers[0]
        .sign(&claim, &SignerId::new(DESK))
        .expect("the desk's key signs");
    drop(signing);
    let held = signed.sole().unwrap();
    let bundle = json!({
        "mediaType": "application/vnd.dev.sigstore.bundle.v0.3+json",
        "verificationMaterial": { "publicKey": { "hint": DESK }, "tlogEntries": [] },
        "dsseEnvelope": {
            "payloadType": signed.payload_type,
            "payload": STANDARD.encode(&signed.payload),
            "signatures": [{ "sig": STANDARD.encode(&held.sig), "keyid": "" }],
        },
    });
    let (code, printed) = a.record(&binding, &bundle);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains(&format!(
            "{DESK} may not ask for rc; ask one of chuck, dana: a person's move is signed by a member"
        )),
        "{printed}"
    );
    let layout = Layout::open(a.layout()).unwrap();
    assert!(matches!(
        layout.resolve(&channel_name(&rc())),
        Err(SeamError::Absent(_))
    ));
    assert!(
        matches!(
            binding.as_ref().unwrap().seams.ledger.chain(&rc()),
            Err(SeamError::Absent(_))
        ),
        "rc's chain was appended to"
    );
}

// A promote with no signing written.

fn beta() -> ChannelId {
    ChannelId::new(None, ChannelName::new("beta"))
}

#[test]
fn a_promote_naming_no_signing_or_landing_records_a_members_move_and_makes_no_key() {
    let scratch = Scratch::new();
    scratch.named("agentplot/promote");
    let member = Member::new();
    let repo = scratch.repo.clone();
    let machine = Machine {
        repo: repo.clone(),
        dir: scratch.path().join("host"),
        state: scratch.path().join("host/state"),
    };
    let data = machine.dir.join("data");
    Layout::create(machine.layout()).unwrap();
    let file = machine.bindings_file();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        format!(
            "[store]\nlayout = {:?}\n",
            machine.layout().display().to_string()
        ),
    )
    .unwrap();
    let bind = || machine.bind_with(Some(&data), For::Promote);

    // Promote binds no signer to sign, and reads and makes no host key.
    let binding = bind().expect("the host binds");
    assert_eq!(binding.signer, None, "a promote bound a signer");

    // The policy lists the members under the stand-in's root and writes
    // no channel; one version is landed, tagged and put in the layout.
    repo.write(
        POLICY_FILE,
        &format!(
            "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n{}",
            members()
        ),
    );
    repo.write(ROOT, &member.root());
    repo.write("site/index.html", "<p>hello</p>");
    let revision = Revision::new(repo.commit("feat: the site"));
    repo.git(&["tag", "v0.1.0", revision.as_str()]);
    repo.git(&["push", "-q", "origin", MAIN, "v0.1.0"]);
    let store = &binding.seams.store;
    let meta = IndexMeta::new(
        ComponentName::new("repository"),
        Version::new("0.1.0"),
        vec![],
    )
    .unwrap();
    let index = store.put_artifact(&Manifest::Index(meta)).unwrap().digest;
    store.name(&Name::new("v0.1.0"), &index, None).unwrap();
    drop(binding);

    let promote = bind();
    let (code, printed) = member.moves(&machine, &promote, &["promote", "0.1.0", "--to", "beta"]);
    assert_eq!(code, 0, "{printed}");
    let chain = promote
        .as_ref()
        .unwrap()
        .seams
        .ledger
        .chain(&beta())
        .unwrap();
    assert_eq!(chain.claims.len(), 1);
    assert_eq!(chain.claims[0].sole().unwrap().signer, SignerId::new(CHUCK));
    let made = Promotion::of(&Claim::from_envelope(&chain.claims[0]).unwrap()).unwrap();
    assert_eq!(made.asker, Some(Asker::Person));
    assert!(
        machine.state.join("timber/stores/timber_local").is_dir(),
        "the chain is not in the drive's store"
    );
    assert!(
        !data.join("timber/host").exists(),
        "a promote read or made a host key"
    );
    for (at, refs) in [
        (
            "the checkout",
            repo.git(&["for-each-ref", "refs/timber/ledger"]),
        ),
        (
            "origin",
            scratch::git(&scratch.remote, &["for-each-ref", "refs/timber/ledger"]),
        ),
    ] {
        assert_eq!(refs, "", "a ledger ref was written in {at}");
    }
}

/// `[channels.rc]`, whose `require` asks the desk's provenance, naming
/// `approvers`, members, as who may sign a person's move of it.
fn rc_asked_by(approvers: &str) -> String {
    format!(
        "[channels.rc]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n\
         approvers = {approvers}\n"
    )
}

#[test]
fn an_asker_the_approvers_do_not_name_is_refused_naming_both_and_nothing_is_appended() {
    let Two {
        scratch: _kept,
        a,
        member,
        ..
    } = two_with("[\"provenance\"]", &rc_asked_by("[\"dana\"]"));
    let binding = a.bind(For::Promote);
    let (code, printed) = member.moves(&a, &binding, &["promote", "0.1.0", "--to", "rc"]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains(&format!("{CHUCK} may not ask for rc; ask one of dana")),
        "{printed}"
    );
    assert_eq!(
        a.repo.git(&["for-each-ref", "refs/timber/ledger"]),
        "",
        "a ledger ref was written"
    );
    let layout = Layout::open(a.layout()).unwrap();
    assert!(matches!(
        layout.resolve(&channel_name(&rc())),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn an_approvers_signed_move_moves_the_channel() {
    let Two {
        scratch: _kept,
        a,
        member,
        indexes: [first, _],
        ..
    } = two_with("[\"provenance\"]", &rc_asked_by("[\"dana\", \"chuck\"]"));
    let binding = a.bind(For::Promote);
    let (code, printed) = member.moves(&a, &binding, &["promote", "0.1.0", "--to", "rc"]);
    assert_eq!(code, 0, "{printed}");
    let (head, _, _) = at_of(channel(
        binding.as_ref().unwrap().seams.ledger.as_ref(),
        &rc(),
    ));
    assert_eq!(head.to.index, first);
    assert_eq!(head.asked_by, Some(SignerId::new(CHUCK)));
    assert_eq!(head.asker, Some(Asker::Person));
}
