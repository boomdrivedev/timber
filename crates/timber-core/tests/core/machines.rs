//! A report counted through a signer of every machine of a pinned trust
//! domain, over the fakes: the listings of one machine's keys read from
//! the fake domain ledger, whose entries a software owner key signs; and
//! every other check passing over such a signer
//! (a-policy-signer-names-every-machine-of-its-domain-for-reports).

use timber_core::domain::{domain_made, machine_registered, machine_revoked, NAMESPACE};
use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::{Entry, Head, KeyEvent, KeyLine, Sshsig};
use timber_seams::{ClaimKind, Digest, Machines, NamedSigner, SignerId};

/// The root that pins the host's local trust domain.
const LOCAL: &str = "local";

/// 2026-12-13T09:00:00Z, when the domain was made, and a minute later,
/// when each later entry was.
const AT: &str = "2026-12-13T09:00:00Z";
const LATER_AT: &str = "2026-12-13T09:01:00Z";

/// The ARN of a machine's key in KMS, of the published form.
const ARN: &str = "arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

/// The owner's security key, made in software from `seed`.
fn owner(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Ed25519Sk, seed)
}

/// `key`'s signature over `message`, as a key event's.
fn signed(key: &SoftKey, message: &[u8]) -> Sshsig {
    Sshsig::new(key.sign(NAMESPACE, message).unwrap())
}

/// The domain's first entry, registering the owner's `key`, signed by it.
fn first(key: &SoftKey) -> KeyEvent {
    KeyEvent::First {
        key: key.line(),
        signature: signed(key, &domain_made(&key.line(), AT)),
        at: AT.into(),
    }
}

/// The machine `machine`'s key `key`, with `kms` for a KMS key, after its
/// key event `previous`, none for its first, and the ledger's `head`,
/// signed for the owner of the domain whose first entry is `first` by
/// `by`.
fn registered(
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
fn revoked(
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

/// The signer of every machine of the domain `local` pins, as the policy
/// names it: by its root alone, which no signer profile reads as a key.
fn every_machine() -> NamedSigner {
    every_machine_of(&Digest::of(b"the local domain's first entry"))
}

/// The signer of every machine of `domain`, which `local` pins.
fn every_machine_of(domain: &Digest) -> NamedSigner {
    NamedSigner {
        id: SignerId::new("machines"),
        verified_by: LOCAL.into(),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
        root: None,
        machines: Some(Machines {
            root: LOCAL.into(),
            domain: domain.clone(),
            machine: None,
        }),
    }
}

/// The listing of the machine `name`, whose id is `id`, by its key
/// `key`, verified by `verified_by`, in the place of
/// [`every_machine_of`] `domain`.
fn listing(
    domain: &Digest,
    name: &str,
    id: &Digest,
    key: &KeyLine,
    verified_by: &str,
) -> NamedSigner {
    let every = every_machine_of(domain);
    NamedSigner {
        verified_by: verified_by.into(),
        machines: Some(Machines {
            machine: Some(timber_seams::ListedMachine {
                name: name.into(),
                id: id.clone(),
                key: key.clone(),
            }),
            ..every.machines.clone().unwrap()
        }),
        ..every
    }
}

// Requirement: A count with no copy of the pinned domain's ledger is
// unreadable, and what a machine's listings are
mod listings {
    use timber_core::machines::listings;
    use timber_fakes::{DomainOp, Fakes, Fault, Times};
    use timber_seams::{Seam, SeamError};

    use super::*;

    /// A machine's plain `ssh-ed25519` key, made in software from `seed`.
    fn ssh(seed: u8) -> KeyLine {
        SoftKey::new(SoftType::Plain, seed).line()
    }

    /// A P-256 key's public half as one OpenSSH line, as the ledger holds
    /// a KMS key's.
    const KMS_KEY: &str = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q=";

    /// The fakes whose domain ledger holds the owner's first entry and
    /// `mac-1`'s `ssh-ed25519` key; the first entry and `mac-1`'s.
    fn with_mac_1() -> (Fakes, Entry, Entry) {
        let fakes = Fakes::new();
        let one = fakes.domain.holds(first(&owner(1)));
        let two = fakes.domain.holds(registered(
            &one,
            "mac-1",
            &ssh(5),
            None,
            None,
            &one.head(),
            &owner(1),
        ));
        (fakes, one, two)
    }

    #[test]
    fn a_standing_ssh_key_gives_one_listing_of_its_line() {
        let (fakes, one, two) = with_mac_1();
        let every = every_machine_of(&one.leaf);
        assert_eq!(
            listings(&fakes.seams(), &every, &two.leaf),
            Ok(vec![listing(
                &one.leaf,
                "mac-1",
                &two.leaf,
                &ssh(5),
                ssh(5).as_str()
            )])
        );
    }

    #[test]
    fn a_kms_key_gives_one_listing_of_its_arn_carrying_its_public_half() {
        let fakes = Fakes::new();
        let one = fakes.domain.holds(first(&owner(1)));
        let two = fakes.domain.holds(registered(
            &one,
            "mac-1",
            &KeyLine::new(KMS_KEY),
            Some(ARN),
            None,
            &one.head(),
            &owner(1),
        ));
        assert_eq!(
            listings(&fakes.seams(), &every_machine_of(&one.leaf), &two.leaf),
            Ok(vec![listing(
                &one.leaf,
                "mac-1",
                &two.leaf,
                &KeyLine::new(KMS_KEY),
                ARN
            )])
        );
    }

    #[test]
    fn a_revoked_key_an_uncounted_key_an_owners_key_and_another_machines_give_none() {
        let (fakes, one, two) = with_mac_1();
        // mac-1's second key, standing, then its first revoked.
        let three = fakes.domain.holds(registered(
            &one,
            "mac-1",
            &ssh(6),
            None,
            Some(&two.leaf),
            &two.head(),
            &owner(1),
        ));
        let four = fakes.domain.holds(revoked(
            &one,
            "mac-1",
            &ssh(5),
            &three.leaf,
            &three.head(),
            &owner(1),
        ));
        // A third key of mac-1 signed by no owner's key: it counts for
        // nothing.
        fakes.domain.holds(registered(
            &one,
            "mac-1",
            &ssh(7),
            None,
            Some(&four.leaf),
            &four.head(),
            &owner(9),
        ));
        // Another machine's key.
        let mac_2 = fakes.domain.holds(registered(
            &one,
            "mac-2",
            &ssh(8),
            None,
            None,
            &four.head(),
            &owner(1),
        ));
        let every = every_machine_of(&one.leaf);
        let seams = fakes.seams();
        assert_eq!(
            listings(&seams, &every, &two.leaf),
            Ok(vec![listing(
                &one.leaf,
                "mac-1",
                &two.leaf,
                &ssh(6),
                ssh(6).as_str()
            )]),
            "only mac-1's standing key is listed"
        );
        assert_eq!(
            listings(&seams, &every, &one.leaf),
            Ok(vec![]),
            "the owner's id names no machine"
        );
        let of_mac_2 = listings(&seams, &every, &mac_2.leaf).unwrap();
        assert_eq!(of_mac_2.len(), 1);
        assert_eq!(of_mac_2[0].verified_by, ssh(8).as_str());
    }

    #[test]
    fn a_machine_the_domain_does_not_hold_gives_none() {
        let (fakes, one, _) = with_mac_1();
        let unheld = Digest::of(b"no machine's first key event");
        assert_eq!(
            listings(&fakes.seams(), &every_machine_of(&one.leaf), &unheld),
            Ok(vec![])
        );
    }

    /// What `listings` answers unreadable: its seam, what it names and
    /// what it says.
    fn unreadable(answer: Result<Vec<NamedSigner>, SeamError>) -> (Seam, String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.source.seam, u.what, u.said.unwrap_or_default()),
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    #[test]
    fn a_ledger_that_cannot_be_read_is_unreadable_with_its_words() {
        let (fakes, one, two) = with_mac_1();
        fakes.domain.fault(
            DomainOp::Entries,
            Fault::Unreadable("the store ledger_local: another process holds it".into()),
            Times::UntilHealed,
        );
        let (seam, what, said) = unreadable(listings(
            &fakes.seams(),
            &every_machine_of(&one.leaf),
            &two.leaf,
        ));
        assert_eq!(seam, Seam::Domain);
        assert_eq!(
            what,
            format!(
                "the machines of the signer machines, every machine of the domain {} that the root local pins",
                one.leaf
            )
        );
        assert!(
            said.contains("the store ledger_local: another process holds it"),
            "{said}"
        );
    }

    #[test]
    fn a_ledger_with_no_entry_is_unreadable_saying_the_host_holds_no_copy() {
        let fakes = Fakes::new();
        let pinned = Digest::of(b"the local domain's first entry");
        let (_, what, said) = unreadable(listings(
            &fakes.seams(),
            &every_machine_of(&pinned),
            &Digest::of(b"mac-1's first key event"),
        ));
        assert!(
            what.contains("the signer machines") && what.contains(pinned.as_str()),
            "{what}"
        );
        assert!(what.contains("the root local"), "{what}");
        assert_eq!(
            said,
            format!("the host holds no copy of the ledger of the domain {pinned}")
        );
    }

    #[test]
    fn a_ledger_of_another_domain_is_unreadable_naming_both() {
        let (fakes, one, two) = with_mac_1();
        let pinned = Digest::of(b"another domain's first entry");
        let (_, what, said) = unreadable(listings(
            &fakes.seams(),
            &every_machine_of(&pinned),
            &two.leaf,
        ));
        assert!(what.contains(pinned.as_str()), "{what}");
        assert_eq!(
            said,
            format!(
                "the host's ledger is of the domain {}, and the root local pins {pinned}",
                one.leaf
            )
        );
    }
}

// Requirement: Every other check passes over a signer of every machine
mod other_checks {
    use serde_json::json;
    use timber_core::check::{Count, WhyWanting};
    use timber_fakes::SignerOp;
    use timber_seams::{AskedOf, ClaimKind, InstallationName, RequiredClaim};

    use super::*;
    use crate::check::{attach, channel, count, published, wanting};
    use crate::world::{version_of, World, HOST};

    /// No signer profile of the world reads a listing of `local`, as no
    /// host's profile reads a root as a key.
    fn unread(world: &World) {
        world.fakes.signer.not_read(LOCAL);
    }

    /// No listing of every machine was asked of the world's signer.
    fn never_asked(world: &World) {
        let asked: Vec<_> = world
            .fakes
            .signer
            .calls()
            .into_iter()
            .filter(|c| c.op == SignerOp::Reads)
            .filter(|c| c.given["listing"]["verified_by"] == LOCAL)
            .collect();
        assert!(asked.is_empty(), "asked {asked:?}");
    }

    #[test]
    fn a_provenance_laptop_made_is_accepted_beside_every_machine() {
        let laptop = crate::check::named(HOST, &[ClaimKind::Provenance], &[]);
        let beside = RequiredClaim {
            signers: vec![laptop, every_machine()],
            ..crate::check::provenance()
        };
        let (world, _) = published(vec![beside]);
        unread(&world);
        let counted = count(&world, &channel(vec![]));
        assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
        never_asked(&world);
    }

    #[test]
    fn an_after_channel_only_every_machine_may_report_for_refuses_naming_the_report() {
        let (world, published) = published(vec![crate::check::provenance()]);
        unread(&world);
        let (_, index) = version_of(&published);
        attach(
            &world,
            index,
            ClaimKind::Report,
            "machines",
            json!({
                "installation": "us",
                "component": "lib",
                "channel": "stable",
                "version": "0.2.0",
                "index": index,
                "runs": index,
                "converged_at": "2026-01-01T00:00:00Z",
                "at": 0,
            }),
        );
        let of_us = RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(InstallationName::new("us")),
            signers: vec![every_machine()],
            asked_of: AskedOf::Every,
        };
        let (_, claim, why) = wanting(count(&world, &channel(vec![of_us.clone()])));
        assert_eq!(claim, of_us);
        assert_eq!(why, WhyWanting::Missing);
        never_asked(&world);
    }
}
