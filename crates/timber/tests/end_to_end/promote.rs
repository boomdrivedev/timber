//! A promotion's main path, and a channel read from the drive's store
//! alone, over real profiles in two checkouts on one drive: a bare
//! remote, and two clones of it in a scratch directory, each with a
//! bindings file of its own and one state directory between them, which
//! holds the drive's store. Checkout A lands on a plain branch, holds an
//! OCI layout and a host key the policy file lets claim a promotion, a
//! person's, and promotes, promotes from a version and moves back through
//! `timber::run`; checkout B, bound to an empty layout, reads the channel
//! from the drive's store alone. Who may ask for a move, and a move the
//! policy finds wanting, are the core's tests' and the conformance
//! suite's; the given key a promote signs with where nothing names one,
//! the bindings' unit tests'. Runs git, so it is in the binary tier.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::scratch;
use crate::scratch::{Repo, Scratch, MAIN, POLICY_FILE};
use clap::Parser;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use timber::bindings::{self, For};
use timber::profiles::store::layout::Layout;
use timber::{run, Binding, Cli};
use timber_core::{channel, Channel};
use timber_seams::{
    channel_name, ChannelId, ChannelName, Claim, ClaimKind, ComponentName, Digest, IndexMeta,
    Manifest, Name, Read, Revision, SeamResult, SignerId, Store, Version,
};

const DESK: &str = "desk";

/// A channel declared by hand, moving by a promotion alone, which the
/// person at the desk promotes as its `require` lets it.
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

    /// The machine's binding for `command`, its keeper the drive
    /// `local`'s store in its state directory, as the binary's is; the
    /// keeper holds the store from its first operation until the binding
    /// is dropped.
    fn bind(&self, command: For) -> SeamResult<Binding> {
        bindings::bind_in(
            &self.bindings_file(),
            Some(&self.home()),
            None,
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
/// provenance and promotion and holding `rc`.
struct Two {
    scratch: Scratch,
    a: Machine,
    b: Machine,
    indexes: [Digest; 2],
}

fn two() -> Two {
    let scratch = Scratch::new();
    scratch.named("agentplot/promote");
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
    let repo = scratch.repo.clone();
    repo.write(
        POLICY_FILE,
        &format!(
            "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n\
             [signers.{DESK}]\nssh = \"{}\"\nkinds = [\"provenance\", \"promotion\"]\n\n\
             [channels.rc]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n",
            key.public_key().to_openssh().unwrap()
        ),
    );
    repo.write("site/index.html", "<p>hello</p>");
    let first = Revision::new(repo.commit("feat: the site"));
    repo.write("site/index.html", "<p>hello again</p>");
    let second = Revision::new(repo.commit("feat: the site grows"));
    repo.git(&["tag", "v0.1.0", first.as_str()]);
    repo.git(&["tag", "v0.2.0", second.as_str()]);
    repo.git(&["push", "-q", "origin", MAIN, "v0.1.0", "v0.2.0"]);

    let state = scratch.path().join("state");
    let a = Machine::new(repo, scratch.path().join("a"), Some(&key), state.clone());
    let binding = a.bind(For::Promote).expect("machine A binds");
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
        indexes: [first, second],
    } = two();
    let binding = a.bind(For::Promote);
    for args in [
        &["promote", "0.1.0", "--to", "rc"][..],
        &["promote", "0.2.0", "--to", "rc", "--from", "0.1.0"][..],
        &["promote", "--back", "--to", "rc"][..],
    ] {
        let (code, printed) = a.run(&binding, args);
        assert_eq!(code, 0, "{args:?}: {printed}");
        assert!(printed.contains("the store followed"), "{printed}");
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
