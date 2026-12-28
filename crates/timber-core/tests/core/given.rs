//! The head of another tool's store taken into the host's own ledger, over
//! the fake ledger, software keys and a made-up tool's tree (store-heads).

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::json;
use timber_core::domain::{
    self, ask_person_key, ask_revoke, domain_made, machine_registered, machine_revoked, Domain,
    Revocation, NAMESPACE,
};
use timber_core::given::{take, GivenHead, NotTaken, Taken};
use timber_fakes::{Fakes, SignerOp, SoftKey, SoftType, ToolTree, NOW};
use timber_seams::domain::{Entry, KeyEvent, Root, Sshsig};
use timber_seams::keys::{HeldHead, Place, Standing};
use timber_seams::{Seam, SeamError, Signer, SignerId, Source};
use timber_verify::export::{chain_of, Document};

const AT: &str = "2026-12-13T09:00:00Z";

fn key(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Plain, seed)
}

/// The owner's key, their second one, and the machine `delta`'s, the host's.
fn owner() -> SoftKey {
    key(1)
}
fn spare() -> SoftKey {
    key(2)
}
fn delta() -> SoftKey {
    key(5)
}

fn signed(key: &SoftKey, message: &[u8]) -> Sshsig {
    Sshsig::new(key.sign(NAMESPACE, message).unwrap())
}

fn read(fakes: &Fakes) -> Domain {
    domain::read(&fakes.domain.held()).unwrap().unwrap()
}

/// `key`, the key of the machine `machine`, registered by the owner.
fn registered(fakes: &Fakes, machine: &str, key: &SoftKey) -> Entry {
    let held = fakes.domain.held();
    let (id, head) = (held[0].leaf.clone(), held.last().unwrap().head());
    let message = machine_registered(&id, machine, &key.line(), None, None, &head, &id);
    fakes.domain.holds(KeyEvent::MachineRegistered {
        machine: machine.into(),
        key: key.line(),
        kms: None,
        previous: None,
        head,
        by: id,
        signature: signed(&owner(), &message),
        at: AT.into(),
    })
}

/// A host whose ledger holds the owner's two keys at entries 1 and 2 and the
/// machine `delta`'s at entry 3, and whose signer signs with delta's.
fn host() -> Fakes {
    let fakes = Fakes::new();
    fakes.domain.holds(KeyEvent::First {
        key: owner().line(),
        signature: signed(&owner(), &domain_made(&owner().line(), AT)),
        at: AT.into(),
    });
    let ask = ask_person_key(&read(&fakes), &owner().line(), &spare().line(), AT).unwrap();
    fakes.domain.holds(ask.signed(
        signed(&owner(), &ask.message),
        Some(signed(&spare(), ask.possession.as_ref().unwrap())),
    ));
    registered(&fakes, "delta", &delta());
    fakes.signer.hold(&SignerId::new("host"));
    fakes.signer.note_with(delta());
    fakes
}

/// The owner's first key revoked by the second.
fn owner_revoked(fakes: &Fakes) -> Entry {
    let gone = domain::fingerprint(&owner().line());
    let Revocation::Ask(ask) = ask_revoke(&read(fakes), &spare().line(), &gone, AT).unwrap() else {
        panic!("the key was revoked already");
    };
    let event = ask.signed(signed(&spare(), &ask.message), None);
    fakes.domain.holds(event)
}

/// The head of the made-up tool's store in `d1` at `size`, with its events
/// since the head at `from`.
fn head_of(store: &str, size: u64, from: Option<u64>) -> GivenHead {
    serde_json::from_value(ToolTree::new(7).head(store, "d1", size, from)).unwrap()
}

fn rollway(size: u64, from: Option<u64>) -> GivenHead {
    head_of("rollway", size, from)
}

/// How many texts the host's signer was asked to sign.
fn notes_signed(fakes: &Fakes) -> usize {
    let calls = fakes.signer.calls();
    let notes = calls.iter().filter(|call| call.op == SignerOp::SignNote);
    notes.count()
}

fn give(fakes: &Fakes, given: &GivenHead) -> Result<Option<Taken>, NotTaken> {
    let signer = || {
        let signer: Box<dyn Signer> = Box::new(fakes.signer.clone());
        Ok((SignerId::new("host"), signer))
    };
    let source = Source::new(Seam::Domain, "ledger");
    take(&fakes.domain, &source, &signer, given, NOW)
}

/// `given` taken, as the ledger's last entry, which counts.
fn taken(fakes: &Fakes, given: &GivenHead) -> Taken {
    let taken = give(fakes, given).unwrap().expect("a ledger");
    assert!(taken.written);
    assert_eq!(taken.entry, fakes.domain.held().last().unwrap().number);
    let domain = read(fakes);
    assert_eq!(domain.uncounted_heads, []);
    let newest = domain.newest_head(&given.store, &given.drive).unwrap();
    assert_eq!((newest.size, newest.entry), (given.size, taken.entry));
    assert_eq!(newest.machine, "delta");
    taken
}

/// The words by which `given` is refused, nothing signed and the ledger as it
/// was, and the size of the last head that the refusal names.
fn refused(fakes: &Fakes, given: &GivenHead) -> (String, Option<u64>) {
    let (before, signed) = (fakes.domain.held(), notes_signed(fakes));
    let not = give(fakes, given).expect_err("the head was taken");
    assert_eq!(fakes.domain.held(), before, "the ledger took an entry");
    assert_eq!(notes_signed(fakes), signed, "timber signed the head");
    match not.not {
        SeamError::Refused(refusal) => (
            refusal.said.unwrap_or_default(),
            not.last.map(|last| last.size),
        ),
        other => panic!("not refused: {other:?}"),
    }
}

/// How the owner's first key's yes, event 2 of Rollway's store, stands, by
/// the heads of the tool's own tree.
fn yes(fakes: &Fakes) -> Standing {
    let domain = read(fakes);
    let place = Place {
        store: "rollway".into(),
        drive: "d1".into(),
        host: "local".into(),
        number: 2,
    };
    let tree = ToolTree::new(7);
    let own = |heads: &[HeldHead]| Ok(heads.iter().map(|h| h.root == tree.root(h.size)).collect());
    domain
        .standing(&owner().line(), &domain.owner, Some(&place), &own)
        .unwrap()
}

/// The made-up tree is weir's of the same events: each root that it gives is
/// the one that weir's crate computes, so the heads of these tests are of the
/// form that a tool's own store has.
#[test]
fn the_made_up_tools_roots_are_weirs_of_its_events() {
    for (size, from) in [(2, 1), (3, 1), (3, 2)] {
        let given = rollway(size, Some(from));
        let chained = chain_of(&Document {
            store: given.drive.clone(),
            class: given.store.clone(),
            events: given.events.clone(),
            heads: Vec::new(),
            before: given.before.clone(),
            consistency: Vec::new(),
            included: Vec::new(),
        });
        let root = Root::new(STANDARD.encode(chained.roots[&size].0));
        assert_eq!(given.root, root, "size {size} from {from}");
    }
}

// Requirement: timber signs the head of another tool's store

/// The checkpoint is of the store, the size and the root that the tool gave,
/// in timber's own text, signed by the machine's key.
#[test]
fn a_given_head_is_signed_by_timber_with_the_machines_key() {
    let fakes = host();
    let given = rollway(2, None);
    taken(&fakes, &given);
    let KeyEvent::Head(head) = fakes.domain.held().last().unwrap().event.clone() else {
        panic!("the last entry is no head");
    };
    let text = format!("boomdrive.dev/rollway/d1\n2\n{}\n", given.root);
    assert_eq!(head.checkpoint, delta().sign_note(&text).unwrap());
    assert_eq!((head.size, head.root), (2, given.root));
}

// Requirement: A tool's act counts by the head that it gave

#[test]
fn a_yes_whose_head_came_before_the_revocation_stands() {
    let fakes = host();
    let entry = taken(&fakes, &rollway(2, None)).entry;
    owner_revoked(&fakes);
    assert_eq!(yes(&fakes), Standing::ForGood { entry });
}

#[test]
fn a_yes_with_no_head_before_the_revocation_does_not_stand() {
    let fakes = host();
    taken(&fakes, &rollway(1, None));
    let entry = owner_revoked(&fakes).number;
    assert_eq!(yes(&fakes), Standing::Revoked { entry });
    taken(&fakes, &rollway(2, Some(1)));
    assert_eq!(yes(&fakes), Standing::Revoked { entry });
}

// Requirement: A given head goes on from the last one of its store

#[test]
fn a_head_goes_on_from_the_last_one_by_its_events_since() {
    let fakes = host();
    taken(&fakes, &rollway(1, None));
    taken(&fakes, &rollway(2, Some(1)));
    taken(&fakes, &rollway(3, Some(2)));
}

#[test]
fn a_head_that_does_not_go_on_from_the_last_is_refused_naming_it() {
    let fakes = host();
    taken(&fakes, &rollway(2, None));
    let other = |size, from| {
        let given = ToolTree::new(9).head("rollway", "d1", size, from);
        serde_json::from_value::<GivenHead>(given).unwrap()
    };
    let with = |before: &GivenHead, events: &GivenHead| GivenHead {
        before: before.before.clone(),
        events: events.events.clone(),
        ..rollway(3, None)
    };
    let (one, two) = (rollway(3, Some(1)), rollway(3, Some(2)));
    let short = GivenHead {
        events: one.events[..1].to_vec(),
        ..one.clone()
    };
    let none = GivenHead {
        before: vec![],
        ..two.clone()
    };
    for (given, words) in [
        (rollway(3, None), "no event after"),
        (with(&one, &two), "another root at size 2"),
        (with(&two, &other(3, Some(2))), "another root at size 3"),
        (other(3, Some(2)), "another root at size 2"),
        (short, "no root at size 3"),
        (none, "subtrees before event 3"),
        (other(2, None), "its root is another"),
        (rollway(1, None), "a later head"),
    ] {
        let (said, last) = refused(&fakes, &given);
        assert!(said.contains(words), "{words}: {said}");
        assert!(said.contains("entry 4"), "{said}");
        assert_eq!(last, Some(2));
    }
    // Events that begin before the last head give its root too.
    taken(&fakes, &one);
}

// Requirement: A store's first head is held to what comes with it

/// The first head of a store is held to the events that come with it, and one
/// that comes with none is taken as given.
#[test]
fn a_first_head_is_held_to_the_events_that_come_with_it() {
    let with = |from: &GivenHead| GivenHead {
        before: from.before.clone(),
        events: from.events.clone(),
        ..rollway(3, None)
    };
    let other: GivenHead =
        serde_json::from_value(ToolTree::new(9).head("rollway", "d1", 3, Some(1))).unwrap();
    let fakes = host();
    let alone = GivenHead {
        events: vec![],
        ..rollway(3, Some(2))
    };
    for given in [with(&other), alone] {
        let (said, last) = refused(&fakes, &given);
        assert!(said.contains("do not give it"), "{said}");
        assert_eq!(last, None);
    }
    taken(&fakes, &rollway(3, Some(1)));
    taken(&host(), &rollway(3, None));
}

// Requirement: A given head is checked before it is written

#[test]
fn a_name_of_no_stores_form_is_refused_and_nothing_is_signed() {
    let fakes = host();
    let long = "a".repeat(33);
    for store in ["", "Rollway", "7up", "a/b", "a\nb", "a b", &long] {
        let given = GivenHead {
            store: store.into(),
            ..rollway(2, None)
        };
        assert!(refused(&fakes, &given).0.contains("names no store"));
    }
    for drive in ["", "local/hst-0", "d1\n12", "d 1"] {
        let given = GivenHead {
            drive: drive.into(),
            ..rollway(2, None)
        };
        assert!(refused(&fakes, &given).0.contains("names no drive"));
    }
}

#[test]
fn a_head_of_timbers_own_store_is_refused() {
    let (said, _) = refused(&host(), &head_of("timber", 2, None));
    assert!(said.contains("its own store"), "{said}");
}

#[test]
fn a_head_of_no_event_or_of_no_root_is_refused() {
    let fakes = host();
    let none = GivenHead {
        size: 0,
        ..rollway(2, None)
    };
    assert!(refused(&fakes, &none).0.contains("no event"));
    let past = GivenHead {
        size: 9_007_199_254_740_992,
        ..rollway(2, None)
    };
    assert!(refused(&fakes, &past).0.contains("the largest"));
    for (root, words) in [("AA==", "not 32 bytes"), ("a\nb", "no base64")] {
        let given = GivenHead {
            root: Root::new(root),
            ..rollway(2, None)
        };
        let (said, _) = refused(&fakes, &given);
        assert!(said.contains(words), "{said}");
    }
}

/// The host's signer holds the owner's key, or one that the ledger never held:
/// neither signs a store's head.
#[test]
fn a_host_whose_key_is_no_machines_signs_no_head_and_is_told_its_key() {
    for by in [owner(), key(6)] {
        let fakes = host();
        fakes.signer.note_with(by.clone());
        let (said, _) = refused(&fakes, &rollway(2, None));
        assert!(said.contains("stands for no machine"), "{said}");
        assert!(said.contains("timber init --key"), "{said}");
        assert!(said.contains(&domain::fingerprint(&by.line())), "{said}");
    }
}

#[test]
fn a_host_whose_machine_key_was_revoked_signs_no_head() {
    let fakes = host();
    let held = fakes.domain.held();
    let (id, three) = (held[0].leaf.clone(), held[2].clone());
    let head = three.head();
    let line = delta().line();
    let message = machine_revoked(&id, "delta", &line, &three.leaf, &head, &id);
    fakes.domain.holds(KeyEvent::MachineRevoked {
        machine: "delta".into(),
        key: line,
        previous: three.leaf,
        head,
        by: id,
        signature: signed(&owner(), &message),
        at: AT.into(),
    });
    let (said, _) = refused(&fakes, &rollway(2, None));
    assert!(said.contains("revoked by entry 4"), "{said}");
    assert!(said.contains("timber keys add --machine"), "{said}");
}

// Requirement: A given head that the ledger holds is written once

#[test]
fn the_same_head_twice_is_one_entry() {
    let fakes = host();
    let first = taken(&fakes, &rollway(1, None));
    taken(&fakes, &rollway(2, Some(1)));
    let before = fakes.domain.held();
    let again = give(&fakes, &rollway(1, None)).unwrap().unwrap();
    assert_eq!((again.entry, again.written), (first.entry, false));
    let again = give(&fakes, &rollway(2, Some(1))).unwrap().unwrap();
    assert_eq!((again.entry, again.written), (first.entry + 1, false));
    assert_eq!(fakes.domain.held(), before);
}

/// Another writer's head comes between the read and the append: the head is
/// checked again over the ledger as it is then, and written after it.
#[test]
fn a_ledger_that_moved_since_it_was_read_is_read_again() {
    let events = |given: &GivenHead| {
        let fakes = host();
        taken(&fakes, given);
        fakes.domain.held().last().unwrap().event.clone()
    };
    let fakes = host();
    fakes.domain.cut_in(events(&head_of("boom", 2, None)));
    assert_eq!(taken(&fakes, &rollway(2, None)).entry, 5);
    // The one that came between is of the same store, and at its size.
    let fakes = host();
    fakes.domain.cut_in(events(&rollway(2, None)));
    let answer = give(&fakes, &rollway(2, None)).unwrap().unwrap();
    assert_eq!((answer.entry, answer.written), (4, false));
    assert_eq!(fakes.domain.held().len(), 4);
}

// Requirement: A host with no ledger takes no given head

#[test]
fn a_host_with_no_ledger_takes_none_and_makes_none() {
    let fakes = Fakes::new();
    assert_eq!(give(&fakes, &rollway(2, None)), Ok(None));
    assert_eq!(fakes.domain.held(), []);
}

/// A field that the form does not know is refused, a text or a signature to
/// write in place of timber's own among them.
#[test]
fn a_given_head_takes_no_other_field() {
    let mut signed = ToolTree::new(7).head("rollway", "d1", 2, None);
    signed["checkpoint"] = json!("boomdrive.dev/rollway/d1\n2\n");
    assert!(serde_json::from_value::<GivenHead>(signed).is_err());
    let mut given = ToolTree::new(7).head("rollway", "d1", 2, None);
    given["at"] = json!(AT);
    assert!(serde_json::from_value::<GivenHead>(given).is_err());
}
