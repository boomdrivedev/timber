//! The ledger's group: a promotion appended after its predecessor, and a
//! channel's chain answered in order and never cut or reordered, as a
//! ledger keeps them
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head); a chain
//! the ledger cannot reach answered as last read, an empty one among them
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target); and two
//! components' channels of one name kept as two chains
//! (a-channel-is-its-component-and-its-name).

use timber_seams::{
    Chain, ChannelId, ChannelName, ComponentName, Envelope, Ledger, Read, Seam, SeamError, Why,
};

use crate::seams::{absent, unreadable};
use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "ledger";

/// A ledger, made new for each scenario.
pub trait LedgerRig: Rig {
    fn ledger(&self) -> &dyn Ledger;

    /// The `n`th promotion claim of `channel`, signed, each `n` another
    /// claim.
    fn promotion(&self, channel: &ChannelId, n: u32) -> Envelope;

    /// Two promotions held in `channel`'s chain naming one predecessor, a
    /// fork, as the ledger came to hold them.
    fn fork(&self, channel: &ChannelId) -> [Envelope; 2];

    /// The ledger made unreachable, and the words it answers with: every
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

pub fn scenarios() -> Vec<Scenario<dyn LedgerRig>> {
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
            name: "a ledger that cannot be reached",
            plays: None,
            cites: &[58, 59],
            run: a_ledger_that_cannot_be_reached,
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
    ]
}

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

/// Two promotions of `channel`, the second following the first, appended.
fn two(rig: &dyn LedgerRig, channel: &ChannelId) -> [Envelope; 2] {
    let ledger = rig.ledger();
    let (first, second) = (rig.promotion(channel, 1), rig.promotion(channel, 2));
    let held = ok(ledger.append(channel, &first, None), "the first append");
    assert_eq!(
        held,
        first.digest(),
        "the first append answered another digest"
    );
    let held = ok(
        ledger.append(channel, &second, Some(&first.digest())),
        "the second append",
    );
    assert_eq!(
        held,
        second.digest(),
        "the second append answered another digest"
    );
    [first, second]
}

fn a_chain_appended_in_order(rig: &dyn LedgerRig) {
    let channel = stable();
    let appended = two(rig, &channel);
    let ledger = rig.ledger();
    let first = ok(ledger.chain(&channel), "the first reader's chain").claims;
    let second = ok(ledger.chain(&channel), "the second reader's chain").claims;
    assert_eq!(first, appended, "the chain is not the promotions in order");
    assert_eq!(first, second, "two readers were answered two chains");
}

fn not_head(answer: timber_seams::SeamResult<timber_seams::Digest>, head: &Envelope, asked: &str) {
    match answer {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NotHead {
                head: Some(head.digest())
            },
            "{asked} was refused naming another head"
        ),
        other => panic!("{asked} answered {other:?}, not refused"),
    }
}

fn a_stale_predecessor(rig: &dyn LedgerRig) {
    let channel = stable();
    let [first, second] = two(rig, &channel);
    let ledger = rig.ledger();
    let third = rig.promotion(&channel, 3);
    not_head(
        ledger.append(&channel, &third, Some(&first.digest())),
        &second,
        "an append naming a claim that is not the head",
    );
    not_head(
        ledger.append(&channel, &third, None),
        &second,
        "an append naming no predecessor on a chain that has one",
    );
    assert_eq!(
        ok(ledger.chain(&channel), "chain").claims,
        [first, second],
        "a refused append changed the chain"
    );
}

fn a_fork(rig: &dyn LedgerRig) {
    let channel = stable();
    let [a, b] = rig.fork(&channel);
    for reader in ["the first reader", "the second reader"] {
        match rig.ledger().chain(&channel) {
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

fn a_channel_with_no_promotion(rig: &dyn LedgerRig) {
    absent(
        rig.ledger()
            .chain(&ChannelId::new(None, ChannelName::new("never-promoted"))),
        Seam::Ledger,
        "never-promoted",
        "the chain of a channel never appended to",
    );
}

fn a_ledger_that_cannot_be_reached(rig: &dyn LedgerRig) {
    let channel = stable();
    let promotion = rig.promotion(&channel, 1);
    let words = rig.unreachable();
    let ledger = rig.ledger();
    unreadable(ledger.chain(&channel), Seam::Ledger, &words, "chain");
    unreadable(
        ledger.append(&channel, &promotion, None),
        Seam::Ledger,
        &words,
        "append",
    );
}

fn a_chain_read_as_last_read(rig: &dyn LedgerRig) {
    let channel = stable();
    let appended = two(rig, &channel);
    let third = rig.promotion(&channel, 3);
    let first_read = rig.now();
    let read = ok(rig.ledger().chain(&channel), "the chain");
    assert_eq!(
        read.read,
        Read::Source,
        "a chain read from the ledger itself does not say so"
    );
    let words = rig.unreachable();
    match rig.ledger().chain(&channel) {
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
        other => panic!("a chain read before the ledger was unreachable answered {other:?}"),
    }
    unreadable(
        rig.ledger()
            .append(&channel, &third, Some(&appended[1].digest())),
        Seam::Ledger,
        &words,
        "an append to a chain read as last read",
    );
}

/// A channel read holding no promotion, then the ledger unreachable, is
/// a chain of no claims as last read, saying when and with the ledger's
/// words, never absent
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn an_empty_chain_read_as_last_read(rig: &dyn LedgerRig) {
    let channel = stable();
    let first = rig.promotion(&channel, 1);
    let first_read = rig.now();
    absent(
        rig.ledger().chain(&channel),
        Seam::Ledger,
        "stable",
        "the chain of a channel with no promotion",
    );
    let words = rig.unreachable();
    match rig.ledger().chain(&channel) {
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
        other => panic!("an empty chain read before the ledger was unreachable answered {other:?}"),
    }
    unreadable(
        rig.ledger().append(&channel, &first, None),
        Seam::Ledger,
        &words,
        "an append to an empty chain read as last read",
    );
}

fn two_components_channels_of_one_name(rig: &dyn LedgerRig) {
    let beta = |component: &str| {
        ChannelId::new(
            Some(ComponentName::new(component)),
            ChannelName::new("beta"),
        )
    };
    let (lib, web) = (beta("lib"), beta("web"));
    let ledger = rig.ledger();
    let ours = rig.promotion(&lib, 1);
    let theirs = rig.promotion(&web, 1);
    assert_eq!(
        ok(ledger.append(&lib, &ours, None), "beta of lib's append"),
        ours.digest(),
        "beta of lib's first append answered another digest"
    );
    assert_eq!(
        ok(ledger.append(&web, &theirs, None), "beta of web's append"),
        theirs.digest(),
        "beta of web's first append was not held beside lib's"
    );
    assert_eq!(
        ok(ledger.chain(&lib), "beta of lib's chain").claims,
        [ours],
        "beta of lib's chain holds other claims than its own"
    );
    assert_eq!(
        ok(ledger.chain(&web), "beta of web's chain").claims,
        [theirs],
        "beta of web's chain holds other claims than its own"
    );
}
