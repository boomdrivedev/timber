//! A person's move's main path, and a channel read from the drive's
//! store alone, over real profiles in two checkouts on one drive: a bare
//! remote, and two clones of it in a scratch directory, each with a
//! bindings file of its own and one state directory between them, which
//! holds the drive's store. The repository commits the stand-in
//! instance's trusted root under `.config/timber/roots/`, and its policy
//! lists `chuck` as a member under it. Checkout A lands on a plain
//! branch, holds an OCI layout and the desk's host key, which signs each
//! version's provenance; through `timber_command::run` it asks a promote, a
//! promote from a version and a move back, the stand-in member's device
//! signs each answered statement as `mbr_7Q2` in the test, and `timber
//! promote --signed` records it. Checkout B, bound to an empty layout,
//! reads the channel from the drive's store alone. Who may ask for or
//! sign a move, a key's person's move refused, a member's move naming no
//! one who asked, and a move the policy finds wanting, are the core's
//! tests' and the conformance suite's; that a promote binds no signer to
//! sign, the bindings' unit tests'. Runs git, so it is in the binary
//! tier.

use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::keyless::member::Device;
use crate::keyless::StandIn;
use crate::scratch;
use crate::scratch::{Repo, Scratch, MAIN, POLICY_FILE};
use clap::Parser;
use serde_json::Value;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use timber_command::bindings::{self, For};
use timber_command::profiles::store::layout::Layout;
use timber_command::{run, Binding, Cli};
use timber_core::{channel, Channel};
use timber_seams::{
    channel_name, ChannelId, ChannelName, Claim, ClaimKind, ComponentName, Digest, IndexMeta,
    Manifest, Name, Read, Revision, SeamResult, SignerId, Store, Version,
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

    /// The machine's binding for `command`, its drive store the drive
    /// `local`'s store in its state directory, as the binary's is; the
    /// drive store holds the store from its first operation until the binding
    /// is dropped.
    fn bind(&self, command: For) -> SeamResult<Binding> {
        bindings::bind_in(
            &self.bindings_file(),
            Some(&self.home()),
            None,
            &self.repo.path,
            command,
            &timber_command::profiles::drive_store::drive::open::local(),
            &bindings::DriveStorePlace {
                state: self.state.join("timber"),
                accounts: None,
                job: None,
                start: std::sync::Arc::new(|| panic!("a test started a serving process")),
                cloud: None,
                run_registry: None,
            },
        )
    }

    /// `args` asked through `timber_command::run` over `binding`: the exit and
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
/// empty layout and no key; the policy file naming the desk for
/// provenance, the stand-in's root and `chuck`, a member under it that
/// may claim a promotion, and holding `rc`; and the member's device.
struct Two {
    scratch: Scratch,
    a: Machine,
    b: Machine,
    member: Member,
    indexes: [Digest; 2],
}

fn two() -> Two {
    let scratch = Scratch::new();
    scratch.named("agentplot/promote");
    let member = Member::new();
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
    let repo = scratch.repo.clone();
    repo.write(
        POLICY_FILE,
        &format!(
            "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n\
             [roots.acme]\ntrusted_root = \"{ROOT}\"\n\n\
             [signers.chuck]\npasskey = \"{CHUCK}@acme\"\nkinds = [\"promotion\"]\n\n\
             [signers.{DESK}]\nssh = \"{}\"\nkinds = [\"provenance\"]\n\n\
             [channels.rc]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n",
            key.public_key().to_openssh().unwrap()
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
    let binding = a.bind(For::Publish).expect("machine A binds to sign");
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
        binding.as_ref().unwrap().seams.drive_store.as_ref(),
        &rc(),
    ));
    assert_eq!(ours.0.to.index, first);
    assert_eq!(ours.0.from.as_ref().map(|f| &f.index), Some(&second));
    assert_eq!(ours.1.len(), 3);
    // Checkout A's command ends, and lets the store go.
    drop(binding);

    let untouched = files(&b.layout());
    let theirs = b.bind(For::Verify).expect("machine B binds");
    let read = at_of(channel(theirs.seams.drive_store.as_ref(), &rc()));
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
    let kept = at_of(channel(theirs.seams.drive_store.as_ref(), &rc()));
    assert_eq!(kept, (ours.0, ours.1, Read::Source));
    assert_eq!(
        b.repo.git(&["for-each-ref", "refs/timber/ledger"]),
        "",
        "a ref under refs/timber/ledger/ was written"
    );
    assert_eq!(
        files(&b.layout()),
        untouched,
        "machine B's layout was touched"
    );
}
