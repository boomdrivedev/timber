//! The keeper's group: a promotion appended after its predecessor, and a
//! channel's chain answered in order and never cut or reordered, as a
//! keeper keeps them
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head); a chain
//! the keeper cannot reach answered as last read, an empty one among them
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target); and two
//! components' channels of one name kept as two chains
//! (a-channel-is-its-component-and-its-name); and each publish, report
//! and refusal recorded and answered back, a record given twice kept once
//! (timbers-records-are-events-of-its-store-for-each-drive); and how the
//! keeper reads its store, as last read once its source is cut off, and
//! its read, publishes and refusals unreadable where it never read from
//! the source (a-read-of-what-timber-holds-reaches-no-signer-and-no-target);
//! and the policies a landing declares: a policy recorded and read back,
//! held once for a later revision; a policy back as it was, written again;
//! a first policy that declares nothing, which writes none; and a policy
//! recorded as last read, written whatever the keeper holds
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
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).

use timber_seams::{
    canonical, Act, ActRefused, AppliedBy, Branch, Chain, ChannelId, ChannelName, Check, ClaimKind,
    ComponentName, DeclaredPolicy, Digest, Envelope, HeldReport, InstallationAddress,
    InstallationName, InstallationReport, Keeper, Link, MemberId, NotesFrom, PolicyChannel,
    PolicyClaim, PolicyInstallation, PromotionPolicy, Publish, Read, Record, Revision, Seam,
    SeamError, Signature, SignedPolicy, SignerId, Source, Version, Why, IN_TOTO,
};

use crate::seams::{absent, unreadable};
use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "keeper";

/// A keeper, made new for each scenario.
pub trait KeeperRig: Rig {
    fn keeper(&self) -> &dyn Keeper;

    /// The `n`th promotion claim of `channel`, signed, each `n` another
    /// claim.
    fn promotion(&self, channel: &ChannelId, n: u32) -> Envelope;

    /// Two promotions held in `channel`'s chain naming one predecessor, a
    /// fork, as the keeper came to hold them.
    fn fork(&self, channel: &ChannelId) -> [Envelope; 2];

    /// The keeper made unreachable, and the words it answers with: every
    /// append, and the chain of a channel it never answered, unreadable
    /// with them, and a chain it answered before as last read, an empty
    /// one as a chain of no claims
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    fn unreachable(&self) -> String;

    /// The moment by the profile's clock, in seconds since the Unix
    /// epoch: the host's, where the profile keeps no clock of its own. A
    /// fake keeps its own, so a unit test reads no real clock
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    fn now(&self) -> u64 {
        super::host_now()
    }
}

pub fn scenarios() -> Vec<Scenario<dyn KeeperRig>> {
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
            name: "a keeper that cannot be reached",
            plays: None,
            cites: &[58, 59],
            run: a_keeper_that_cannot_be_reached,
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
            name: "a keeper read from its source, then cut off",
            plays: None,
            cites: &[60, 61],
            run: a_keeper_read_from_its_source_then_cut_off,
        },
        Scenario {
            name: "a keeper never read from its source",
            plays: None,
            cites: &[58, 60, 61],
            run: a_keeper_never_read_from_its_source,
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
            name: "signed policies as last read",
            plays: None,
            cites: &[60, 61, 63],
            run: signed_policies_as_last_read,
        },
    ]
}

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

/// Two promotions of `channel`, the second following the first, appended.
fn two(rig: &dyn KeeperRig, channel: &ChannelId) -> [Envelope; 2] {
    let keeper = rig.keeper();
    let (first, second) = (rig.promotion(channel, 1), rig.promotion(channel, 2));
    let held = ok(keeper.append(channel, &first, None), "the first append");
    assert_eq!(
        held,
        first.digest(),
        "the first append answered another digest"
    );
    let held = ok(
        keeper.append(channel, &second, Some(&first.digest())),
        "the second append",
    );
    assert_eq!(
        held,
        second.digest(),
        "the second append answered another digest"
    );
    [first, second]
}

fn a_chain_appended_in_order(rig: &dyn KeeperRig) {
    let channel = stable();
    let appended = two(rig, &channel);
    let keeper = rig.keeper();
    let first = ok(keeper.chain(&channel), "the first reader's chain").claims;
    let second = ok(keeper.chain(&channel), "the second reader's chain").claims;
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

fn a_stale_predecessor(rig: &dyn KeeperRig) {
    let channel = stable();
    let [first, second] = two(rig, &channel);
    let keeper = rig.keeper();
    let third = rig.promotion(&channel, 3);
    not_head(
        keeper.append(&channel, &third, Some(&first.digest())),
        &second,
        &third,
        "an append naming a claim that is not the head",
    );
    not_head(
        keeper.append(&channel, &third, None),
        &second,
        &third,
        "an append naming no predecessor on a chain that has one",
    );
    assert_eq!(
        ok(keeper.chain(&channel), "chain").claims,
        [first, second],
        "a refused append changed the chain"
    );
}

fn a_fork(rig: &dyn KeeperRig) {
    let channel = stable();
    let [a, b] = rig.fork(&channel);
    for reader in ["the first reader", "the second reader"] {
        match rig.keeper().chain(&channel) {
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

fn a_channel_with_no_promotion(rig: &dyn KeeperRig) {
    absent(
        rig.keeper()
            .chain(&ChannelId::new(None, ChannelName::new("never-promoted"))),
        Seam::Keeper,
        "never-promoted",
        "the chain of a channel never appended to",
    );
}

fn a_keeper_that_cannot_be_reached(rig: &dyn KeeperRig) {
    let channel = stable();
    let promotion = rig.promotion(&channel, 1);
    let words = rig.unreachable();
    let keeper = rig.keeper();
    unreadable(keeper.chain(&channel), Seam::Keeper, &words, "chain");
    unreadable(
        keeper.append(&channel, &promotion, None),
        Seam::Keeper,
        &words,
        "append",
    );
}

fn a_chain_read_as_last_read(rig: &dyn KeeperRig) {
    let channel = stable();
    let appended = two(rig, &channel);
    let third = rig.promotion(&channel, 3);
    let first_read = rig.now();
    let read = ok(rig.keeper().chain(&channel), "the chain");
    assert_eq!(
        read.read,
        Read::Source,
        "a chain read from the keeper itself does not say so"
    );
    let words = rig.unreachable();
    match rig.keeper().chain(&channel) {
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
        other => panic!("a chain read before the keeper was unreachable answered {other:?}"),
    }
    unreadable(
        rig.keeper()
            .append(&channel, &third, Some(&appended[1].digest())),
        Seam::Keeper,
        &words,
        "an append to a chain read as last read",
    );
}

/// A channel read holding no promotion, then the keeper unreachable, is
/// a chain of no claims as last read, saying when and with the keeper's
/// words, never absent
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn an_empty_chain_read_as_last_read(rig: &dyn KeeperRig) {
    let channel = stable();
    let first = rig.promotion(&channel, 1);
    let first_read = rig.now();
    absent(
        rig.keeper().chain(&channel),
        Seam::Keeper,
        "stable",
        "the chain of a channel with no promotion",
    );
    let words = rig.unreachable();
    match rig.keeper().chain(&channel) {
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
        other => panic!("an empty chain read before the keeper was unreachable answered {other:?}"),
    }
    unreadable(
        rig.keeper().append(&channel, &first, None),
        Seam::Keeper,
        &words,
        "an append to an empty chain read as last read",
    );
}

fn two_components_channels_of_one_name(rig: &dyn KeeperRig) {
    let beta = |component: &str| {
        ChannelId::new(
            Some(ComponentName::new(component)),
            ChannelName::new("beta"),
        )
    };
    let (lib, web) = (beta("lib"), beta("web"));
    let keeper = rig.keeper();
    let ours = rig.promotion(&lib, 1);
    let theirs = rig.promotion(&web, 1);
    assert_eq!(
        ok(keeper.append(&lib, &ours, None), "beta of lib's append"),
        ours.digest(),
        "beta of lib's first append answered another digest"
    );
    assert_eq!(
        ok(keeper.append(&web, &theirs, None), "beta of web's append"),
        theirs.digest(),
        "beta of web's first append was not held beside lib's"
    );
    assert_eq!(
        ok(keeper.chain(&lib), "beta of lib's chain").claims,
        [ours],
        "beta of lib's chain holds other claims than its own"
    );
    assert_eq!(
        ok(keeper.chain(&web), "beta of web's chain").claims,
        [theirs],
        "beta of web's chain holds other claims than its own"
    );
}

/// A publish of `version` of `component`, from revision `4f2a9c1` on
/// `main`, its notes rendered from one commit.
fn publish(component: &str, version: &str) -> Publish {
    Publish {
        component: ComponentName::new(component),
        version: Version::new(version),
        tag: format!("{component}-v{version}"),
        revision: Revision::new("4f2a9c1"),
        branch: Branch::new("main"),
        index: Digest::of(format!("{component} {version}'s index").as_bytes()),
        store: Source::new(Seam::Store, "registry, ghcr.io/acme/app"),
        notes: Some(NotesFrom {
            last: None,
            commits: vec![Revision::new("4f2a9c1")],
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

fn a_publish_a_report_and_a_refusal_held_and_read_back(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let made = publish("lib", "0.2.0");
    ok(
        keeper.record(&Record::Publish(made.clone())),
        "the record of a publish",
    );
    let envelope = rig.promotion(&stable(), 1);
    let index = Digest::of(b"0.4.0's index");
    ok(
        keeper.record(&Record::Report(report(&index, &envelope))),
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
        keeper.record(&Record::Refusal(refused.clone())),
        "the record of a refusal",
    );
    assert_eq!(
        ok(keeper.published(None), "every publish"),
        std::slice::from_ref(&made),
        "the publish read back is not the one recorded"
    );
    assert_eq!(
        ok(
            keeper.published(Some(&ComponentName::new("lib"))),
            "lib's publishes"
        ),
        [made],
        "lib's publishes read back are not the one recorded"
    );
    let (installation, component) = srv();
    let reports = ok(keeper.reports(&installation, &component), "srv's reports");
    assert_eq!(
        reports.reports,
        [HeldReport { index, envelope }],
        "the report read back is not the one recorded"
    );
    assert_eq!(
        reports.read,
        Read::Source,
        "reports read from the keeper itself do not say so"
    );
    assert_eq!(
        ok(keeper.refusals(), "the refusals"),
        [refused],
        "the refusal read back is not the one recorded"
    );
}

fn a_record_given_twice_held_once(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let made = publish("lib", "0.2.0");
    for time in ["first", "second"] {
        ok(
            keeper.record(&Record::Publish(made.clone())),
            &format!("the {time} record of one publish"),
        );
    }
    assert_eq!(
        ok(keeper.published(None), "every publish"),
        [made],
        "a publish recorded twice is held twice"
    );
    let envelope = rig.promotion(&stable(), 1);
    let index = Digest::of(b"0.4.0's index");
    for time in ["first", "second"] {
        ok(
            keeper.record(&Record::Report(report(&index, &envelope))),
            &format!("the {time} record of one report"),
        );
    }
    let (installation, component) = srv();
    assert_eq!(
        ok(keeper.reports(&installation, &component), "srv's reports").reports,
        [HeldReport { index, envelope }],
        "a report recorded twice is held twice"
    );
}

fn publishes_of_two_components_apart(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let (lib, web) = (publish("lib", "0.1.0"), publish("web", "1.0.0"));
    for made in [&lib, &web] {
        ok(
            keeper.record(&Record::Publish(made.clone())),
            "the record of a publish",
        );
    }
    assert_eq!(
        ok(
            keeper.published(Some(&ComponentName::new("lib"))),
            "lib's publishes"
        ),
        std::slice::from_ref(&lib),
        "lib's publishes hold another component's"
    );
    assert_eq!(
        ok(keeper.published(None), "every publish"),
        [lib, web],
        "every publish is not each in the order recorded"
    );
    absent(
        keeper.published(Some(&ComponentName::new("docs"))),
        Seam::Keeper,
        "docs",
        "the publishes of a component never published",
    );
}

fn reports_with_their_indexes_and_envelopes(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let (installation, component) = srv();
    absent(
        keeper.reports(&installation, &component),
        Seam::Keeper,
        "srv",
        "the reports of an installation never reported",
    );
    let first = rig.promotion(&stable(), 1);
    let second = rig.promotion(&stable(), 2);
    let (older, newer) = (Digest::of(b"0.3.0's index"), Digest::of(b"0.4.0's index"));
    for (index, envelope) in [(&older, &first), (&newer, &second)] {
        ok(
            keeper.record(&Record::Report(report(index, envelope))),
            "the record of a report",
        );
    }
    let other = InstallationReport {
        installation: InstallationName::new("ap"),
        ..report(&newer, &rig.promotion(&stable(), 3))
    };
    ok(
        keeper.record(&Record::Report(other)),
        "the record of another installation's report",
    );
    assert_eq!(
        ok(keeper.reports(&installation, &component), "srv's reports").reports,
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

/// The keeper's read from its source, then the source unreachable: its
/// read answers as last read, at or after the moment it read from the
/// source, with the source's words
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn a_keeper_read_from_its_source_then_cut_off(rig: &dyn KeeperRig) {
    let first_read = rig.now();
    assert_eq!(
        ok(rig.keeper().read(), "the read"),
        Read::Source,
        "a keeper read from its source does not say so"
    );
    let words = rig.unreachable();
    match rig.keeper().read() {
        Ok(Read::Kept { at, said }) => {
            assert!(
                at >= first_read,
                "the store was last read at {at}, before it was read at {first_read}"
            );
            assert_eq!(said, words, "the read as last read carries other words");
        }
        other => {
            panic!("the read of a keeper read from its source, then cut off, answered {other:?}")
        }
    }
}

/// A publish and a refusal recorded through a keeper that never read its
/// store from its source, then the source unreachable: its read, its
/// publishes and its refusals answer unreadable with the source's words,
/// never what it holds and never absent
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// absent-refused-and-unreadable-are-three-answers).
fn a_keeper_never_read_from_its_source(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    ok(
        keeper.record(&Record::Publish(publish("lib", "0.2.0"))),
        "the record of a publish",
    );
    ok(
        keeper.record(&Record::Refusal(refusal(rig))),
        "the record of a refusal",
    );
    let words = rig.unreachable();
    let keeper = rig.keeper();
    unreadable(
        keeper.read(),
        Seam::Keeper,
        &words,
        "the read of a keeper never read from its source",
    );
    unreadable(
        keeper.published(None),
        Seam::Keeper,
        &words,
        "every publish of a keeper never read from its source",
    );
    unreadable(
        keeper.published(Some(&ComponentName::new("lib"))),
        Seam::Keeper,
        &words,
        "lib's publishes of a keeper never read from its source",
    );
    unreadable(
        keeper.refusals(),
        Seam::Keeper,
        &words,
        "the refusals of a keeper never read from its source",
    );
}

/// A refused promotion of `0.2.0` of `lib` to `stable`, at the rig's
/// moment.
fn refusal(rig: &dyn KeeperRig) -> ActRefused {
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
        bound_to: None,
        after: vec![],
        policy: None,
        require: vec![],
        approvers: vec![],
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
            address: None,
        }],
        channels: declared,
    }
}

/// The channel `eu` of `lib`, bound to `us` and coming after `us`.
fn eu() -> PolicyChannel {
    PolicyChannel {
        component: ComponentName::new("lib"),
        channel: ChannelName::new("eu"),
        bound_to: Some(ChannelName::new("us")),
        after: vec![InstallationName::new("us")],
        policy: None,
        require: vec![],
        approvers: vec![],
    }
}

/// A policy recorded, then recorded again for a later revision: both
/// answered held, and the keeper answers the one policy as first given
/// (timbers-records-are-events-of-its-store-for-each-drive).
fn a_policy_recorded_and_read_back(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let first = policy("4f2a9c1", &[]);
    ok(
        keeper.record(&Record::Policy(first.clone())),
        "the record of a policy",
    );
    ok(
        keeper.record(&Record::Policy(policy("7b0e3d9", &[]))),
        "the record of the same policy for a later revision",
    );
    assert_eq!(
        ok(keeper.policies(), "the policies"),
        [first],
        "a policy declared by two landings is not held once, as first given"
    );
}

/// A policy A, then B whose channel `eu` comes after `us`, then A again:
/// the keeper answers A, B and A, in that order, since only the newest
/// counts.
fn a_policy_back_as_it_was(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let made = [
        policy("4f2a9c1", &[]),
        policy("7b0e3d9", &[eu()]),
        policy("9c8d7e6", &[]),
    ];
    for policy in &made {
        ok(
            keeper.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(keeper.policies(), "the policies"),
        made,
        "a policy back as it was is not held again after the one between"
    );
}

/// A keeper holding no policy records one declaring no installation and no
/// channel: held, and its policies absent.
fn a_first_policy_that_declares_nothing(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let nothing = DeclaredPolicy {
        installations: vec![],
        channels: vec![],
        ..policy("4f2a9c1", &[])
    };
    ok(
        keeper.record(&Record::Policy(nothing)),
        "the record of a policy that declares nothing",
    );
    absent(
        keeper.policies(),
        Seam::Keeper,
        "policies",
        "the policies of a keeper given only a policy that declares nothing",
    );
}

/// `policy`, its installation `srv` at `address`.
fn srv_at(policy: DeclaredPolicy, address: &str) -> DeclaredPolicy {
    let mut policy = policy;
    policy.installations[0].address = Some(InstallationAddress::new(address));
    policy
}

/// A policy declaring `srv` at `https://srv.acme.example` and `desk` with
/// no address, recorded: the keeper answers it as given, each
/// installation with its own address or none
/// (an-installations-address-is-declared-in-its-policy).
fn a_policys_addresses_recorded_and_read_back(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let mut made = srv_at(policy("4f2a9c1", &[]), "https://srv.acme.example");
    made.installations.push(PolicyInstallation {
        installation: InstallationName::new("desk"),
        address: None,
        ..made.installations[0].clone()
    });
    ok(
        keeper.record(&Record::Policy(made.clone())),
        "the record of a policy with an address",
    );
    assert_eq!(
        ok(keeper.policies(), "the policies"),
        [made],
        "the keeper does not answer each installation's address, or none, as given"
    );
}

/// A policy declaring `srv` at `https://srv.acme.example`, then the same
/// policy for a later revision with `srv` at `https://srv2.acme.example`:
/// the keeper answers both, in that order, each with its own address,
/// since an address counts in what a policy declares
/// (an-installations-address-is-declared-in-its-policy).
fn an_address_moved_by_a_later_landing(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let made = [
        srv_at(policy("4f2a9c1", &[]), "https://srv.acme.example"),
        srv_at(policy("7b0e3d9", &[]), "https://srv2.acme.example"),
    ];
    for policy in &made {
        ok(
            keeper.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(keeper.policies(), "the policies"),
        made,
        "a policy that moves an installation's address alone is not written as a policy of its own"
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
    };
    let mut gated = policy(
        revision,
        &[PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new("stable"),
            bound_to: Some(ChannelName::new("beta")),
            after: vec![],
            policy: Some(stable_policy),
            require: vec![verdict.clone()],
            approvers: approvers.iter().map(|a| MemberId::new(*a)).collect(),
        }],
    );
    gated.channels[0].policy = Some(PromotionPolicy::Auto);
    gated.channels[0].require = vec![verdict];
    gated
}

/// A policy declaring `beta` auto and `stable` manual, each requiring a
/// verdict of `test` from `landing`, and `stable` naming the approver
/// `mbr_7Q2`, recorded: the keeper answers it as given, each channel with
/// its promotion policy, its claims in order and its approvers
/// (a-stores-gate-records-use-the-gates-words).
fn a_policys_gates_recorded_and_read_back(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let made = gated("4f2a9c1", PromotionPolicy::Manual, &["mbr_7Q2"]);
    ok(
        keeper.record(&Record::Policy(made.clone())),
        "the record of a policy with its gates",
    );
    assert_eq!(
        ok(keeper.policies(), "the policies"),
        [made],
        "the keeper does not answer each channel's gate as given"
    );
}

/// A policy whose `stable` is manual with the approver `mbr_7Q2`, then
/// the same policy for a later revision with `stable` auto and no
/// approver: the keeper answers both, in that order, each with its own
/// gate for `stable`, since a channel's gate counts in what a policy
/// declares (a-stores-gate-records-use-the-gates-words).
fn a_gate_changed_by_a_later_landing(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let made = [
        gated("4f2a9c1", PromotionPolicy::Manual, &["mbr_7Q2"]),
        gated("7b0e3d9", PromotionPolicy::Auto, &[]),
    ];
    for policy in &made {
        ok(
            keeper.record(&Record::Policy(policy.clone())),
            "the record of a policy",
        );
    }
    assert_eq!(
        ok(keeper.policies(), "the policies"),
        made,
        "a policy that changes a channel's gate alone is not written as a policy of its own"
    );
}

/// A policy recorded and read back, the keeper then cut off from its
/// source, and the same policy recorded again: held, and written whatever
/// the keeper holds, since it cannot read its newest from the source
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn a_policy_recorded_as_last_read(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let made = policy("4f2a9c1", &[]);
    ok(
        keeper.record(&Record::Policy(made.clone())),
        "the record of a policy",
    );
    assert_eq!(
        ok(keeper.policies(), "the policies"),
        std::slice::from_ref(&made),
        "the policy read back is not the one recorded"
    );
    assert_eq!(
        ok(keeper.read(), "the read"),
        Read::Source,
        "a keeper read from its source does not say so"
    );
    rig.unreachable();
    let keeper = rig.keeper();
    ok(
        keeper.record(&Record::Policy(made.clone())),
        "the record of a policy as last read",
    );
    assert_eq!(
        ok(keeper.policies(), "the policies as last read"),
        [made.clone(), made],
        "a policy recorded as last read is not written whatever the keeper holds"
    );
}

/// The link of `publish`'s index, made for its revision and naming one
/// verdict, signed by `signer`: the keeper holds it as given and checks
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

fn a_publishs_link_read_back(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let second = publish("lib", "0.2.0");
    let its_link = link(&second, "main");
    let second = linked(second, its_link.clone());
    let first = publish("lib", "0.1.0");
    for made in [&second, &first] {
        ok(
            keeper.record(&Record::Publish(made.clone())),
            &format!("the record of {}", made.version),
        );
    }
    let held = ok(keeper.published(None), "every publish");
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
        canonical(back),
        canonical(&its_link),
        "0.2.0's link was not answered byte for byte"
    );
    assert_eq!(
        back.digest(),
        its_link.digest(),
        "0.2.0's link was answered under another digest"
    );
    assert_eq!(held[1].link, None, "0.1.0 was answered with a link");
}

fn a_publish_recorded_again_with_another_link(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let made = publish("lib", "0.2.0");
    let (laptops, mains) = (link(&made, "laptop"), link(&made, "main"));
    let first = linked(made.clone(), laptops);
    for (time, record) in [("first", &first), ("second", &linked(made, mains))] {
        ok(
            keeper.record(&Record::Publish(record.clone())),
            &format!("the {time} record of 0.2.0"),
        );
    }
    assert_eq!(
        ok(keeper.published(None), "every publish"),
        [first],
        "a publish recorded again with another link is not held once with the first"
    );
}

/// A member's signed policy over `revision` on `main`: the digest of the
/// policy file there and an envelope as signed, the rig's `n`th.
fn signed_policy(rig: &dyn KeeperRig, revision: &str, n: u32) -> SignedPolicy {
    SignedPolicy {
        branch: Branch::new("main"),
        revision: Revision::new(revision),
        policy: Digest::of(format!("the policy at {revision}").as_bytes()),
        envelope: rig.promotion(&stable(), n),
    }
}

/// A signed policy recorded, then recorded again: held once, answered
/// with its revision, its policy's digest and its envelope byte for byte,
/// read from the source (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
fn a_signed_policy_recorded_twice(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    absent(
        keeper.signed_policies(),
        Seam::Keeper,
        "signed policies",
        "the signed policies of a keeper holding none",
    );
    let made = signed_policy(rig, "4f2a9c1", 1);
    for _ in 0..2 {
        ok(
            keeper.record(&Record::SignedPolicy(made.clone())),
            "the record of a signed policy",
        );
    }
    let held = ok(keeper.signed_policies(), "the signed policies");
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
        canonical(&held.signed[0].envelope),
        canonical(&made.envelope),
        "the signed policy's envelope is not held byte for byte"
    );
}

/// Signed policies over revisions A and B recorded in that order are
/// answered A, then B.
fn two_signed_policies_in_order(rig: &dyn KeeperRig) {
    let keeper = rig.keeper();
    let (a, b) = (signed_policy(rig, "a", 1), signed_policy(rig, "b", 2));
    for made in [&a, &b] {
        ok(
            keeper.record(&Record::SignedPolicy(made.clone())),
            "the record of a signed policy",
        );
    }
    assert_eq!(
        ok(keeper.signed_policies(), "the signed policies").signed,
        [a, b],
        "the signed policies are not answered in the order recorded"
    );
}

/// A signed policy recorded and read back, then the source cut off: the
/// signed policies answer it as last read, at or after the moment read,
/// with the source's words
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn signed_policies_as_last_read(rig: &dyn KeeperRig) {
    let made = signed_policy(rig, "4f2a9c1", 1);
    ok(
        rig.keeper().record(&Record::SignedPolicy(made.clone())),
        "the record of a signed policy",
    );
    let first_read = rig.now();
    ok(rig.keeper().signed_policies(), "the signed policies");
    let words = rig.unreachable();
    let held = ok(
        rig.keeper().signed_policies(),
        "the signed policies of a keeper cut off",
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
        Read::Source => panic!("the signed policies of a keeper cut off are read from the source"),
    }
    assert_eq!(
        held.signed,
        [made],
        "the signed policies as last read lack the one held"
    );
}
