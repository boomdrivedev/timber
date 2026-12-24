//! The moves given, in the order that their own signed claims name: each
//! after the one whose digest it names as its predecessor, never by the
//! order given or by a time
//! (a-promotion-is-appended-only-after-its-predecessor-is-the-head).

use std::collections::BTreeMap;

use timber_seams::{
    ChannelId, DeclaredChannel, Digest, Envelope, Promotion, Revision, Seam, SeamError, SeamResult,
    Source, Why, BOUND,
};

use super::MoveTold;
use crate::check::{channel_of, move_of};

/// One move of a channel: its envelope and digest, the promotion it holds,
/// the revision its claim names, and the promotion before it.
pub(super) struct Link<'a> {
    pub digest: Digest,
    pub envelope: &'a Envelope,
    pub promotion: Promotion,
    pub revision: Revision,
    /// The promotion that this one names as its predecessor, none where it
    /// names none; the missing move's digest where it is not given.
    pub before: Result<Option<Promotion>, Digest>,
}

/// The moves given, each channel's oldest first, and those of none of the
/// channels asked, each answered.
pub(super) struct Given<'a> {
    channels: Vec<(ChannelId, Vec<Link<'a>>)>,
    pub strangers: Vec<MoveTold>,
}

impl<'a> Given<'a> {
    /// The moves given of `channel`, oldest first.
    pub fn of(&self, channel: &ChannelId) -> &[Link<'a>] {
        self.channels
            .iter()
            .find(|(id, _)| id == channel)
            .map_or(&[], |(_, links)| links.as_slice())
    }
}

fn drive_store() -> Source {
    Source::new(Seam::DriveStore, BOUND)
}

/// `moves` in order, those of `channels`, the channel asked and each that
/// it is bound to, and those of none of them: one of another channel
/// refused [`Why::OtherChannel`], and an envelope that holds no promotion
/// of timber's form unreadable, each naming its digest. Two moves of one
/// channel that name one predecessor are refused [`Why::Fork`] naming
/// both, the whole answer, as the drive store refuses a chain that forks.
pub(super) fn given<'a>(
    moves: &'a [Envelope],
    channels: &[DeclaredChannel],
) -> SeamResult<Given<'a>> {
    let asked = &channels[0].channel;
    let mut strangers = Vec::new();
    let mut read: Vec<BTreeMap<Digest, (&Envelope, Promotion, Revision)>> =
        channels.iter().map(|_| BTreeMap::new()).collect();
    let by_digest: BTreeMap<Digest, &Envelope> = moves.iter().map(|e| (e.digest(), e)).collect();
    for (digest, envelope) in by_digest {
        let (promotion, revision) = match move_of(asked, envelope) {
            Ok(read) => read,
            Err(not) => {
                strangers.push(MoveTold {
                    claim: digest,
                    version: None,
                    index: None,
                    answer: Err(not),
                });
                continue;
            }
        };
        let names = channel_of(&promotion);
        let place = channels.iter().position(|c| {
            c.channel.name == names.name && c.channel.component_name() == names.component_name()
        });
        match place {
            Some(place) => {
                read[place].insert(digest, (envelope, promotion, revision));
            }
            None => strangers.push(MoveTold {
                claim: digest.clone(),
                version: Some(promotion.to.version),
                index: Some(promotion.to.index),
                answer: Err(SeamError::refused(
                    &drive_store(),
                    Why::OtherChannel {
                        claim: digest,
                        names,
                        asked: asked.clone(),
                    },
                    None,
                )),
            }),
        }
    }
    let channels = channels
        .iter()
        .zip(read)
        .map(|(channel, read)| Ok((channel.channel.clone(), linked(read)?)))
        .collect::<SeamResult<_>>()?;
    Ok(Given {
        channels,
        strangers,
    })
}

/// One channel's moves, by digest, each after the one it names.
fn linked(
    mut read: BTreeMap<Digest, (&Envelope, Promotion, Revision)>,
) -> SeamResult<Vec<Link<'_>>> {
    let predecessors = read
        .iter()
        .map(|(digest, (_, promotion, _))| (digest.clone(), promotion.predecessor.clone()))
        .collect();
    let segments =
        chained(&predecessors).map_err(|why| SeamError::refused(&drive_store(), why, None))?;
    let mut links = Vec::new();
    for segment in segments {
        let mut last: Option<Promotion> = None;
        for digest in segment {
            let (envelope, promotion, revision) =
                read.remove(&digest).expect("a segment holds moves given");
            let before = match (last.take(), &promotion.predecessor) {
                (None, Some(missing)) => Err(missing.clone()),
                (before, _) => Ok(before),
            };
            last = Some(promotion.clone());
            links.push(Link {
                digest,
                envelope,
                promotion,
                revision,
                before,
            });
        }
    }
    Ok(links)
}

/// The records of `named`, each with the one it names as its predecessor,
/// in segments, each record after the one it names: the segment whose
/// first names none before any whose first names one that is not given,
/// those by the digest that is missing. [`Why::Fork`] where two name one
/// predecessor, or two name none. A digest cannot name one made after it,
/// so every record is in a segment.
pub(super) fn chained(named: &BTreeMap<Digest, Option<Digest>>) -> Result<Vec<Vec<Digest>>, Why> {
    let mut after: BTreeMap<Option<&Digest>, Vec<&Digest>> = BTreeMap::new();
    for (digest, predecessor) in named {
        after.entry(predecessor.as_ref()).or_default().push(digest);
    }
    if let Some((predecessor, claims)) = after.iter().find(|(_, claims)| claims.len() > 1) {
        return Err(Why::Fork {
            predecessor: predecessor.cloned(),
            claims: claims.iter().map(|digest| (*digest).clone()).collect(),
        });
    }
    let begins = after
        .iter()
        .filter(|(predecessor, _)| predecessor.is_none_or(|digest| !named.contains_key(digest)));
    Ok(begins
        .map(|(_, first)| {
            std::iter::successors(Some(first[0]), |digest| {
                after.get(&Some(*digest)).map(|next| next[0])
            })
            .cloned()
            .collect()
        })
        .collect())
}

#[cfg(test)]
mod tests;
