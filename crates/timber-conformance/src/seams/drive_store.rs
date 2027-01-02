//! The drive store's group: a promotion appended after its predecessor, and a
//! channel's chain answered in order and never cut or reordered, as a
//! drive store keeps them
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head); a chain
//! the drive store cannot reach answered as last read, an empty one among them
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target); and two
//! components' channels of one name kept as two chains
//! (a-channel-is-its-component-and-its-name); and each publish, report
//! and refusal recorded and answered back, a record given twice kept once
//! (timbers-records-are-events-of-its-store-for-each-drive); and how the
//! drive store reads its store, as last read once its source is cut off, and
//! its read, publishes and refusals unreadable where it never read from
//! the source (a-read-of-what-timber-holds-reaches-no-signer-and-no-target);
//! and the policies a landing declares: a policy recorded and read back,
//! held once for a later revision; a policy back as it was, written again;
//! a first policy that declares nothing, which writes none; and a policy
//! recorded as last read, written whatever the drive store holds
//! (timbers-records-are-events-of-its-store-for-each-drive); and each
//! installation's address: a policy's addresses recorded and read back,
//! and an address moved by a later landing, written as a policy of its own
//! (an-installations-address-is-declared-in-its-policy); and each
//! publish's link: a publish's link read back byte for byte, and one
//! recorded with none answered with none; and a publish recorded again
//! with another link, held once with the first
//! (timbers-records-are-events-of-its-store-for-each-drive,
//! every-publish-signs-a-link-to-its-landing); each channel's gate: a
//! policy's gates recorded and read back, and a gate changed by a later
//! landing, written as a policy of its own
//! (a-stores-gate-records-use-the-gates-words); and each member's signed
//! policy: one recorded twice held once, two answered in the order
//! recorded, and both as last read once the source is cut off
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it); and the store's tree: a
//! store of two writes answers its size and a root, a third write another
//! size and another root, and a write that holds nothing new neither, and
//! an empty store answers absent naming the store
//! (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments,
//! each-store-writes-its-signed-head-into-the-ledger); and what is held of
//! when an apply starts and how its run went: a start, a begin and an end with
//! its report or its refusal, a lapse and an ask, answered in order for their
//! installation alone, and one that the cloud has not taken as waiting
//! (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).

use timber_seams::{
    Act, ActId, ActRefused, AgentRules, AppliedBy, AppliedTo, ApplyAgain, ApplyAnswer, ApplyBegin,
    ApplyEnd, ApplyEvents, ApplyLapse, ApplyRecord, ApplyStart, Branch, Chain, ChannelId,
    ChannelName, Check, ClaimKind, ComponentName, DeclaredPolicy, Digest, DriveStore, Ecosystem,
    EcosystemName, EndsWith, Envelope, HeldAddress, HeldReport, InstallationAddress,
    InstallationName, InstallationReport, Link, NotesFrom, PolicyChannel, PolicyClaim,
    PolicyInstallation, PromotionPolicy, Publish, Read, Record, RepositoryName, Revision, Seam,
    SeamError, SeamResult, Signature, SignedPolicy, SignerId, Source, StartedBy, Stood, Team,
    Version, VersionNotes, VersionOutput, Why, IN_TOTO,
};

use timber_seams::{Address, Claim, Moved, Origin, Promotion, Satisfied};

use crate::seams::{absent, unreadable};
use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "drive_store";

/// A drive store, made new for each scenario.
pub trait DriveStoreRig: Rig {
    fn drive_store(&self) -> &dyn DriveStore;

    /// The `n`th promotion claim of `channel`, signed, each `n` another
    /// claim.
    fn promotion(&self, channel: &ChannelId, n: u32) -> Envelope;

    /// Two promotions held in `channel`'s chain naming one predecessor, a
    /// fork, as the drive store came to hold them.
    fn fork(&self, channel: &ChannelId) -> [Envelope; 2];

    /// The drive store made unreachable, and the words it answers with: every
    /// append, and the chain of a channel it never answered, unreadable
    /// with them, and a chain it answered before as last read, an empty
    /// one as a chain of no claims
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    fn unreachable(&self) -> String;

    /// The repository whose records the drive store keeps.
    fn repository(&self) -> RepositoryName;

    /// `record` recorded under `repository`, another one of the same drive.
    fn record_beside(&self, repository: &RepositoryName, record: &Record) -> SeamResult<()>;

    /// The moment by the profile's clock, in seconds since the Unix
    /// epoch: the host's, where the profile keeps no clock of its own. A
    /// fake keeps its own, so a unit test reads no real clock
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    fn now(&self) -> u64 {
        super::host_now()
    }

    /// The drive of the store the ledger keeps, as its tree names it:
    /// `local`, where the rig names no other.
    fn drive(&self) -> String {
        "local".into()
    }
}

pub fn scenarios() -> Vec<Scenario<dyn DriveStoreRig>> {
    vec![
        Scenario {
            name: "a chain appended in order",
            plays: None,
            cites: &[34, 120, 121, 122],
            run: a_chain_appended_in_order,
        },
        Scenario {
            name: "a stale predecessor",
            plays: None,
            cites: &[35, 105, 120],
            run: a_stale_predecessor,
        },
        Scenario {
            name: "a fork",
            plays: None,
            cites: &[105, 122],
            run: a_fork,
        },
        Scenario {
            name: "a channel with no promotion",
            plays: None,
            cites: &[31, 121],
            run: a_channel_with_no_promotion,
        },
        Scenario {
            name: "a drive store that cannot be reached",
            plays: None,
            cites: &[58, 59],
            run: a_drive_store_that_cannot_be_reached,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "a chain read as last read",
            plays: None,
            cites: &[60, 61, 121],
            run: a_chain_read_as_last_read,
        },
        Scenario {
            name: "two components' channels of one name",
            plays: None,
            cites: &[125, 120, 121],
            run: two_components_channels_of_one_name,
        },
        Scenario {
            name: "an empty chain read as last read",
            plays: None,
            cites: &[60, 61],
            run: an_empty_chain_read_as_last_read,
        },
        Scenario {
            name: "a publish, a report and a refusal held and read back",
            plays: None,
            cites: &[61, 62, 59],
            run: a_publish_a_report_and_a_refusal_held_and_read_back,
        },
        Scenario {
            name: "a record given twice held once",
            plays: None,
            cites: &[61, 63],
            run: a_record_given_twice_held_once,
        },
        Scenario {
            name: "publishes of two components apart",
            plays: None,
            cites: &[61],
            run: publishes_of_two_components_apart,
        },
        Scenario {
            name: "reports with their indexes and envelopes",
            plays: None,
            cites: &[60, 61],
            run: reports_with_their_indexes_and_envelopes,
        },
        Scenario {
            name: "a drive store read from its source, then cut off",
            plays: None,
            cites: &[60, 61],
            run: a_drive_store_read_from_its_source_then_cut_off,
        },
        Scenario {
            name: "a drive store never read from its source",
            plays: None,
            cites: &[58, 60, 61],
            run: a_drive_store_never_read_from_its_source,
        },
        Scenario {
            name: "a policy recorded and read back",
            plays: None,
            cites: &[60, 61, 63],
            run: a_policy_recorded_and_read_back,
        },
        Scenario {
            name: "a policy back as it was",
            plays: None,
            cites: &[60, 61, 63],
            run: a_policy_back_as_it_was,
        },
        Scenario {
            name: "a first policy that declares nothing",
            plays: None,
            cites: &[61, 63],
            run: a_first_policy_that_declares_nothing,
        },
        Scenario {
            name: "a policy recorded as last read",
            plays: None,
            cites: &[60, 61, 63],
            run: a_policy_recorded_as_last_read,
        },
        Scenario {
            name: "a policy's addresses recorded and read back",
            plays: None,
            cites: &[60, 61, 63],
            run: a_policys_addresses_recorded_and_read_back,
        },
        Scenario {
            name: "an address moved by a later landing",
            plays: None,
            cites: &[61, 63],
            run: an_address_moved_by_a_later_landing,
        },
        Scenario {
            name: "what starts a publish recorded and read back",
            plays: None,
            cites: &[60, 61, 63],
            run: what_starts_a_publish_recorded_and_read_back,
        },
        Scenario {
            name: "a publish's link read back",
            plays: None,
            cites: &[60, 61, 63],
            run: a_publishs_link_read_back,
        },
        Scenario {
            name: "a publish recorded again with another link",
            plays: None,
            cites: &[60, 61, 63],
            run: a_publish_recorded_again_with_another_link,
        },
        Scenario {
            name: "a policy's gates recorded and read back",
            plays: None,
            cites: &[60, 61, 63],
            run: a_policys_gates_recorded_and_read_back,
        },
        Scenario {
            name: "a gate changed by a later landing",
            plays: None,
            cites: &[61, 63],
            run: a_gate_changed_by_a_later_landing,
        },
        Scenario {
            name: "a signed policy recorded twice",
            plays: None,
            cites: &[60, 61, 63],
            run: a_signed_policy_recorded_twice,
        },
        Scenario {
            name: "two signed policies in order",
            plays: None,
            cites: &[60, 61, 63],
            run: two_signed_policies_in_order,
        },
        Scenario {
            name: "a store with claims that name an address and none",
            plays: None,
            cites: &[61],
            run: a_store_with_claims_that_name_an_address_and_none,
        },
        Scenario {
            name: "a store with none that names one",
            plays: None,
            cites: &[61],
            run: a_store_with_none_that_names_one,
        },
        Scenario {
            name: "another repository of the drive",
            plays: None,
            cites: &[61],
            run: another_repository_of_the_drive,
        },
        Scenario {
            name: "signed policies as last read",
            plays: None,
            cites: &[60, 61, 63],
            run: signed_policies_as_last_read,
        },
        Scenario {
            name: "a store's tree of two writes",
            plays: None,
            cites: &[61],
            run: a_stores_tree_of_two_writes,
        },
        Scenario {
            name: "an empty store's tree",
            plays: None,
            cites: &[61],
            run: an_empty_stores_tree,
        },
        Scenario {
            name: "a bolt's policy landed on main",
            plays: None,
            cites: &[60, 61, 63],
            run: a_bolts_policy_landed_on_main,
        },
        Scenario {
            name: "a branch's first policy that declares nothing",
            plays: None,
            cites: &[61, 63],
            run: a_branchs_first_policy_that_declares_nothing,
        },
        Scenario {
            name: "one run of an apply read back",
            plays: None,
            cites: &[61, 88],
            run: one_run_of_an_apply_read_back,
        },
        Scenario {
            name: "a refusal held with its run's end",
            plays: None,
            cites: &[61, 88],
            run: a_refusal_held_with_its_runs_end,
        },
        Scenario {
            name: "a begin that waits",
            plays: None,
            cites: &[58, 61],
            run: a_begin_that_waits,
        },
    ]
}

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

/// Two promotions of `channel`, the second following the first, appended.
fn two(rig: &dyn DriveStoreRig, channel: &ChannelId) -> [Envelope; 2] {
    let drive_store = rig.drive_store();
    let (first, second) = (rig.promotion(channel, 1), rig.promotion(channel, 2));
    let held = ok(
        drive_store.append(channel, &first, None),
        "the first append",
    );
    assert_eq!(
        held,
        first.digest(),
        "the first append answered another digest"
    );
    let held = ok(
        drive_store.append(channel, &second, Some(&first.digest())),
        "the second append",
    );
    assert_eq!(
        held,
        second.digest(),
        "the second append answered another digest"
    );
    [first, second]
}

fn a_chain_appended_in_order(rig: &dyn DriveStoreRig) {
    let channel = stable();
    let appended = two(rig, &channel);
    let drive_store = rig.drive_store();
    let first = ok(drive_store.chain(&channel), "the first reader's chain").claims;
    let second = ok(drive_store.chain(&channel), "the second reader's chain").claims;
    assert_eq!(first, appended, "the chain is not the promotions in order");
    assert_eq!(first, second, "two readers were answered two chains");
}

/// `answer` refused naming the claim at `head` as the head and the digest
/// of `promotion`, the envelope the append was given.
fn not_head(
    answer: timber_seams::SeamResult<timber_seams::Digest>,
    head: &Envelope,
    promotion: &Envelope,
    asked: &str,
) {
    match answer {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NotHead {
                head: Some(head.digest()),
                promotion: promotion.digest(),
            },
            "{asked} was refused naming another head or another promotion"
        ),
        other => panic!("{asked} answered {other:?}, not refused"),
    }
}

fn a_stale_predecessor(rig: &dyn DriveStoreRig) {
    let channel = stable();
    let [first, second] = two(rig, &channel);
    let drive_store = rig.drive_store();
    let third = rig.promotion(&channel, 3);
    not_head(
        drive_store.append(&channel, &third, Some(&first.digest())),
        &second,
        &third,
        "an append naming a claim that is not the head",
    );
    not_head(
        drive_store.append(&channel, &third, None),
        &second,
        &third,
        "an append naming no predecessor on a chain that has one",
    );
    assert_eq!(
        ok(drive_store.chain(&channel), "chain").claims,
        [first, second],
        "a refused append changed the chain"
    );
}

fn a_fork(rig: &dyn DriveStoreRig) {
    let channel = stable();
    let [a, b] = rig.fork(&channel);
    for reader in ["the first reader", "the second reader"] {
        match rig.drive_store().chain(&channel) {
            Err(SeamError::Refused(r)) => match r.why {
                Why::Fork { claims, .. } => {
                    for claim in [&a, &b] {
                        assert!(
                            claims.contains(&claim.digest()),
                            "the fork told {reader} names {claims:?}, without {}",
                            claim.digest()
                        );
                    }
                }
                why => panic!("the chain of a fork was refused to {reader} for {why:?}"),
            },
            other => panic!("the chain of a fork answered {reader} {other:?}"),
        }
    }
}

fn a_channel_with_no_promotion(rig: &dyn DriveStoreRig) {
    absent(
        rig.drive_store()
            .chain(&ChannelId::new(None, ChannelName::new("never-promoted"))),
        Seam::DriveStore,
        "never-promoted",
        "the chain of a channel never appended to",
    );
}

fn a_drive_store_that_cannot_be_reached(rig: &dyn DriveStoreRig) {
    let channel = stable();
    let promotion = rig.promotion(&channel, 1);
    let words = rig.unreachable();
    let drive_store = rig.drive_store();
    unreadable(
        drive_store.chain(&channel),
        Seam::DriveStore,
        &words,
        "chain",
    );
    unreadable(
        drive_store.append(&channel, &promotion, None),
        Seam::DriveStore,
        &words,
        "append",
    );
}

fn a_chain_read_as_last_read(rig: &dyn DriveStoreRig) {
    let channel = stable();
    let appended = two(rig, &channel);
    let third = rig.promotion(&channel, 3);
    let first_read = rig.now();
    let read = ok(rig.drive_store().chain(&channel), "the chain");
    assert_eq!(
        read.read,
        Read::Source,
        "a chain read from the drive store itself does not say so"
    );
    let words = rig.unreachable();
    match rig.drive_store().chain(&channel) {
        Ok(Chain {
            claims,
            read: Read::Kept { at, said },
        }) => {
            assert_eq!(
                claims, appended,
                "the chain as last read is not the chain read"
            );
            assert!(
                at >= first_read,
                "the chain was kept at {at}, before it was read at {first_read}"
            );
            assert_eq!(said, words, "the chain as last read carries other words");
        }
        other => panic!("a chain read before the drive store was unreachable answered {other:?}"),
    }
    unreadable(
        rig.drive_store()
            .append(&channel, &third, Some(&appended[1].digest())),
        Seam::DriveStore,
        &words,
        "an append to a chain read as last read",
    );
}

/// A channel read holding no promotion, then the drive store unreachable, is
/// a chain of no claims as last read, saying when and with the drive store's
/// words, never absent
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn an_empty_chain_read_as_last_read(rig: &dyn DriveStoreRig) {
    let channel = stable();
    let first = rig.promotion(&channel, 1);
    let first_read = rig.now();
    absent(
        rig.drive_store().chain(&channel),
        Seam::DriveStore,
        "stable",
        "the chain of a channel with no promotion",
    );
    let words = rig.unreachable();
    match rig.drive_store().chain(&channel) {
        Ok(Chain {
            claims,
            read: Read::Kept { at, said },
        }) => {
            assert_eq!(claims, [], "an empty chain as last read holds claims");
            assert!(
                at >= first_read,
                "the empty chain was kept at {at}, before it was read at {first_read}"
            );
            assert_eq!(
                said, words,
                "the empty chain as last read carries other words"
            );
        }
        other => {
            panic!("an empty chain read before the drive store was unreachable answered {other:?}")
        }
    }
    unreadable(
        rig.drive_store().append(&channel, &first, None),
        Seam::DriveStore,
        &words,
        "an append to an empty chain read as last read",
    );
}

fn two_components_channels_of_one_name(rig: &dyn DriveStoreRig) {
    let beta = |component: &str| {
        ChannelId::new(
            Some(ComponentName::new(component)),
            ChannelName::new("beta"),
        )
    };
    let (lib, web) = (beta("lib"), beta("web"));
    let drive_store = rig.drive_store();
    let ours = rig.promotion(&lib, 1);
    let theirs = rig.promotion(&web, 1);
    assert_eq!(
        ok(
            drive_store.append(&lib, &ours, None),
            "beta of lib's append"
        ),
        ours.digest(),
        "beta of lib's first append answered another digest"
    );
    assert_eq!(
        ok(
            drive_store.append(&web, &theirs, None),
            "beta of web's append"
        ),
        theirs.digest(),
        "beta of web's first append was not held beside lib's"
    );
    assert_eq!(
        ok(drive_store.chain(&lib), "beta of lib's chain").claims,
        [ours],
        "beta of lib's chain holds other claims than its own"
    );
    assert_eq!(
        ok(drive_store.chain(&web), "beta of web's chain").claims,
        [theirs],
        "beta of web's chain holds other claims than its own"
    );
}

/// A publish of `version` of `component`, from revision `4f2a9c1` on
/// `main`, with one output and its notes rendered from one commit.
fn publish(component: &str, version: &str) -> Publish {
    Publish {
        component: ComponentName::new(component),
        version: Version::new(version),
        tag: format!("{component}-v{version}"),
        revision: Revision::new("4f2a9c1"),
        branch: Branch::new("main"),
        index: Digest::of(format!("{component} {version}'s index").as_bytes()),
        store: Source::new(Seam::Store, "registry, ghcr.io/acme/app"),
        outputs: vec![VersionOutput {
            name: EcosystemName::new(component),
            digest: Digest::of(format!("{component} {version}").as_bytes()),
            projection: Ecosystem::new("npm"),
        }],
        notes: Some(VersionNotes {
            from: NotesFrom {
                last: None,
                commits: vec![Revision::new("4f2a9c1")],
            },
            text: format!("## {version}\n"),
            cut: false,
            digest: Digest::of(format!("{component} {version}'s notes").as_bytes()),
        }),
        link: None,
    }
}

/// A report of `srv` of `web` following `stable`, about `index`, its
/// envelope `envelope`.
fn report(index: &Digest, envelope: &Envelope) -> InstallationReport {
    InstallationReport {
        installation: InstallationName::new("srv"),
        component: ComponentName::new("web"),
        channel: ChannelName::new("stable"),
        index: index.clone(),
        envelope: envelope.clone(),
    }
}

fn srv() -> (InstallationName, ComponentName) {
    (InstallationName::new("srv"), ComponentName::new("web"))
}

fn a_publish_a_report_and_a_refusal_held_and_read_back(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = publish("lib", "0.2.0");
    ok(
        drive_store.record(&Record::Publish(made.clone())),
        "the record of a publish",
    );
    let envelope = rig.promotion(&stable(), 1);
    let index = Digest::of(b"0.4.0's index");
    ok(
        drive_store.record(&Record::Report(report(&index, &envelope))),
        "the record of a report",
    );
    let refused = ActRefused {
        act: Act::Promote,
        branch: Some(Branch::new("main")),
        revision: Some(Revision::new("4f2a9c1")),
        component: Some(ComponentName::new("lib")),
        version: Some(Version::new("0.2.0")),
        channel: Some(ChannelName::new("stable")),
        installation: None,
        index: Some(Digest::of(b"0.2.0's index")),
        source: Source::new(Seam::Policy, "file"),
        words: "refused: the claim `acceptance` is wanting".into(),
        at: rig.now(),
    };
    ok(
        drive_store.record(&Record::Refusal(refused.clone())),
        "the record of a refusal",
    );
    assert_eq!(
        ok(drive_store.published(None), "every publish"),
        std::slice::from_ref(&made),
        "the publish read back is not the one recorded"
    );
    assert_eq!(
        ok(
            drive_store.published(Some(&ComponentName::new("lib"))),
            "lib's publishes"
        ),
        [made],
        "lib's publishes read back are not the one recorded"
    );
    let (installation, component) = srv();
    let reports = ok(
        drive_store.reports(&installation, &component),
        "srv's reports",
    );
    assert_eq!(
        reports.reports,
        [HeldReport { index, envelope }],
        "the report read back is not the one recorded"
    );
    assert_eq!(
        reports.read,
        Read::Source,
        "reports read from the drive store itself do not say so"
    );
    assert_eq!(
        ok(drive_store.refusals(), "the refusals"),
        [refused],
        "the refusal read back is not the one recorded"
    );
}

fn a_record_given_twice_held_once(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = publish("lib", "0.2.0");
    for time in ["first", "second"] {
        ok(
            drive_store.record(&Record::Publish(made.clone())),
            &format!("the {time} record of one publish"),
        );
    }
    assert_eq!(
        ok(drive_store.published(None), "every publish"),
        [made],
        "a publish recorded twice is held twice"
    );
    let envelope = rig.promotion(&stable(), 1);
    let index = Digest::of(b"0.4.0's index");
    for time in ["first", "second"] {
        ok(
            drive_store.record(&Record::Report(report(&index, &envelope))),
            &format!("the {time} record of one report"),
        );
    }
    let (installation, component) = srv();
    assert_eq!(
        ok(
            drive_store.reports(&installation, &component),
            "srv's reports"
        )
        .reports,
        [HeldReport { index, envelope }],
        "a report recorded twice is held twice"
    );
}

fn publishes_of_two_components_apart(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let (lib, web) = (publish("lib", "0.1.0"), publish("web", "1.0.0"));
    for made in [&lib, &web] {
        ok(
            drive_store.record(&Record::Publish(made.clone())),
            "the record of a publish",
        );
    }
    assert_eq!(
        ok(
            drive_store.published(Some(&ComponentName::new("lib"))),
            "lib's publishes"
        ),
        std::slice::from_ref(&lib),
        "lib's publishes hold another component's"
    );
    assert_eq!(
        ok(drive_store.published(None), "every publish"),
        [lib, web],
        "every publish is not each in the order recorded"
    );
    absent(
        drive_store.published(Some(&ComponentName::new("docs"))),
        Seam::DriveStore,
        "docs",
        "the publishes of a component never published",
    );
}

fn reports_with_their_indexes_and_envelopes(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let (installation, component) = srv();
    absent(
        drive_store.reports(&installation, &component),
        Seam::DriveStore,
        "srv",
        "the reports of an installation never reported",
    );
    let first = rig.promotion(&stable(), 1);
    let second = rig.promotion(&stable(), 2);
    let (older, newer) = (Digest::of(b"0.3.0's index"), Digest::of(b"0.4.0's index"));
    for (index, envelope) in [(&older, &first), (&newer, &second)] {
        ok(
            drive_store.record(&Record::Report(report(index, envelope))),
            "the record of a report",
        );
    }
    let other = InstallationReport {
        installation: InstallationName::new("ap"),
        ..report(&newer, &rig.promotion(&stable(), 3))
    };
    ok(
        drive_store.record(&Record::Report(other)),
        "the record of another installation's report",
    );
    assert_eq!(
        ok(
            drive_store.reports(&installation, &component),
            "srv's reports"
        )
        .reports,
        [
            HeldReport {
                index: older,
                envelope: first,
            },
            HeldReport {
                index: newer,
                envelope: second,
            },
        ],
        "srv's reports are not each with its index and envelope, in the order recorded"
    );
}

/// The drive store's read from its source, then the source unreachable: its
/// read answers as last read, at or after the moment it read from the
/// source, with the source's words
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn a_drive_store_read_from_its_source_then_cut_off(rig: &dyn DriveStoreRig) {
    let first_read = rig.now();
    assert_eq!(
        ok(rig.drive_store().read(), "the read"),
        Read::Source,
        "a drive store read from its source does not say so"
    );
    let words = rig.unreachable();
    match rig.drive_store().read() {
        Ok(Read::Kept { at, said }) => {
            assert!(
                at >= first_read,
                "the store was last read at {at}, before it was read at {first_read}"
            );
            assert_eq!(said, words, "the read as last read carries other words");
        }
        other => {
            panic!(
                "the read of a drive store read from its source, then cut off, answered {other:?}"
            )
        }
    }
}

/// A publish and a refusal recorded through a drive store that never read its
/// store from its source, then the source unreachable: its read, its
/// publishes and its refusals answer unreadable with the source's words,
/// never what it holds and never absent
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// absent-refused-and-unreadable-are-three-answers).
fn a_drive_store_never_read_from_its_source(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    ok(
        drive_store.record(&Record::Publish(publish("lib", "0.2.0"))),
        "the record of a publish",
    );
    ok(
        drive_store.record(&Record::Refusal(refusal(rig))),
        "the record of a refusal",
    );
    let words = rig.unreachable();
    let drive_store = rig.drive_store();
    unreadable(
        drive_store.read(),
        Seam::DriveStore,
        &words,
        "the read of a drive store never read from its source",
    );
    unreadable(
        drive_store.published(None),
        Seam::DriveStore,
        &words,
        "every publish of a drive store never read from its source",
    );
    unreadable(
        drive_store.published(Some(&ComponentName::new("lib"))),
        Seam::DriveStore,
        &words,
        "lib's publishes of a drive store never read from its source",
    );
    unreadable(
        drive_store.refusals(),
        Seam::DriveStore,
        &words,
        "the refusals of a drive store never read from its source",
    );
}

/// A refused promotion of `0.2.0` of `lib` to `stable`, at the rig's
/// moment.
fn refusal(rig: &dyn DriveStoreRig) -> ActRefused {
    ActRefused {
        act: Act::Promote,
        branch: Some(Branch::new("main")),
        revision: Some(Revision::new("4f2a9c1")),
        component: Some(ComponentName::new("lib")),
        version: Some(Version::new("0.2.0")),
        channel: Some(ChannelName::new("stable")),
        installation: None,
        index: Some(Digest::of(b"0.2.0's index")),
        source: Source::new(Seam::Policy, "file"),
        words: "refused: the claim `acceptance` is wanting".into(),
        at: rig.now(),
    }
}

/// The policy of `revision` on `main` declaring `srv` of `lib`, following
/// `beta` and applied by the kind `timber/apply`, and the channel `beta`
/// of `lib` bound to none, with `channels` beside it.
fn policy(revision: &str, channels: &[PolicyChannel]) -> DeclaredPolicy {
    let lib = ComponentName::new("lib");
    let mut declared = vec![PolicyChannel {
        component: lib.clone(),
        channel: ChannelName::new("beta"),
        promotes_from: None,
        after: vec![],
        policy: None,
        require: vec![],
        approvers: vec![],
        followers_see: vec![],
    }];
    declared.extend_from_slice(channels);
    DeclaredPolicy {
        branch: Branch::new("main"),
        revision: Revision::new(revision),
        installations: vec![PolicyInstallation {
            component: lib,
            installation: InstallationName::new("srv"),
            channel: ChannelName::new("beta"),
            applied_by: Some(AppliedBy::Kind("timber/apply".into())),
            machine: None,
            address: None,
            agents: AgentRules::default(),
        }],
        channels: declared,
        publish: None,
        waits: vec![],
    }
}

/// The channel `eu` of `lib`, bound to `us` and coming after `us`.
fn eu() -> PolicyChannel {
    PolicyChannel {
        component: ComponentName::new("lib"),
        channel: ChannelName::new("eu"),
        promotes_from: Some(ChannelName::new("us")),
        after: vec![InstallationName::new("us")],
        policy: None,
        require: vec![],
        approvers: vec![],
        followers_see: vec![],
    }
}

/// A policy recorded, then recorded again for a later revision: both
/// answered held, and the drive store answers the one policy as first given
/// (timbers-records-are-events-of-its-store-for-each-drive).
fn a_policy_recorded_and_read_back(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let first = policy("4f2a9c1", &[]);
    ok(
        drive_store.record(&Record::Policy(first.clone())),
        "the record of a policy",
    );
    ok(
        drive_store.record(&Record::Policy(policy("7b0e3d9", &[]))),
        "the record of the same policy for a later revision",
    );
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        [first],
        "a policy declared by two landings is not held once, as first given"
    );
}

/// A policy A, then B whose channel `eu` comes after `us`, then A again:
/// the drive store answers A, B and A, in that order, since only the newest
/// counts.
fn a_policy_back_as_it_was(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = [
        policy("4f2a9c1", &[]),
        policy("7b0e3d9", &[eu()]),
        policy("9c8d7e6", &[]),
    ];
    for policy in &made {
        ok(
            drive_store.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        made,
        "a policy back as it was is not held again after the one between"
    );
}

/// `policy`, landed on the branch `bolt/next`.
fn on_the_bolt(policy: DeclaredPolicy) -> DeclaredPolicy {
    DeclaredPolicy {
        branch: Branch::new("bolt/next"),
        ..policy
    }
}

/// Main's policy A, a bolt's B, then B landed on main by two revisions: the
/// drive store answers A, the bolt's B and main's B once, since each branch's
/// policy is compared with its own newest
/// (timbers-drive-store-holds-a-policy-once-where-its-newest-read-from-its-source-declares-the-same).
fn a_bolts_policy_landed_on_main(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = [
        policy("4f2a9c1", &[]),
        on_the_bolt(policy("7b0e3d9", &[eu()])),
        policy("9c8d7e6", &[eu()]),
    ];
    for policy in made.iter().chain([&policy("a1b2c3d", &[eu()])]) {
        ok(
            drive_store.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        made,
        "a policy is not held once for each branch that declares it"
    );
}

/// Main's policy recorded, then a bolt's first, which declares nothing, and
/// the bolt's next, which declares what main's does: the drive store holds
/// none of the first and the bolt's own of the next, whatever main holds
/// (timbers-drive-store-holds-a-policy-once-where-its-newest-read-from-its-source-declares-the-same).
fn a_branchs_first_policy_that_declares_nothing(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let mains = policy("4f2a9c1", &[]);
    let nothing = on_the_bolt(DeclaredPolicy {
        installations: vec![],
        channels: vec![],
        ..policy("7b0e3d9", &[])
    });
    let bolts = on_the_bolt(policy("9c8d7e6", &[]));
    for policy in [&mains, &nothing, &bolts] {
        ok(
            drive_store.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        [mains, bolts],
        "a branch's first policy is not compared with a policy that declares nothing"
    );
}

/// A drive store holding no policy records one declaring no installation and no
/// channel: held, and its policies absent.
fn a_first_policy_that_declares_nothing(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let nothing = DeclaredPolicy {
        installations: vec![],
        channels: vec![],
        ..policy("4f2a9c1", &[])
    };
    ok(
        drive_store.record(&Record::Policy(nothing)),
        "the record of a policy that declares nothing",
    );
    absent(
        drive_store.policies(),
        Seam::DriveStore,
        "policies",
        "the policies of a drive store given only a policy that declares nothing",
    );
}

/// `policy`, its installation `srv` at `address`.
fn srv_at(policy: DeclaredPolicy, address: &str) -> DeclaredPolicy {
    let mut policy = policy;
    policy.installations[0].address = Some(InstallationAddress::new(address));
    policy
}

/// A policy declaring `srv` at `https://srv.acme.example` and `desk` with
/// no address, recorded: the drive store answers it as given, each
/// installation with its own address or none
/// (an-installations-address-is-declared-in-its-policy).
fn a_policys_addresses_recorded_and_read_back(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let mut made = srv_at(policy("4f2a9c1", &[]), "https://srv.acme.example");
    made.installations.push(PolicyInstallation {
        installation: InstallationName::new("desk"),
        address: None,
        ..made.installations[0].clone()
    });
    ok(
        drive_store.record(&Record::Policy(made.clone())),
        "the record of a policy with an address",
    );
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        [made],
        "the drive store does not answer each installation's address, or none, as given"
    );
}

/// A policy declaring `srv` at `https://srv.acme.example`, then the same
/// policy for a later revision with `srv` at `https://srv2.acme.example`:
/// the drive store answers both, in that order, each with its own address,
/// since an address counts in what a policy declares
/// (an-installations-address-is-declared-in-its-policy).
fn an_address_moved_by_a_later_landing(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = [
        srv_at(policy("4f2a9c1", &[]), "https://srv.acme.example"),
        srv_at(policy("7b0e3d9", &[]), "https://srv2.acme.example"),
    ];
    for policy in &made {
        ok(
            drive_store.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        made,
        "a policy that moves an installation's address alone is not written as a policy of its own"
    );
}

/// One policy whose `[publish]` alone changes at each landing, from none to
/// each binding and to none again, recorded: the drive store answers each,
/// with its binding as given, since what starts a publish counts in what a
/// policy declares (a-publish-names-what-runs-it-as-an-apply-does).
fn what_starts_a_publish_recorded_and_read_back(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = [
        ("4f2a9c1", None),
        ("7b0e3d9", Some(StartedBy::Ci("github-actions".into()))),
        ("9c8d7e6", Some(StartedBy::Kind("timber/publish".into()))),
        ("a1b2c3d", Some(StartedBy::Schedule("launchd".into()))),
        ("b2c3d4e", None),
    ]
    .map(|(revision, publish)| DeclaredPolicy {
        publish,
        ..policy(revision, &[])
    });
    for policy in &made {
        ok(
            drive_store.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        made,
        "the drive store does not answer what starts a publish, or none, as given"
    );
}

/// [`policy`] of `revision` with its gates: `beta` auto, requiring a
/// verdict of `test` from `landing`, and `stable` of `lib`, bound to
/// `beta`, `stable_policy`, requiring that verdict and naming `approvers`
/// (a-stores-gate-records-use-the-gates-words).
fn gated(revision: &str, stable_policy: PromotionPolicy, approvers: &[&str]) -> DeclaredPolicy {
    let verdict = PolicyClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new("test")),
        installation: None,
        signers: vec![SignerId::new("landing")],
        suite: None,
        soak_time: None,
    };
    let mut gated = policy(
        revision,
        &[PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new("stable"),
            promotes_from: Some(ChannelName::new("beta")),
            after: vec![],
            policy: Some(stable_policy),
            require: vec![verdict.clone()],
            approvers: approvers.iter().map(|a| Team::new(*a)).collect(),
            followers_see: vec![],
        }],
    );
    gated.channels[0].policy = Some(PromotionPolicy::Auto);
    gated.channels[0].require = vec![verdict];
    gated
}

/// A policy declaring `beta` auto and `stable` manual, each requiring a
/// verdict of `test` from `landing`, and `stable` naming the team
/// `@release` as its approvers, recorded: the drive store answers it as given, each channel with
/// its promotion policy, its claims in order and its approvers
/// (a-stores-gate-records-use-the-gates-words).
fn a_policys_gates_recorded_and_read_back(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = gated("4f2a9c1", PromotionPolicy::Manual, &["@release"]);
    ok(
        drive_store.record(&Record::Policy(made.clone())),
        "the record of a policy with its gates",
    );
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        [made],
        "the drive store does not answer each channel's gate as given"
    );
}

/// A policy whose `stable` is manual naming the team `@release`, then
/// the same policy for a later revision with `stable` auto and no
/// approver: the drive store answers both, in that order, each with its own
/// gate for `stable`, since a channel's gate counts in what a policy
/// declares (a-stores-gate-records-use-the-gates-words).
fn a_gate_changed_by_a_later_landing(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = [
        gated("4f2a9c1", PromotionPolicy::Manual, &["@release"]),
        gated("7b0e3d9", PromotionPolicy::Auto, &[]),
    ];
    for policy in &made {
        ok(
            drive_store.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        made,
        "a policy that changes a channel's gate alone is not written as a policy of its own"
    );
}

/// A policy recorded and read back, the drive store then cut off from its
/// source, and the same policy recorded again: held, and written whatever
/// the drive store holds, since it cannot read its newest from the source
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn a_policy_recorded_as_last_read(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = policy("4f2a9c1", &[]);
    ok(
        drive_store.record(&Record::Policy(made.clone())),
        "the record of a policy",
    );
    assert_eq!(
        ok(drive_store.policies(), "the policies"),
        std::slice::from_ref(&made),
        "the policy read back is not the one recorded"
    );
    assert_eq!(
        ok(drive_store.read(), "the read"),
        Read::Source,
        "a drive store read from its source does not say so"
    );
    rig.unreachable();
    let drive_store = rig.drive_store();
    ok(
        drive_store.record(&Record::Policy(made.clone())),
        "the record of a policy as last read",
    );
    assert_eq!(
        ok(drive_store.policies(), "the policies as last read"),
        [made.clone(), made],
        "a policy recorded as last read is not written whatever the drive store holds"
    );
}

/// The link of `publish`'s index, made for its revision and naming one
/// verdict, signed by `signer`: the drive store holds it as given and checks
/// no signature.
fn link(publish: &Publish, signer: &str) -> Envelope {
    let claim = Link {
        index: publish.index.clone(),
        revision: publish.revision.clone(),
        verdicts: vec![Digest::of(b"the landing's test verdict")],
    }
    .claim();
    Envelope::signed(
        IN_TOTO,
        claim.payload(),
        Signature {
            signer: SignerId::new(signer),
            keyid: String::new(),
            sig: signer.as_bytes().to_vec(),
            material: None,
        },
    )
}

/// `publish` carrying `link`.
fn linked(publish: Publish, link: Envelope) -> Publish {
    Publish {
        link: Some(link),
        ..publish
    }
}

/// `claim` naming `repository`'s address on `forge.example`, or saying that
/// its repository has none, in an envelope.
fn naming(claim: Claim, repository: Option<&RepositoryName>) -> Envelope {
    let origin = Origin {
        address: repository.map(address),
        branch: None,
    };
    let claim = claim.naming(&origin, Some(&ComponentName::new("lib")));
    Envelope::signed(
        IN_TOTO,
        claim.payload(),
        Signature {
            signer: SignerId::new("main"),
            keyid: String::new(),
            sig: b"main".to_vec(),
            material: None,
        },
    )
}

fn address(repository: &RepositoryName) -> Address {
    let remote = format!("https://forge.example/{}", repository.lowercased());
    Address::parse(&remote).expect("a repository's address")
}

/// A publish of `version` whose link names `repository`, or no address.
fn publish_naming(version: &str, repository: Option<&RepositoryName>) -> Publish {
    let made = publish("lib", version);
    let link = Link {
        index: made.index.clone(),
        revision: made.revision.clone(),
        verdicts: vec![],
    };
    let link = naming(link.claim(), repository);
    linked(made, link)
}

fn a_store_with_claims_that_name_an_address_and_none(rig: &dyn DriveStoreRig) {
    let (drive_store, repository) = (rig.drive_store(), rig.repository());
    let made = [
        publish_naming("0.1.0", None),
        publish_naming("0.2.0", Some(&repository)),
        publish_naming("0.3.0", Some(&repository)),
    ];
    for publish in &made {
        ok(
            drive_store.record(&Record::Publish(publish.clone())),
            &format!("the record of {}", publish.version),
        );
    }
    let taken = ok(drive_store.taken(&repository), "what the store took");
    let held = HeldAddress {
        address: address(&repository),
        root: repository.lowercased(),
    };
    assert_eq!(taken.addresses, [held], "the address that two links name");
}

fn a_store_with_none_that_names_one(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let mut head: Option<Digest> = None;
    for version in ["0.1.0", "0.2.0"] {
        let promotion = Promotion {
            channel: stable().name,
            component: stable().component_name(),
            to: Moved {
                version: Version::new(version),
                index: Digest::of(version.as_bytes()),
            },
            from: None,
            predecessor: head.clone(),
            asker: timber_seams::Asker::Ci,
            cause: None,
            executor: None,
            policy: Satisfied {
                revision: Revision::new("4f2a9c1"),
                claims: vec![],
            },
            at: 1_767_225_600,
        };
        let envelope = naming(promotion.claim(Revision::new("4f2a9c1")), None);
        let held = ok(
            drive_store.append(&stable(), &envelope, head.as_ref()),
            "the append",
        );
        head = Some(held);
    }
    let taken = ok(drive_store.taken(&rig.repository()), "what the store took");
    assert_eq!(taken.addresses, [], "an address that no claim names");
}

fn another_repository_of_the_drive(rig: &dyn DriveStoreRig) {
    let (drive_store, repository) = (rig.drive_store(), rig.repository());
    let site = RepositoryName {
        owner: "acme".into(),
        name: "site".into(),
    };
    let ours = publish_naming("0.1.0", Some(&repository));
    let theirs = publish_naming("0.2.0", Some(&site));
    ok(
        drive_store.record(&Record::Publish(ours.clone())),
        "this repository's publish",
    );
    ok(
        rig.record_beside(&site, &Record::Publish(theirs.clone())),
        "the other repository's publish",
    );
    let taken = ok(drive_store.taken(&site), "what the store took of the other");
    assert!(taken.earlier(&address(&site)), "{taken:?}");
    assert!(!taken.earlier(&address(&repository)), "{taken:?}");
    let taken = ok(drive_store.taken(&repository), "what the store took");
    assert!(taken.earlier(&address(&repository)), "{taken:?}");
    assert!(!taken.earlier(&address(&site)), "{taken:?}");
}

fn a_publishs_link_read_back(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let second = publish("lib", "0.2.0");
    let its_link = link(&second, "main");
    let second = linked(second, its_link.clone());
    let first = publish("lib", "0.1.0");
    for made in [&second, &first] {
        ok(
            drive_store.record(&Record::Publish(made.clone())),
            &format!("the record of {}", made.version),
        );
    }
    let held = ok(drive_store.published(None), "every publish");
    assert_eq!(
        held,
        [second, first],
        "the publishes read back are not those recorded, each with its link or none"
    );
    let back = held[0]
        .link
        .as_ref()
        .expect("0.2.0 was answered with no link");
    assert_eq!(
        back.written(),
        its_link.written(),
        "0.2.0's link was not answered byte for byte"
    );
    assert_eq!(
        back.digest(),
        its_link.digest(),
        "0.2.0's link was answered under another digest"
    );
    assert_eq!(held[1].link, None, "0.1.0 was answered with a link");
}

fn a_publish_recorded_again_with_another_link(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = publish("lib", "0.2.0");
    let (laptops, mains) = (link(&made, "laptop"), link(&made, "main"));
    let first = linked(made.clone(), laptops);
    for (time, record) in [("first", &first), ("second", &linked(made, mains))] {
        ok(
            drive_store.record(&Record::Publish(record.clone())),
            &format!("the {time} record of 0.2.0"),
        );
    }
    assert_eq!(
        ok(drive_store.published(None), "every publish"),
        [first],
        "a publish recorded again with another link is not held once with the first"
    );
}

/// A member's signed policy over `revision` on `main`: the digest of the
/// policy file there and an envelope as signed, the rig's `n`th.
fn signed_policy(rig: &dyn DriveStoreRig, revision: &str, n: u32) -> SignedPolicy {
    SignedPolicy {
        branch: Branch::new("main"),
        revision: Revision::new(revision),
        policy: Digest::of(format!("the policy at {revision}").as_bytes()),
        envelope: rig.promotion(&stable(), n),
        channels: vec![stable()],
        installations: vec![],
    }
}

/// A signed policy recorded, then recorded again: held once, answered
/// with its revision, its policy's digest and its envelope byte for byte,
/// read from the source (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
fn a_signed_policy_recorded_twice(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    absent(
        drive_store.signed_policies(),
        Seam::DriveStore,
        "signed policies",
        "the signed policies of a drive store holding none",
    );
    let made = signed_policy(rig, "4f2a9c1", 1);
    for _ in 0..2 {
        ok(
            drive_store.record(&Record::SignedPolicy(made.clone())),
            "the record of a signed policy",
        );
    }
    let held = ok(drive_store.signed_policies(), "the signed policies");
    assert_eq!(
        held.read,
        Read::Source,
        "signed policies read from the source say otherwise"
    );
    assert_eq!(
        held.signed,
        std::slice::from_ref(&made),
        "a signed policy recorded twice is not held once as made"
    );
    assert_eq!(
        held.signed[0].envelope.written(),
        made.envelope.written(),
        "the signed policy's envelope is not held byte for byte"
    );
}

/// Signed policies over revisions A and B recorded in that order are
/// answered A, then B.
fn two_signed_policies_in_order(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let (a, b) = (signed_policy(rig, "a", 1), signed_policy(rig, "b", 2));
    for made in [&a, &b] {
        ok(
            drive_store.record(&Record::SignedPolicy(made.clone())),
            "the record of a signed policy",
        );
    }
    assert_eq!(
        ok(drive_store.signed_policies(), "the signed policies").signed,
        [a, b],
        "the signed policies are not answered in the order recorded"
    );
}

/// A signed policy recorded and read back, then the source cut off: the
/// signed policies answer it as last read, at or after the moment read,
/// with the source's words
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn signed_policies_as_last_read(rig: &dyn DriveStoreRig) {
    let made = signed_policy(rig, "4f2a9c1", 1);
    ok(
        rig.drive_store()
            .record(&Record::SignedPolicy(made.clone())),
        "the record of a signed policy",
    );
    let first_read = rig.now();
    ok(rig.drive_store().signed_policies(), "the signed policies");
    let words = rig.unreachable();
    let held = ok(
        rig.drive_store().signed_policies(),
        "the signed policies of a drive store cut off",
    );
    match held.read {
        Read::Kept { at, said } => {
            assert!(
                at >= first_read,
                "the signed policies were last read at {at}, before they were read at {first_read}"
            );
            assert_eq!(
                said, words,
                "the signed policies as last read carry other words"
            );
        }
        read => {
            panic!("the signed policies of a drive store cut off are read {read:?}")
        }
    }
    assert_eq!(
        held.signed,
        [made],
        "the signed policies as last read lack the one held"
    );
}

/// A publish and a refusal recorded: the tree is the store `timber` of the
/// rig's drive at size 2 with a root; the publish recorded again holds
/// nothing new and leaves the tree as it was; a third write, a refusal,
/// moves it to size 3 and another root (seam-contracts: The drive store
/// answers its tree).
fn a_stores_tree_of_two_writes(rig: &dyn DriveStoreRig) {
    let drive_store = rig.drive_store();
    let made = publish("lib", "0.2.0");
    ok(
        drive_store.record(&Record::Publish(made.clone())),
        "the record of a publish",
    );
    ok(
        drive_store.record(&Record::Refusal(refusal(rig))),
        "the record of a refusal",
    );
    let two = ok(drive_store.tree(), "the tree of two writes");
    assert_eq!(two.store, "timber", "the tree names another store: {two:?}");
    assert_eq!(
        two.drive,
        rig.drive(),
        "the tree names another drive: {two:?}"
    );
    assert_eq!(
        two.size, 2,
        "the tree of two writes is of another size: {two:?}"
    );
    assert!(
        !two.root.as_str().is_empty(),
        "the tree has no root: {two:?}"
    );
    ok(
        drive_store.record(&Record::Publish(made)),
        "the record of the publish again",
    );
    assert_eq!(
        ok(drive_store.tree(), "the tree after a record held already"),
        two,
        "a record held already moved the tree"
    );
    ok(
        drive_store.record(&Record::Refusal(refusal(rig))),
        "the record of a second refusal",
    );
    let three = ok(drive_store.tree(), "the tree of three writes");
    assert_eq!(
        three.size, 3,
        "the tree of three writes is of another size: {three:?}"
    );
    assert_ne!(
        three.root, two.root,
        "a third write left the tree's root as it was"
    );
}

/// A store that holds no event answers its tree absent, naming the store
/// (seam-contracts: The drive store answers its tree).
fn an_empty_stores_tree(rig: &dyn DriveStoreRig) {
    let store = format!("timber_{}", rig.drive());
    absent(
        rig.drive_store().tree(),
        Seam::DriveStore,
        &store,
        "the tree of an empty store",
    );
}

/// The `n`th id of a start, a run or an ask.
fn id(n: u32) -> ActId {
    ActId::parse(&format!("019b2f1e-7c40-7a11-9e2d-{n:012x}")).expect("a UUID version 7")
}

fn of(installation: &str) -> AppliedTo {
    AppliedTo {
        component: ComponentName::new("web"),
        installation: InstallationName::new(installation),
    }
}

/// The `n`th start, of `installation` of `web`.
fn start(rig: &dyn DriveStoreRig, installation: &str, n: u32) -> ApplyRecord {
    ApplyRecord::Start(ApplyStart {
        of: of(installation),
        id: id(n),
        channel: ChannelName::new("stable"),
        index: Digest::of(b"0.4.0's index"),
        try_: 1,
        wait_until: rig.now() + 900,
        replaces: None,
        asked: None,
        at: rig.now(),
    })
}

fn begin(rig: &dyn DriveStoreRig, start: u32, run: u32) -> ApplyRecord {
    ApplyRecord::Begin(ApplyBegin {
        of: of("srv"),
        start: id(start),
        run: id(run),
        at: rig.now(),
    })
}

fn end(rig: &dyn DriveStoreRig, start: u32, answer: ApplyAnswer, with: EndsWith) -> ApplyRecord {
    ApplyRecord::End {
        end: ApplyEnd {
            of: of("srv"),
            start: id(start),
            run: id(start + 1),
            answer,
            at: rig.now(),
        },
        with: Some(Box::new(with)),
    }
}

/// `record` recorded, and held.
fn held(rig: &dyn DriveStoreRig, record: &ApplyRecord) {
    let stood = ok(rig.drive_store().record_apply(record), &record.what());
    assert_eq!(stood, Stood::Held, "{} is not held", record.what());
}

/// The names of `events`, in order.
fn names(events: &ApplyEvents) -> Vec<&str> {
    events.events.iter().map(|e| e.name.as_str()).collect()
}

/// A start, a begin and a report with its end are answered in that order for
/// `srv`, with nothing of `edge`; then a lapse and an ask after them.
fn one_run_of_an_apply_read_back(rig: &dyn DriveStoreRig) {
    let index = Digest::of(b"0.4.0's index");
    let report = report(&index, &rig.promotion(&stable(), 1));
    for record in [
        start(rig, "srv", 1),
        begin(rig, 1, 2),
        start(rig, "edge", 3),
        end(
            rig,
            1,
            ApplyAnswer::Converged {
                index: index.clone(),
            },
            EndsWith::Report(report.clone()),
        ),
    ] {
        held(rig, &record);
    }
    let drive_store = rig.drive_store();
    let events = |of: Option<&AppliedTo>| ok(drive_store.apply_events(of), "the events");
    let srv = events(Some(&of("srv")));
    let run = [
        "v1.ApplyStarted",
        "v1.ApplyJobStarted",
        "v1.Reported",
        "v1.ApplyFinished",
    ];
    assert_eq!(names(&srv), run);
    assert_eq!(srv.read, Read::Source);
    for event in &srv.events {
        assert_eq!(event.args["repository"], srv.repository.as_str());
        assert_eq!(event.args["installation"], "srv", "{event:?}");
    }
    assert_eq!(srv.events[0].args["id"], id(1).as_str());
    assert_eq!(srv.events[1].args["run"], id(2).as_str());
    assert_eq!(srv.events[3].args["answer"]["index"], index.as_str());
    assert_eq!(events(None).events.len(), 5, "each installation's events");
    let (installation, component) = self::srv();
    let reports = ok(
        drive_store.reports(&installation, &component),
        "the reports",
    );
    assert_eq!(reports.reports.len(), 1, "the report beside its end");

    for record in [
        ApplyRecord::Again(ApplyAgain {
            of: of("srv"),
            id: id(5),
            start: id(1),
            at: rig.now(),
        }),
        start(rig, "srv", 6),
        ApplyRecord::Lapse(ApplyLapse {
            of: of("srv"),
            start: id(6),
            run: None,
            at: rig.now(),
        }),
    ] {
        held(rig, &record);
    }
    let after = events(Some(&of("srv")));
    assert_eq!(
        names(&after)[4..],
        [
            "v1.ApplyRetryRequested",
            "v1.ApplyStarted",
            "v1.ApplyTimedOut"
        ]
    );
    assert!(
        after.events[4].args["member"].is_null(),
        "an ask here names a member"
    );
    assert!(
        after.events[6].args["run"].is_null(),
        "no run held the start"
    );
}

fn a_refusal_held_with_its_runs_end(rig: &dyn DriveStoreRig) {
    let refused = refusal(rig);
    let answer = ApplyAnswer::Refused {
        source: refused.source.clone(),
        words: refused.words.clone(),
    };
    for record in [
        start(rig, "srv", 1),
        begin(rig, 1, 2),
        end(rig, 1, answer, EndsWith::Refusal(refused.clone())),
    ] {
        ok(rig.drive_store().record_apply(&record), &record.what());
    }
    let refusals = ok(rig.drive_store().refusals(), "the refusals");
    assert_eq!(refusals, [refused]);
    let events = ok(
        rig.drive_store().apply_events(Some(&of("srv"))),
        "the events",
    );
    let last = events.events.last().expect("the end is held");
    assert_eq!(last.name, "v1.ApplyFinished");
    assert_eq!(last.args["answer"]["type"], "refused");
}

/// A record given while the source is away is held as waiting, with the
/// source's words, and the events are as last read.
fn a_begin_that_waits(rig: &dyn DriveStoreRig) {
    ok(
        rig.drive_store().record_apply(&start(rig, "srv", 1)),
        "the start",
    );
    let words = rig.unreachable();
    let stood = ok(
        rig.drive_store().record_apply(&begin(rig, 1, 2)),
        "the begin",
    );
    assert_eq!(stood, Stood::Waits(words.clone()));
    let events = ok(
        rig.drive_store().apply_events(Some(&of("srv"))),
        "the events",
    );
    assert_eq!(names(&events), ["v1.ApplyStarted", "v1.ApplyJobStarted"]);
    assert!(
        matches!(&events.read, Read::Kept { said, .. } if *said == words),
        "read as {:?}",
        events.read
    );
}
