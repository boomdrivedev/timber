//! The host's local trust domain over the fake ledger and keys made in
//! software, which sign as a security key signs: the domain read from its
//! entries, each counted only with its proof, and `timber init`
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! a-key-event-counts-only-with-its-domains-proof).

use timber_core::domain::{self, check, holds, owner_registered, read, Domain, NAMESPACE};
use timber_fakes::{FakeDomainLedger, SoftKey, SoftType};
use timber_seams::domain::{Entry, Head, KeyEvent, Ledger, Principal, Sshsig};
use timber_seams::{Digest, Seam, SeamError};

const AT: &str = "2026-12-13T09:00:00Z";
const LATER_AT: &str = "2026-12-13T09:01:00Z";

fn ed(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Ed25519Sk, seed)
}

fn ecdsa(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::EcdsaSk, seed)
}

/// `key`'s signature over `message` in `namespace`.
fn signed_in(key: &SoftKey, namespace: &str, message: &[u8]) -> Sshsig {
    Sshsig::new(key.sign(namespace, message).unwrap())
}

fn signed(key: &SoftKey, message: &[u8]) -> Sshsig {
    signed_in(key, NAMESPACE, message)
}

/// The domain's first entry, registering `key`, signed by it.
fn first(key: &SoftKey) -> KeyEvent {
    KeyEvent::First {
        key: key.line(),
        signature: signed(key, &domain::domain_made(&key.line(), AT)),
        at: AT.into(),
    }
}

/// The owner's later key `new` in the domain whose first entry is
/// `first`, after `head`, its previous key event `previous`, signed by
/// `by` and by `possessed`, each as the test chooses.
fn later_by(
    first: &Entry,
    previous: &Digest,
    head: &Head,
    new: &SoftKey,
    by: &SoftKey,
    possessed: &SoftKey,
) -> KeyEvent {
    let domain = &first.leaf;
    KeyEvent::Later {
        principal: Principal::Owner(domain.clone()),
        key: new.line(),
        previous: previous.clone(),
        head: head.clone(),
        signature: signed(by, &owner_registered(domain, &new.line(), previous, head)),
        possession: signed(possessed, &holds(domain, &new.line())),
        at: LATER_AT.into(),
    }
}

/// The owner's later key `new` after the first entry, signed by `by` and
/// by itself.
fn later(first: &Entry, new: &SoftKey, by: &SoftKey) -> KeyEvent {
    later_by(first, &first.leaf, &first.head(), new, by, new)
}

fn domain_of(ledger: &FakeDomainLedger) -> Domain {
    read(&ledger.entries().unwrap())
        .unwrap()
        .expect("the ledger holds a domain")
}

// Requirement: The domain's digest is the leaf of its first entry

#[test]
fn the_domains_digest_and_its_owners_id_are_the_leaf_of_its_first_entry() {
    let ledger = FakeDomainLedger::new();
    assert_eq!(read(&ledger.entries().unwrap()), Ok(None));
    let one = ledger.holds(first(&ed(1)));
    let domain = domain_of(&ledger);
    assert_eq!(domain.digest, one.leaf);
    assert_eq!(domain.owner, one.leaf);
    assert_eq!(domain.last_key_event, one.leaf);
    assert_eq!(domain.head, one.head());
    assert_eq!(domain.keys.len(), 1);
    assert_eq!(domain.keys[0].key, ed(1).line());
    assert_eq!(domain.keys[0].entry, 1);
    assert!(domain.keys[0].fingerprint.starts_with("SHA256:"));
    assert_eq!(domain.uncounted, []);
}

#[test]
fn a_second_key_signed_by_the_owner_and_by_itself_counts() {
    for new in [ecdsa(2), ed(2)] {
        let ledger = FakeDomainLedger::new();
        let one = ledger.holds(first(&ed(1)));
        let two = ledger.holds(later(&one, &new, &ed(1)));
        let domain = domain_of(&ledger);
        let keys: Vec<_> = domain
            .keys
            .iter()
            .map(|k| (k.key.clone(), k.entry))
            .collect();
        assert_eq!(keys, [(ed(1).line(), 1), (new.line(), 2)]);
        assert_eq!(domain.last_key_event, two.leaf);
        assert_eq!(domain.head, two.head());
        assert_eq!(domain.uncounted, []);
    }
}

// Requirement: An entry counts only with the domain's proof

/// `event`, the ledger's second entry after `first(ed(1))`, counts for
/// nothing: the domain holds the owner's first key alone, and names entry
/// 2 among its uncounted with words holding `why`.
fn counts_for_nothing(event: impl FnOnce(&Entry) -> KeyEvent, why: &str) {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&ed(1)));
    let two = ledger.holds(event(&one));
    let domain = domain_of(&ledger);
    assert_eq!(domain.keys.len(), 1, "{:?}", domain.keys);
    assert_eq!(domain.last_key_event, one.leaf);
    assert_eq!(
        domain.head,
        two.head(),
        "the head is the ledger's last entry"
    );
    assert_eq!(domain.uncounted.len(), 1, "{:?}", domain.uncounted);
    assert_eq!(domain.uncounted[0].entry, 2);
    assert!(
        domain.uncounted[0].why.contains(why),
        "{:?}",
        domain.uncounted
    );
}

#[test]
fn a_second_key_with_no_signature_of_its_own_counts_for_nothing() {
    counts_for_nothing(
        |one| later_by(one, &one.leaf, &one.head(), &ecdsa(2), &ed(1), &ecdsa(3)),
        "its new key's own signature does not count",
    );
}

#[test]
fn a_signature_in_another_namespace_counts_for_nothing() {
    counts_for_nothing(
        |one| {
            let KeyEvent::Later {
                principal,
                key,
                previous,
                head,
                possession,
                at,
                ..
            } = later(one, &ecdsa(2), &ed(1))
            else {
                unreachable!()
            };
            let message = owner_registered(&one.leaf, &key, &previous, &head);
            KeyEvent::Later {
                signature: signed_in(&ed(1), "boom", &message),
                principal,
                key,
                previous,
                head,
                possession,
                at,
            }
        },
        "namespace boom",
    );
}

#[test]
fn a_signature_made_with_no_one_present_counts_for_nothing() {
    counts_for_nothing(
        |one| later(one, &ecdsa(2), &ed(1).absent()),
        "user-presence flag is unset",
    );
}

#[test]
fn a_second_key_signed_by_no_owner_key_counts_for_nothing() {
    counts_for_nothing(
        |one| later(one, &ecdsa(2), &ed(9)),
        "by no standing owner key",
    );
}

#[test]
fn a_later_key_that_names_another_place_in_the_chain_counts_for_nothing() {
    counts_for_nothing(
        |one| {
            later_by(
                one,
                &Digest::of(b"another key event"),
                &one.head(),
                &ecdsa(2),
                &ed(1),
                &ecdsa(2),
            )
        },
        "previous key event",
    );
    counts_for_nothing(
        |one| {
            let head = Head {
                number: 1,
                leaf: Digest::of(b"another ledger's first entry"),
            };
            later_by(one, &one.leaf, &head, &ecdsa(2), &ed(1), &ecdsa(2))
        },
        "which the ledger does not hold there",
    );
}

#[test]
fn the_owners_first_key_registered_again_counts_for_nothing() {
    counts_for_nothing(|one| later(one, &ed(1), &ed(1)), "holds or held already");
}

#[test]
fn an_event_the_core_does_not_read_counts_for_nothing() {
    counts_for_nothing(
        |_| KeyEvent::Unmapped {
            name: "v2.MachineKeyRegistered".into(),
        },
        "v2.MachineKeyRegistered",
    );
}

// Requirement: A first entry that does not count leaves the ledger unreadable

#[test]
fn a_first_entry_signed_over_another_keys_message_leaves_the_ledger_unreadable() {
    let ledger = FakeDomainLedger::new();
    let (key, other) = (ed(1), ed(2));
    ledger.holds(KeyEvent::First {
        key: key.line(),
        signature: signed(&key, &domain::domain_made(&other.line(), AT)),
        at: AT.into(),
    });
    let held = ledger.held();
    let answer = read(&ledger.entries().unwrap());
    let Err(SeamError::Unreadable(unreadable)) = &answer else {
        panic!("a first entry signed over other fields answered {answer:?}");
    };
    assert_eq!(unreadable.source.seam, Seam::Domain);
    assert!(unreadable.what.contains("entry 1"), "{unreadable:?}");
    let said = unreadable.said.as_deref().unwrap_or_default();
    assert!(said.contains("signature"), "{said}");
    assert_eq!(ledger.held(), held, "reading the ledger wrote it");
}

#[test]
fn a_first_entry_with_no_one_present_or_another_event_leaves_no_domain() {
    for event in [
        first(&ed(1).absent()),
        KeyEvent::Unmapped {
            name: "v2.MachineKeyRegistered".into(),
        },
    ] {
        let ledger = FakeDomainLedger::new();
        ledger.holds(event.clone());
        assert!(
            matches!(
                read(&ledger.entries().unwrap()),
                Err(SeamError::Unreadable(_))
            ),
            "{event:?}"
        );
    }
}

#[test]
fn check_holds_an_entry_to_reads_rules_before_its_append() {
    assert_eq!(check(None, &first(&ed(1))), Ok(()));
    assert!(check(None, &first(&ed(1).absent())).is_err());

    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&ed(1)));
    let domain = domain_of(&ledger);
    assert_eq!(
        check(Some(&domain), &later(&one, &ecdsa(2), &ed(1))),
        Ok(())
    );
    let stale = later_by(
        &one,
        &one.leaf,
        &Head {
            number: 1,
            leaf: Digest::of(b"a head the domain was not read at"),
        },
        &ecdsa(2),
        &ed(1),
        &ecdsa(2),
    );
    assert!(check(Some(&domain), &stale).is_err());
    assert!(check(Some(&domain), &first(&ed(3))).is_err());
}
