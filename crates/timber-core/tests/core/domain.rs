//! The host's local trust domain over the fake ledger and plain keys made
//! in software, which mark no touch: the domain read from its
//! entries, each counted only with its proof, and `timber init`
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! a-key-event-counts-only-with-its-domains-proof).

use proptest::strategy::Strategy as _;
use timber_core::domain::{self, check, holds, owner_registered, read, Domain, NAMESPACE};
use timber_fakes::{all_own, FakeDomainLedger, SoftKey, SoftType};
use timber_seams::domain::{Entry, Head, KeyEvent, KeyLine, Ledger, Principal, Sshsig};
use timber_seams::keys::{HeldHead, Holder, Place, PrincipalKind, Standing};
use timber_seams::{Digest, Seam, SeamError, Source};

const AT: &str = "2026-12-13T09:00:00Z";
const LATER_AT: &str = "2026-12-13T09:01:00Z";

/// A person's key, a plain one, whose signature marks no touch
/// (no-gate-task-signs-with-a-persons-key), of no seed that [`spare`] or
/// [`plain`] makes a key from.
fn person(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Plain, 100 + seed)
}

/// A person's other key, a plain one.
fn spare(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Plain, 200 + seed)
}

/// A security key that no one touches, so its signature's user-presence
/// flag is unset.
fn untouched(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Ed25519Sk, seed)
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
    let one = ledger.holds(first(&person(1)));
    let domain = domain_of(&ledger);
    assert_eq!(domain.digest, one.leaf);
    assert_eq!(domain.owner, one.leaf);
    assert_eq!(domain.last_key_event, one.leaf);
    assert_eq!(domain.head, one.head());
    assert_eq!(domain.keys.len(), 1);
    assert_eq!(domain.keys[0].key, person(1).line());
    assert_eq!(domain.keys[0].entry, 1);
    assert!(domain.keys[0].fingerprint.starts_with("SHA256:"));
}

#[test]
fn a_second_key_signed_by_the_owner_and_by_itself_counts() {
    for new in [spare(2), person(2)] {
        let ledger = FakeDomainLedger::new();
        let one = ledger.holds(first(&person(1)));
        let two = ledger.holds(later(&one, &new, &person(1)));
        let domain = domain_of(&ledger);
        let keys: Vec<_> = domain
            .keys
            .iter()
            .map(|k| (k.key.clone(), k.entry))
            .collect();
        assert_eq!(keys, [(person(1).line(), 1), (new.line(), 2)]);
        assert_eq!(domain.last_key_event, two.leaf);
        assert_eq!(domain.head, two.head());
    }
}

// Requirement: An entry counts only with the domain's proof

/// The whole of `ledger` is unreadable, naming the entry `number`, words
/// holding `why`, the backup that brings the ledger back, and what a person
/// does once it is back.
fn unreadable_at(ledger: &FakeDomainLedger, number: u64, why: &str) {
    let answer = read(&ledger.held());
    let Err(SeamError::Unreadable(unreadable)) = &answer else {
        panic!("a ledger with a bad entry {number} answered {answer:?}");
    };
    assert_eq!(unreadable.source.seam, Seam::Domain);
    let said = unreadable.said.as_deref().unwrap_or_default();
    assert!(said.starts_with(&format!("entry {number}: ")), "{said}");
    assert!(said.contains(why), "{said}");
    assert!(
        said.ends_with(
            "a backup of timber's data folder brings the ledger back; once it is back, revoke \
             again each key that you revoked since that backup was made"
        ),
        "{said}"
    );
}

/// `event`, the ledger's second entry after `first(person(1))`, leaves the
/// ledger unreadable, naming entry 2 with words holding `why`.
fn refuses_the_ledger(event: impl FnOnce(&Entry) -> KeyEvent, why: &str) {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    ledger.holds(event(&one));
    unreadable_at(&ledger, 2, why);
}

#[test]
fn a_second_key_with_no_signature_of_its_own_refuses_the_ledger() {
    refuses_the_ledger(
        |one| {
            later_by(
                one,
                &one.leaf,
                &one.head(),
                &spare(2),
                &person(1),
                &spare(3),
            )
        },
        "its new key's own signature does not count",
    );
}

#[test]
fn a_signature_in_another_namespace_refuses_the_ledger() {
    refuses_the_ledger(
        |one| {
            let KeyEvent::Later {
                principal,
                key,
                previous,
                head,
                possession,
                at,
                ..
            } = later(one, &spare(2), &person(1))
            else {
                unreachable!()
            };
            let message = owner_registered(&one.leaf, &key, &previous, &head);
            KeyEvent::Later {
                signature: signed_in(&person(1), "boom", &message),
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
fn a_signature_made_with_no_one_present_refuses_the_ledger() {
    refuses_the_ledger(
        |one| later(one, &untouched(2), &person(1)),
        "user-presence flag is unset",
    );
}

#[test]
fn a_second_key_signed_by_no_owner_key_refuses_the_ledger() {
    refuses_the_ledger(
        |one| later(one, &spare(2), &person(9)),
        "by no standing owner key",
    );
}

#[test]
fn a_later_key_that_names_another_place_in_the_chain_refuses_the_ledger() {
    refuses_the_ledger(
        |one| {
            later_by(
                one,
                &Digest::of(b"another key event"),
                &one.head(),
                &spare(2),
                &person(1),
                &spare(2),
            )
        },
        "previous key event",
    );
    refuses_the_ledger(
        |one| {
            let head = Head {
                number: 1,
                leaf: Digest::of(b"another ledger's first entry"),
            };
            later_by(one, &one.leaf, &head, &spare(2), &person(1), &spare(2))
        },
        "which the ledger does not hold there",
    );
}

#[test]
fn the_owners_first_key_registered_again_refuses_the_ledger() {
    refuses_the_ledger(
        |one| later(one, &person(1), &person(1)),
        "holds or held already",
    );
}

#[test]
fn an_event_the_core_does_not_read_refuses_the_ledger() {
    refuses_the_ledger(
        |_| KeyEvent::Unmapped {
            name: "v1.MachineKeyRegistered".into(),
        },
        "v1.MachineKeyRegistered",
    );
}

/// One bad entry of each sort at the end of the same list, the owner's keys
/// `person(1)` and `spare(2)` and the machine `delta`'s `plain(5)`: the entry
/// that weir's reader refuses the ledger at, by its rules as of its commit
/// 5226c975, written here as fixed values, or none where it reads the ledger.
#[test]
fn a_ledger_is_refused_at_the_entry_that_weirs_reader_refuses_it_at() {
    type Bad = fn(&Entry, &Entry, &Entry) -> KeyEvent;
    let sorts: [(&str, Bad, Option<u64>); 13] = [
        (
            "a machine's key by the owner",
            |one, _, three| {
                machine_by(
                    one,
                    "deploy",
                    &plain(6).line(),
                    None,
                    None,
                    &three.head(),
                    &spare(2),
                )
            },
            None,
        ),
        (
            "a third key of the owner",
            |one, two, three| {
                later_by(
                    one,
                    &two.leaf,
                    &three.head(),
                    &spare(3),
                    &person(1),
                    &spare(3),
                )
            },
            None,
        ),
        (
            "a head no machine's key signed",
            |_, _, _| {
                let root = TreeHash([3; 32]);
                head_of("local", 5, root, root, &plain(6))
            },
            None,
        ),
        (
            "a head that a cloud wrote",
            |_, _, _| KeyEvent::Unmapped {
                name: "v1.HeadWritten".into(),
            },
            None,
        ),
        (
            "a key signed by no owner's key",
            |one, two, three| {
                later_by(
                    one,
                    &two.leaf,
                    &three.head(),
                    &spare(3),
                    &person(9),
                    &spare(3),
                )
            },
            Some(4),
        ),
        (
            "a key with no signature of its own",
            |one, two, three| {
                later_by(
                    one,
                    &two.leaf,
                    &three.head(),
                    &spare(3),
                    &person(1),
                    &spare(4),
                )
            },
            Some(4),
        ),
        (
            "a machine's key signed by a machine's",
            |one, _, three| {
                machine_by(
                    one,
                    "deploy",
                    &plain(6).line(),
                    None,
                    None,
                    &three.head(),
                    &plain(5),
                )
            },
            Some(4),
        ),
        (
            "another previous key event",
            |one, _, three| {
                later_by(
                    one,
                    &one.leaf,
                    &three.head(),
                    &spare(3),
                    &person(1),
                    &spare(3),
                )
            },
            Some(4),
        ),
        (
            "a head the ledger does not hold",
            |one, two, _| {
                let head = Head {
                    number: 3,
                    leaf: Digest::of(b"no entry of the ledger"),
                };
                later_by(one, &two.leaf, &head, &spare(3), &person(1), &spare(3))
            },
            Some(4),
        ),
        (
            "a key held already",
            |one, two, three| {
                later_by(
                    one,
                    &two.leaf,
                    &three.head(),
                    &plain(5),
                    &person(1),
                    &plain(5),
                )
            },
            Some(4),
        ),
        (
            "a revocation of a key not held",
            |one, two, three| {
                owner_gone(one, &spare(3).line(), &two.leaf, &three.head(), &person(1))
            },
            Some(4),
        ),
        ("a second first entry", |_, _, _| first(&person(3)), Some(4)),
        (
            "an account's event",
            |_, _, _| KeyEvent::Unmapped {
                name: "v1.DriveStarted".into(),
            },
            Some(4),
        ),
    ];
    for (sort, bad, refused_at) in sorts {
        let ledger = FakeDomainLedger::new();
        let one = ledger.holds(first(&person(1)));
        let two = ledger.holds(later(&one, &spare(2), &person(1)));
        let three = ledger.holds(machine_by(
            &one,
            "delta",
            &plain(5).line(),
            None,
            None,
            &two.head(),
            &person(1),
        ));
        assert!(read(&ledger.held()).is_ok(), "{sort}");
        ledger.holds(bad(&one, &two, &three));
        match refused_at {
            Some(number) => unreadable_at(&ledger, number, ""),
            None => {
                let domain = read(&ledger.held());
                let domain = domain
                    .unwrap_or_else(|not| panic!("{sort}: {not}"))
                    .unwrap();
                let heads = usize::from(sort.contains("head"));
                assert_eq!(domain.uncounted_heads.len(), heads, "{sort}");
            }
        }
    }
}

// Requirement: A first entry that does not count leaves the ledger unreadable

#[test]
fn a_first_entry_signed_over_another_keys_message_leaves_the_ledger_unreadable() {
    let ledger = FakeDomainLedger::new();
    let (key, other) = (person(1), person(2));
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
        first(&untouched(1)),
        KeyEvent::Unmapped {
            name: "v1.MachineKeyRegistered".into(),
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
    assert_eq!(check(None, &first(&person(1))), Ok(()));
    assert!(check(None, &first(&untouched(1))).is_err());

    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let domain = domain_of(&ledger);
    assert_eq!(
        check(Some(&domain), &later(&one, &spare(2), &person(1))),
        Ok(())
    );
    let stale = later_by(
        &one,
        &one.leaf,
        &Head {
            number: 1,
            leaf: Digest::of(b"a head the domain was not read at"),
        },
        &spare(2),
        &person(1),
        &spare(2),
    );
    assert!(check(Some(&domain), &stale).is_err());
    assert!(check(Some(&domain), &first(&person(3))).is_err());
}

// Every principal's keys: the owner's revoked, and each machine's
// registered and revoked, each counted only with the domain's proof.

use timber_core::domain::{
    machine_registered, machine_revoked, owner_revoked, HeldKey, Kind, PrincipalKeys,
};

/// A machine's key in AWS KMS, the published example's P-256 key.
const KMS_KEY: &str = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q=";

/// The ARN of a key in KMS, of the published form.
const ARN: &str = "arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

/// A machine's plain key.
fn plain(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Plain, seed)
}

/// The machine `machine`'s key `key`, with `kms` for a KMS key, after
/// `previous` and `head`, signed for the owner of the domain whose first
/// entry is `first` by `by`.
#[allow(clippy::too_many_arguments)]
fn machine_by(
    first: &Entry,
    machine: &str,
    key: &KeyLine,
    kms: Option<&str>,
    previous: Option<&Digest>,
    head: &Head,
    by: &SoftKey,
) -> KeyEvent {
    let domain = &first.leaf;
    KeyEvent::MachineRegistered {
        machine: machine.into(),
        key: key.clone(),
        kms: kms.map(str::to_string),
        previous: previous.cloned(),
        head: head.clone(),
        by: domain.clone(),
        signature: signed(
            by,
            &machine_registered(domain, machine, key, kms, previous, head, domain),
        ),
        at: LATER_AT.into(),
    }
}

/// The machine `machine`'s key `key` revoked after `previous` and `head`,
/// signed by `by`.
fn machine_gone(
    first: &Entry,
    machine: &str,
    key: &KeyLine,
    previous: &Digest,
    head: &Head,
    by: &SoftKey,
) -> KeyEvent {
    let domain = &first.leaf;
    KeyEvent::MachineRevoked {
        machine: machine.into(),
        key: key.clone(),
        previous: previous.clone(),
        head: head.clone(),
        by: domain.clone(),
        signature: signed(
            by,
            &machine_revoked(domain, machine, key, previous, head, domain),
        ),
        at: LATER_AT.into(),
    }
}

/// The owner's key `key` revoked after `previous` and `head`, signed by
/// `by`.
fn owner_gone(
    first: &Entry,
    key: &KeyLine,
    previous: &Digest,
    head: &Head,
    by: &SoftKey,
) -> KeyEvent {
    let domain = &first.leaf;
    KeyEvent::Revoked {
        principal: Principal::Owner(domain.clone()),
        key: key.clone(),
        previous: previous.clone(),
        head: head.clone(),
        signature: signed(by, &owner_revoked(domain, key, previous, head)),
        at: LATER_AT.into(),
    }
}

/// Each key of `principal`: its line, its registration and its revocation.
fn keys_of(principal: &PrincipalKeys) -> Vec<(KeyLine, u64, Option<u64>)> {
    principal
        .keys
        .iter()
        .map(
            |HeldKey {
                 key,
                 registered,
                 revoked,
                 ..
             }| (key.clone(), *registered, *revoked),
        )
        .collect()
}

// Requirement: A principal's id is its first key event's leaf

#[test]
fn the_owners_id_is_the_domains_digest_and_stands_across_its_keys() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(later(&one, &spare(2), &person(1)));
    let three = ledger.holds(owner_gone(
        &one,
        &person(1).line(),
        &two.leaf,
        &two.head(),
        &spare(2),
    ));
    let domain = domain_of(&ledger);
    assert_eq!(domain.principals.len(), 1, "{:?}", domain.principals);
    let owner = &domain.principals[0];
    assert_eq!(owner.kind, Kind::Owner);
    assert_eq!(owner.name, None);
    assert_eq!(owner.id, domain.digest);
    assert_eq!(owner.principal(), Principal::Owner(one.leaf.clone()));
    assert_eq!(owner.last_key_event, three.leaf);
    assert_eq!(
        keys_of(owner),
        [(person(1).line(), 1, Some(3)), (spare(2).line(), 2, None)]
    );
    let standing: Vec<_> = domain.keys.iter().map(|k| k.key.clone()).collect();
    assert_eq!(standing, [spare(2).line()], "the revoked key stands");
    assert_eq!(domain.last_key_event, three.leaf);
}

#[test]
fn a_machines_id_stays_the_leaf_of_its_first_key_event_across_its_keys() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(machine_by(
        &one,
        "delta",
        &plain(5).line(),
        None,
        None,
        &one.head(),
        &person(1),
    ));
    let three = ledger.holds(machine_by(
        &one,
        "delta",
        &plain(6).line(),
        None,
        Some(&two.leaf),
        &two.head(),
        &person(1),
    ));
    let four = ledger.holds(machine_gone(
        &one,
        "delta",
        &plain(5).line(),
        &three.leaf,
        &three.head(),
        &person(1),
    ));
    let five = ledger.holds(machine_by(
        &one,
        "deploy",
        &KeyLine::new(KMS_KEY),
        Some(ARN),
        None,
        &four.head(),
        &person(1),
    ));
    let domain = domain_of(&ledger);
    let kinds: Vec<_> = domain
        .principals
        .iter()
        .map(|p| (p.kind, p.name.clone(), p.id.clone()))
        .collect();
    assert_eq!(
        kinds,
        [
            (Kind::Owner, None, one.leaf.clone()),
            (Kind::Machine, Some("delta".into()), two.leaf.clone()),
            (Kind::Machine, Some("deploy".into()), five.leaf.clone()),
        ]
    );
    let delta = &domain.principals[1];
    assert_eq!(delta.principal(), Principal::Machine("delta".into()));
    assert_eq!(delta.last_key_event, four.leaf);
    assert_eq!(
        keys_of(delta),
        [(plain(5).line(), 2, Some(4)), (plain(6).line(), 3, None)]
    );
    let deploy = &domain.principals[2];
    assert_eq!(deploy.keys[0].kms.as_deref(), Some(ARN));
    assert_eq!(deploy.keys[0].registered, 5);
    assert_eq!(domain.keys.len(), 1, "a machine's key signs as an owner");
    assert_eq!(domain.last_key_event, one.leaf, "the owner's chain moved");
}

// Requirement: A key event counts only with the domain's proof

#[test]
fn an_entry_signed_by_a_machines_key_that_registers_a_machines_key_refuses_the_ledger() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(machine_by(
        &one,
        "delta",
        &plain(5).line(),
        None,
        None,
        &one.head(),
        &person(1),
    ));
    ledger.holds(machine_by(
        &one,
        "deploy",
        &KeyLine::new(KMS_KEY),
        Some(ARN),
        None,
        &two.head(),
        &plain(5),
    ));
    unreadable_at(&ledger, 3, "by no standing owner key");
}

/// `event`, the ledger's third entry after `first(person(1))` and the
/// machine `delta`'s first key `plain(5)`, leaves the ledger unreadable,
/// naming entry 3 with words holding `why`.
fn third_refuses_the_ledger(event: impl FnOnce(&Entry, &Entry) -> KeyEvent, why: &str) {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(machine_by(
        &one,
        "delta",
        &plain(5).line(),
        None,
        None,
        &one.head(),
        &person(1),
    ));
    ledger.holds(event(&one, &two));
    unreadable_at(&ledger, 3, why);
}

#[test]
fn an_entry_whose_signature_is_over_other_fields_refuses_the_ledger() {
    third_refuses_the_ledger(
        |one, two| {
            let KeyEvent::MachineRevoked {
                machine,
                key,
                previous,
                head,
                by,
                at,
                ..
            } = machine_gone(
                one,
                "delta",
                &plain(5).line(),
                &two.leaf,
                &two.head(),
                &person(1),
            )
            else {
                unreachable!()
            };
            let other = machine_revoked(&one.leaf, "deploy", &key, &previous, &head, &by);
            KeyEvent::MachineRevoked {
                signature: signed(&person(1), &other),
                machine,
                key,
                previous,
                head,
                by,
                at,
            }
        },
        "its signature does not verify",
    );
    third_refuses_the_ledger(
        |one, two| {
            let message = owner_revoked(&one.leaf, &person(1).line(), &one.leaf, &two.head());
            KeyEvent::Revoked {
                principal: Principal::Owner(one.leaf.clone()),
                key: person(1).line(),
                previous: one.leaf.clone(),
                head: two.head(),
                signature: signed(&person(1), &[message.as_slice(), b"x\n"].concat()),
                at: LATER_AT.into(),
            }
        },
        "its signature does not verify",
    );
}

#[test]
fn an_entry_signed_in_another_namespace_or_with_no_one_present_refuses_the_ledger() {
    third_refuses_the_ledger(
        |one, two| {
            let message = machine_registered(
                &one.leaf,
                "deploy",
                &KeyLine::new(KMS_KEY),
                Some(ARN),
                None,
                &two.head(),
                &one.leaf,
            );
            KeyEvent::MachineRegistered {
                machine: "deploy".into(),
                key: KeyLine::new(KMS_KEY),
                kms: Some(ARN.into()),
                previous: None,
                head: two.head(),
                by: one.leaf.clone(),
                signature: signed_in(&person(1), "boom", &message),
                at: LATER_AT.into(),
            }
        },
        "namespace boom",
    );
    third_refuses_the_ledger(
        |one, two| {
            let new = untouched(3);
            later_by(one, &one.leaf, &two.head(), &new, &person(1), &new)
        },
        "user-presence flag is unset",
    );
}

// Requirement: Each key event names its principal's previous key event

#[test]
fn an_entry_that_names_an_older_key_event_of_its_principal_refuses_the_ledger() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(later(&one, &spare(2), &person(1)));
    ledger.holds(owner_gone(
        &one,
        &spare(2).line(),
        &one.leaf,
        &two.head(),
        &person(1),
    ));
    let last = format!("the owner's last is {}", two.leaf);
    unreadable_at(&ledger, 3, &last);
    third_refuses_the_ledger(
        |one, two| {
            machine_by(
                one,
                "delta",
                &plain(6).line(),
                None,
                Some(&one.leaf),
                &two.head(),
                &person(1),
            )
        },
        "previous key event",
    );
    third_refuses_the_ledger(
        |one, two| {
            machine_by(
                one,
                "deploy",
                &plain(6).line(),
                None,
                Some(&two.leaf),
                &two.head(),
                &person(1),
            )
        },
        "which the ledger holds no key event of",
    );
}

#[test]
fn a_machines_entry_of_no_machines_key_or_name_refuses_the_ledger() {
    third_refuses_the_ledger(
        |one, two| {
            machine_by(
                one,
                "deploy",
                &untouched(3).line(),
                None,
                None,
                &two.head(),
                &person(1),
            )
        },
        "a machine has no person to touch a key",
    );
    third_refuses_the_ledger(
        |one, two| {
            machine_by(
                one,
                "Deploy",
                &plain(6).line(),
                None,
                None,
                &two.head(),
                &person(1),
            )
        },
        "a machine's name is a lowercase letter",
    );
    third_refuses_the_ledger(
        |one, two| {
            machine_by(
                one,
                "deploy",
                &KeyLine::new(KMS_KEY),
                Some("arn:aws:kms:eu-west-1:111122223333:key/k1"),
                None,
                &two.head(),
                &person(1),
            )
        },
        "which is no key ARN",
    );
    third_refuses_the_ledger(
        |one, two| {
            machine_by(
                one,
                "deploy",
                &KeyLine::new(KMS_KEY),
                None,
                None,
                &two.head(),
                &person(1),
            )
        },
        "it names no key ARN in KMS",
    );
    third_refuses_the_ledger(
        |one, two| {
            machine_by(
                one,
                "deploy",
                &plain(5).line(),
                None,
                None,
                &two.head(),
                &person(1),
            )
        },
        "holds or held already",
    );
}

/// The published examples of a local domain's owner's events, signed by
/// plain keys over the messages the cloud's schema gives: each verifies
/// over the core's message rebuilt from its fields, so every copy of the
/// ledger checks the same entries.
#[test]
fn the_published_examples_verify_over_the_cores_messages() {
    fn verified(key: &KeyLine, message: &[u8], signature: &str) {
        let public = weir_sign::signing_key(signature).expect("the example names its signer");
        assert_eq!(weir_sign::key_line(&public), key.as_str());
        assert_eq!(
            weir_sign::verify(NAMESPACE, &public, message, signature),
            Ok(weir_sign::Touch::No),
            "{}",
            String::from_utf8_lossy(message)
        );
    }
    let owner = KeyLine::new(
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHGyhY5112culngFD4nlcbNlXaez/u/rObsO5tIZuwgV",
    );
    let second = KeyLine::new(
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGmcpX8zETtHPBzbNJHqBdNzGJFI4rG5wcMrGZ89rQZY",
    );
    let made = Head {
        number: 1,
        leaf: Digest::parse(
            "sha256:df07d0b44ff5493e768fb1e7a2dc265ba6aac9b919899a4aef7de7fef0b0b12d",
        )
        .unwrap(),
    };
    let later = Head {
        number: 2,
        leaf: Digest::parse(
            "sha256:e0b6dccbac13b8f9f93a907810ec9d1f5e99e71e4ffe974c975d465df69769b0",
        )
        .unwrap(),
    };
    let domain = &made.leaf;
    verified(
        &owner,
        &domain::domain_made(&owner, "2026-12-22T09:00:00Z"),
        "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgcbKFjnXXZy6WeAUPieVxs2Vdp7\nP+7+s5uw7m0hm7CBUAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\nZWQyNTUxOQAAAEDDoRmZzLjIZVwfUVtxR+UuTgup+I1i0sR9ni6a4CIuTL0eqmGnc7Y7Vv\nBloLmGp8PPa681dh5bosZhJ9a2BbsA\n-----END SSH SIGNATURE-----\n",
    );
    verified(
        &owner,
        &owner_registered(domain, &second, &made.leaf, &made),
        "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgcbKFjnXXZy6WeAUPieVxs2Vdp7\nP+7+s5uw7m0hm7CBUAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\nZWQyNTUxOQAAAEDmlLB4moL6kK4876lRQYvqkoN5T/DJS2xHoypCEbPTQ98eoy/ignjnpK\nMmC0+C4+13G7fiqdCCJJ4lMhQpkGYK\n-----END SSH SIGNATURE-----\n",
    );
    verified(&second, &holds(domain, &second), "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgaZylfzMRO0c8HNs0keoF03MYkU\njisbnBwysZnz2tBlgAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\nZWQyNTUxOQAAAECzpiCR6kMwKUuxYoqUJJH4HiaLjHegyl8WkUwrd7InOF/HZWirVeL6NM\nNbnnppaWerN+/j6AjNiepZeQx3vjAC\n-----END SSH SIGNATURE-----\n");
    verified(
        &second,
        &owner_revoked(domain, &owner, &later.leaf, &later),
        "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgaZylfzMRO0c8HNs0keoF03MYkU\njisbnBwysZnz2tBlgAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\nZWQyNTUxOQAAAEDk9qY4upiAx+6CXLVaOVofgabeL/R88kCmjYs/DotsSRXSfdo55GInRY\nuKzTwOukMswmup2dwQOWAsPNgliK0B\n-----END SSH SIGNATURE-----\n",
    );
}

/// The published example of a machine's key registered verifies over the
/// core's message rebuilt from its fields. The test reads the example's
/// signature and makes none.
#[test]
fn the_published_example_of_a_machines_key_verifies_over_the_cores_message() {
    let digest = |text: &str| Digest::parse(text).unwrap();
    let domain = digest("sha256:7d790fc8ecaa0d13b912ddc24d72a01b551b67e70fc5cb1949b5d521fa632019");
    let head = |size, leaf: &str| Head {
        number: size,
        leaf: digest(leaf),
    };
    let verified = |message: &[u8], signature: &str| {
        let key = weir_sign::signing_key(signature).expect("the example names its signer");
        weir_sign::verify(NAMESPACE, &key, message, signature).map(drop)
    };
    assert_eq!(
        verified(
        &machine_registered(
            &domain,
            "deploy",
            &KeyLine::new(KMS_KEY),
            Some("arn:aws:kms:us-east-1:111122223333:key/3dae7bc2-4818-d232-2cf7-dce07897a47e"),
            Some(
                &Digest::parse(
                    "sha256:1413cd9dbc5be15817e58fedc588db72a439a9da0812e50857c146eab4c869b6",
                )
                .unwrap(),
            ),
            &head(
                4,
                "sha256:7fb5116d48cdb73d6a4d974e41da7862979954faf1b3e1978cece3e1be6eb12d",
            ),
            &domain,
        ),
        "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\nAAAAhuaXN0cDI1NgAAAEEEysC6Tf3c4Xr2jkTbFdNp8IX8wfg2ky9H6D9654mT8rAAAhFC\nyzS7m/rL6kEVhDwkbgDyYz9hy7vKsI8GEfZG/AAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\nAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\nbQAAAEkAAAAhANuWJWcWXiut4H7UhAiWaB/BGcKE1SYQBiA+OhuQqReKAAAAIHxf+nIgK/\nEEZKhBuB3Ab9saLUl85NmfWhAo/aEJFXkGAQAAAAE=\n-----END SSH SIGNATURE-----\n",
        ),
        Ok(())
    );
}

/// What a real key's touch alone shows, owed to one sitting of a person
/// before the ledger's one version is marked stable. They sign with a
/// security key and a passkey made for these files alone, never with one of
/// their own, and no software key stands in for either
/// (no-gate-task-signs-with-a-persons-key). Three things are owed:
///
/// 1. A domain's first entry, which this test reads.
/// 2. In an account's ledger, a member's revocation of a key and their
///    registration of a machine's key, read through weir's reader, which
///    checks each signature itself. No test of an account's ledger holds a
///    revocation, since a member signs each with a touch.
/// 3. A person's move in the namespace `timber-claim`, by the security key
///    and by the passkey, told as made with a touch.
///
/// OpenSSH's published examples show that such a signature and its touch are
/// read rightly (`touch.rs`), and the units over a fake check show what
/// follows from the answer (`src/domain/tests.rs`, and timber-command's
/// profile of a person's key).
///
/// The first is two files in `tests/core/touched/`: `key.pub`, the key's
/// public half, and `first.sig`, its signature in `timber-key` of the message
/// of a domain's first entry at [`AT`].
/// One command, run in `crates/timber-core` with a security key plugged in,
/// makes the key and both files, and asks for two touches:
///
/// ```console
/// $ key=$(mktemp -d)/key && ssh-keygen -q -t ed25519-sk -N '' -C '' -f "$key" && mkdir -p tests/core/touched && cd tests/core/touched && cut -d' ' -f1,2 "$key.pub" > key.pub && printf 'timber-key/1\ndomain-made\n%s\n2026-12-13T09:00:00Z\n' "$(cat key.pub)" | ssh-keygen -Y sign -f "$key" -n timber-key > first.sig
/// ```
#[test]
#[ignore = "waits for a signature that a person makes once with a security key"]
fn a_first_entry_that_a_security_keys_touch_signed_makes_its_domain() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/core/touched");
    let public = weir_sign::read_public_key(&folder.join("key.pub")).unwrap();
    assert_eq!(
        weir_sign::check_key_type(&public),
        Ok(weir_sign::Touch::Yes),
        "the key is no security key"
    );
    let key = KeyLine::new(weir_sign::key_line(&public));
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(KeyEvent::First {
        key: key.clone(),
        signature: Sshsig::new(std::fs::read_to_string(folder.join("first.sig")).unwrap()),
        at: AT.into(),
    });
    let domain = domain_of(&ledger);
    assert_eq!(domain.digest, one.leaf);
    assert_eq!(domain.keys[0].key, key);
}

// The asks of a change of a key, each refused by the rules before any
// key is asked to sign.

use timber_core::domain::{
    ask_machine_key, ask_person_key, ask_revoke, owner_keys_warning, Ask, Revocation, NO_OWNER_KEY,
    ONE_KEY_SIGNS,
};

/// `ask` signed by `by` and, for a person's key, by `new`.
fn sign(ask: &Ask, by: &SoftKey, new: Option<&SoftKey>) -> KeyEvent {
    let possession = new.map(|new| signed(new, ask.possession.as_ref().expect("a possession")));
    ask.signed(signed(by, &ask.message), possession)
}

/// `ask` signed, held to `check` and appended after its head.
fn appended(
    ledger: &FakeDomainLedger,
    domain: &Domain,
    ask: &Ask,
    by: &SoftKey,
    new: Option<&SoftKey>,
) -> Entry {
    let event = sign(ask, by, new);
    assert_eq!(check(Some(domain), &event), Ok(()), "{event:?}");
    ledger.append(Some(&ask.head), &event).unwrap()
}

/// The words of a refusal, which must be one.
fn refused_with<T: std::fmt::Debug>(answer: Result<T, SeamError>) -> String {
    match answer {
        Err(SeamError::Refused(refused)) => refused.said.unwrap_or_default(),
        other => panic!("the ask was not refused: {other:?}"),
    }
}

/// A domain whose owner holds `person(1)` and whose machine `delta` holds
/// `plain(5)`, and the ledger that holds it.
fn owner_and_delta() -> (FakeDomainLedger, Entry, Entry) {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(machine_by(
        &one,
        "delta",
        &plain(5).line(),
        None,
        None,
        &one.head(),
        &person(1),
    ));
    (ledger, one, two)
}

// Requirement: timber keys add registers a person's later key

#[test]
fn the_owners_second_key_is_asked_after_the_head_and_registered_signed_by_both_keys() {
    let (ledger, one, two) = owner_and_delta();
    let domain = domain_of(&ledger);
    let ask = ask_person_key(&domain, &person(1).line(), &spare(2).line(), LATER_AT).unwrap();
    assert_eq!(ask.head, two.head());
    assert_eq!(
        ask.message,
        owner_registered(&one.leaf, &spare(2).line(), &one.leaf, &two.head())
    );
    assert_eq!(
        ask.possession,
        Some(holds(&one.leaf, &spare(2).line())),
        "the new key signs that the owner holds it"
    );
    let three = appended(&ledger, &domain, &ask, &person(1), Some(&spare(2)));
    let after = domain_of(&ledger);
    assert_eq!(
        keys_of(&after.principals[0]),
        [(person(1).line(), 1, None), (spare(2).line(), 3, None)]
    );
    assert_eq!(after.last_key_event, three.leaf);
    assert_eq!(owner_keys_warning(&after), None);
}

#[test]
fn keys_add_refuses_a_third_owner_key_saying_two_keys_sign_as_an_owner() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    ledger.holds(later(&one, &spare(2), &person(1)));
    let said = refused_with(ask_person_key(
        &domain_of(&ledger),
        &person(1).line(),
        &person(3).line(),
        LATER_AT,
    ));
    assert!(said.contains("2 keys sign as an owner already"), "{said}");
}

// Requirement: A key that stands for no person adds no person's key

#[test]
fn a_key_that_stands_for_no_person_adds_no_persons_key() {
    let (ledger, one, _) = owner_and_delta();
    ledger.holds(later(&one, &spare(2), &person(1)));
    let three = domain_of(&ledger);
    ledger.holds(owner_gone(
        &one,
        &spare(2).line(),
        &three.last_key_event,
        &three.head,
        &person(1),
    ));
    let domain = domain_of(&ledger);
    for (by, whose) in [
        (plain(5), "the machine delta's key"),
        (spare(2), "revoked at entry 4"),
        (person(9), "a key the ledger never held"),
    ] {
        let said = refused_with(ask_person_key(
            &domain,
            &by.line(),
            &person(3).line(),
            LATER_AT,
        ));
        assert!(said.contains("stands for no person"), "{said}");
        assert!(said.contains(whose), "{said}");
    }
}

// Requirement: A person's key is a security key or a plain SSH key

#[test]
fn a_key_of_a_type_that_signs_no_persons_act_is_refused_naming_its_type() {
    let (ledger, ..) = owner_and_delta();
    let said = refused_with(ask_person_key(
        &domain_of(&ledger),
        &person(1).line(),
        &KeyLine::new(KMS_KEY),
        LATER_AT,
    ));
    assert!(said.contains("a key of type ecdsa-sha2-nistp256"), "{said}");
    assert!(said.contains("a person's key is a security key"), "{said}");
    assert!(said.contains("or a plain SSH key, ssh-ed25519"), "{said}");
}

// Requirement: A key the ledger has held is never registered again

#[test]
fn a_key_the_ledger_has_held_is_refused_naming_its_principal_and_entries() {
    let (ledger, one, _) = owner_and_delta();
    let domain = domain_of(&ledger);
    let ask = ask_person_key(&domain, &person(1).line(), &spare(2).line(), LATER_AT).unwrap();
    appended(&ledger, &domain, &ask, &person(1), Some(&spare(2)));
    let domain = domain_of(&ledger);
    let Revocation::Ask(ask) = ask_revoke(
        &domain,
        &person(1).line(),
        &weir_sign::fingerprint(&spare(2).public_key()),
        LATER_AT,
    )
    .unwrap() else {
        panic!("the key was revoked already");
    };
    appended(&ledger, &domain, &ask, &person(1), None);
    let domain = domain_of(&ledger);
    let said = refused_with(ask_person_key(
        &domain,
        &person(1).line(),
        &spare(2).line(),
        LATER_AT,
    ));
    assert!(said.contains("registered at entry 3"), "{said}");
    assert!(said.contains("revoked at entry 4"), "{said}");
    assert!(said.contains(&format!("the owner {}", one.leaf)), "{said}");
    let said = refused_with(ask_machine_key(
        &domain,
        &person(1).line(),
        "deploy",
        &plain(5).line(),
        None,
        LATER_AT,
    ));
    assert!(said.contains("the machine delta's"), "{said}");
    assert!(said.contains("registered at entry 2"), "{said}");
}

// Requirement: An owner adds a machine's SSH key

#[test]
fn an_owner_adds_a_new_machine_and_a_later_key_of_it() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let domain = domain_of(&ledger);
    let ask = ask_machine_key(
        &domain,
        &person(1).line(),
        "delta",
        &plain(5).line(),
        None,
        LATER_AT,
    )
    .unwrap();
    let KeyEvent::MachineRegistered { previous, by, .. } = &ask.event else {
        panic!("the ask is {:?}", ask.event);
    };
    assert_eq!(previous, &None, "a new machine names a previous key event");
    assert_eq!(by, &one.leaf);
    let two = appended(&ledger, &domain, &ask, &person(1), None);
    let domain = domain_of(&ledger);
    let ask = ask_machine_key(
        &domain,
        &person(1).line(),
        "delta",
        &plain(6).line(),
        None,
        LATER_AT,
    )
    .unwrap();
    let KeyEvent::MachineRegistered { previous, .. } = &ask.event else {
        panic!("the ask is {:?}", ask.event);
    };
    assert_eq!(previous, &Some(two.leaf.clone()));
    appended(&ledger, &domain, &ask, &person(1), None);
    let domain = domain_of(&ledger);
    let delta = domain.machine("delta").unwrap();
    assert_eq!(delta.id, two.leaf, "the machine's id moved");
    assert_eq!(
        domain.holder(&plain(5).line()),
        Holder::Held {
            principal: delta.id.clone(),
            kind: PrincipalKind::Machine,
            registered: 2,
            revoked: None,
        },
        "the machine's key reads as a person's"
    );
    assert_eq!(
        keys_of(delta),
        [(plain(5).line(), 2, None), (plain(6).line(), 3, None)]
    );
}

// Requirement: An owner adds a machine's key in a cloud key service

#[test]
fn an_owner_adds_a_kms_key_with_its_arn_and_a_p256_key_needs_one() {
    let (ledger, ..) = owner_and_delta();
    let domain = domain_of(&ledger);
    let kms = KeyLine::new(KMS_KEY);
    let ask = ask_machine_key(
        &domain,
        &person(1).line(),
        "deploy",
        &kms,
        Some(ARN),
        LATER_AT,
    )
    .unwrap();
    appended(&ledger, &domain, &ask, &person(1), None);
    let domain = domain_of(&ledger);
    assert_eq!(
        domain.machine("deploy").unwrap().keys[0].kms.as_deref(),
        Some(ARN)
    );
    for (key, arn, why) in [
        (KMS_KEY, None, "no key ARN names it"),
        (
            KMS_KEY,
            Some("arn:aws:kms:eu-west-1:111122223333:key/k1"),
            "no key ARN of the form",
        ),
        (
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJOaYse+GRobiK8Gxe8sltbtDNxteP9+c9+Qm1R24qps",
            Some(ARN),
            "names a key in KMS",
        ),
    ] {
        let said = refused_with(ask_machine_key(
            &domain,
            &person(1).line(),
            "deploy",
            &KeyLine::new(key),
            arn,
            LATER_AT,
        ));
        assert!(said.contains(why), "{said}");
    }
    let said = refused_with(ask_machine_key(
        &domain,
        &person(1).line(),
        "Deploy",
        &plain(8).line(),
        None,
        LATER_AT,
    ));
    assert!(
        said.contains("a machine's name is a lowercase letter"),
        "{said}"
    );
}

// Requirement: A machine's key is a key with no touch

#[test]
fn a_security_key_is_refused_for_a_machine() {
    let (ledger, ..) = owner_and_delta();
    let said = refused_with(ask_machine_key(
        &domain_of(&ledger),
        &person(1).line(),
        "delta",
        &untouched(3).line(),
        None,
        LATER_AT,
    ));
    assert!(
        said.contains(
            "a machine's key is an SSH key, ssh-ed25519, or a key in a cloud key service"
        ),
        "{said}"
    );
}

// Requirement: Only an owner adds or revokes a machine's key

#[test]
fn only_an_owner_adds_or_revokes_a_machines_key() {
    let (ledger, ..) = owner_and_delta();
    let domain = domain_of(&ledger);
    let said = refused_with(ask_machine_key(
        &domain,
        &plain(5).line(),
        "deploy",
        &KeyLine::new(KMS_KEY),
        Some(ARN),
        LATER_AT,
    ));
    assert!(
        said.contains("only an owner adds or revokes a machine's key"),
        "{said}"
    );
    assert!(said.contains("the machine delta's key"), "{said}");
    let said = refused_with(ask_revoke(
        &domain,
        &plain(5).line(),
        &weir_sign::fingerprint(&plain(5).public_key()),
        LATER_AT,
    ));
    assert!(
        said.contains("only an owner adds or revokes a machine's key"),
        "{said}"
    );
}

// Requirement: timber keys revoke revokes a key by its fingerprint

#[test]
fn the_owner_revokes_a_lost_key_and_a_machines_key_by_their_fingerprints() {
    let (ledger, one, two) = owner_and_delta();
    let domain = domain_of(&ledger);
    let ask = ask_person_key(&domain, &person(1).line(), &spare(2).line(), LATER_AT).unwrap();
    appended(&ledger, &domain, &ask, &person(1), Some(&spare(2)));
    let domain = domain_of(&ledger);
    let lost = weir_sign::fingerprint(&spare(2).public_key());
    let Revocation::Ask(ask) = ask_revoke(&domain, &person(1).line(), &lost, LATER_AT).unwrap()
    else {
        panic!("the key was revoked already");
    };
    assert_eq!(
        ask.message,
        owner_revoked(
            &one.leaf,
            &spare(2).line(),
            &domain.last_key_event,
            &domain.head
        )
    );
    let four = appended(&ledger, &domain, &ask, &person(1), None);
    let domain = domain_of(&ledger);
    assert_eq!(domain.principals[0].keys[1].revoked, Some(four.number));
    let delta = weir_sign::fingerprint(&plain(5).public_key());
    let Revocation::Ask(ask) = ask_revoke(&domain, &person(1).line(), &delta, LATER_AT).unwrap()
    else {
        panic!("the key was revoked already");
    };
    assert_eq!(
        ask.message,
        machine_revoked(
            &one.leaf,
            "delta",
            &plain(5).line(),
            &two.leaf,
            &domain.head,
            &one.leaf
        )
    );
    let five = appended(&ledger, &domain, &ask, &person(1), None);
    let domain = domain_of(&ledger);
    assert_eq!(
        domain.machine("delta").unwrap().keys[0].revoked,
        Some(five.number)
    );
}

#[test]
fn a_key_that_does_not_stand_for_the_owner_revokes_no_owners_key() {
    let (ledger, ..) = owner_and_delta();
    let said = refused_with(ask_revoke(
        &domain_of(&ledger),
        &plain(5).line(),
        &weir_sign::fingerprint(&person(1).public_key()),
        LATER_AT,
    ));
    assert!(said.contains("no standing key of the owner"), "{said}");
}

// Requirement: No revocation is refused for the owner keys it leaves

#[test]
fn the_last_owner_key_revoked_by_itself_is_taken_and_warns() {
    let ledger = FakeDomainLedger::new();
    ledger.holds(first(&person(1)));
    let domain = domain_of(&ledger);
    assert_eq!(owner_keys_warning(&domain).as_deref(), Some(ONE_KEY_SIGNS));
    assert!(ONE_KEY_SIGNS.contains("timber keys add --me --ssh-key"));
    let own = weir_sign::fingerprint(&person(1).public_key());
    let Revocation::Ask(ask) = ask_revoke(&domain, &person(1).line(), &own, LATER_AT).unwrap()
    else {
        panic!("the key was revoked already");
    };
    appended(&ledger, &domain, &ask, &person(1), None);
    let domain = domain_of(&ledger);
    assert_eq!(domain.keys, []);
    assert_eq!(owner_keys_warning(&domain).as_deref(), Some(NO_OWNER_KEY));
    assert!(NO_OWNER_KEY.contains("no key signs as an owner"));
}

// Requirement: A revocation names a key the ledger holds

#[test]
fn a_key_revoked_twice_answers_its_revocation_and_one_never_held_is_absent() {
    let (ledger, one, two) = owner_and_delta();
    ledger.holds(machine_gone(
        &one,
        "delta",
        &plain(5).line(),
        &two.leaf,
        &two.head(),
        &person(1),
    ));
    let domain = domain_of(&ledger);
    let delta = weir_sign::fingerprint(&plain(5).public_key());
    match ask_revoke(&domain, &person(1).line(), &delta, LATER_AT).unwrap() {
        Revocation::Already { principal, key } => {
            assert_eq!(principal, Principal::Machine("delta".into()));
            assert_eq!(key.revoked, Some(3));
        }
        other => panic!("a revoked key asked {other:?}"),
    }
    let answer = ask_revoke(&domain, &person(1).line(), "SHA256:none", LATER_AT);
    let Err(SeamError::Absent(absent)) = &answer else {
        panic!("a fingerprint never held answered {answer:?}");
    };
    assert!(absent.what.contains("SHA256:none"), "{absent:?}");
}

#[test]
fn check_holds_a_revocation_and_a_machines_key_to_reads_rules() {
    let (ledger, one, _) = owner_and_delta();
    let domain = domain_of(&ledger);
    let ask = ask_machine_key(
        &domain,
        &person(1).line(),
        "deploy",
        &plain(6).line(),
        None,
        LATER_AT,
    )
    .unwrap();
    assert_eq!(check(Some(&domain), &sign(&ask, &person(1), None)), Ok(()));
    let by_machine = sign(&ask, &plain(5), None);
    assert!(check(Some(&domain), &by_machine).is_err());
    let own = weir_sign::fingerprint(&person(1).public_key());
    let Revocation::Ask(ask) = ask_revoke(&domain, &person(1).line(), &own, LATER_AT).unwrap()
    else {
        panic!("the key was revoked already");
    };
    let stale = KeyEvent::Revoked {
        principal: Principal::Owner(one.leaf.clone()),
        key: person(1).line(),
        previous: one.leaf.clone(),
        head: one.head(),
        signature: signed(
            &person(1),
            &owner_revoked(&one.leaf, &person(1).line(), &one.leaf, &one.head()),
        ),
        at: LATER_AT.into(),
    };
    assert_eq!(check(Some(&domain), &sign(&ask, &person(1), None)), Ok(()));
    let said = check(Some(&domain), &stale).unwrap_err();
    assert!(
        said.contains("which the ledger does not hold there"),
        "{said}"
    );
}

// timber init, over the fake ledger and software keys named by their
// files, the ask scripted.

use std::path::PathBuf;

use timber_core::domain::{init, ComputersKey, InitAsk, Initialized, ONE_OWNER_KEY};
use timber_fakes::SoftKeys;
use timber_seams::Why;
use weir_sign::Key;

/// Software keys by their files: `a`, `b` and `c`, a person's plain keys,
/// and `x`, one that no ledger holds.
fn soft_keys() -> SoftKeys {
    let keys = SoftKeys::new();
    keys.add("a", person(1));
    keys.add("b", spare(2));
    keys.add("c", person(3));
    keys.add("x", person(9));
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
    init(
        ledger,
        keys,
        &mut || None,
        &mut || Ok(None),
        &ask_of(key, second),
    )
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
    assert_eq!((key, at.as_str()), (&person(1).line(), AT));
    assert!(signature
        .as_str()
        .starts_with("-----BEGIN SSH SIGNATURE-----"));
    assert_eq!(made.domain.digest, held[0].leaf);
    assert_eq!(made.domain.owner, held[0].leaf);
    assert_eq!(made.written, held);
    assert_eq!(made.refused, None);
    assert_eq!(
        keys.told(),
        [format!(
            "your key a ({}) signs to make it your key on this computer and begin the computer's ledger; it signs with no touch, and each act it signs says so\n",
            domain::fingerprint(&person(1).line())
        )]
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
        &mut || Ok(None),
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

// Requirement: An owner's key is a security key or a plain SSH key

#[test]
fn a_key_with_no_public_half_is_refused_before_any_key_signs() {
    for (key, second, names) in [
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
    assert_eq!(key, &spare(2).line());
    assert_eq!(previous, &held[0].leaf);
    assert_eq!(head, &held[0].head());
    let message = owner_registered(&held[0].leaf, key, previous, head);
    assert!(weir_sign::verify(
        NAMESPACE,
        &person(1).public_key(),
        &message,
        signature.as_str()
    )
    .is_ok());
    let held_message = holds(&held[0].leaf, key);
    assert!(weir_sign::verify(
        NAMESPACE,
        &spare(2).public_key(),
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
    assert_eq!(lines, [(person(1).line(), 1), (spare(2).line(), 2)]);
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
    assert_eq!(later.written[0].event.key(), Some(&spare(2).line()));
    assert_eq!(later.domain.keys.len(), 2);
    assert_eq!(later.warning, None);
}

// Requirement: timber init registers this computer's own key

/// `timber init` with `key` and `second` on the computer whose signer signs
/// with `own`, as `name`.
fn run_on(
    ledger: &FakeDomainLedger,
    keys: &SoftKeys,
    (name, own): (&str, &SoftKey),
    key: Option<&str>,
    second: Option<&str>,
) -> Result<Initialized, SeamError> {
    let mut computer = || {
        Ok(Some(ComputersKey {
            name: name.into(),
            key: own.line(),
        }))
    };
    init(
        ledger,
        keys,
        &mut || None,
        &mut computer,
        &ask_of(key, second),
    )
}

/// The machine and the key that the entry registers.
fn machine_of(entry: &Entry) -> (&str, &KeyLine) {
    match &entry.event {
        KeyEvent::MachineRegistered { machine, key, .. } => (machine, key),
        other => panic!("the entry is {other:?}"),
    }
}

/// The computer's key comes right after the owner's, and before the second
/// key; each signature is told first, and the next run writes nothing.
#[test]
fn init_registers_the_computers_key_right_after_the_owners() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let own = person(5);
    let made = run_on(&ledger, &keys, ("delta", &own), Some("a"), Some("b")).unwrap();
    let held = ledger.held();
    assert_eq!((made.written, made.refused), (held.clone(), None));
    assert_eq!(held.len(), 3);
    assert_eq!(machine_of(&held[1]), ("delta", &own.line()));
    assert_eq!(held[2].event.key(), Some(&spare(2).line()));
    assert!(made.domain.machine_standing(&own.line()).is_some());
    let told = keys.told();
    let print = |key: &SoftKey| domain::fingerprint(&key.line());
    let (a, b, delta) = (print(&person(1)), print(&spare(2)), print(&own));
    for (told, words) in told.iter().zip([
        format!("your key a ({a}) signs to make it your key on this computer, delta, and begin"),
        format!("your key a ({a}) signs to add this computer's own key, delta's, {delta}, to"),
        format!("your key a ({a}) signs to add your second key, {b}, to this computer's"),
        format!("your second key b ({b}) signs to show that it is yours; it signs with no touch"),
    ]) {
        assert!(told.starts_with(&words), "{words}: {told}");
    }
    assert_eq!(told.len(), 4);
    let asked = keys.asked().len();
    for key in [Some("a"), None] {
        let again = run_on(&ledger, &keys, ("delta", &own), key, None).unwrap();
        assert_eq!((again.written, again.refused), (vec![], None));
    }
    assert_eq!((ledger.held(), keys.asked().len()), (held, asked));
}

/// A run that stopped after the owner's entry, or one of a timber that
/// registered no computer, is mended by the next, which adds that entry alone.
#[test]
fn init_adds_the_computers_key_to_a_domain_that_stands_without_it() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let own = person(5);
    let made = run(&ledger, &keys, Some("a"), None).unwrap();
    let mended = run_on(&ledger, &keys, ("delta", &own), Some("a"), None).unwrap();
    assert_eq!(mended.domain.digest, made.domain.digest);
    assert_eq!((mended.written.len(), mended.refused), (1, None));
    assert_eq!(machine_of(&mended.written[0]), ("delta", &own.line()));
    assert_eq!(ledger.held().len(), 2);
}

/// The key could not be made or read: the owner's entry stands, the second key
/// is registered, and the answer says why the computer's is not.
#[test]
fn a_computers_key_that_cannot_be_read_leaves_the_domain_and_is_said() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let not = SeamError::absent(&Source::new(Seam::Signer, "host_key"), "a key");
    let made = init(
        &ledger,
        &keys,
        &mut || None,
        &mut || Err(not.clone()),
        &ask_of(Some("a"), Some("b")),
    )
    .unwrap();
    assert_eq!((made.written.len(), made.refused), (2, Some(not)));
    assert_eq!(made.domain.keys.len(), 2);
}

/// A name of no machine's form, and the owner's own key, are refused with no
/// signature for them.
#[test]
fn a_computers_key_that_is_no_machines_is_refused_before_the_owner_signs_for_it() {
    for (name, own, words) in [
        ("my_mac", person(5), "timber keys add --machine"),
        ("delta", person(1), "the ledger"),
    ] {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let made = run_on(&ledger, &keys, (name, &own), Some("a"), None).unwrap();
        assert_eq!(ledger.held().len(), 1);
        assert_eq!(keys.asked().len(), 1);
        let said = made.refused.expect("a refusal").to_string();
        assert!(said.contains(words), "{said}");
    }
}

/// A key is registered once, so a revoked one is not registered again.
#[test]
fn a_revoked_computers_key_is_left_revoked() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let own = person(5);
    run_on(&ledger, &keys, ("delta", &own), Some("a"), None).unwrap();
    let print = domain::fingerprint(&own.line());
    domain::revoke(&ledger, &keys, &Key::at("a"), &print, AT).unwrap();
    let again = run_on(&ledger, &keys, ("delta", &own), Some("a"), None).unwrap();
    assert_eq!((again.written, again.refused), (vec![], None));
    assert_eq!(ledger.held().len(), 3);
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
        &mut || Ok(None),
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
        &mut || Ok(None),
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
        &mut || Ok(None),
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
        &mut || Ok(None),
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
        &mut || Ok(None),
        &ask_of(Some("a"), None),
    )
    .unwrap();
    assert_eq!(asked, 0);
}

// Requirement: timber init warns while one key signs as an owner

/// `timber init`, `timber keys`, a store's listing and a change of a key all
/// refuse the ledger, and none asks a key to sign or writes an entry.
#[test]
fn every_command_refuses_a_ledger_whose_second_key_has_no_signature_of_its_own() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    let one = ledger.holds(first(&person(1)));
    ledger.holds(later_by(
        &one,
        &one.leaf,
        &one.head(),
        &spare(2),
        &person(1),
        &spare(3),
    ));
    let held = ledger.held();
    let refused = [
        run(&ledger, &keys, None, None).err(),
        run(&ledger, &keys, Some("a"), Some("b")).err(),
        domain::keys(&ledger).err(),
        domain::stores(&ledger).err(),
        domain::add_person_key(
            &ledger,
            &keys,
            &weir_sign::Key::at("a"),
            &weir_sign::Key::at("b"),
            LATER_AT,
        )
        .err(),
    ];
    for not in refused {
        let Some(SeamError::Unreadable(not)) = &not else {
            panic!("a ledger with a bad entry 2 answered {not:?}");
        };
        let said = not.said.as_deref().unwrap_or_default();
        assert!(said.starts_with("entry 2: "), "{said}");
    }
    assert_eq!(ledger.held(), held);
    assert_eq!(keys.asked(), [], "a key was asked to sign");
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
    keys.add("a", untouched(1).silent("no touch came"));
    let said = refusal(run(&ledger, &keys, Some("a"), None));
    assert!(
        said.contains("the key a") && said.contains("no touch came"),
        "{said}"
    );
    assert_eq!(ledger.held(), []);
    assert_eq!(
        keys.told(),
        [format!(
            "touch your security key a ({}) to make it your key on this computer and begin the computer's ledger\n",
            domain::fingerprint(&untouched(1).line())
        )]
    );
}

#[test]
fn a_second_key_that_gives_no_signature_leaves_the_first_entry_standing() {
    let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
    keys.add("b", untouched(2).silent("no touch came"));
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
        name: "v1.MachineKeyRegistered".into(),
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
            key == person(1).line().as_str() || key == spare(2).line().as_str(),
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

// Requirement: The local ledger's heads of a store are read
// (domain-ledger), and how an act stands (act-standing)

/// A head of timber's store in the drive `local` at `size`, signed by the
/// key [`plain`]'s 5, the one of the machine that [`host_in`] registers.
fn store_head(size: u64) -> KeyEvent {
    let root = TreeHash([3; 32]);
    head_of("local", size, root, root, &plain(5))
}

/// The host's own machine registered in `ledger` after `head` by
/// [`person`]'s 1, the owner's key whose entry is `one`.
fn host_in(ledger: &FakeDomainLedger, one: &Entry, head: &Head) -> Entry {
    ledger.holds(machine_by(
        one,
        "host",
        &plain(5).line(),
        None,
        None,
        head,
        &person(1),
    ))
}

/// The event `number` of timber's store in the drive `local`.
fn act(number: u64) -> Place {
    Place {
        store: "timber".into(),
        drive: "local".into(),
        host: "local".into(),
        number,
    }
}

/// A ledger whose owner holds [`person`]'s 1 at entry 1 and [`spare`]'s 2 at
/// entry 2, and whose host's key is at entry 3, with the heads of `sizes`
/// before the first key's revocation, signed by the second.
fn revoked_after(sizes: &[u64]) -> (FakeDomainLedger, Entry) {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(later(&one, &spare(2), &person(1)));
    let mut last = host_in(&ledger, &one, &two.head());
    for size in sizes {
        last = ledger.holds(store_head(*size));
    }
    ledger.holds(owner_gone(
        &one,
        &person(1).line(),
        &two.leaf,
        &last.head(),
        &spare(2),
    ));
    (ledger, one)
}

/// How the act numbered `number` that `key` signed as the owner stands.
fn stands(domain: &Domain, key: &SoftKey, number: u64) -> Standing {
    let place = act(number);
    domain
        .standing(&key.line(), &domain.owner, Some(&place), &all_own)
        .unwrap()
}

/// domain-ledger: A head beside key events; act-standing: The head entered
/// before the revocation, The head entered after the revocation, and A
/// claim that names an earlier time, since no time is asked at all.
#[test]
fn an_act_counts_for_good_where_a_head_that_holds_it_comes_before_its_keys_revocation() {
    let (ledger, _) = revoked_after(&[5]);
    ledger.holds(store_head(9));
    let domain = domain_of(&ledger);
    assert_eq!(
        stands(&domain, &person(1), 5),
        Standing::ForGood { entry: 4 }
    );
    assert_eq!(
        stands(&domain, &person(1), 6),
        Standing::Revoked { entry: 5 }
    );
    assert_eq!(
        stands(&domain, &spare(2), 6),
        Standing::ForGood { entry: 6 }
    );
    assert_eq!(
        stands(&domain, &person(1), 10),
        Standing::Revoked { entry: 5 },
        "no head holds the act, and its key is revoked"
    );
}

/// act-standing: A move just recorded, A key revoked while the act waits
/// and A move that waits to sync, whose act has no place.
#[test]
fn an_act_no_head_holds_waits_while_its_key_stands() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(later(&one, &spare(2), &person(1)));
    host_in(&ledger, &one, &two.head());
    let four = ledger.holds(store_head(40));
    let domain = domain_of(&ledger);
    let no_place = |domain: &Domain| {
        domain
            .standing(&person(1).line(), &domain.owner, None, &all_own)
            .unwrap()
    };
    assert_eq!(stands(&domain, &person(1), 41), Standing::Waits);
    assert_eq!(no_place(&domain), Standing::Waits);
    ledger.holds(owner_gone(
        &one,
        &person(1).line(),
        &two.leaf,
        &four.head(),
        &spare(2),
    ));
    ledger.holds(store_head(41));
    let domain = domain_of(&ledger);
    assert_eq!(
        stands(&domain, &person(1), 41),
        Standing::Revoked { entry: 5 }
    );
    assert_eq!(no_place(&domain), Standing::Revoked { entry: 5 });
}

/// act-standing: A key registered after the act's head; and a key never
/// registered, one held for another principal, and a head of another store
/// or drive.
#[test]
fn an_act_whose_key_the_ledger_did_not_hold_there_counts_for_nothing() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    host_in(&ledger, &one, &one.head());
    let head = ledger.holds(store_head(7));
    ledger.holds(later_by(
        &one,
        &one.leaf,
        &head.head(),
        &spare(2),
        &person(1),
        &spare(2),
    ));
    let domain = domain_of(&ledger);
    assert_eq!(stands(&domain, &spare(2), 7), Standing::NeverHeld);
    assert_eq!(stands(&domain, &spare(2), 8), Standing::Waits);
    assert_eq!(stands(&domain, &person(3), 7), Standing::NeverHeld);
    let another = Digest::of(b"another principal");
    assert_eq!(
        domain.standing(&person(1).line(), &another, Some(&act(7)), &all_own),
        Ok(Standing::NeverHeld)
    );
    for other in [
        Place {
            store: "flume".into(),
            ..act(7)
        },
        Place {
            drive: "d1".into(),
            ..act(7)
        },
    ] {
        assert_eq!(
            domain.standing(&person(1).line(), &domain.owner, Some(&other), &all_own),
            Ok(Standing::Waits),
            "{other}"
        );
    }
}

/// act-standing: Only a head that counts holds an act: its checkpoint is of
/// its own size and root, signed by a machine's standing key. Under any
/// other the act waits, and its key's revocation comes first.
#[test]
fn only_a_head_that_a_machines_key_signed_makes_an_act_count_for_good() {
    let root = TreeHash([3; 32]);
    let KeyEvent::Head(mut unsigned) = store_head(5) else {
        unreachable!("a store's head is a head")
    };
    let origin = domain::origin("timber", "local", &host());
    unsigned.checkpoint = format!("{}\nno key signed it\n", checkpoint_text(&origin, 5, root));
    for uncounted in [
        KeyEvent::Head(unsigned),
        head_of("local", 5, root, root, &plain(6)),
        head_of("local", 5, root, TreeHash([4; 32]), &plain(5)),
    ] {
        let ledger = FakeDomainLedger::new();
        let one = ledger.holds(first(&person(1)));
        let two = ledger.holds(later(&one, &spare(2), &person(1)));
        host_in(&ledger, &one, &two.head());
        let head = ledger.holds(uncounted.clone());
        let domain = domain_of(&ledger);
        assert_eq!(
            stands(&domain, &person(1), 5),
            Standing::Waits,
            "{uncounted:?}"
        );
        assert_eq!(domain.uncounted_heads.len(), 1, "{uncounted:?}");
        ledger.holds(owner_gone(
            &one,
            &person(1).line(),
            &two.leaf,
            &head.head(),
            &spare(2),
        ));
        ledger.holds(store_head(6));
        assert_eq!(
            stands(&domain_of(&ledger), &person(1), 5),
            Standing::Revoked { entry: 5 },
            "{uncounted:?}"
        );
    }
}

/// An act stands by the first head that holds it, whatever newer head of
/// its store the ledger took since.
#[test]
fn an_act_stands_by_the_first_head_that_holds_it() {
    let (ledger, _) = revoked_after(&[5, 6]);
    let domain = domain_of(&ledger);
    assert_eq!(
        stands(&domain, &person(1), 5),
        Standing::ForGood { entry: 4 }
    );
    assert_eq!(
        stands(&domain, &person(1), 6),
        Standing::ForGood { entry: 5 }
    );
}

/// How the act numbered `number` that `key` signed as the owner stands
/// where the store's own tree has the root of the bytes `seed` at `size`,
/// and no other root of the ledger's heads.
fn stands_by(domain: &Domain, key: &SoftKey, number: u64, size: u64, seed: u8) -> Standing {
    let root = Root::new(base64::engine::general_purpose::STANDARD.encode([seed; 32]));
    let own = |heads: &[HeldHead]| {
        let of_store = |head: &HeldHead| head.size == size && head.root == root;
        Ok(heads.iter().map(of_store).collect())
    };
    domain
        .standing(&key.line(), &domain.owner, Some(&act(number)), &own)
        .unwrap()
}

/// act-standing: A head of another tree holds no act. The ledger's head of
/// size 500 comes before the key's revocation, and the store that holds the
/// act has another root there; the head of its own tree comes after.
#[test]
fn a_head_of_another_tree_than_the_stores_holds_no_act() {
    let (ledger, _) = revoked_after(&[500]);
    let four = TreeHash([4; 32]);
    let own = ledger.holds(head_of("local", 30, four, four, &plain(5)));
    let domain = domain_of(&ledger);
    let by_own = |key: &SoftKey| stands_by(&domain, key, 30, 30, 4);
    assert_eq!(by_own(&person(1)), Standing::Revoked { entry: 5 });
    assert_eq!(by_own(&spare(2)), Standing::ForGood { entry: own.number });
    assert_eq!(
        stands_by(&domain, &person(1), 30, 500, 3),
        Standing::ForGood { entry: 4 },
        "the head is of the store's own tree"
    );
}

/// act-standing: A key registered after a head of another tree. An act of
/// it waits, and counts for good once a head of the store's own tree holds
/// it.
#[test]
fn a_key_registered_after_a_head_of_another_tree_counts_by_the_stores_own() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    host_in(&ledger, &one, &one.head());
    let head = ledger.holds(store_head(500));
    ledger.holds(later_by(
        &one,
        &one.leaf,
        &head.head(),
        &spare(2),
        &person(1),
        &spare(2),
    ));
    let stands = |ledger: &FakeDomainLedger| stands_by(&domain_of(ledger), &spare(2), 3, 3, 4);
    assert_eq!(stands(&ledger), Standing::Waits);
    let four = TreeHash([4; 32]);
    let own = ledger.holds(head_of("local", 3, four, four, &plain(5)));
    assert_eq!(stands(&ledger), Standing::ForGood { entry: own.number });
}

/// act-standing: An act of the drive `local` is held by its own host's
/// head, where its place names the host by its id.
#[test]
fn an_act_of_a_named_host_is_held_by_that_hosts_head_alone() {
    let (ledger, _) = revoked_after(&[5]);
    let domain = domain_of(&ledger);
    let on = |name: String| Place {
        host: name,
        ..act(5)
    };
    let stands = |place: Place| {
        domain
            .standing(&person(1).line(), &domain.owner, Some(&place), &all_own)
            .unwrap()
    };
    assert_eq!(stands(on(host())), Standing::ForGood { entry: 4 });
    let another = "hst-00000000000000000000000000000002".to_string();
    assert_eq!(stands(on(another)), Standing::Revoked { entry: 5 });
}

/// domain-ledger: Keys unchanged; and who holds each key.
#[test]
fn a_stores_head_between_two_key_events_changes_no_key() {
    let (with, one) = revoked_after(&[5]);
    let (without, _) = revoked_after(&[]);
    let (with, without) = (domain_of(&with), domain_of(&without));
    assert_eq!(with.keys.len(), without.keys.len());
    let lines = |domain: &Domain| -> Vec<(KeyLine, bool)> {
        domain.principals[0]
            .keys
            .iter()
            .map(|held| (held.key.clone(), held.stands()))
            .collect()
    };
    assert_eq!(lines(&with), lines(&without));
    assert_eq!(
        serde_json::to_value(&with).unwrap().get("heads"),
        None,
        "the domain's JSON names a store's head"
    );
    assert_eq!(
        with.holder(&person(1).line()),
        Holder::Held {
            principal: one.leaf.clone(),
            kind: PrincipalKind::Owner,
            registered: 1,
            revoked: Some(5),
        }
    );
    assert_eq!(with.holder(&person(3).line()), Holder::Never);
}

/// What a random ledger takes next.
#[derive(Clone, Copy, Debug)]
enum Next {
    Head(u64),
    Machine(u8),
    Gone(u8),
}

/// A ledger of [`person`]'s 1 and its host's key, with `nexts` after them,
/// each of the machine `delta`'s keys signed for by the owner, whether or not
/// the ledger takes it.
fn ledger_of(nexts: &[Next], takes: impl Fn(&Domain, Next) -> bool) -> FakeDomainLedger {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    host_in(&ledger, &one, &one.head());
    for next in nexts {
        let held = domain_of(&ledger);
        if !takes(&held, *next) {
            continue;
        }
        let previous = held.machine("delta").map(|m| m.last_key_event.clone());
        let by = person(1);
        ledger.holds(match *next {
            Next::Head(size) => store_head(size),
            Next::Machine(seed) => {
                let key = plain(seed).line();
                machine_by(
                    &one,
                    "delta",
                    &key,
                    None,
                    previous.as_ref(),
                    &held.head,
                    &by,
                )
            }
            Next::Gone(seed) => {
                let previous = previous.expect("the machine has a key event");
                machine_gone(
                    &one,
                    "delta",
                    &plain(seed).line(),
                    &previous,
                    &held.head,
                    &by,
                )
            }
        });
    }
    ledger
}

/// Whether a ledger whose domain is `held` takes `next`: a key that it never
/// held registered, and a standing key of the machine revoked. A ledger that
/// holds another is unreadable whole, and no act counts by it.
fn is_taken(held: &Domain, next: Next) -> bool {
    match next {
        Next::Head(_) => true,
        Next::Machine(seed) => held.holder(&plain(seed).line()) == Holder::Never,
        Next::Gone(seed) => held
            .machine("delta")
            .and_then(|machine| machine.key(&plain(seed).line()))
            .is_some_and(|key| key.stands()),
    }
}

/// Each act of a key of `delta` that counts for good under a ledger of
/// `nexts` counts for good, at the same entry, under each longer one.
/// Answers how many did.
fn stays_for_good(nexts: &[Next]) -> usize {
    let entries = ledger_of(nexts, is_taken).held();
    let domains: Vec<Domain> = (1..=entries.len())
        .map(|n| read(&entries[..n]).unwrap().unwrap())
        .collect();
    let Some(machine) = domains.last().unwrap().machine("delta") else {
        return 0;
    };
    let mut for_good = 0;
    for held in &machine.keys {
        for number in 1..8 {
            let mut settled = None;
            for domain in &domains {
                let stands = domain
                    .standing(&held.key, &machine.id, Some(&act(number)), &all_own)
                    .unwrap();
                if let Some(before) = settled {
                    assert_eq!(stands, before, "event {number} after {nexts:?}");
                } else if matches!(stands, Standing::ForGood { .. }) {
                    settled = Some(stands);
                    for_good += 1;
                }
            }
        }
    }
    for_good
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(48))]

    /// An act that counts for good under a ledger counts for good, at the
    /// same entry, under each longer one, whatever heads, registrations
    /// and revocations follow.
    #[test]
    fn an_act_that_counts_for_good_does_under_each_longer_ledger(
        nexts in proptest::collection::vec(
            proptest::prop_oneof![
                (1..8u64).prop_map(Next::Head),
                (10..13u8).prop_map(Next::Machine),
                (10..13u8).prop_map(Next::Gone),
            ],
            1..12,
        ),
    ) {
        stays_for_good(&nexts);
    }
}

/// A machine's key registered, and then another key, which the machine never
/// held, revoked for it: the owner's signature makes that no entry, and the
/// ledger that holds it is unreadable, naming it.
#[test]
fn a_revocation_of_a_key_that_the_machine_never_held_leaves_the_ledger_unreadable() {
    let nexts = [Next::Machine(10), Next::Gone(11)];
    let ledger = ledger_of(&nexts, |_, _| true);
    unreadable_at(&ledger, 4, "is no key of the machine delta");
    assert_eq!(ledger_of(&nexts, is_taken).held().len(), 3);
}

/// An act that a head holds before its key's revocation counts for good
/// after it, and one that only a later head holds never does.
#[test]
fn an_act_held_before_its_keys_revocation_counts_for_good_after_it() {
    let nexts = [
        Next::Machine(10),
        Next::Head(2),
        Next::Gone(10),
        Next::Machine(11),
        Next::Head(5),
    ];
    // Events 1 and 2 of the first key, and 3 to 5 of the second.
    assert_eq!(stays_for_good(&nexts), 5);
}

// Each store's head in the ledger, counted only by its checkpoint and its
// signer (store-heads: A head counts only by its checkpoint and its
// signer).

use base64::Engine as _;
use timber_core::domain::CountedHead;
use timber_seams::domain::{Root, StoreHead};
use timber_verify::export::{checkpoint_text, TreeHash};

/// The host every head of these tests names.
fn host() -> String {
    timber_core::heads::host_id(&plain(5).line()).expect("a plain key names its host")
}

/// The head of `timber_<drive>` at `size` with the root `root`, its
/// checkpoint of `checkpoint_root` signed by `by` under its origin.
fn head_of(
    drive: &str,
    size: u64,
    root: TreeHash,
    checkpoint_root: TreeHash,
    by: &SoftKey,
) -> KeyEvent {
    let origin = domain::origin("timber", drive, &host());
    let text = checkpoint_text(&origin, size, checkpoint_root);
    KeyEvent::Head(StoreHead {
        store: "timber".into(),
        drive: drive.into(),
        host: host(),
        size,
        root: Root::new(base64::engine::general_purpose::STANDARD.encode(root.0)),
        checkpoint: by.sign_note(&text).expect("a plain key signs a note"),
        at: "2026-12-15T10:00:00Z".into(),
    })
}

/// A ledger of the owner `person(1)` and the machine `delta` of `plain(5)`.
fn with_delta() -> (FakeDomainLedger, Entry, Entry) {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(machine_by(
        &one,
        "delta",
        &plain(5).line(),
        None,
        None,
        &one.head(),
        &person(1),
    ));
    (ledger, one, two)
}

#[test]
fn a_head_signed_by_a_machines_standing_key_counts_and_changes_no_principal() {
    let (ledger, _, _) = with_delta();
    let before = domain_of(&ledger);
    let root = TreeHash([3; 32]);
    let three = ledger.holds(head_of("local", 3, root, root, &plain(5)));
    let newer = TreeHash([4; 32]);
    let four = ledger.holds(head_of("local", 4, newer, newer, &plain(5)));
    let five = ledger.holds(head_of("d1", 2, root, root, &plain(5)));
    let domain = domain_of(&ledger);
    assert_eq!(domain.uncounted_heads, []);
    let encoded =
        |root: TreeHash| Root::new(base64::engine::general_purpose::STANDARD.encode(root.0));
    assert_eq!(
        domain.heads,
        [
            CountedHead {
                store: "timber".into(),
                drive: "local".into(),
                size: 4,
                root: encoded(newer),
                entry: four.number,
                at: "2026-12-15T10:00:00Z".into(),
                host: host(),
                machine: "delta".into(),
            },
            CountedHead {
                store: "timber".into(),
                drive: "d1".into(),
                size: 2,
                root: encoded(root),
                entry: five.number,
                at: "2026-12-15T10:00:00Z".into(),
                host: host(),
                machine: "delta".into(),
            },
        ]
    );
    assert_eq!(
        domain.newest_head("timber", "local").map(|h| h.entry),
        Some(four.number)
    );
    assert!(three.number < four.number);
    assert_eq!(
        domain.principals, before.principals,
        "a head changed a principal"
    );
    assert_eq!(domain.keys, before.keys);
    assert_eq!(domain.last_key_event, before.last_key_event);
    assert_eq!(
        domain.head,
        five.head(),
        "the ledger's head is not its last entry"
    );
    assert_eq!(
        domain
            .machine_standing(&plain(5).line())
            .and_then(|m| m.name.clone()),
        Some("delta".into())
    );
}

/// The why of the one head of `ledger` that counts for nothing.
fn head_for_nothing(ledger: &FakeDomainLedger) -> String {
    let domain = domain_of(ledger);
    assert_eq!(domain.heads, [], "a head counted");
    let [uncounted] = domain.uncounted_heads.as_slice() else {
        panic!("{:?}", domain.uncounted_heads);
    };
    uncounted.why.clone()
}

#[test]
fn a_head_whose_checkpoint_is_of_another_root_counts_for_nothing_naming_it() {
    let (ledger, _, _) = with_delta();
    let other = TreeHash([9; 32]);
    ledger.holds(head_of("local", 3, TreeHash([3; 32]), other, &plain(5)));
    let why = head_for_nothing(&ledger);
    let named = base64::engine::general_purpose::STANDARD.encode(other.0);
    assert!(why.contains(&named), "{why}");
    assert!(why.contains("root"), "{why}");
}

#[test]
fn a_head_signed_by_a_key_revoked_before_it_counts_for_nothing_naming_the_revocation() {
    let (ledger, one, two) = with_delta();
    let three = ledger.holds(machine_gone(
        &one,
        "delta",
        &plain(5).line(),
        &two.leaf,
        &two.head(),
        &person(1),
    ));
    let root = TreeHash([3; 32]);
    ledger.holds(head_of("local", 3, root, root, &plain(5)));
    let why = head_for_nothing(&ledger);
    assert!(
        why.contains(&format!("entry {} revoked", three.number)),
        "{why}"
    );
}

#[test]
fn a_head_signed_by_no_machines_key_or_of_another_origin_counts_for_nothing() {
    let (ledger, _, _) = with_delta();
    let root = TreeHash([3; 32]);
    ledger.holds(head_of("local", 3, root, root, &plain(7)));
    assert!(
        head_for_nothing(&ledger).contains("no machine's standing key"),
        "a head signed by no machine counted"
    );

    let (ledger, _, _) = with_delta();
    let KeyEvent::Head(mut head) = head_of("d1", 3, root, root, &plain(5)) else {
        unreachable!()
    };
    head.drive = "d2".into();
    ledger.holds(KeyEvent::Head(head));
    let why = head_for_nothing(&ledger);
    assert!(why.contains("boomdrive.dev/timber/d2"), "{why}");
}

/// store-heads: A head that names another host than its signer's counts for
/// nothing.
#[test]
fn a_head_that_names_another_host_than_its_signers_counts_for_nothing() {
    let (ledger, _, _) = with_delta();
    let another = "hst-00000000000000000000000000000002";
    let root = TreeHash([3; 32]);
    let KeyEvent::Head(head) = head_of("local", 3, root, root, &plain(5)) else {
        unreachable!()
    };
    let text = checkpoint_text(&domain::origin("timber", "local", another), 3, root);
    ledger.holds(KeyEvent::Head(StoreHead {
        host: another.into(),
        checkpoint: plain(5).sign_note(&text).expect("a plain key signs a note"),
        ..head
    }));
    let why = head_for_nothing(&ledger);
    assert!(why.contains(another) && why.contains(&host()), "{why}");
}

// Each change of a key, with its entry, the time its entry writes and the
// standing key whose signature made it count (principal-keys: A change's
// signer is the standing key its signature counted by).

use timber_core::domain::{KeyChange, KeyChangeKind};

/// `event` written at `when`, which a later entry's signature does not
/// cover.
fn written(mut event: KeyEvent, when: &str) -> KeyEvent {
    match &mut event {
        KeyEvent::Later { at, .. }
        | KeyEvent::Revoked { at, .. }
        | KeyEvent::MachineRegistered { at, .. }
        | KeyEvent::MachineRevoked { at, .. } => *at = when.into(),
        KeyEvent::First { .. } | KeyEvent::Head(_) | KeyEvent::Unmapped { .. } => {
            unreachable!("only a later key event is written at another time here")
        }
    }
    event
}

/// The time `entry`'s key event writes.
fn entry_at(entry: &Entry) -> &str {
    match &entry.event {
        KeyEvent::First { at, .. }
        | KeyEvent::Later { at, .. }
        | KeyEvent::Revoked { at, .. }
        | KeyEvent::MachineRegistered { at, .. }
        | KeyEvent::MachineRevoked { at, .. } => at,
        KeyEvent::Head(head) => &head.at,
        KeyEvent::Unmapped { .. } => "",
    }
}

/// Each change of `key` in `domain`: which, its entry, its time and the
/// fingerprint of its signer.
fn changes_of(domain: &Domain, key: &KeyLine) -> Vec<(KeyChangeKind, u64, String, String)> {
    let (_, held) = domain.held(key).expect("the ledger holds the key");
    held.changes
        .iter()
        .map(
            |KeyChange {
                 change,
                 entry,
                 at,
                 signed_by,
             }| (*change, *entry, at.clone(), signed_by.clone()),
        )
        .collect()
}

fn print(key: &SoftKey) -> String {
    domain::fingerprint(&key.line())
}

const SECOND_AT: &str = "2026-12-13T09:02:00Z";
const THIRD_AT: &str = "2026-12-13T10:30:00Z";
const FOURTH_AT: &str = "2026-12-13T11:00:00Z";

#[test]
fn the_first_entrys_key_names_its_own_fingerprint_and_the_first_entrys_at() {
    let ledger = FakeDomainLedger::new();
    ledger.holds(first(&person(1)));
    let domain = domain_of(&ledger);
    assert_eq!(
        changes_of(&domain, &person(1).line()),
        [(
            KeyChangeKind::Registered,
            1,
            AT.to_string(),
            print(&person(1))
        )]
    );
}

#[test]
fn a_persons_later_key_names_the_owner_key_that_signed_it_and_not_the_new_key() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    ledger.holds(written(later(&one, &spare(2), &person(1)), SECOND_AT));
    let domain = domain_of(&ledger);
    let changes = changes_of(&domain, &spare(2).line());
    assert_eq!(
        changes,
        [(
            KeyChangeKind::Registered,
            2,
            SECOND_AT.to_string(),
            print(&person(1))
        )]
    );
    assert_ne!(
        changes[0].3,
        print(&spare(2)),
        "the new key's own signature"
    );
}

#[test]
fn a_key_that_signs_its_own_revocation_names_itself() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(written(later(&one, &spare(2), &person(1)), SECOND_AT));
    ledger.holds(written(
        owner_gone(&one, &spare(2).line(), &two.leaf, &two.head(), &spare(2)),
        THIRD_AT,
    ));
    let domain = domain_of(&ledger);
    assert_eq!(
        changes_of(&domain, &spare(2).line()),
        [
            (
                KeyChangeKind::Registered,
                2,
                SECOND_AT.to_string(),
                print(&person(1))
            ),
            (
                KeyChangeKind::Revoked,
                3,
                THIRD_AT.to_string(),
                print(&spare(2))
            ),
        ]
    );
}

#[test]
fn a_machines_key_names_the_owner_key_that_signed_each_change() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(written(later(&one, &spare(2), &person(1)), SECOND_AT));
    let three = ledger.holds(written(
        machine_by(
            &one,
            "delta",
            &plain(5).line(),
            None,
            None,
            &two.head(),
            &spare(2),
        ),
        THIRD_AT,
    ));
    ledger.holds(written(
        machine_gone(
            &one,
            "delta",
            &plain(5).line(),
            &three.leaf,
            &three.head(),
            &person(1),
        ),
        FOURTH_AT,
    ));
    let domain = domain_of(&ledger);
    assert_eq!(
        changes_of(&domain, &plain(5).line()),
        [
            (
                KeyChangeKind::Registered,
                3,
                THIRD_AT.to_string(),
                print(&spare(2))
            ),
            (
                KeyChangeKind::Revoked,
                4,
                FOURTH_AT.to_string(),
                print(&person(1))
            ),
        ]
    );
}

#[test]
fn each_changes_at_is_its_entrys_byte_for_byte() {
    let ledger = FakeDomainLedger::new();
    let one = ledger.holds(first(&person(1)));
    let two = ledger.holds(written(
        later(&one, &spare(2), &person(1)),
        "2026-12-13T09:01:00.250Z",
    ));
    let three = ledger.holds(written(
        machine_by(
            &one,
            "delta",
            &plain(5).line(),
            None,
            None,
            &two.head(),
            &person(1),
        ),
        "2026-12-13T10:30:00.000001Z",
    ));
    ledger.holds(written(
        machine_gone(
            &one,
            "delta",
            &plain(5).line(),
            &three.leaf,
            &three.head(),
            &spare(2),
        ),
        "2026-12-13T11:00:00Z",
    ));
    let entries = ledger.entries().unwrap();
    let domain = domain_of(&ledger);
    let changes: Vec<_> = domain
        .principals
        .iter()
        .flat_map(|principal| &principal.keys)
        .flat_map(|held| &held.changes)
        .collect();
    assert_eq!(changes.len(), 4, "{changes:?}");
    for change in changes {
        let entry = &entries[usize::try_from(change.entry).unwrap() - 1];
        assert_eq!(entry.number, change.entry);
        assert_eq!(change.at, entry_at(entry), "entry {}", change.entry);
    }
}
