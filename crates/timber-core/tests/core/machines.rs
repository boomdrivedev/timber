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

/// The owner's plain key, made in software from `seed`, of no seed that a
/// machine's key is made from.
fn owner(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Plain, 100 + seed)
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
        installations: None,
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
    fn a_revoked_key_an_owners_key_and_another_machines_give_none() {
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
                "at": "1970-01-01T00:00:00Z",
            }),
        );
        let of_us = RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(InstallationName::new("us")),
            suite: None,
            soak_time: None,
            signers: vec![every_machine()],
            asked_of: AskedOf::Every,
        };
        let (_, claim, why) = wanting(count(&world, &channel(vec![of_us.clone()])));
        assert_eq!(claim, of_us);
        assert_eq!(why, WhyWanting::Missing);
        never_asked(&world);
    }
}

// Requirement: A machine's report counts by its standing key for its
// instance, Requirement: A report counted through every machine names
// its machine, Requirement: An installation no roster gives a machine
// counts no machine's report, and Requirement: A count with no copy of
// the pinned domain's ledger is unreadable
mod count {
    use p256::ecdsa::signature::Signer as _;
    use p256::ecdsa::SigningKey;
    use ssh_key::private::Ed25519Keypair;
    use ssh_key::public::{EcdsaPublicKey, KeyData};
    use ssh_key::{HashAlg, LineEnding, PrivateKey};
    use timber_core::after::Counted;
    use timber_core::{kept_reports, newest, CountedMachine, Reported};
    use timber_fakes::Fakes;
    use timber_seams::{
        ChannelName, ComponentName, DriveStore, Envelope, InstallationName, InstallationReport,
        Record, Revision, SeamError, SeamResult, Signature, Version, IN_TOTO,
    };
    use timber_verify::profiles::signer::host_key::{pae, HostKey, NAMESPACE as CLAIMS};
    use timber_verify::profiles::signer::kms::Kms;

    use super::*;

    /// The moment the host key half tells a listing's `valid-before`
    /// against.
    const NOW: i64 = 1_800_000_000;

    /// A machine's SSH key, made in the test from `seed`.
    fn ssh_key(seed: u8) -> PrivateKey {
        PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]))
    }

    fn line_of(key: &PrivateKey) -> KeyLine {
        KeyLine::new(key.public_key().to_openssh().unwrap())
    }

    /// A machine's key in KMS, made in the test from `seed`.
    fn p256_key(seed: u8) -> SigningKey {
        SigningKey::from_slice(&[seed; 32]).unwrap()
    }

    /// The public half of `key` as the ledger holds a KMS key's.
    fn p256_line(key: &SigningKey) -> KeyLine {
        let point = key.verifying_key().to_encoded_point(false);
        KeyLine::new(
            ssh_key::PublicKey::new(KeyData::Ecdsa(EcdsaPublicKey::NistP256(point)), "")
                .to_openssh()
                .unwrap(),
        )
    }

    fn lib() -> ComponentName {
        ComponentName::new("lib")
    }

    /// A report of `installation` of `lib` on 0.2.0's index.
    fn report_of(installation: &str) -> Reported {
        let index = Digest::of(b"0.2.0's index");
        Reported {
            installation: InstallationName::new(installation),
            component: lib(),
            channel: ChannelName::new("stable"),
            version: Version::new("0.2.0"),
            index: index.clone(),
            runs: index,
            converged_at: "2026-12-13T10:00:00Z".into(),
            at: 1_799_000_000,
            credentials: Default::default(),
        }
    }

    /// `report`'s claim in an envelope holding `signature` over it.
    fn sealed(report: &Reported, sign: impl FnOnce(&[u8]) -> Signature) -> Envelope {
        let payload = crate::world::at_app(report.claim(Revision::new("4f2a9c1"))).payload();
        let signature = sign(&pae(IN_TOTO, &payload));
        Envelope::signed(IN_TOTO, payload, signature)
    }

    /// `report` signed by the SSH key `key`, as a host key signs a claim.
    fn ssh_signed(report: &Reported, key: &PrivateKey) -> Envelope {
        sealed(report, |signed| Signature {
            signer: SignerId::new("a machine"),
            keyid: String::new(),
            sig: key
                .sign(CLAIMS, HashAlg::Sha512, signed)
                .and_then(|sig| sig.to_pem(LineEnding::LF))
                .unwrap()
                .into_bytes(),
            material: None,
        })
    }

    /// `report` signed by the P-256 key `key`, as KMS signs one for `ARN`.
    fn p256_signed(report: &Reported, key: &SigningKey) -> Envelope {
        sealed(report, |signed| {
            let sig: p256::ecdsa::Signature = key.sign(signed);
            Signature {
                signer: SignerId::new(ARN),
                keyid: ARN.into(),
                sig: sig.to_der().as_bytes().to_vec(),
                material: None,
            }
        })
    }

    /// `envelope`, holding `report`, recorded in the drive store as an
    /// apply records it.
    fn kept(fakes: &Fakes, report: &Reported, envelope: &Envelope) {
        fakes
            .drive_store
            .record(&Record::Report(InstallationReport {
                installation: report.installation.clone(),
                component: report.component.clone(),
                channel: report.channel.clone(),
                index: report.index.clone(),
                envelope: envelope.clone(),
            }))
            .unwrap();
    }

    /// The fakes whose domain ledger holds the owner's first entry and
    /// `mac-1`'s and `mac-2`'s SSH keys; the first entry, `mac-1`'s and
    /// `mac-2`'s.
    fn domain() -> (Fakes, Entry, Entry, Entry) {
        let fakes = Fakes::new();
        let one = fakes.domain.holds(first(&owner(1)));
        let mac_1 = fakes.domain.holds(registered(
            &one,
            "mac-1",
            &line_of(&ssh_key(5)),
            None,
            None,
            &one.head(),
            &owner(1),
        ));
        let mac_2 = fakes.domain.holds(registered(
            &one,
            "mac-2",
            &line_of(&ssh_key(6)),
            None,
            None,
            &mac_1.head(),
            &owner(1),
        ));
        (fakes, one, mac_1, mac_2)
    }

    /// The newest report of `installation` counted through `reporters`,
    /// `machine` the one the roster gives it, over the fakes with the
    /// verify crate's host key half and its KMS half, which reaches no
    /// service, as the signers.
    fn newest_of(
        fakes: &Fakes,
        installation: &str,
        reporters: &[NamedSigner],
        machine: Option<&Digest>,
    ) -> SeamResult<Counted> {
        let mut seams = fakes.seams();
        seams.signers = vec![Box::new(HostKey::at(NOW)), Box::new(Kms)];
        newest(
            &seams,
            &InstallationName::new(installation),
            &lib(),
            reporters,
            machine,
        )
    }

    /// The reports of `installation` the drive store holds, counted or not.
    fn attached(fakes: &Fakes, installation: &str) -> usize {
        kept_reports(
            &timber_core::check::Chained(&fakes.drive_store),
            &InstallationName::new(installation),
            &lib(),
        )
        .unwrap()
        .0
        .attached
        .len()
    }

    /// What a count answers absent: what it names.
    fn absent(answer: SeamResult<Counted>) -> String {
        match answer {
            Err(SeamError::Absent(a)) => a.what,
            other => panic!("answered {other:?}, not absent"),
        }
    }

    #[test]
    fn the_machines_own_key_counts_its_report_through_every_machine_naming_it() {
        let (fakes, one, mac_1, _) = domain();
        let report = report_of("mac-1");
        let envelope = ssh_signed(&report, &ssh_key(5));
        kept(&fakes, &report, &envelope);
        let counted = newest_of(
            &fakes,
            "mac-1",
            &[every_machine_of(&one.leaf)],
            Some(&mac_1.leaf),
        )
        .unwrap();
        assert_eq!(counted.newest.claim, envelope.digest());
        assert_eq!(counted.newest.report, report);
        assert_eq!(counted.signer, SignerId::new("machines"));
        assert_eq!(
            counted.machine,
            Some(CountedMachine {
                name: "mac-1".into(),
                id: mac_1.leaf.clone(),
            })
        );
        let json = serde_json::to_value(&counted).unwrap();
        assert_eq!(json["machine"]["name"], "mac-1");
        assert_eq!(json["machine"]["id"], serde_json::json!(mac_1.leaf));
    }

    #[test]
    fn another_machines_key_counts_the_report_for_nothing_and_it_stays_attached() {
        let (fakes, one, mac_1, _) = domain();
        let report = report_of("mac-1");
        kept(&fakes, &report, &ssh_signed(&report, &ssh_key(6)));
        let what = absent(newest_of(
            &fakes,
            "mac-1",
            &[every_machine_of(&one.leaf)],
            Some(&mac_1.leaf),
        ));
        assert!(what.contains("installation mac-1 of lib"), "{what}");
        assert_eq!(attached(&fakes, "mac-1"), 1);
    }

    #[test]
    fn a_revoked_keys_report_counts_for_nothing_and_stays_attached() {
        let (fakes, one, mac_1, mac_2) = domain();
        let report = report_of("mac-1");
        kept(&fakes, &report, &ssh_signed(&report, &ssh_key(5)));
        fakes.domain.holds(revoked(
            &one,
            "mac-1",
            &line_of(&ssh_key(5)),
            &mac_1.leaf,
            &mac_2.head(),
            &owner(1),
        ));
        let what = absent(newest_of(
            &fakes,
            "mac-1",
            &[every_machine_of(&one.leaf)],
            Some(&mac_1.leaf),
        ));
        assert!(what.contains("installation mac-1 of lib"), "{what}");
        assert_eq!(attached(&fakes, "mac-1"), 1);
    }

    #[test]
    fn a_ledger_with_a_key_entry_that_fails_a_check_leaves_the_report_unreadable() {
        let (fakes, one, mac_1, mac_2) = domain();
        // mac-1's second key, registered by an entry no owner's key
        // signed.
        fakes.domain.holds(registered(
            &one,
            "mac-1",
            &line_of(&ssh_key(7)),
            None,
            Some(&mac_1.leaf),
            &mac_2.head(),
            &owner(9),
        ));
        let report = report_of("mac-1");
        kept(&fakes, &report, &ssh_signed(&report, &ssh_key(7)));
        let answer = newest_of(
            &fakes,
            "mac-1",
            &[every_machine_of(&one.leaf)],
            Some(&mac_1.leaf),
        );
        let Err(not) = &answer else {
            panic!("a ledger with a bad entry answered {answer:?}");
        };
        assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
        assert!(
            not.to_string().contains("by no standing owner key"),
            "{not}"
        );
    }

    #[test]
    fn an_owners_key_counts_the_report_through_no_signer_of_every_machine() {
        let (fakes, one, mac_1, _) = domain();
        let report = report_of("mac-1");
        let envelope = sealed(&report, |signed| Signature {
            signer: SignerId::new("the owner"),
            keyid: String::new(),
            sig: owner(1).sign(CLAIMS, signed).unwrap().into_bytes(),
            material: None,
        });
        kept(&fakes, &report, &envelope);
        absent(newest_of(
            &fakes,
            "mac-1",
            &[every_machine_of(&one.leaf)],
            Some(&mac_1.leaf),
        ));
    }

    #[test]
    fn a_machines_key_in_a_key_service_counts_by_the_half_the_ledger_holds() {
        let fakes = Fakes::new();
        let one = fakes.domain.holds(first(&owner(1)));
        let key = p256_key(7);
        let mac_1 = fakes.domain.holds(registered(
            &one,
            "mac-1",
            &p256_line(&key),
            Some(ARN),
            None,
            &one.head(),
            &owner(1),
        ));
        let report = report_of("mac-1");
        let envelope = p256_signed(&report, &key);
        kept(&fakes, &report, &envelope);
        // The KMS half bound holds no client, no credential and no
        // endpoint: no request can reach KMS.
        let counted = newest_of(
            &fakes,
            "mac-1",
            &[every_machine_of(&one.leaf)],
            Some(&mac_1.leaf),
        )
        .unwrap();
        assert_eq!(counted.newest.claim, envelope.digest());
        assert_eq!(counted.signer, SignerId::new("machines"));
        assert_eq!(counted.machine.map(|m| m.name), Some("mac-1".to_string()));
    }

    #[test]
    fn a_machines_report_of_an_installation_no_roster_gives_it_is_absent_and_no_ledger_is_read() {
        let fakes = Fakes::new();
        let one = fakes.domain.holds(first(&owner(1)));
        fakes.domain.holds(registered(
            &one,
            "delta",
            &line_of(&ssh_key(5)),
            None,
            None,
            &one.head(),
            &owner(1),
        ));
        let report = report_of("srv");
        kept(&fakes, &report, &ssh_signed(&report, &ssh_key(5)));
        let what = absent(newest_of(
            &fakes,
            "srv",
            &[every_machine_of(&one.leaf)],
            None,
        ));
        assert!(what.contains("installation srv of lib"), "{what}");
        assert!(what.ends_with("no roster gives srv a machine"), "{what}");
        assert!(
            fakes.domain.calls().is_empty(),
            "the host's ledger was read"
        );
    }

    #[test]
    fn another_reporter_beside_every_machine_counts_with_no_ledger_read() {
        let (fakes, one, _, _) = domain();
        let deployer = ssh_key(8);
        let listed = NamedSigner {
            id: SignerId::new("deployer"),
            verified_by: line_of(&deployer).as_str().to_string(),
            kinds: vec![ClaimKind::Report],
            checks: vec![],
            root: None,
            machines: None,
            installations: None,
        };
        let report = report_of("srv");
        let envelope = ssh_signed(&report, &deployer);
        kept(&fakes, &report, &envelope);
        let counted =
            newest_of(&fakes, "srv", &[listed, every_machine_of(&one.leaf)], None).unwrap();
        assert_eq!(counted.newest.claim, envelope.digest());
        assert_eq!(counted.signer, SignerId::new("deployer"));
        assert_eq!(counted.machine, None);
        assert_eq!(serde_json::to_value(&counted).unwrap().get("machine"), None);
        assert!(
            fakes.domain.calls().is_empty(),
            "the host's ledger was read"
        );
    }

    /// What a count answers unreadable: what it names and what it says.
    fn unreadable(answer: SeamResult<Counted>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    #[test]
    fn a_host_of_another_domain_is_unreadable_naming_both() {
        let (fakes, one, mac_1, _) = domain();
        let report = report_of("mac-1");
        kept(&fakes, &report, &ssh_signed(&report, &ssh_key(5)));
        let pinned = Digest::of(b"another domain's first entry");
        let (what, said) = unreadable(newest_of(
            &fakes,
            "mac-1",
            &[every_machine_of(&pinned)],
            Some(&mac_1.leaf),
        ));
        assert!(what.contains("the signer machines"), "{what}");
        assert!(what.contains("the root local"), "{what}");
        assert!(what.contains(pinned.as_str()), "{what}");
        assert!(said.contains(one.leaf.as_str()), "{said}");
    }

    #[test]
    fn a_host_with_no_ledger_is_unreadable_saying_it_holds_no_copy() {
        let fakes = Fakes::new();
        let pinned = Digest::of(b"the local domain's first entry");
        let report = report_of("mac-1");
        kept(&fakes, &report, &ssh_signed(&report, &ssh_key(5)));
        let (what, said) = unreadable(newest_of(
            &fakes,
            "mac-1",
            &[every_machine_of(&pinned)],
            Some(&Digest::of(b"mac-1's first key event")),
        ));
        assert!(what.contains("the signer machines"), "{what}");
        assert!(what.contains("the root local"), "{what}");
        assert!(what.contains(pinned.as_str()), "{what}");
        assert_eq!(
            said,
            format!("the host holds no copy of the ledger of the domain {pinned}")
        );
    }
}
