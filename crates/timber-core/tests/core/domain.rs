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

// timber init, over the fake ledger and software keys named by their
// files, the ask scripted.

use std::path::PathBuf;

use timber_core::domain::{init, InitAsk, Initialized, ONE_OWNER_KEY};
use timber_fakes::SoftKeys;
use timber_seams::Why;
use weir_sign::Key;

/// Software keys by their files: `a`, `b` and `c`, security keys of
/// both types, `x`, a security key no ledger holds, and `plain`, an
/// `ssh-ed25519` key.
fn soft_keys() -> SoftKeys {
    let keys = SoftKeys::new();
    keys.add("a", ed(1));
    keys.add("b", ecdsa(2));
    keys.add("c", ed(3));
    keys.add("x", ed(9));
    keys.add("plain", SoftKey::new(SoftType::Plain, 4));
    keys
}

fn ask_of(key: Option<&str>, second: Option<&str>) -> InitAsk {
    InitAsk {
        key: key.map(Key::at),
        second_key: second.map(Key::at),
        at: AT.into(),
    }
}

/// `timber init` with `key` and `second`, the ask never answered.
fn run(
    ledger: &FakeDomainLedger,
    keys: &SoftKeys,
    key: Option<&str>,
    second: Option<&str>,
) -> Result<Initialized, SeamError> {
    init(ledger, keys, &mut || None, &ask_of(key, second))
}

/// The words of a refusal, which must be one.
fn refusal(answer: Result<Initialized, SeamError>) -> String {
    match answer {
        Err(SeamError::Refused(refused)) => refused.said.unwrap_or_default(),
        other => panic!("the init was not refused: {other:?}"),
    }
}

// Requirement: timber init writes the domain's first entry

#[test]
fn init_on_a_host_with_no_domain_writes_the_first_entry() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let made = run(&ledger, &keys, Some("a"), None).unwrap();
    let held = ledger.held();
    assert_eq!(held.len(), 1);
    let KeyEvent::First { key, signature, at } = &held[0].event else {
        panic!("the first entry is {:?}", held[0].event);
    };
    assert_eq!((key, at.as_str()), (&ed(1).line(), AT));
    assert!(signature
        .as_str()
        .starts_with("-----BEGIN SSH SIGNATURE-----"));
    assert_eq!(made.domain.digest, held[0].leaf);
    assert_eq!(made.domain.owner, held[0].leaf);
    assert_eq!(made.written, held);
    assert_eq!(made.refused, None);
    assert_eq!(
        keys.told(),
        ["touch your security key to sign the domain's first entry\n"]
    );
}

// Requirement: timber init answers the domain a host already has

#[test]
fn init_run_twice_answers_the_same_domain_and_writes_nothing() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let made = run(&ledger, &keys, Some("a"), None).unwrap();
    let (held, asked) = (ledger.held(), keys.asked().len());
    let mut was_asked = false;
    let again = init(
        &ledger,
        &keys,
        &mut || {
            was_asked = true;
            None
        },
        &ask_of(None, None),
    )
    .unwrap();
    assert_eq!(again.domain.digest, made.domain.digest);
    assert_eq!(again.domain.keys, made.domain.keys);
    assert_eq!(again.written, []);
    assert_eq!(ledger.held(), held, "the ledger changed");
    assert_eq!(keys.asked().len(), asked, "a key was asked to sign");
    assert!(
        !was_asked,
        "the second key was asked with no key to sign it"
    );
}

// Requirement: A host with no domain names the owner's key

#[test]
fn init_with_no_key_on_a_host_with_no_domain_is_refused_naming_key() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let said = refusal(run(&ledger, &keys, None, None));
    assert!(
        said.contains("no trust domain") && said.contains("--key"),
        "{said}"
    );
    assert_eq!(ledger.held(), []);
}

// Requirement: An owner's key is a security key

#[test]
fn a_plain_key_or_one_with_no_public_half_is_refused_before_any_key_signs() {
    for (key, second, names) in [
        (Some("plain"), None, ["plain", "ssh-ed25519"]),
        (Some("a"), Some("plain"), ["plain", "ssh-ed25519"]),
        (Some("nowhere"), None, ["nowhere.pub", "--key"]),
        (Some("a"), Some("nowhere"), ["nowhere.pub", "--second-key"]),
    ] {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let said = refusal(run(&ledger, &keys, key, second));
        for name in names {
            assert!(said.contains(name), "{said} names no {name}");
        }
        assert_eq!(keys.asked(), [], "a key was asked to sign");
        assert_eq!(ledger.held(), []);
    }
}

// Requirement: timber init registers the owner's second key

#[test]
fn both_keys_at_the_first_run_are_registered_with_no_warning() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let made = run(&ledger, &keys, Some("a"), Some("b")).unwrap();
    let held = ledger.held();
    assert_eq!(held.len(), 2);
    let KeyEvent::Later {
        key,
        signature,
        possession,
        previous,
        head,
        ..
    } = &held[1].event
    else {
        panic!("the second entry is {:?}", held[1].event);
    };
    assert_eq!(key, &ecdsa(2).line());
    assert_eq!(previous, &held[0].leaf);
    assert_eq!(head, &held[0].head());
    let message = owner_registered(&held[0].leaf, key, previous, head);
    assert!(
        weir_sign::verify(NAMESPACE, &ed(1).public_key(), &message, signature.as_str()).is_ok()
    );
    let held_message = holds(&held[0].leaf, key);
    assert!(weir_sign::verify(
        NAMESPACE,
        &ecdsa(2).public_key(),
        &held_message,
        possession.as_str()
    )
    .is_ok());
    let lines: Vec<_> = made
        .domain
        .keys
        .iter()
        .map(|k| (k.key.clone(), k.entry))
        .collect();
    assert_eq!(lines, [(ed(1).line(), 1), (ecdsa(2).line(), 2)]);
    assert_eq!(made.written, held);
    assert_eq!(made.warning, None);
}

#[test]
fn the_second_key_at_a_later_run_is_the_next_entry_and_the_digest_stands() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let made = run(&ledger, &keys, Some("a"), None).unwrap();
    let later = run(&ledger, &keys, Some("a"), Some("b")).unwrap();
    assert_eq!(later.domain.digest, made.domain.digest);
    assert_eq!(later.written.len(), 1);
    assert_eq!(later.written[0].number, 2);
    assert_eq!(later.written[0].event.key(), Some(&ecdsa(2).line()));
    assert_eq!(later.domain.keys.len(), 2);
    assert_eq!(later.warning, None);
}

// Requirement: timber init asks for the second key on a terminal

#[test]
fn the_ask_answered_registers_the_key_it_names() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let mut asked = 0;
    let made = init(
        &ledger,
        &keys,
        &mut || {
            asked += 1;
            Some(Key::at("b"))
        },
        &ask_of(Some("a"), None),
    )
    .unwrap();
    assert_eq!(asked, 1);
    assert_eq!(ledger.held().len(), 2);
    assert_eq!(made.domain.keys.len(), 2);
    assert_eq!(made.warning, None);
}

#[test]
fn the_ask_passed_over_writes_the_first_entry_alone_and_warns() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let mut asked = 0;
    let made = init(
        &ledger,
        &keys,
        &mut || {
            asked += 1;
            None
        },
        &ask_of(Some("a"), None),
    )
    .unwrap();
    assert_eq!(asked, 1);
    assert_eq!(ledger.held().len(), 1);
    assert_eq!(made.warning.as_deref(), Some(ONE_OWNER_KEY));
}

#[test]
fn no_ask_is_made_with_no_key_to_sign_the_second() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    run(&ledger, &keys, Some("a"), None).unwrap();
    let held = ledger.held();
    let mut asked = 0;
    let answer = init(
        &ledger,
        &keys,
        &mut || {
            asked += 1;
            Some(Key::at("b"))
        },
        &ask_of(None, None),
    )
    .unwrap();
    assert_eq!(asked, 0, "the second key was asked with no key to sign it");
    assert_eq!(answer.domain.digest, held[0].leaf);
    assert_eq!(answer.written, []);
    assert_eq!(ledger.held(), held);
    assert_eq!(answer.warning.as_deref(), Some(ONE_OWNER_KEY));
}

#[test]
fn no_ask_is_made_where_the_second_key_is_named_or_two_keys_stand() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let mut asked = 0;
    init(
        &ledger,
        &keys,
        &mut || {
            asked += 1;
            None
        },
        &ask_of(Some("a"), Some("b")),
    )
    .unwrap();
    init(
        &ledger,
        &keys,
        &mut || {
            asked += 1;
            None
        },
        &ask_of(Some("a"), None),
    )
    .unwrap();
    assert_eq!(asked, 0);
}

// Requirement: timber init warns while one key signs as an owner

#[test]
fn init_over_a_second_key_with_no_signature_of_its_own_answers_one_owner_key_and_warns() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let one = ledger.holds(first(&ed(1)));
    ledger.holds(later_by(
        &one,
        &one.leaf,
        &one.head(),
        &ecdsa(2),
        &ed(1),
        &ecdsa(3),
    ));
    let held = ledger.held();
    for key in [None, Some("a")] {
        let answer = run(&ledger, &keys, key, None).unwrap();
        let keys_standing: Vec<_> = answer
            .domain
            .keys
            .iter()
            .map(|k| (k.key.clone(), k.entry))
            .collect();
        assert_eq!(keys_standing, [(ed(1).line(), 1)], "{key:?}");
        assert_eq!(answer.domain.uncounted.len(), 1, "{key:?}");
        assert_eq!(answer.domain.uncounted[0].entry, 2, "{key:?}");
        assert_eq!(answer.warning.as_deref(), Some(ONE_OWNER_KEY), "{key:?}");
        assert_eq!(answer.written, [], "{key:?}");
        assert_eq!(ledger.held(), held, "{key:?}");
    }
}

#[test]
fn init_warns_while_one_key_signs_as_an_owner_naming_the_command() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let one = run(&ledger, &keys, Some("a"), None).unwrap();
    let warning = one.warning.expect("one owner key warns");
    assert!(warning.contains("one key signs as an owner"), "{warning}");
    assert!(
        warning.contains("a lost key leaves no owner who can sign"),
        "{warning}"
    );
    assert!(warning.contains("timber init --second-key"), "{warning}");
    let two = run(&ledger, &keys, Some("a"), Some("b")).unwrap();
    assert_eq!(two.warning, None);
    assert_eq!(run(&ledger, &keys, None, None).unwrap().warning, None);
}

// Requirement: A second key is refused before any key signs

#[test]
fn the_same_key_twice_is_refused_and_writes_nothing() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let said = refusal(run(&ledger, &keys, Some("a"), Some("a")));
    assert!(said.contains("would hold already"), "{said}");
    assert_eq!(keys.asked(), []);
    assert_eq!(ledger.held(), []);
}

#[test]
fn a_third_owner_key_is_refused_saying_two_keys_sign_as_an_owner() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    run(&ledger, &keys, Some("a"), Some("b")).unwrap();
    let (held, asked) = (ledger.held(), keys.asked().len());
    let said = refusal(run(&ledger, &keys, Some("a"), Some("c")));
    assert!(said.contains("2 keys sign as an owner"), "{said}");
    assert_eq!(ledger.held(), held);
    assert_eq!(keys.asked().len(), asked);
}

#[test]
fn a_signing_key_that_is_not_the_owners_is_refused_before_any_key_signs() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    run(&ledger, &keys, Some("a"), None).unwrap();
    let (held, asked) = (ledger.held(), keys.asked().len());
    let said = refusal(run(&ledger, &keys, Some("x"), Some("b")));
    assert!(
        said.contains("--key x") && said.contains("no standing owner key"),
        "{said}"
    );
    assert_eq!(keys.asked().len(), asked, "a key was asked to sign");
    assert_eq!(ledger.held(), held);
    let said = refusal(run(&ledger, &keys, None, Some("b")));
    assert!(said.contains("--key"), "{said}");
    let said = refusal(run(&ledger, &keys, Some("a"), Some("a")));
    assert!(said.contains("holds already"), "{said}");
    assert_eq!(keys.asked().len(), asked, "a key was asked to sign");
}

// Requirement: A key that does not sign writes nothing

#[test]
fn a_first_key_that_gives_no_signature_writes_nothing() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    keys.add("a", ed(1).silent("no touch came"));
    let said = refusal(run(&ledger, &keys, Some("a"), None));
    assert!(
        said.contains("the key a") && said.contains("no touch came"),
        "{said}"
    );
    assert_eq!(ledger.held(), []);
}

#[test]
fn a_second_key_that_gives_no_signature_leaves_the_first_entry_standing() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    keys.add("b", ecdsa(2).silent("no touch came"));
    let made = run(&ledger, &keys, Some("a"), Some("b")).unwrap();
    let Some(SeamError::Refused(refused)) = &made.refused else {
        panic!("the silent second key answered {made:?}");
    };
    let said = refused.said.as_deref().unwrap_or_default();
    assert!(
        said.contains("the key b") && said.contains("no touch came"),
        "{said}"
    );
    let held = ledger.held();
    assert_eq!(held.len(), 1);
    assert_eq!(made.domain.digest, held[0].leaf);
    assert_eq!(made.written, held);
    assert_eq!(made.warning.as_deref(), Some(ONE_OWNER_KEY));
}

// Requirement: Each owner key's entry is signed after the head its signer read

#[test]
fn an_entry_is_refused_naming_the_head_where_the_ledger_moved_while_its_keys_signed() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    run(&ledger, &keys, Some("a"), None).unwrap();
    let other = KeyEvent::Unmapped {
        name: "v2.MachineKeyRegistered".into(),
    };
    ledger.cut_in(other.clone());
    let answer = run(&ledger, &keys, Some("a"), Some("b"));
    let held = ledger.held();
    let Err(SeamError::Refused(refused)) = &answer else {
        panic!("an append after a head that moved answered {answer:?}");
    };
    assert_eq!(
        refused.why,
        Why::NotLedgersHead {
            head: Some(held[1].head())
        }
    );
    assert_eq!(held.len(), 2);
    assert_eq!(held[1].event, other, "the ledger holds the other entry");

    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    ledger.cut_in(other.clone());
    let answer = run(&ledger, &keys, Some("a"), Some("b"));
    assert!(
        matches!(&answer, Err(SeamError::Refused(r)) if matches!(r.why, Why::NotLedgersHead { .. })),
        "{answer:?}"
    );
    assert_eq!(
        ledger.held().len(),
        1,
        "the run wrote an entry after the head moved"
    );
}

// Requirement: The ledger holds no secret

#[test]
fn the_entries_of_a_new_domain_hold_public_keys_and_signatures_alone() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    run(&ledger, &keys, Some("a"), Some("b")).unwrap();
    for entry in ledger.held() {
        let event = serde_json::to_value(&entry.event).unwrap();
        let text = event.to_string();
        assert!(!text.contains("PRIVATE KEY"), "{text}");
        let key = event["key"].as_str().unwrap();
        assert!(
            key == ed(1).line().as_str() || key == ecdsa(2).line().as_str(),
            "{key} is no key's public half"
        );
        for (field, value) in event.as_object().unwrap() {
            if matches!(field.as_str(), "signature" | "possession") {
                assert!(value
                    .as_str()
                    .unwrap()
                    .starts_with("-----BEGIN SSH SIGNATURE-----"));
            }
        }
    }
    let files: Vec<PathBuf> = keys.asked().iter().map(|a| a.key.clone()).collect();
    assert_eq!(
        files,
        [PathBuf::from("a"), PathBuf::from("a"), PathBuf::from("b")]
    );
}
