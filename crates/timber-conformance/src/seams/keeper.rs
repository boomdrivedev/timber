//! The keeper's group: a promotion appended after its predecessor, and a
//! channel's chain answered in order and never cut or reordered, as a
//! keeper keeps them
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head); a chain
//! the keeper cannot reach answered as last read, an empty one among them
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target); and two
//! components' channels of one name kept as two chains
//! (a-channel-is-its-component-and-its-name).

use std::time::{SystemTime, UNIX_EPOCH};

use timber_seams::{
    Chain, ChannelId, ChannelName, ComponentName, Envelope, Keeper, Read, Seam, SeamError, Why,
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

fn a_stale_predecessor(rig: &dyn KeeperRig) {
    let channel = stable();
    let [first, second] = two(rig, &channel);
    let keeper = rig.keeper();
    let third = rig.promotion(&channel, 3);
    not_head(
        keeper.append(&channel, &third, Some(&first.digest())),
        &second,
        "an append naming a claim that is not the head",
    );
    not_head(
        keeper.append(&channel, &third, None),
        &second,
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
    let first_read = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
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
    let first_read = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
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
