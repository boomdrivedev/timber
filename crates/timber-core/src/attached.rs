//! A channel's chain as the claims attached in the bound store project
//! it: the promotion claims of that channel and component attached to the
//! indexes they move to, walked back by predecessor from the index the
//! channel's name in the store names, through the store seam alone
//! (a-promotion-is-appended-only-after-its-predecessor-is-the-head,
//! a-channel-is-its-component-and-its-name,
//! each-seam-is-reached-through-one-interface). Each move, the policy's
//! or a person's, brings it into the drive store before its first append to a
//! channel the drive store holds none of
//! (timbers-gate-brings-a-channels-attached-chain-before-its-first-append).

use timber_seams::{
    channel_name, ChannelId, Claim, Digest, Envelope, Promotion, Seam, SeamError, SeamResult,
    Source, Store, Why,
};

use crate::BOUND;

fn source() -> Source {
    Source::new(Seam::Store, BOUND)
}

/// A promotion claim of a chain attached in the store, with its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub envelope: Envelope,
    pub promotion: Promotion,
}

impl Link {
    fn digest(&self) -> Digest {
        self.envelope.digest()
    }
}

/// The fork of two walks neither of which holds the other: the claim both
/// follow, where they share one, and the first claim of each after it
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn fork(a: &[Link], b: &[Link]) -> SeamError {
    let shared = a
        .iter()
        .zip(b)
        .take_while(|(x, y)| x.digest() == y.digest())
        .count();
    SeamError::refused(
        &source(),
        Why::Fork {
            predecessor: shared.checked_sub(1).map(|i| a[i].digest()),
            claims: vec![a[shared].digest(), b[shared].digest()],
        },
        None,
    )
}

/// The promotion claims of `channel` attached to `index`, each naming its
/// name and its component (a-channel-is-its-component-and-its-name), in
/// the order attached.
fn on(store: &dyn Store, channel: &ChannelId, index: &Digest) -> SeamResult<Vec<Link>> {
    Ok(store
        .claims_of(index)?
        .into_iter()
        .filter_map(|envelope| {
            let promotion = Claim::from_envelope(&envelope)
                .as_ref()
                .and_then(Promotion::of)?;
            (promotion.channel == channel.name && promotion.component == channel.component_name())
                .then_some(Link {
                    envelope,
                    promotion,
                })
        })
        .collect())
}

/// `head` walked back by the index each claim moved from and the digest
/// of the claim it follows, until a claim that follows none: the chain to
/// it, from the first. A predecessor not attached to its index is
/// unreadable naming both digests; two claims met on one index naming one
/// predecessor are a fork
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn walk_back(store: &dyn Store, channel: &ChannelId, head: Link) -> SeamResult<Vec<Link>> {
    let mut walk = vec![head];
    loop {
        let at = &walk[walk.len() - 1].promotion;
        let Some(predecessor) = at.predecessor.clone() else {
            break;
        };
        let missing = |index: &str| {
            SeamError::unreadable(
                &source(),
                format!("the claim {predecessor} on {index}"),
                Some(format!(
                    "the chain of {channel} names {predecessor} as a predecessor on {index}, which does not hold it"
                )),
            )
        };
        let Some(from) = at.from.clone() else {
            return Err(missing("no index"));
        };
        let held = match on(store, channel, &from.index) {
            Ok(held) => held,
            Err(SeamError::Absent(_)) => return Err(missing(from.index.as_str())),
            Err(not) => return Err(not),
        };
        let Some(found) = held.iter().find(|l| l.digest() == predecessor).cloned() else {
            return Err(missing(from.index.as_str()));
        };
        if let Some(other) = held.iter().find(|l| {
            l.digest() != predecessor && l.promotion.predecessor == found.promotion.predecessor
        }) {
            return Err(SeamError::refused(
                &source(),
                Why::Fork {
                    predecessor: found.promotion.predecessor.clone(),
                    claims: vec![found.digest(), other.digest()],
                },
                None,
            ));
        }
        walk.push(found);
    }
    walk.reverse();
    Ok(walk)
}

/// The chain of `channel` as the claims attached in `store` project it,
/// walked from the index the channel's name names; `None` where the name
/// names nothing. Of the channel's claims on that index, the head is the
/// one whose walk holds every other; two neither of which holds the other
/// are a fork (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
/// A name at an index holding no promotion of the channel is unreadable
/// naming both.
pub fn walk(store: &dyn Store, channel: &ChannelId) -> SeamResult<Option<Vec<Link>>> {
    let name = channel_name(channel);
    let index = match store.resolve(&name) {
        Ok(index) => index,
        Err(SeamError::Absent(_)) => return Ok(None),
        Err(not) => return Err(not),
    };
    let candidates = on(store, channel, &index)?;
    if candidates.is_empty() {
        return Err(SeamError::unreadable(
            &source(),
            format!("the chain of {channel} on {index}"),
            Some(format!(
                "{name} names {index}, which holds no promotion of {channel}"
            )),
        ));
    }
    let mut walks = Vec::new();
    for candidate in candidates {
        walks.push(walk_back(store, channel, candidate)?);
    }
    let holds = |walk: &[Link], other: &[Link]| {
        walk.iter()
            .any(|l| l.digest() == other[other.len() - 1].digest())
    };
    if let Some(i) = walks
        .iter()
        .position(|walk| walks.iter().all(|other| holds(walk, other)))
    {
        return Ok(Some(walks.swap_remove(i)));
    }
    for (i, a) in walks.iter().enumerate() {
        for b in &walks[i + 1..] {
            if !holds(a, b) && !holds(b, a) {
                return Err(fork(a, b));
            }
        }
    }
    unreachable!("walks of which none holds every other hold two that part")
}
