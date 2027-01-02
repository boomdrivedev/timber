//! A store's head written into the host's trust domain's ledger, over the
//! fakes: the fake drive store's tree, the fake ledger of a trust domain
//! whose entries a software owner key signs, and the fake signer's
//! software note key (store-heads).

use base64::Engine as _;
use timber_core::domain::{self, domain_made, machine_registered, machine_revoked, NAMESPACE};
use timber_core::heads::{self, host_id, Wrote};
use timber_fakes::{DomainOp, Fakes, Fault, SoftKey, SoftType, Times, NOW};
use timber_seams::domain::{Entry, KeyEvent, KeyLine, Sshsig};
use timber_seams::{
    Act, ActRefused, Branch, ComponentName, Digest, DriveStore as _, Envelope, Made, NamedSigner,
    Record, Revision, Seam, SeamResult, SignedAs, Signer, SignerId, Source, Version,
};
use timber_verify::export::{head_key, note_key, read_head};

const AT: &str = "2026-12-13T09:00:00Z";

/// The identity the host's signer signs as.
fn host() -> SignerId {
    SignerId::new("host")
}

/// The owner's plain key.
fn owner() -> SoftKey {
    SoftKey::new(SoftType::Plain, 1)
}

/// The machine `delta`'s plain key, the host's.
fn delta() -> SoftKey {
    SoftKey::new(SoftType::Plain, 5)
}

fn signed(key: &SoftKey, message: &[u8]) -> Sshsig {
    Sshsig::new(key.sign(NAMESPACE, message).unwrap())
}

/// Fakes whose ledger holds the owner's first entry and the machine
/// `delta`'s key, whose signer signs notes with delta's key as `host`,
/// and whose drive store is of `drive`; and delta's key event.
fn domain_of(drive: &str) -> (Fakes, Entry, Entry) {
    let fakes = Fakes::new();
    let key = owner();
    let one = fakes.domain.holds(KeyEvent::First {
        key: key.line(),
        signature: signed(&key, &domain_made(&key.line(), AT)),
        at: AT.into(),
    });
    let two = fakes.domain.holds(registered(&one, &delta().line(), &one));
    fakes.signer.hold(&host());
    fakes.signer.note_with(delta());
    fakes.drive_store.set_drive(drive);
    (fakes, one, two)
}

/// The machine `delta`'s key `key`, its first, after `after`.
fn registered(first: &Entry, key: &KeyLine, after: &Entry) -> KeyEvent {
    let domain = &first.leaf;
    let head = after.head();
    KeyEvent::MachineRegistered {
        machine: "delta".into(),
        key: key.clone(),
        kms: None,
        previous: None,
        head: head.clone(),
        by: domain.clone(),
        signature: signed(
            &owner(),
            &machine_registered(domain, "delta", key, None, None, &head, domain),
        ),
        at: AT.into(),
    }
}

/// A publish of `version` of `lib`, recorded in the drive store.
fn publish(version: &str) -> Record {
    Record::Publish(timber_seams::Publish {
        component: ComponentName::new("lib"),
        version: Version::new(version),
        tag: format!("lib-v{version}"),
        revision: Revision::new("4f2a9c1"),
        branch: Branch::new("main"),
        index: Digest::of(version.as_bytes()),
        store: Source::new(Seam::Store, "layout, /srv/timber"),
        notes: None,
        link: None,
        outputs: vec![],
    })
}

/// A refused promotion of `0.2.0`, recorded in the drive store.
fn refusal() -> Record {
    Record::Refusal(ActRefused {
        act: Act::Promote,
        branch: Some(Branch::new("main")),
        revision: Some(Revision::new("4f2a9c1")),
        component: Some(ComponentName::new("lib")),
        version: Some(Version::new("0.2.0")),
        channel: None,
        installation: None,
        index: None,
        source: Source::new(Seam::Policy, "file"),
        words: "refused: the claim `acceptance` is wanting".into(),
        at: NOW,
    })
}

/// The head `wrote` appended, and its event.
fn written(wrote: &Wrote) -> (Entry, timber_seams::domain::StoreHead) {
    let Wrote::Head(entry) = wrote else {
        panic!("the write answered {wrote:?}, not a head");
    };
    let KeyEvent::Head(head) = &entry.event else {
        panic!("the entry is {:?}, not a head", entry.event);
    };
    (entry.clone(), head.clone())
}

/// The warning `wrote` answered, as the act's answer renders it.
fn warned(wrote: &Wrote) -> String {
    wrote
        .warning()
        .unwrap_or_else(|| panic!("the write answered {wrote:?}, not a warning"))
        .to_string()
}

// Requirement: Each head is a v1.HeadWritten

#[test]
fn a_head_names_the_store_timber_its_drive_size_root_and_moment() {
    let (fakes, _, two) = domain_of("local");
    for _ in 0..3 {
        fakes.drive_store.record(&refusal()).unwrap();
    }
    let seams = fakes.seams();
    let tree = fakes.drive_store.tree().unwrap();
    let (entry, head) = written(&heads::write(&seams, &fakes.signer, &host(), NOW));
    assert_eq!(entry.number, two.number + 1);
    assert_eq!(
        (head.store.as_str(), head.drive.as_str(), head.size),
        ("timber", "local", 3)
    );
    assert_eq!(head.root, tree.root);
    assert_eq!(head.at, timber_seams::utc(NOW));
    assert_eq!(fakes.domain.held().last(), Some(&entry));
    let counted = domain::read(&fakes.domain.held()).unwrap().unwrap();
    assert_eq!(
        counted.uncounted_heads,
        [],
        "the head the core wrote counts for nothing"
    );
    assert_eq!(counted.heads.len(), 1);
    assert_eq!(counted.heads[0].machine, "delta");
}

// Requirement: A head's checkpoint is a signed note of its store's origin

#[test]
fn the_checkpoint_of_a_drive_of_the_host_is_of_its_origin() {
    let (fakes, _, _) = domain_of("d1");
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    fakes.drive_store.record(&refusal()).unwrap();
    fakes.drive_store.record(&refusal()).unwrap();
    let (_, head) = written(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    let lines: Vec<&str> = head.checkpoint.lines().collect();
    assert_eq!(
        lines[..3],
        ["boomdrive.dev/timber/d1", "3", head.root.as_str()]
    );
    let signatures: Vec<&&str> = lines.iter().filter(|l| l.starts_with('\u{2014}')).collect();
    assert_eq!(signatures.len(), 1, "{}", head.checkpoint);
    assert!(
        signatures[0].starts_with("\u{2014} boomdrive.dev/timber/d1 "),
        "{}",
        head.checkpoint
    );
}

#[test]
fn the_checkpoint_of_the_drive_local_names_the_host_in_its_origin() {
    let (fakes, _, _) = domain_of("local");
    fakes.drive_store.record(&refusal()).unwrap();
    let (_, head) = written(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    let origin = format!("boomdrive.dev/timber/local/{}", head.host);
    assert_eq!(head.checkpoint.lines().next(), Some(origin.as_str()));
}

// Requirement: A head names its host by its signing key

#[test]
fn a_heads_host_is_hst_and_the_sha256_of_its_signing_keys_32_bytes() {
    let (fakes, _, _) = domain_of("local");
    fakes.drive_store.record(&refusal()).unwrap();
    let (_, head) = written(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    let bytes = note_key(delta().line().as_str()).unwrap();
    let hex = Digest::of(&bytes).hex().to_string();
    assert_eq!(head.host, format!("hst-{}", &hex[..32]));
    assert_eq!(host_id(&delta().line()), Ok(head.host.clone()));
    assert!(
        head.host.len() == 36 && head.host[4..].chars().all(|c| c.is_ascii_hexdigit()),
        "{}",
        head.host
    );
}

// Requirement: The host's machine key signs each head

#[test]
fn a_head_signed_by_a_machines_key_verifies_under_it() {
    let (fakes, _, _) = domain_of("local");
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    let (_, head) = written(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    let origin = domain::origin("timber", "local", &head.host);
    let key = head_key(delta().line().as_str()).unwrap();
    let read = read_head(&head.checkpoint, &origin, &[key]);
    assert_eq!(read.signed, Ok(()));
    assert_eq!(read.size, Some(1));
    let encoded = base64::engine::general_purpose::STANDARD.encode(read.root.unwrap().0);
    assert_eq!(encoded, head.root.as_str());
}

#[test]
fn a_host_whose_key_no_machine_holds_writes_none_and_warns_naming_it() {
    let (fakes, _, _) = domain_of("local");
    let stranger = SoftKey::new(SoftType::Plain, 7);
    fakes.signer.note_with(stranger.clone());
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    let before = fakes.domain.held();
    let warning = warned(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    assert_eq!(fakes.domain.held(), before, "the ledger took an entry");
    assert!(
        warning.starts_with("the head of timber_local is not in the ledger: "),
        "{warning}"
    );
    assert!(
        warning.contains(&domain::fingerprint(&stranger.line())),
        "{warning}"
    );
    assert!(warning.contains("timber init --key"), "{warning}");
}

#[test]
fn a_host_whose_machine_key_was_revoked_writes_none_and_warns_naming_the_key() {
    let (fakes, one, two) = domain_of("local");
    let head = two.head();
    let domain = &one.leaf;
    fakes.domain.holds(KeyEvent::MachineRevoked {
        machine: "delta".into(),
        key: delta().line(),
        previous: two.leaf.clone(),
        head: head.clone(),
        by: domain.clone(),
        signature: signed(
            &owner(),
            &machine_revoked(domain, "delta", &delta().line(), &two.leaf, &head, domain),
        ),
        at: AT.into(),
    });
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    let before = fakes.domain.held();
    let warning = warned(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    assert_eq!(fakes.domain.held(), before, "the ledger took an entry");
    assert!(
        warning.contains(&domain::fingerprint(&delta().line())),
        "{warning}"
    );
}

// Requirement: A host with no trust domain writes no head

#[test]
fn a_host_with_no_trust_domain_writes_nothing_and_warns_of_none() {
    let fakes = Fakes::new();
    fakes.signer.hold(&host());
    fakes.signer.note_with(delta());
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    assert_eq!(
        heads::write(&fakes.seams(), &fakes.signer, &host(), NOW),
        Wrote::Nothing
    );
    assert_eq!(fakes.domain.held(), []);
    assert!(
        fakes
            .domain
            .calls()
            .iter()
            .all(|call| call.op != DomainOp::Append),
        "the ledger was asked to append"
    );
}

// Requirement: A host that attached writes no head into its ledger

#[test]
fn a_host_that_attached_writes_no_head_and_warns_naming_its_attach() {
    let (fakes, _, _) = domain_of("local");
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    let words = "/home/delta/.config/flume/accounts/acc-a/host.toml is on this host: the host's ledger takes no entry after its attach, and a store's head waits for the account's ledger";
    fakes.domain.fault(
        DomainOp::Append,
        Fault::Refused(words.into()),
        Times::UntilHealed,
    );
    let before = fakes.domain.held();
    let warning = warned(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    assert_eq!(fakes.domain.held(), before);
    assert!(
        warning.contains("takes no entry after its attach"),
        "{warning}"
    );
}

// Requirement: A head signed by no host key is none

/// A key service's signer: the fake's claims, and a P-256 key, which
/// signs no note.
struct KeyService(timber_fakes::FakeSigner);

impl Signer for KeyService {
    fn sign(&self, claim: &timber_seams::Claim, identity: &SignerId) -> SeamResult<Envelope> {
        self.0.sign(claim, identity)
    }
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made> {
        self.0.verify(attestation, signers, signed_as)
    }
    fn reads(&self, listing: &NamedSigner) -> bool {
        self.0.reads(listing)
    }
    fn key_kind(&self) -> String {
        "ecdsa-sha2-nistp256".into()
    }
}

#[test]
fn a_key_services_signer_writes_no_head_and_warns_that_only_a_host_key_signs_one() {
    let (fakes, _, _) = domain_of("local");
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    let seams = fakes.seams();
    let before = fakes.domain.held();
    let service = KeyService(fakes.signer.clone());
    let warning = warned(&heads::write(&seams, &service, &host(), NOW));
    assert_eq!(fakes.domain.held(), before);
    assert!(
        warning.contains("only an ssh-ed25519 host key signs a store's head"),
        "{warning}"
    );
}

// The ledger that moved between the read and the append is read again,
// and a head it holds already is not written again.

#[test]
fn a_ledger_moved_before_the_append_is_read_again_and_written_once_more() {
    let (fakes, one, two) = domain_of("local");
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    let other = SoftKey::new(SoftType::Plain, 8);
    fakes.domain.cut_in(KeyEvent::MachineRegistered {
        machine: "deploy".into(),
        key: other.line(),
        kms: None,
        previous: None,
        head: two.head(),
        by: one.leaf.clone(),
        signature: signed(
            &owner(),
            &machine_registered(
                &one.leaf,
                "deploy",
                &other.line(),
                None,
                None,
                &two.head(),
                &one.leaf,
            ),
        ),
        at: AT.into(),
    });
    let (entry, _) = written(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    assert_eq!(entry.number, 4, "the head is not after the entry cut in");
    let appends = fakes
        .domain
        .calls()
        .iter()
        .filter(|call| call.op == DomainOp::Append)
        .count();
    assert_eq!(appends, 2);
}

#[test]
fn a_head_the_ledger_holds_at_that_size_is_not_written_again() {
    let (fakes, _, _) = domain_of("local");
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    written(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    let held = fakes.domain.held();
    assert_eq!(
        heads::write(&fakes.seams(), &fakes.signer, &host(), NOW),
        Wrote::Nothing
    );
    assert_eq!(fakes.domain.held(), held);
}

/// store-heads: A store smaller than its newest head. The store was begun
/// anew, and its first write is written into the ledger though the ledger
/// holds a larger head, and so is a tree of the same size with another root.
#[test]
fn a_store_begun_anew_writes_its_head_below_the_ledgers_newest() {
    let (fakes, _, _) = domain_of("local");
    let seams = fakes.seams();
    let write = || heads::write(&seams, &fakes.signer, &host(), NOW);
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    fakes.drive_store.record(&publish("0.3.0")).unwrap();
    let (first, larger) = written(&write());
    assert_eq!(larger.size, 2);
    fakes.drive_store.rebuilt();
    fakes.drive_store.record(&refusal()).unwrap();
    let (second, smaller) = written(&write());
    assert_eq!((second.number, smaller.size), (first.number + 1, 1));
    assert_eq!(write(), Wrote::Nothing, "the head of this tree is held");
    fakes.drive_store.record(&refusal()).unwrap();
    let (_, equal) = written(&write());
    assert_eq!(equal.size, larger.size);
    assert_ne!(equal.root, larger.root);
    let counted = domain::read(&fakes.domain.held()).unwrap().unwrap();
    assert_eq!(counted.uncounted_heads, []);
    assert_eq!(counted.counted_heads.len(), 3);
}

/// store-heads: A ledger with a key entry that fails a check.
#[test]
fn a_ledger_with_a_key_entry_that_fails_a_check_takes_no_head_and_warns() {
    let (fakes, one, two) = domain_of("local");
    fakes.drive_store.record(&publish("0.2.0")).unwrap();
    // delta's first key again, which the ledger holds already.
    fakes.domain.holds(registered(&one, &delta().line(), &two));
    let held = fakes.domain.held();
    let warning = warned(&heads::write(&fakes.seams(), &fakes.signer, &host(), NOW));
    assert_eq!(fakes.domain.held(), held);
    assert!(warning.contains("timber_local"), "{warning}");
    assert!(warning.contains("entry 3: "), "{warning}");
    assert!(
        warning.contains("a backup of timber's data folder"),
        "{warning}"
    );
}

#[test]
fn an_empty_store_writes_nothing() {
    let (fakes, _, _) = domain_of("local");
    let held = fakes.domain.held();
    assert_eq!(
        heads::write(&fakes.seams(), &fakes.signer, &host(), NOW),
        Wrote::Nothing
    );
    assert_eq!(fakes.domain.held(), held);
}

/// A head written after each write of an act: a publish, a member's
/// signed move, the policy's move of two channels, a refusal, a record
/// held already, and a head left out that the next write covers
/// (store-heads: A head is written after each write to timber's store; A
/// head that cannot be written leaves the act as recorded).
mod after_each_write {
    use timber_core::domain;
    use timber_core::{
        follow_publish, publish, rebuild, Ask, FollowPublish, RebuildAsk, RecordedAs,
    };
    use timber_fakes::{DomainOp, Fakes, Fault, Times, NOW};
    use timber_seams::domain::{Entry, Heads, KeyEvent, StoreHead};
    use timber_seams::{
        Branch, ComponentName, DriveStore as _, SeamError, Seams, SignerId, Version,
    };

    use super::{delta, owner, registered, signed, AT};
    use crate::world::{self, World, HOST};

    /// `fakes`' ledger made to hold the owner's first entry and the
    /// machine `delta`'s key, the signer signing notes with delta's key.
    fn with_domain(fakes: &Fakes) {
        let key = owner();
        let one = fakes.domain.holds(KeyEvent::First {
            key: key.line(),
            signature: signed(&key, &domain::domain_made(&key.line(), AT)),
            at: AT.into(),
        });
        fakes.domain.holds(registered(&one, &delta().line(), &one));
        fakes.signer.note_with(delta());
    }

    /// `fakes`' seams, each write's head signed as `signer` at the fakes'
    /// moment.
    fn seams(fakes: &Fakes, signer: &str) -> Seams {
        let mut seams = fakes.seams();
        seams.heads = Heads::new(
            Some((SignerId::new(signer), Box::new(fakes.signer.clone()))),
            || NOW,
        );
        seams
    }

    /// The store's head of `entry`, where it holds one.
    fn head_of(entry: &Entry) -> Option<&StoreHead> {
        match &entry.event {
            KeyEvent::Head(head) => Some(head),
            _ => None,
        }
    }

    /// The ledger's last entry, a head of `timber_<drive>` at the size of
    /// the drive store's log now, counted by the core's read.
    fn last_is_the_head_now(fakes: &Fakes, drive: &str) {
        let held = fakes.domain.held();
        let last = held.last().expect("the ledger holds an entry");
        let head = head_of(last).unwrap_or_else(|| panic!("the last entry is {last:?}"));
        let tree = fakes.drive_store.tree().unwrap();
        assert_eq!(
            (head.store.as_str(), head.drive.as_str(), head.size),
            ("timber", drive, tree.size)
        );
        let read = domain::read(&held).unwrap().unwrap();
        assert_eq!(
            read.uncounted_heads,
            [],
            "a head written counts for nothing"
        );
        assert_eq!(
            read.newest_head("timber", drive).map(|h| h.entry),
            Some(last.number)
        );
    }

    /// The number of heads the ledger holds.
    fn heads_held(fakes: &Fakes) -> usize {
        fakes
            .domain
            .held()
            .iter()
            .filter(|entry| head_of(entry).is_some())
            .count()
    }

    #[test]
    fn a_publish_leaves_the_head_of_its_store_last_in_the_ledger() {
        let world = World::new();
        with_domain(&world.fakes);
        let seams = seams(&world.fakes, HOST);
        let answer = publish(&seams, &world.history(), &world.ask_for("lib")).unwrap();
        assert!(
            answer.components.iter().all(|(_, a)| a.is_ok()),
            "{answer:?}"
        );
        assert_eq!(seams.heads.warnings(), Vec::<String>::new());
        last_is_the_head_now(&world.fakes, "local");
        let size = world.fakes.drive_store.tree().unwrap().size;
        assert_eq!(
            heads_held(&world.fakes) as u64,
            size,
            "a head after each write"
        );
    }

    #[test]
    fn a_members_signed_move_leaves_the_head_of_its_drives_store_last() {
        let crate::promotion::Two { world, .. } = crate::promotion::two();
        world.fakes.drive_store.set_drive("d1");
        with_domain(&world.fakes);
        let seams = seams(&world.fakes, "gate");
        let moved = world::person_moves(
            &seams,
            &world.history(),
            &crate::promotion::ask(crate::promotion::to("0.2.0")),
            world::CASEY,
        );
        assert!(moved.is_ok(), "{moved:?}");
        assert_eq!(seams.heads.warnings(), Vec::<String>::new());
        last_is_the_head_now(&world.fakes, "d1");
    }

    #[test]
    fn the_policys_move_of_two_channels_writes_a_head_after_each_append() {
        use crate::follow::on_publish::{beta_world, follows, host, of};
        let (world, _) = beta_world();
        follows(&world, &of("lib", "edge"), false, vec![], vec![host()]);
        with_domain(&world.fakes);
        let seams = seams(&world.fakes, HOST);
        let before = heads_held(&world.fakes);
        let followed = follow_publish(
            &seams,
            &world.history(),
            &FollowPublish {
                branch: Branch::new("main"),
                component: Some(ComponentName::new("lib")),
                version: Version::new("0.2.0"),
                signer: SignerId::new(HOST),
                at: NOW,
            },
        )
        .unwrap();
        let moved = followed.channels.iter().filter(|(_, a)| a.is_ok()).count();
        assert_eq!(moved, 2, "{followed:?}");
        assert_eq!(
            heads_held(&world.fakes) - before,
            2,
            "a head after each channel's append"
        );
        last_is_the_head_now(&world.fakes, "local");
    }

    #[test]
    fn a_refusal_recorded_leaves_the_head_of_the_store_after_it() {
        let world = World::new();
        with_domain(&world.fakes);
        let seams = seams(&world.fakes, HOST);
        let unlanded = world.repo.touch("feat: not landed", &["crates/lib"]);
        let answer = publish(
            &seams,
            &world.history(),
            &Ask {
                revision: unlanded,
                ..world.ask_for("lib")
            },
        );
        assert!(matches!(answer, Err(SeamError::Refused(_))), "{answer:?}");
        assert_eq!(world.fakes.drive_store.refusals_recorded().len(), 1);
        last_is_the_head_now(&world.fakes, "local");
        assert_eq!(world.fakes.drive_store.tree().unwrap().size, 1);
    }

    #[test]
    fn a_record_held_already_writes_no_head() {
        let world = World::new();
        with_domain(&world.fakes);
        let seams = seams(&world.fakes, HOST);
        publish(&seams, &world.history(), &world.ask_for("lib")).unwrap();
        let held = world.fakes.domain.held();
        let rebuilt = rebuild(
            &seams,
            &world.history(),
            &RebuildAsk {
                branch: world.main.clone(),
                revision: world.head.clone(),
                store: world::store(),
            },
        )
        .unwrap();
        assert!(
            rebuilt
                .entries
                .iter()
                .all(|(_, written)| written == &Ok(RecordedAs::Held)),
            "{rebuilt:?}"
        );
        assert_eq!(world.fakes.domain.held(), held, "the ledger took an entry");
    }

    #[test]
    fn a_head_left_out_by_a_held_ledger_is_covered_by_the_next_write() {
        let world = World::new();
        with_domain(&world.fakes);
        let seams = seams(&world.fakes, HOST);
        let held = "another process holds the store at /state/timber/stores/ledger_local, and timber waited 30 seconds for it";
        world.fakes.domain.fault(
            DomainOp::Entries,
            Fault::Unreadable(held.into()),
            Times::UntilHealed,
        );
        let before = world.fakes.domain.held();
        let first = publish(&seams, &world.history(), &world.ask_for("lib")).unwrap();
        assert!(first.components.iter().all(|(_, a)| a.is_ok()), "{first:?}");
        let warnings = seams.heads.warnings();
        assert!(!warnings.is_empty(), "the publish warned of no head");
        assert!(
            warnings.iter().all(|w| w
                .starts_with("the head of timber_local is not in the ledger: ")
                && w.contains("ledger_local")),
            "{warnings:?}"
        );
        assert_eq!(
            world.fakes.domain.held(),
            before,
            "a held ledger took an entry"
        );

        world.fakes.domain.heal(DomainOp::Entries);
        let unlanded = world.repo.touch("feat: not landed", &["crates/lib"]);
        let refused = publish(
            &seams,
            &world.history(),
            &Ask {
                revision: unlanded,
                ..world.ask_for("lib")
            },
        );
        assert!(refused.is_err());
        let now = world.fakes.domain.held();
        assert_eq!(
            now.len(),
            before.len() + 1,
            "the ledger took other than one entry"
        );
        last_is_the_head_now(&world.fakes, "local");
    }
}
