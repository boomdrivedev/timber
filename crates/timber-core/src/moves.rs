//! A channel's recorded moves, each told as every check of a move tells it,
//! whatever its body says of itself: signed by one that the channel's policy
//! at the landed head names for its kind, a person's through the channel's
//! counted approvers; and made as its kind is, the policy's by a run on the
//! governed branch or by a key that the policy lists, and a person's in no
//! run (each-apply-checks-the-whole-move-it-runs,
//! offering-is-never-trusting). An apply, the channel's name in the
//! store, a move asked over a head, `verify` and `status` all ask it, and so
//! does a channel that is bound to another, of the moves of that one
//! ([`Counting`]), so no two of them count a move by rules of their own.

use std::cell::OnceCell;

use timber_seams::{
    Asker, Audience, ChannelId, DeclaredChannel, Digest, Envelope, Made, Promotion, Required,
    Revision, Seam, SeamError, SeamResult, Seams, Source, UnknownKey, Why,
};
use timber_verify::checking::Bound;

use crate::check;
use crate::counted::{self, Counted};
use crate::{policy_at, History, Landed, BOUND};

/// What a check of a channel's recorded moves reads: the landed head, the
/// channel as the policy there lists it and the policy for it; and the
/// channel's counted approvers, given or worked out at the first person's
/// move.
pub(crate) struct Moves<'a> {
    seams: &'a Seams,
    history: &'a History,
    at_head: &'a Landed,
    listed: &'a DeclaredChannel,
    required: &'a Required,
    given: Option<&'a Counted>,
    /// The signed policies serve as last read, for a check that moves
    /// nothing.
    as_last_read: bool,
    worked: OnceCell<Counted>,
}

impl<'a> Moves<'a> {
    pub(crate) fn of(
        seams: &'a Seams,
        history: &'a History,
        at_head: &'a Landed,
        listed: &'a DeclaredChannel,
        required: &'a Required,
    ) -> Moves<'a> {
        Moves {
            seams,
            history,
            at_head,
            listed,
            required,
            given: None,
            as_last_read: false,
            worked: OnceCell::new(),
        }
    }

    /// With `counted` the channel's counted approvers, worked out already.
    pub(crate) fn through(self, counted: Option<&'a Counted>) -> Moves<'a> {
        Moves {
            given: counted,
            ..self
        }
    }

    /// With the signed policies as last read, where `as_last_read`.
    pub(crate) fn last_read(self, as_last_read: bool) -> Moves<'a> {
        Moves {
            as_last_read,
            ..self
        }
    }

    /// The channel's counted approvers.
    pub(crate) fn approvers(&self) -> SeamResult<&Counted> {
        if let Some(counted) = self.given.or_else(|| self.worked.get()) {
            return Ok(counted);
        }
        let (channel, required) = (&self.listed.channel, self.required);
        let counted = if self.as_last_read {
            let signed = || counted::signed_policies(self.seams).map(|held| held.signed);
            counted::counted_from(
                self.seams,
                self.history,
                self.at_head,
                channel,
                required,
                &signed,
            )?
        } else {
            counted::counted(self.seams, self.history, self.at_head, channel, required)?
        };
        Ok(self.worked.get_or_init(|| counted))
    }

    /// Each key that the counted policy was read without, where a person's
    /// move had it worked out.
    pub(crate) fn unknown_keys(&self) -> Vec<UnknownKey> {
        self.worked
            .get()
            .map_or_else(Vec::new, |counted| counted.unknown_keys.clone())
    }

    /// `envelope`, a recorded move of the channel holding `promotion`, counts:
    /// told by its signature, `said` beside a refusal of it, and by the run
    /// that it was made in. Its asker's kind and what the signer seam told of
    /// its signature are the answer.
    pub(crate) fn told(
        &self,
        envelope: &Envelope,
        promotion: &Promotion,
        said: Option<String>,
    ) -> SeamResult<(Asker, Made)> {
        let (seams, listed, required) = (self.seams, self.listed, self.required);
        let (asker, made) = if promotion.asker == Some(Asker::Person) {
            let approvers = self.approvers()?;
            counted::signed(
                seams, approvers, listed, required, envelope, promotion, said,
            )?
        } else {
            check::signed(&seams.signers, listed, required, envelope, promotion, said)?
        };
        let promoters = required.promoted_by();
        let governed = (
            self.at_head.branch(),
            check::Reads::of(self.at_head.results()),
        );
        check::ran(&seams.signers, promoters, governed, asker, &made)?;
        Ok((asker, made))
    }
}

/// What a channel that another is bound to held, by its moves that count
/// alone, as a follower counts them
/// (a-channel-is-its-component-and-its-name,
/// a-follower-counts-a-followed-move-only-where-the-publishers-check-would).
#[derive(Clone, Copy)]
pub struct Counting<'a> {
    seams: &'a Seams,
    history: &'a History,
    at_head: &'a Landed,
    as_last_read: bool,
}

impl<'a> Counting<'a> {
    pub fn of(seams: &'a Seams, history: &'a History, at_head: &'a Landed) -> Counting<'a> {
        Counting {
            seams,
            history,
            at_head,
            as_last_read: false,
        }
    }

    /// With the signed policies as last read, for a check that moves
    /// nothing.
    pub(crate) fn last_read(self) -> Counting<'a> {
        Counting {
            as_last_read: true,
            ..self
        }
    }
}

impl Bound for Counting<'_> {
    /// One of the moves of `bound`'s chain to `index` counts, asked from the
    /// newest back. Where the chain names moves to it and none counts, the
    /// answer is what cannot be read, where one cannot be, and else a
    /// refusal naming the newest and why it does not count. A chain that the
    /// drive store holds none of held nothing.
    fn held(&self, bound: &ChannelId, index: &Digest) -> SeamResult<bool> {
        let claims = match self.seams.drive_store.chain(bound) {
            Ok(chain) => chain.claims,
            Err(SeamError::Absent(_)) => return Ok(false),
            Err(not) => return Err(not),
        };
        let moves: Vec<Option<(Promotion, Revision)>> = claims
            .iter()
            .map(|envelope| check::move_of(bound, envelope).ok())
            .collect();
        let to = |at: &usize| matches!(&moves[*at], Some((p, _)) if p.to.index == *index);
        let named: Vec<usize> = (0..moves.len()).rev().filter(to).collect();
        if named.is_empty() {
            return Ok(false);
        }
        let policy = self.seams.policy.as_ref();
        let component = bound.component_name();
        let listed = crate::landed::listed(policy, self.at_head, &bound.name, &component)?;
        let of = Audience::Channel(bound.clone());
        let required = policy_at(policy, self.at_head, &of)?;
        let moved = Moves::of(self.seams, self.history, self.at_head, &listed, &required)
            .last_read(self.as_last_read);
        let (mut refused, mut unread) = (None, None);
        for at in named {
            let Some((promotion, _)) = &moves[at] else {
                continue;
            };
            let before = at.checked_sub(1).and_then(|before| moves[before].as_ref());
            let counts = moved
                .told(&claims[at], promotion, None)
                .and_then(|_| check::moves_from(bound, before.map(|(p, _)| p), promotion))
                .and_then(|()| check::held_by(self, &listed, index));
            match counts {
                Ok(()) => return Ok(true),
                Err(not @ SeamError::Refused(_)) => {
                    refused.get_or_insert((claims[at].digest(), &promotion.to.version, not));
                }
                Err(not) => {
                    unread.get_or_insert(not);
                }
            }
        }
        if let Some(not) = unread {
            return Err(not);
        }
        Err(refused.map_or_else(
            || {
                SeamError::absent(
                    &Source::new(Seam::DriveStore, BOUND),
                    format!("a move of {bound} to {index}"),
                )
            },
            |(claim, version, not)| {
                SeamError::refused(
                    &Source::new(Seam::DriveStore, BOUND),
                    Why::Said,
                    Some(format!(
                        "the move {claim} of {bound} to {version} does not count, so {bound} \
                         held no {version}: {not}"
                    )),
                )
            },
        ))
    }
}
