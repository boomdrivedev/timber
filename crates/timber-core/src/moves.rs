//! A channel's recorded moves, each told as every check of a move tells it,
//! whatever its body says of itself: signed by one that the channel's policy
//! at the landed head names for its kind, a person's through the channel's
//! counted approvers; made as its kind is, the policy's by a run on the
//! governed branch or by a key that the policy lists, and a person's in no
//! run; signed by a key that no pinned domain holds for a person or revoked
//! before a head held the move; and, a person's, standing in the ledger
//! (each-apply-checks-the-whole-move-it-runs, offering-is-never-trusting,
//! who-signed-is-read-from-the-key). An apply, the channel's name in the
//! store, a move asked over a head, `verify` and `status` all ask it, and so
//! does a channel that is bound to another, of the moves of that one
//! ([`Counting`]), so no two of them count a move by rules of their own.

use std::cell::{Cell, OnceCell};

use timber_seams::{
    Asker, Audience, ChannelId, ClaimKind, DeclaredChannel, Digest, Envelope, NamedSigner,
    Promotion, Required, Revision, Seam, SeamError, SeamResult, Seams, SignerId, Source,
    UnknownKey, Version, Why,
};
use timber_verify::checking::Bound;
use timber_verify::landed::as_of;
use timber_verify::profiles::signer::workflow::means_workflow;
use timber_verify::trust::KEY;
use timber_verify::written::{key, list, text};

use crate::check::{self, Signed};
use crate::counted::{self, Counted};
use crate::{names, policy_at, History, Landed, BOUND};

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
    /// The repository that each move is read for.
    own: names::Own<'a>,
    /// Given where the moves are a chain that the drive's store does not hold
    /// yet, told oldest first: whether one that has the names was passed
    /// ([`names::Attached`]).
    attached: Option<Cell<bool>>,
    /// Where the policy pins the domains that a key is held to: the landed
    /// head, whatever revision the channel's policy is read at.
    pinned_at: &'a Revision,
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
            own: names::own(seams),
            attached: None,
            pinned_at: at_head.revision(),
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

    /// Of a chain attached in the version's store, which the drive's store
    /// does not hold, each told oldest first.
    pub(crate) fn attached(self) -> Moves<'a> {
        Moves {
            attached: Some(Cell::new(false)),
            ..self
        }
    }

    /// `envelope`, a move that its signer made, is one of this repository and
    /// of the channel's component, or one from before the names; refused
    /// naming what it names and what it was read for otherwise, `said` beside
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    fn of_this_repository(&self, envelope: &Envelope, said: Option<String>) -> SeamResult<()> {
        let attached = self
            .attached
            .as_ref()
            .map(|named| names::Attached::at(&self.own, named, envelope));
        let read_for = names::ReadFor {
            repository: match &attached {
                Some(attached) => attached,
                None => &self.own,
            },
            component: Some(&self.listed.channel.component_name()),
            version: None,
        };
        names::held(envelope, &read_for).map_err(|not| names::beside(not, said))
    }

    /// With the domains that the policy pins at `revision`, the landed head,
    /// where the channel's policy is read at an earlier one.
    pub(crate) fn pinned_at(self, revision: &'a Revision) -> Moves<'a> {
        Moves {
            pinned_at: revision,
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

    /// `envelope`, a recorded move of the channel holding `promotion`, told:
    /// by its signature, `said` beside a refusal of it, by the repository and
    /// the component that it names, by the run that it was made in, and by its
    /// key.
    pub(crate) fn told(
        &self,
        envelope: &Envelope,
        promotion: &Promotion,
        said: Option<String>,
    ) -> SeamResult<Signed> {
        let (seams, listed, required) = (self.seams, self.listed, self.required);
        let of_another = said.clone();
        let signed = if promotion.asker == Some(Asker::Person) {
            let approvers = self.approvers()?;
            counted::signed(
                seams, approvers, listed, required, envelope, promotion, said,
            )?
        } else {
            check::signed(seams, listed, required, envelope, promotion, said)?
        };
        self.of_this_repository(envelope, of_another)?;
        let promoters = required.promoted_by();
        let governed = (
            self.at_head.branch(),
            check::Reads::of(self.at_head.results()),
        );
        check::ran(
            &seams.signers,
            promoters,
            governed,
            signed.asker,
            &signed.made,
        )?;
        check::by_a_standing_key(
            seams,
            Some(self.pinned_at),
            promoters,
            envelope,
            &signed,
            check::MadeAt::Earlier,
        )?;
        Ok(signed)
    }

    /// The move counts where a chain is read back: a person's for good or
    /// while it waits.
    pub(crate) fn counts(&self, envelope: &Envelope, promotion: &Promotion) -> SeamResult<Signed> {
        let signed = self.told(envelope, promotion, None)?;
        signed.counts()?;
        Ok(signed)
    }

    /// The move counts at a gate: a person's only once it counts for good,
    /// and the signed policy that brought its signer too
    /// (a-release-moves-only-on-a-yes-that-counts-for-good).
    pub(crate) fn for_good(
        &self,
        envelope: &Envelope,
        promotion: &Promotion,
    ) -> SeamResult<Signed> {
        let signed = self.told(envelope, promotion, None)?;
        if signed.stands.is_some() {
            self.approvers()?.for_good(&signed)?;
        }
        Ok(signed)
    }
}

/// What a channel that another is bound to held, by its moves that count
/// alone: each by its signer, its run, its key and the version that it moved
/// from, and a person's only once it counts for good, since what it opens is
/// a gate ([`Moves::for_good`]). It asks no build record and no required claim of the version, since the move
/// of the channel that is bound asks its own claims. A follower asks more: it
/// holds each move of the bound channel to the whole check of a move
/// ([`check::head`]).
///
/// A new move reads the bound channel's policy at the landed head, so a
/// signer that the head drops counts for none. A recorded head reads it at
/// the revision that this head names ([`Counting::read_at`]), as its maker's
/// check did, so a change of the bound channel's promoters stops no apply of
/// what the channel holds
/// (a-channel-is-its-component-and-its-name,
/// each-check-of-a-move-works-out-the-acceptance,
/// each-apply-checks-the-whole-move-it-runs).
#[derive(Clone, Copy)]
pub struct Counting<'a> {
    seams: &'a Seams,
    history: &'a History,
    at_head: &'a Landed,
    /// Where the bound channel's policy is read for a recorded head; the
    /// landed head for a new move.
    recorded_at: Option<&'a Landed>,
    as_last_read: bool,
}

impl<'a> Counting<'a> {
    pub fn of(seams: &'a Seams, history: &'a History, at_head: &'a Landed) -> Counting<'a> {
        Counting {
            seams,
            history,
            at_head,
            recorded_at: None,
            as_last_read: false,
        }
    }

    /// For a recorded head that names the policy at `named`, as landed
    /// ([`check::policy_of_move`]).
    pub fn read_at(self, named: &'a Landed) -> Counting<'a> {
        Counting {
            recorded_at: Some(named),
            ..self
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

    /// Beside the refusal of a new move: what lists again the signer of
    /// `envelope`, a move of `bound` to `index` holding `promotion` and
    /// naming `revision`, where the move counted by the policy that it names
    /// and the head has dropped its signer; none otherwise, and none where
    /// that cannot be read, since the refusal stands without it.
    fn listed_again(
        &self,
        bound: &ChannelId,
        index: &Digest,
        envelope: &Envelope,
        (promotion, revision): (&Promotion, &Revision),
    ) -> Option<String> {
        if self.recorded_at.is_some() || self.as_last_read {
            return None;
        }
        let (seams, at_head) = (self.seams, self.at_head);
        let named = &promotion.policy.revision;
        let there = check::policy_of_move(seams, self.history, at_head, named, revision).ok()?;
        if there.revision() == at_head.revision() {
            return None;
        }
        let counted = Counting::of(seams, self.history, at_head).read_at(&there);
        if !counted.held(bound, index).ok()? {
            return None;
        }
        let signer = &envelope.sole()?.signer;
        dropped(
            seams,
            (at_head, &there),
            signer,
            bound,
            &promotion.to.version,
        )
    }
}

/// The words that name `signer`, one that the policy at `there` lets claim a
/// promotion and the policy at the landed head counts for no move of
/// `channel`, and the lines that list it again, so the channel can go back to
/// `version`; none where the policy at `there` lists it for none, and none
/// where either cannot be read
/// (each-check-of-a-move-works-out-the-acceptance).
pub(crate) fn dropped(
    seams: &Seams,
    (at_head, there): (&Landed, &Landed),
    signer: &SignerId,
    channel: &ChannelId,
    version: &Version,
) -> Option<String> {
    let head = at_head.revision();
    let entry = |listings: Vec<NamedSigner>| listings.into_iter().find(|l| l.id == *signer);
    let promotes = |l: &NamedSigner| l.kinds.contains(&ClaimKind::Promotion);
    let older = as_of(seams.policy.as_ref(), head, there.revision());
    let was = entry(older.signers(there.revision()).ok()?).filter(promotes)?;
    let now = entry(seams.policy.signers(head).ok()?);
    if now.is_some_and(|now| now.verified_by == was.verified_by && promotes(&now)) {
        return Some(format!(
            "the policy at {head} lists {signer} and names it no promoter of {channel}. To go \
             back to {version}, name {signer} again in the `require` of {channel}"
        ));
    }
    Some(format!(
        "the policy at {head} does not list {signer} as the one at {} does. To go back to \
         {version}, where you still trust {signer}, list it again under {}",
        there.revision(),
        line(&was),
    ))
}

/// The table and the lines of a policy file that list `was`: a person by
/// `key`, under the root that pins their domain, and any other signer by the
/// key of its form.
fn line(was: &NamedSigner) -> String {
    let form = match &was.root {
        Some(_) => KEY,
        None if means_workflow(&was.verified_by) => "workflow",
        None if was.verified_by.starts_with("arn:") => "kms",
        None => "ssh",
    };
    format!(
        "[signers.{}]: {form} = {}, kinds = {}",
        key(was.id.as_str()),
        text(&was.verified_by),
        list(was.kinds.iter().map(|kind| kind.name())),
    )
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
        let read_at = self.recorded_at.unwrap_or(self.at_head);
        let policy = as_of(
            self.seams.policy.as_ref(),
            self.at_head.revision(),
            read_at.revision(),
        );
        let component = bound.component_name();
        let listed = crate::landed::listed(policy.as_ref(), read_at, &bound.name, &component)?;
        let of = Audience::Channel(bound.clone());
        let required = policy_at(policy.as_ref(), read_at, &of)?;
        let moved = Moves::of(self.seams, self.history, read_at, &listed, &required)
            .last_read(self.as_last_read)
            .pinned_at(self.at_head.revision());
        let (mut refused, mut unread) = (None, None);
        for at in named {
            let Some((promotion, revision)) = &moves[at] else {
                continue;
            };
            let before = at.checked_sub(1).and_then(|before| moves[before].as_ref());
            let counts = moved
                .for_good(&claims[at], promotion)
                .and_then(|_| check::moves_from(bound, before.map(|(p, _)| p), promotion))
                .and_then(|()| check::held_by(self, &listed, index));
            match counts {
                Ok(()) => return Ok(true),
                Err(not @ SeamError::Refused(_)) => {
                    refused.get_or_insert((&claims[at], (promotion, revision), not));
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
            |(envelope, named, not)| {
                let (claim, version) = (envelope.digest(), &named.0.to.version);
                let mut said = format!(
                    "the move {claim} of {bound} to {version} does not count, so {bound} held no \
                     {version}: {not}"
                );
                if let Some(again) = self.listed_again(bound, index, envelope, named) {
                    said = format!("{said}; {again}");
                }
                SeamError::refused(&Source::new(Seam::DriveStore, BOUND), Why::Said, Some(said))
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::Root;

    use super::*;

    fn signer(id: &str, verified_by: &str, root: Option<Root>) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: verified_by.into(),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
            root,
            installations: None,
            machines: None,
        }
    }

    /// Each signer that a refusal says to list again is written as the
    /// policy reads it: a person by `key`, and never by `passkey`, which no
    /// signer's table takes.
    #[test]
    fn a_signer_to_list_again_is_written_in_the_form_the_policy_reads() {
        let acme = Root {
            name: "acme".into(),
            domain: Digest::of(b"acme's first entry"),
        };
        let person = format!("{}@acme", Digest::of(b"alice's first key"));
        let workflow = "https://github.com/acme/app/.github/workflows/timber.yml@refs/heads/main";
        let kms = "arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";
        for (was, form) in [
            (signer("alice", &person, Some(acme)), "key"),
            (signer("main", workflow, None), "workflow"),
            (signer("vault", kms, None), "kms"),
            (signer("studio", "ssh-ed25519 AAAA", None), "ssh"),
        ] {
            assert_eq!(
                line(&was),
                format!(
                    "[signers.{}]: {form} = \"{}\", kinds = [\"promotion\"]",
                    was.id, was.verified_by
                )
            );
        }
    }
}
