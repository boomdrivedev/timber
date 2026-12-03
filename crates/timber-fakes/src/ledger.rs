//! The fake ledger: per channel and its component
//! (a-channel-is-its-component-and-its-name), a chain of promotion
//! claims, each held with the predecessor it named, and the chain as it
//! last answered it, which it answers as last read once made
//! unreachable.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use timber_seams::{
    Chain, ChannelId, Digest, Envelope, Ledger, Read, Seam, SeamError, SeamResult, Why,
};

use crate::Fake;

/// The fake ledger's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedgerOp {
    Append,
    Chain,
}

/// A promotion claim held, and the predecessor it named.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Link {
    promotion: Envelope,
    predecessor: Option<Digest>,
}

/// Each channel's chain, in the order held; per channel, the claims it
/// last answered and when, in seconds since the Unix epoch; and the words
/// it answers with once unreachable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LedgerState {
    chains: BTreeMap<ChannelId, Vec<Link>>,
    answered: BTreeMap<ChannelId, (Vec<Envelope>, u64)>,
    unreachable: Option<String>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A ledger in memory.
pub type FakeLedger = Fake<LedgerState, LedgerOp>;

impl Default for FakeLedger {
    fn default() -> Self {
        Self::new()
    }
}

/// The claims of a chain naming one predecessor, where two do
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn fork(chain: &[Link]) -> Option<Why> {
    chain.iter().enumerate().find_map(|(i, link)| {
        let claims: Vec<Digest> = chain[i..]
            .iter()
            .filter(|l| l.predecessor == link.predecessor)
            .map(|l| l.promotion.digest())
            .collect();
        (claims.len() > 1).then(|| Why::Fork {
            predecessor: link.predecessor.clone(),
            claims,
        })
    })
}

impl FakeLedger {
    pub fn new() -> Self {
        Fake::with(Seam::Ledger, LedgerState::default())
    }

    /// `a` and `b` both held in `channel`'s chain naming its head as
    /// their predecessor, a fork that chain then refuses
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    pub fn fork(&self, channel: &ChannelId, a: &Envelope, b: &Envelope) {
        let mut state = self.state();
        let chain = state.chains.entry(channel.clone()).or_default();
        let predecessor = chain.last().map(|l| l.promotion.digest());
        for promotion in [a, b] {
            chain.push(Link {
                promotion: promotion.clone(),
                predecessor: predecessor.clone(),
            });
        }
    }

    /// A ledger of its own holding every chain this one holds now, with
    /// its own record and nothing answered yet, as the ledger over a root
    /// a repository moved to reads the chains it moved with.
    pub fn chains_copied(&self) -> FakeLedger {
        let chains = self.state().chains.clone();
        Fake::with(
            Seam::Ledger,
            LedgerState {
                chains,
                ..LedgerState::default()
            },
        )
    }

    /// The source holding the ledger no longer answers, for `words`, its
    /// own: a chain answered before is answered as then, [`Read::Kept`]
    /// with the time of that answer and the words, one answered holding
    /// none as a chain of no claims; one never answered, and every append,
    /// unreadable with them
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    pub fn unreachable(&self, words: impl Into<String>) {
        self.state().unreachable = Some(words.into());
    }
}

impl Ledger for FakeLedger {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        let given =
            json!({ "channel": channel, "promotion": promotion, "predecessor": predecessor });
        self.ask(
            LedgerOp::Append,
            given,
            format!("the chain of {channel}"),
            |s, source| {
                if let Some(words) = &s.unreachable {
                    let what = format!("the chain of {channel}");
                    return Err(SeamError::unreadable(source, what, Some(words.clone())));
                }
                let chain = s.chains.entry(channel.clone()).or_default();
                if let Some(why) = fork(chain) {
                    return Err(SeamError::refused(source, why, None));
                }
                let head = chain.last().map(|l| l.promotion.digest());
                if head.as_ref() != predecessor {
                    return Err(SeamError::refused(source, Why::NotHead { head }, None));
                }
                chain.push(Link {
                    promotion: promotion.clone(),
                    predecessor: predecessor.cloned(),
                });
                Ok(promotion.digest())
            },
        )
    }

    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        let given = json!({ "channel": channel });
        self.ask(
            LedgerOp::Chain,
            given,
            format!("the chain of {channel}"),
            |s, source| {
                if let Some(words) = &s.unreachable {
                    return match s.answered.get(channel) {
                        Some((claims, at)) => Ok(Chain {
                            claims: claims.clone(),
                            read: Read::Kept {
                                at: *at,
                                said: words.clone(),
                            },
                        }),
                        None => Err(SeamError::unreadable(
                            source,
                            format!("the chain of {channel}"),
                            Some(words.clone()),
                        )),
                    };
                }
                let chain = match s.chains.get(channel) {
                    Some(chain) if !chain.is_empty() => chain,
                    _ => {
                        s.answered.insert(channel.clone(), (Vec::new(), now()));
                        return Err(SeamError::absent(source, format!("chain of {channel}")));
                    }
                };
                if let Some(why) = fork(chain) {
                    return Err(SeamError::refused(source, why, None));
                }
                let claims: Vec<Envelope> = chain.iter().map(|l| l.promotion.clone()).collect();
                s.answered.insert(channel.clone(), (claims.clone(), now()));
                Ok(Chain {
                    claims,
                    read: Read::Source,
                })
            },
        )
    }
}
