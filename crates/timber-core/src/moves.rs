//! A channel's recorded moves, each told as every check of a move tells it,
//! whatever its body says of itself: signed by one that the channel's policy
//! at the landed head names for its kind, a person's through the channel's
//! counted approvers; made as its kind is; signed by a key that no pinned
//! domain holds for a person or revoked before a head held the move; and, a
//! person's, standing in the ledger
//! (each-apply-checks-the-whole-move-it-runs, offering-is-never-trusting,
//! who-signed-is-read-from-the-key). An apply, the channel's name in the
//! store, a move asked over a head, `verify` and `status` all ask it, so no
//! two of them count a move by rules of their own.

use std::cell::{Cell, OnceCell};

use timber_seams::{
    Asker, DeclaredChannel, Envelope, Promotion, Required, SeamResult, Seams, UnknownKey,
};

use crate::check::{self, Signed};
use crate::counted::{self, Counted};
use crate::{names, History, Landed};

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
            Some(self.at_head.revision()),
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
