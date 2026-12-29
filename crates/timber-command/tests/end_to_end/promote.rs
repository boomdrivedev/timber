//! A person's move that waits for its head, over real profiles in two
//! checkouts on one host: a bare remote and two clones of it in a scratch
//! directory, the drive's store and the host's own ledger in one state
//! directory between them. The policy pins the host's own domain and lists
//! `chuck`, its owner, whose plain key signs each move. Checkout A
//! records moves of `rc` that the owner signed, which wait, since the
//! host's ledger holds no head of the store: the chain holds them, and the
//! layout names no `rc`. They wait until a head that a machine's key
//! signed holds them. Checkout B, bound
//! to an empty layout, reads the channel from the drive's store alone. Who
//! may sign a move, and each way that one counts, are the core's tests' and
//! the conformance suite's. Runs git, so it is in the binary tier
//! (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation,
//! a-release-moves-only-on-a-yes-that-counts-for-good).

use std::fs;
use std::path::{Path, PathBuf};

use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, PrivateKey};
use timber_command::bindings::For;
use timber_command::profiles::store::layout::Layout;
use timber_core::{channel, Channel};
use timber_seams::domain::{KeyLine, Ledger as _};
use timber_seams::{
    channel_name, ChannelId, ChannelName, Claim, ClaimKind, ComponentName, Digest, IndexMeta,
    Manifest, Name, Placed, Read, Revision, SeamResult, SignerId, Store, Version,
};

use crate::machine::Machine;
use crate::person::{host_ledger, Person};
use crate::scratch;
use crate::scratch::{Scratch, MAIN, POLICY_FILE};

const DESK: &str = "desk";

/// A channel declared by hand, moving by a promotion alone, whose
/// `require` asks the desk's provenance.
fn rc() -> ChannelId {
    ChannelId::new(None, ChannelName::new("rc"))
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

/// Machine A, with two versions of the repository's one component landed,
/// tagged and put in its layout, each index carrying the desk's
/// provenance; machine B, a second clone with an empty layout and no key,
/// on the same host; `chuck`, the owner of the host's domain; and the two
/// versions' indexes. The policy names the desk for provenance and `chuck`
/// for a promotion, and holds `rc`.
struct Two {
    a: Machine,
    b: Machine,
    chuck: Person,
    /// The desk's public key, which signs machine A's heads.
    desk: KeyLine,
    indexes: [Digest; 2],
    _scratch: Scratch,
}

fn two() -> Two {
    let scratch = Scratch::new();
    scratch.named("agentplot/promote");
    let state = scratch.path().join("state");
    let chuck = Person::owning(&host_ledger(&state), 1);
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
    let repo = scratch.repo.clone();
    repo.write(
        POLICY_FILE,
        &format!(
            "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n{}\
             [signers.{DESK}]\nssh = \"{}\"\nkinds = [\"provenance\"]\n\n\
             [channels.rc]\nrequire = [{{ kind = \"provenance\", signers = [\"{DESK}\"] }}]\n",
            chuck.listed("chuck"),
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

    let signing = Some((DESK, &key));
    let a = Machine::new(repo, scratch.path().join("a"), state.clone(), signing);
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
            body: serde_json::json!({
             "buildDefinition": { "buildType": "https://example.com/build/v1", "resolvedDependencies": [timber_seams::catalogue::source(revision)] },
             "version": version,
            }),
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
    let b = Machine::new(clone, scratch.path().join("b"), state, None);
    Two {
        a,
        b,
        chuck,
        desk: KeyLine::new(key.public_key().to_openssh().unwrap()),
        indexes: indexes.try_into().unwrap(),
        _scratch: scratch,
    }
}

fn at_of(channel: SeamResult<Channel>) -> (timber_seams::Promotion, Vec<Digest>, Read) {
    match channel {
        Ok(Channel::At { head, chain, read }) => {
            let digests = chain.into_iter().map(|(d, _)| d).collect();
            (head.promotion, digests, read)
        }
        other => panic!("the channel answered {other:?}"),
    }
}

/// What `machine` reads of `rc` from the drive's store alone.
fn read_by(machine: &Machine) -> (timber_seams::Promotion, Vec<Digest>, Read) {
    let binding = machine.bind(For::Verify).expect("the machine binds");
    at_of(channel(binding.seams.drive_store.as_ref(), &rc()))
}

/// Where `rc` is in `machine`'s layout; none where the layout names no
/// `rc`.
fn named(machine: &Machine) -> Option<Digest> {
    let layout = Layout::open(machine.layout()).unwrap();
    layout.resolve(&channel_name(&rc())).ok()
}

/// A head over `rc`'s chain, as far as its last move, written into the
/// host's own ledger, signed by no key.
fn writes_unsigned_head(machine: &Machine) {
    let place = {
        let binding = machine.bind(For::Verify).expect("the machine binds");
        let store = binding.seams.drive_store.as_ref();
        let last = store.chain(&rc()).unwrap().claims.pop().expect("a move");
        match store.place(&last.digest()) {
            Ok(Placed::At(place)) => place,
            other => panic!("the store places the move {other:?}"),
        }
    };
    machine.writes_unsigned_head(&place);
}

// Requirement: A record on a host with no sync waits
// Requirement: Only a head that counts holds an act (store-heads)

#[test]
fn an_owners_moves_wait_until_a_head_that_a_machines_key_signed_holds_them() {
    let Two {
        a,
        b,
        chuck,
        indexes: [first, second],
        _scratch,
        ..
    } = two();
    let before = files(&b.layout());
    let (code, printed) = a.moved_by(&chuck, &["promote", "0.1.0", "--to", "rc"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("rc's move is recorded"), "{printed}");
    assert!(
        printed.contains("signed by chuck") && printed.contains("it waits for a head of the store"),
        "{printed}"
    );
    assert_eq!(named(&a), None, "a move that waits moved the name");
    // A second move follows the first in the chain, which waits too.
    let (code, printed) = a.moved_by(
        &chuck,
        &["promote", "0.2.0", "--to", "rc", "--from", "0.1.0"],
    );
    assert_eq!(code, 0, "{printed}");
    assert_eq!(named(&a), None, "a move that waits moved the name");
    let again = &["promote", "0.2.0", "--to", "rc"][..];
    assert_eq!(a.answer(For::Promote, again)["asked"], "there");
    assert_eq!(named(&a), None, "the ask moved the name before the head");

    writes_unsigned_head(&a);
    let domain = timber_core::domain::read(&a.ledger().entries().unwrap())
        .unwrap()
        .expect("chuck's domain");
    assert_eq!(
        domain.counted_heads,
        [],
        "a head counts with no machine's signature"
    );
    assert_eq!(domain.uncounted_heads.len(), 1);
    let (code, printed) = a.run(For::Promote, again);
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.contains("it waits for a head of the store")
            && !printed.contains("it counts for good"),
        "{printed}"
    );
    assert_eq!(named(&a), None, "a move that waits moved the name");

    // Checkout B reads the same chain from the drive's store, and its own
    // layout is untouched.
    let ours = read_by(&a);
    assert_eq!(ours.0.to.index, second);
    assert_eq!(ours.0.from.as_ref().map(|f| &f.index), Some(&first));
    assert_eq!((ours.1.len(), &ours.2), (2, &Read::Source));
    assert_eq!(read_by(&b), ours, "machine B read another chain");
    assert_eq!(
        b.repo.git(&["for-each-ref", "refs/timber/ledger"]),
        "",
        "a ref under refs/timber/ledger/ was written"
    );
    assert_eq!(files(&b.layout()), before, "machine B's layout was touched");
}

/// The desk's key is a machine's in the owner's domain: timber writes the
/// store's head right after the owner's move, so the move counts for good
/// with its record and the layout's name moves.
#[test]
fn an_owners_move_counts_for_good_with_its_record_where_the_hosts_key_is_a_machines() {
    let Two {
        a,
        chuck,
        desk,
        indexes: [first, _],
        _scratch,
        ..
    } = two();
    chuck.adds_machine(&a.ledger(), DESK, &desk);
    let (code, printed) = a.moved_by(&chuck, &["promote", "0.1.0", "--to", "rc"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("it counts for good"), "{printed}");
    assert_eq!(named(&a), Some(first));
    let domain = timber_core::domain::read(&a.ledger().entries().unwrap())
        .unwrap()
        .expect("chuck's domain");
    assert_eq!(domain.uncounted_heads, []);
    assert!(!domain.counted_heads.is_empty(), "no head was written");
}
