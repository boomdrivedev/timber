//! The trust domain ledger's group: entries answered in order from the
//! first, each with its number and a leaf that two reads give alike; an
//! append after its head held at the next number; an append after another
//! head refused naming the head, and of two appends after one head the
//! first held and the second refused naming it; an empty ledger answering
//! an empty list; and a ledger the rig makes unreachable answering
//! unreadable with its words
//! (each-principals-key-events-form-their-own-chain, 58, 59).
//!
//! The group writes its own key events, each of the published set's form,
//! a key line and an armored signature made by a key made in software
//! (every-tool-takes-a-passkey-and-both-security-key-types): a ledger
//! holds them and checks no signature, which the core's read of the
//! domain does.

use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::{Entry, Head, KeyEvent, Ledger, Principal, Sshsig};
use timber_seams::{Seam, SeamError, Why};

use crate::seams::unreadable;
use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "domain";

/// A trust domain's ledger, made new for each scenario.
pub trait DomainRig: Rig {
    fn ledger(&self) -> &dyn Ledger;

    /// The ledger made unreachable, and the words it answers with: every
    /// operation unreadable with them.
    fn unreachable(&self) -> String;
}

pub fn scenarios() -> Vec<Scenario<dyn DomainRig>> {
    vec![
        Scenario {
            name: "entries in order from the first, alike on every read",
            plays: None,
            cites: &[57],
            run: entries_in_order_alike_on_every_read,
        },
        Scenario {
            name: "an append after its head held at the next number",
            plays: None,
            cites: &[57],
            run: an_append_after_its_head,
        },
        Scenario {
            name: "an append after another head refused naming the head",
            plays: None,
            cites: &[58],
            run: an_append_after_another_head,
        },
        Scenario {
            name: "a stale head",
            plays: None,
            cites: &[58],
            run: a_stale_head,
        },
        Scenario {
            name: "an empty ledger",
            plays: None,
            cites: &[58],
            run: an_empty_ledger,
        },
        Scenario {
            name: "a ledger that cannot be reached",
            plays: None,
            cites: &[58, 59],
            run: a_ledger_that_cannot_be_reached,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
    ]
}

/// The namespace the group's keys sign in.
const NAMESPACE: &str = "timber-key";

/// The key made in software from `seed`, of the first security key type.
fn key(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Ed25519Sk, seed)
}

/// `key`'s signature over `words`.
fn signed(key: &SoftKey, words: &str) -> Sshsig {
    Sshsig::new(
        key.sign(NAMESPACE, words.as_bytes())
            .expect("a software key signs"),
    )
}

/// A domain's first entry, registering the key made from `seed`.
fn first(seed: u8) -> KeyEvent {
    let key = key(seed);
    KeyEvent::First {
        key: key.line(),
        signature: signed(&key, &format!("the first entry of {seed}")),
        at: "2026-12-13T09:00:00Z".into(),
    }
}

/// A later key of the owner whose first entry is `first`, the key made
/// from `seed`, signed after `head`.
fn later(first: &Entry, head: &Head, seed: u8) -> KeyEvent {
    let new = key(seed);
    KeyEvent::Later {
        principal: Principal::Owner(first.leaf.clone()),
        key: new.line(),
        previous: first.leaf.clone(),
        head: head.clone(),
        signature: signed(&key(1), &format!("registered {seed} after {head}")),
        possession: signed(&new, &format!("holds {seed}")),
        at: "2026-12-13T09:01:00Z".into(),
    }
}

/// That `answer` was refused by the ledger naming `head` as its head.
fn refused_naming(answer: Result<Entry, SeamError>, head: Option<Head>, asked: &str) {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source.seam, Seam::Domain, "{asked} answered {r:?}");
            assert_eq!(
                r.why,
                Why::NotLedgersHead { head },
                "{asked} named another head"
            );
        }
        other => panic!("{asked} answered {other:?}, not refused naming the head"),
    }
}

fn entries_in_order_alike_on_every_read(rig: &dyn DomainRig) {
    let ledger = rig.ledger();
    let one = ok(ledger.append(None, &first(1)), "append of the first entry");
    let two_event = later(&one, &one.head(), 2);
    let two = ok(
        ledger.append(Some(&one.head()), &two_event),
        "append after the first entry",
    );
    let read = ok(ledger.entries(), "entries");
    let again = ok(ledger.entries(), "entries read again");
    assert_eq!(read, again, "two reads of the entries differ");
    assert_eq!(
        read,
        [one.clone(), two.clone()],
        "entries are not as appended"
    );
    let numbers: Vec<u64> = read.iter().map(|e| e.number).collect();
    assert_eq!(numbers, [1, 2], "entries are not numbered from the first");
    assert_ne!(one.leaf, two.leaf, "two entries share a leaf");
    assert_eq!(read[0].event, first(1));
    assert_eq!(read[1].event, two_event);
}

fn an_append_after_its_head(rig: &dyn DomainRig) {
    let ledger = rig.ledger();
    let one = ok(ledger.append(None, &first(1)), "append to an empty ledger");
    assert_eq!(one.number, 1, "the first entry is not entry 1");
    let event = later(&one, &one.head(), 2);
    let two = ok(
        ledger.append(Some(&one.head()), &event),
        "append after the head",
    );
    assert_eq!(
        two.number, 2,
        "an append after the head is not the next number"
    );
    assert_eq!(two.event, event);
    assert_eq!(ok(ledger.entries(), "entries"), [one, two]);
}

fn an_append_after_another_head(rig: &dyn DomainRig) {
    let ledger = rig.ledger();
    let made_up = Head {
        number: 1,
        leaf: timber_seams::Digest::of(b"no entry of this ledger"),
    };
    refused_naming(
        ledger.append(Some(&made_up), &first(1)),
        None,
        "append to an empty ledger after a head it never had",
    );
    assert_eq!(
        ok(ledger.entries(), "entries"),
        [],
        "a refused append was held"
    );

    let one = ok(ledger.append(None, &first(1)), "append of the first entry");
    let two = ok(
        ledger.append(Some(&one.head()), &later(&one, &one.head(), 2)),
        "append after the first entry",
    );
    refused_naming(
        ledger.append(Some(&one.head()), &later(&one, &one.head(), 3)),
        Some(two.head()),
        "append after a head the ledger moved past",
    );
    refused_naming(
        ledger.append(None, &first(4)),
        Some(two.head()),
        "append after no head to a ledger holding entries",
    );
    assert_eq!(
        ok(ledger.entries(), "entries"),
        [one, two],
        "a refused append changed the entries"
    );
}

fn a_stale_head(rig: &dyn DomainRig) {
    let ledger = rig.ledger();
    let one = ok(ledger.append(None, &first(1)), "append of the first entry");
    let head = one.head();
    let held = ok(
        ledger.append(Some(&head), &later(&one, &head, 2)),
        "the first append after the head",
    );
    refused_naming(
        ledger.append(Some(&head), &later(&one, &head, 3)),
        Some(held.head()),
        "the second append after the same head",
    );
    assert_eq!(ok(ledger.entries(), "entries"), [one, held]);
}

fn an_empty_ledger(rig: &dyn DomainRig) {
    assert_eq!(
        ok(rig.ledger().entries(), "entries of an empty ledger"),
        [],
        "an empty ledger answered entries"
    );
}

fn a_ledger_that_cannot_be_reached(rig: &dyn DomainRig) {
    let words = rig.unreachable();
    let ledger = rig.ledger();
    unreadable(ledger.entries(), Seam::Domain, &words, "entries");
    unreadable(
        ledger.append(None, &first(1)),
        Seam::Domain,
        &words,
        "append",
    );
}
