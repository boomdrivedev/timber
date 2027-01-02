//! A version found and read for a check of a move, from the repository's
//! history, the drive store and the version's store: by its name resolved
//! first or by the index a chain or reports moved to, its tag's revision
//! landed, and the store its record names
//! (every-act-resolves-a-name-to-a-digest-first,
//! a-published-version-stays-where-it-was-published,
//! publish-refuses-a-revision-that-has-not-landed).
//!
//! The judgment itself is timber-verify's ([`timber_verify::check`]), which
//! a follower's check runs over signed records too, and the core names it
//! where it always has, so the policy's move, a person's move and each
//! apply call it here
//! (a-channel-move-is-signed-by-whoever-makes-it,
//! a-follower-counts-a-followed-move-only-where-the-publishers-check-would).

use std::cell::OnceCell;

use timber_seams::domain::KeyLine;
use timber_seams::keys::{Holder, Standing};
use timber_seams::{
    ActRefused, Asker, Branch, Chain, ChannelId, Check, Component, ComponentName, DeclaredChannel,
    Digest, DriveStore, Envelope, Held, HeldReports, IndexMeta, InstallationName, Made, Manifest,
    Moved, NamedSigner, Promotion, Read, Required, Revision, Satisfied, Seam, SeamError,
    SeamResult, Seams, SignedAs, SignerId, Source, Verdicts, Version, Why,
};
use timber_verify::checking::{Bound, Chains, Checking, HeldBefore, Versions, Withdrawal};
use timber_verify::landed::as_of;

use crate::moves::{up_to, Counting};
use crate::names;
use crate::release::{newest_elsewhere, MOVE};
use crate::standing::{placed as place_of, stands, OwnTrees, Stands};
use crate::stored::{self, Stored};
use crate::{landed, History, Landed, BOUND, LOCAL};

pub use timber_verify::check::*;

/// A move told by its signature ([`signed`]): its asker's kind, what the
/// signer seam told of the signature, and, for a person's move, how it
/// stands; none for the policy's move, which asks no ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signed {
    pub asker: Asker,
    pub made: Made,
    pub stands: Option<Stands>,
}

impl Signed {
    /// The move counts where it is recorded or read back in a chain: the
    /// policy's as told, and a person's for good or while it waits
    /// ([`Stands::counts`]).
    pub fn counts(&self) -> SeamResult<()> {
        self.stands.as_ref().map_or(Ok(()), Stands::counts)
    }
}

/// `envelope`, a move of `channel` holding `promotion`, told by its
/// signature as every check of a move tells it
/// ([`timber_verify::check::signed`]). How a person's move stands is asked
/// of the ledger that the member's root pins ([`stands`]) and answered
/// beside, for each caller to count: one that records or reads back by
/// [`Signed::counts`], and a gate only for good
/// (a-release-moves-only-on-a-yes-that-counts-for-good). The policy's move
/// asks no ledger.
pub fn signed(
    seams: &Seams,
    channel: &DeclaredChannel,
    required: &Required,
    envelope: &Envelope,
    promotion: &Promotion,
    said: Option<String>,
) -> SeamResult<Signed> {
    let (asker, made) =
        timber_verify::check::signed(&seams.signers, channel, required, envelope, promotion, said)?;
    let stands = match asker {
        Asker::Person => {
            let cause = promotion.cause.as_ref();
            let signers = signers_for(channel, required, &made.signer, asker, cause)?;
            Some(stands(seams, signers, &made, &envelope.digest())?)
        }
        Asker::Ci => None,
    };
    Ok(Signed {
        asker,
        made,
        stands,
    })
}

/// `made`, the signature of a move that is being made, is one of a signer
/// whose listing has not ended: a lapsed signer's older signatures count,
/// and it makes no new one (a-lapsed-signers-signature-is-made-and-expired).
pub fn not_lapsed(made: &Made) -> SeamResult<()> {
    if !made.expired {
        return Ok(());
    }
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Said,
        Some(format!(
            "the listing [signers.{}] has ended, and an ended listing signs no new move; what \
             it signed before counts still",
            made.signer
        )),
    ))
}

/// When the move that a check judges was made: now, by the act that checks
/// it, or earlier, as each move that a chain holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MadeAt {
    Now,
    Earlier,
}

/// The policy's move in `envelope`, told as `signed` through `listings`,
/// was signed by a key that still stands and is no person's. The policy
/// says whom a channel trusts, and the ledger whether that key still
/// stands, for an SSH key and a key in KMS alike:
///
/// - a key that a trust domain pinned at `policy_at` holds for an owner or a
///   member is refused naming the signer, its key and the person
///   (who-signed-is-read-from-the-key);
/// - a key that such a domain holds as revoked signs no new move, refused
///   [`Why::KeyRevoked`], and an earlier one counts only where a head of the
///   store's own tree holds it before the revocation;
/// - a key that no pinned domain holds counts by the policy alone. So does
///   one on a host that holds no ledger of the domain, as in a CI job, and
///   the act's answer says there that a revocation can't be seen. A ledger
///   that the host holds and can't read is unreadable.
///
/// A person's move, and one by a signer that no key lists, asks no ledger.
pub fn by_a_standing_key(
    seams: &Seams,
    policy_at: Option<&Revision>,
    listings: &[NamedSigner],
    envelope: &Envelope,
    signed: &Signed,
    made_at: MadeAt,
) -> SeamResult<()> {
    let signer = &signed.made.signer;
    if signed.asker != Asker::Ci || !by_key(&seams.signers, listings, signer) {
        return Ok(());
    }
    let refused = |why, said| SeamError::refused(&Source::new(Seam::Policy, BOUND), why, said);
    let pinned = match policy_at {
        Some(revision) => seams.policy.domains(revision)?,
        None => Vec::new(),
    };
    if pinned.is_empty() {
        return Ok(());
    }
    let keys = signing_keys(seams, listings, envelope, signer)?;
    for pinned in pinned {
        if let Some(why) = seams.keys.unheld(&pinned.domain)? {
            seams.heads.unseen(format!(
                "a revocation of the key that [signers.{signer}] lists can't be seen on this \
                 host, which holds no ledger of the domain {} of the root {}: {why}",
                pinned.domain, pinned.root,
            ));
            continue;
        }
        for key in &keys {
            let Holder::Held {
                principal,
                kind,
                revoked,
                ..
            } = seams.keys.holder(&pinned.domain, key)?
            else {
                continue;
            };
            let fingerprint = crate::domain::fingerprint(key);
            if kind.is_person() {
                return Err(refused(
                    Why::Said,
                    Some(format!(
                        "[signers.{signer}] lists the key {fingerprint} as a computer's, and the \
                         domain of the root {} holds it for the {kind} {principal}: a person's \
                         key signs no move of the policy, so list another key",
                        pinned.root,
                    )),
                ));
            }
            let Some(entry) = revoked else { continue };
            if made_at == MadeAt::Earlier {
                let act = envelope.digest();
                let (place, _) = place_of(seams.drive_store.as_ref(), &act)?;
                let trees = OwnTrees::of(seams.drive_store.as_ref());
                let standing = seams.keys.standing(
                    &pinned.domain,
                    key,
                    &principal,
                    place.as_ref(),
                    &|heads| trees.own(heads),
                )?;
                // A head that holds the move before the key's registration
                // is before its revocation too, and the policy alone trusted
                // the key then.
                if matches!(standing, Standing::ForGood { .. } | Standing::NeverHeld) {
                    continue;
                }
            }
            return Err(refused(
                Why::KeyRevoked {
                    signer: signer.clone(),
                    key: fingerprint,
                    entry,
                },
                None,
            ));
        }
    }
    Ok(())
}

/// The key that `signer`, which `listings` list by a key, signed `envelope`
/// with, as a ledger holds it: the line that the signature gives, or, for a
/// key service's, whose signature gives none, the public half of each
/// listing of `signer` that tells it. Unreadable where no bound profile
/// answers one, since a revocation would go unseen.
fn signing_keys(
    seams: &Seams,
    listings: &[NamedSigner],
    envelope: &Envelope,
    signer: &SignerId,
) -> SeamResult<Vec<KeyLine>> {
    let mut profiles = seams.signers.iter();
    if let Some(line) = profiles.find_map(|p| p.listing_of(envelope, SignedAs::Claim)) {
        return Ok(vec![KeyLine::new(line)]);
    }
    let own: Vec<&NamedSigner> = listings.iter().filter(|l| l.id == *signer).collect();
    let mut keys = Vec::new();
    for profile in &seams.signers {
        for listing in &own {
            let tells = || {
                let alone = std::slice::from_ref(*listing);
                profile.verify(envelope, alone, SignedAs::Claim).is_ok()
            };
            if profile.lists_a_key(listing) && (own.len() == 1 || tells()) {
                keys.extend(profile.public_half(listing)?);
            }
        }
    }
    if keys.is_empty() {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Signer, BOUND),
            format!("the public half of the key that [signers.{signer}] lists"),
            None,
        ));
    }
    Ok(keys)
}

/// What a check judges: a version by its name, resolved in the store
/// before anything of it is read
/// (every-act-resolves-a-name-to-a-digest-first), or the index a chain's
/// head or the installations' reports moved to, read with no name
/// resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    Named(Version),
    At(Moved),
}

/// What a check is asked: the branch and its landed head the channel's
/// policy is read at, the component, the version or index judged, what a
/// move counted already, its claims and the revision of the policy they
/// satisfied, each counting though its signer has since expired and
/// through that signer's entry there
/// (a-lapsed-signers-signature-is-made-and-expired,
/// each-check-of-a-move-works-out-the-acceptance): the head's
/// promotion's, at an apply, and none at a move; `at`, the moment it
/// judges a test and a soak as of, in seconds since the Unix epoch: the
/// act's moment for the policy's move and a person's ask, and the moment
/// the head's promotion names at an apply and at a person's move
/// recorded; and `acted`, whether the policy's move asks, which reads an
/// installation's reports from the drive store's source alone
/// (nothing-acts-on-a-chain-read-as-last-read).
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    pub branch: &'a Branch,
    pub at_head: &'a Landed,
    pub component: &'a Component,
    pub subject: &'a Subject,
    pub counted: Option<&'a Satisfied>,
    pub at: u64,
    pub acted: bool,
}

/// The drive store as a check of a move reads it, never written.
#[derive(Clone, Copy)]
pub struct Chained<'a>(pub &'a dyn DriveStore);

impl Chains for Chained<'_> {
    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        self.0.chain(channel)
    }

    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        self.0.reports(installation, component)
    }

    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        self.0.refusals()
    }

    fn read(&self) -> SeamResult<Read> {
        self.0.read()
    }
}

/// The index at `digest`, read in the store of `stored`: where the store a
/// record names answers it absent, refused [`Why::Unserved`] naming that
/// store and the index, since the store no longer serves the version its
/// record names (a-published-version-stays-where-it-was-published); the
/// bound store's own answer otherwise.
pub fn served(stored: &Stored<'_>, digest: &Digest) -> SeamResult<Held> {
    match stored.store().read(digest) {
        Err(SeamError::Absent(_)) if stored.recorded() => Err(SeamError::refused(
            &stored.name,
            Why::Unserved {
                store: stored.name.profile.clone(),
                index: digest.clone(),
            },
            None,
        )),
        read => read,
    }
}

/// What a check of a move of the version `asked` names is given: the
/// version, found the first time it is asked for and read in the store its
/// record names, and the drive store, the policy and the signers of
/// `seams`.
pub struct Gathered<'a> {
    seams: &'a Seams,
    history: &'a History,
    asked: Asked<'a>,
    chains: Chained<'a>,
    /// The repository that each claim is read for.
    own: names::Own<'a>,
    located: OnceCell<Located<'a>>,
}

impl<'a> Gathered<'a> {
    pub fn of(seams: &'a Seams, history: &'a History, asked: &Asked<'a>) -> Gathered<'a> {
        Gathered {
            seams,
            history,
            asked: *asked,
            chains: Chained(seams.drive_store.as_ref()),
            own: names::own(seams),
            located: OnceCell::new(),
        }
    }

    /// The view the judgment reads.
    pub fn checking(&self) -> Checking<'_> {
        Checking {
            versions: self,
            chains: &self.chains,
            repository: &self.own,
            bound: self,
            policy: self.seams.policy.as_ref(),
            signers: &self.seams.signers,
        }
    }

    /// The version located ([`locate`]), once.
    pub fn located(&self) -> SeamResult<&Located<'a>> {
        if let Some(located) = self.located.get() {
            return Ok(located);
        }
        let located = locate(self.seams, self.history, &self.asked)?;
        Ok(self.located.get_or_init(|| located))
    }

    /// Where the version was found, as the judgment asks it.
    pub fn found(&self) -> SeamResult<Found> {
        let located = self.located()?;
        Ok(Found {
            revision: located.landed.revision().clone(),
            results: located.landed.results(self.seams.landing.as_ref())?,
            store: located.stored.name.clone(),
        })
    }

    /// The judging revision of the version's landing, as the landing named
    /// it when the version was found, asked of it once.
    pub fn judging(&self) -> SeamResult<landed::Judging> {
        Ok(self.located()?.landed.judging())
    }

    /// The version read for judging ([`Judging::read`]).
    pub fn read(&self) -> SeamResult<Judging> {
        let located = self.located()?;
        Judging::read(
            &self.checking(),
            Reading {
                at_head: self.asked.at_head,
                component: &self.asked.component.name,
                version: &located.version,
                index: &located.stored.index,
                found: self.found()?,
                counted: self.asked.counted,
                at: self.asked.at,
                acted: self.asked.acted,
            },
        )
    }
}

impl Gathered<'_> {
    /// What `ask` answers of a channel's moves ([`Counting`]), the channel's
    /// policy read at the landed head for a new move, and for a recorded head,
    /// whose claims are given as counted, at the revision that the head names
    /// (each-check-of-a-move-works-out-the-acceptance).
    fn counting<T>(&self, ask: impl FnOnce(Counting<'_>) -> SeamResult<T>) -> SeamResult<T> {
        let at_head = self.asked.at_head;
        let counting = Counting::of(self.seams, self.history, at_head);
        let named = self.asked.counted.map(|satisfied| &satisfied.revision);
        let landed = match named {
            Some(named) if named != at_head.revision() => self.landed(named)?,
            _ => None,
        };
        match &landed {
            Some(landed) => ask(counting.read_at(landed)),
            None => ask(counting),
        }
    }

    /// The oldest move of `chain` that brought `channel` to `index` and
    /// counts ([`Counting::held_in`]), `chain` being the moves before the one
    /// judged.
    pub(crate) fn held_in(
        &self,
        chain: &[Envelope],
        channel: &ChannelId,
        index: &Digest,
    ) -> SeamResult<Option<HeldBefore>> {
        let names = |envelope: &Envelope| {
            move_of(channel, envelope).is_ok_and(|(moved, _)| moved.to.index == *index)
        };
        if !chain.iter().any(names) {
            return Ok(None);
        }
        self.counting(|counting| counting.held_in(channel, chain, index))
    }
}

impl Bound for Gathered<'_> {
    fn held(&self, bound: &ChannelId, index: &Digest) -> SeamResult<bool> {
        self.counting(|counting| counting.held(bound, index))
    }

    fn held_before(
        &self,
        channel: &ChannelId,
        index: &Digest,
        last: &Digest,
    ) -> SeamResult<Option<HeldBefore>> {
        let chain = up_to(self.seams.drive_store.as_ref(), channel, last)?;
        self.held_in(&chain, channel, index)
    }
}

impl Versions for Gathered<'_> {
    fn index(&self, digest: &Digest) -> SeamResult<IndexMeta> {
        match served(&self.located()?.stored, digest)? {
            Held::Manifest(Manifest::Index(meta)) => Ok(meta),
            _ => Err(SeamError::unreadable(
                &Source::new(Seam::Store, BOUND),
                format!("{digest} as an index"),
                Some(format!("{digest} holds no index")),
            )),
        }
    }

    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.located()?.stored.store().claims_of(digest)
    }

    fn judging(&self) -> SeamResult<Option<landed::Judging>> {
        Gathered::judging(self).map(Some)
    }

    fn landed(&self, revision: &Revision) -> SeamResult<Option<Landed>> {
        let landing = self.located()?.landed.revision();
        policy_of_move(
            self.seams,
            self.history,
            self.asked.at_head,
            revision,
            landing,
        )
        .map(Some)
    }

    /// By the default branch's policy alone, since a branch's own withdraws
    /// none. A recorded move of another branch's channel names that branch's
    /// policy, which does not show what the default branch's withdrew then, so
    /// such a version is held back where the move is made, and a channel at it
    /// stays there
    /// (a-withdrawn-version-stays-published-and-no-channel-moves-to-it).
    fn withdrawn(
        &self,
        component: &ComponentName,
        version: &Version,
        named: Option<&Revision>,
    ) -> SeamResult<Option<Withdrawal>> {
        let (landing, at_head) = (self.seams.landing.as_ref(), self.asked.at_head);
        let of = (component, version);
        let listed = |head: &Revision, at: &Revision| {
            let policy = as_of(self.seams.policy.as_ref(), head, at);
            Withdrawal::at(policy.as_ref(), at, of)
        };
        let Some(named) = named else {
            let default = landing.default_branch()?;
            if default == *self.asked.branch {
                return listed(at_head.revision(), at_head.revision());
            }
            let newest = newest_elsewhere(landing, &default, &MOVE, true)?;
            return listed(newest.revision(), newest.revision());
        };
        if named != at_head.revision() {
            self.landed(named)?;
        }
        let withdrawal = listed(at_head.revision(), named)?;
        if withdrawal.is_some() && landing.default_branch()? != *self.asked.branch {
            return Ok(None);
        }
        Ok(withdrawal)
    }

    /// The landing's own answer, with how it read the results, so an act
    /// refuses what a copy as last fetched does not prove
    /// ([`timber_verify::checks::Checks::acted_on`]).
    fn checks_at(&self, revision: &Revision, _checks: &[Check]) -> SeamResult<Verdicts> {
        self.seams.landing.checks_at(revision)
    }
}

/// `named`, the revision whose policy a move names, as landed: `landing`, the
/// one its version is of, or a later commit on the first-parent line of
/// `at_head`, the branch's head as this clone holds it; refused
/// [`Why::MovePolicy`] naming both otherwise. Where the clone does not hold
/// `named`, or its branch has not reached it, what the clone holds cannot place
/// it, and the refusal is [`Why::CloneBehind`] with what brings the clone up to
/// date. A move is made at the head of its day, which is never older than
/// the landing of the version that it moves to, so the policy that it is told
/// by is never one from before the version
/// (the-policy-is-read-from-a-landed-revision).
pub(crate) fn policy_of_move(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    named: &Revision,
    landing: &Revision,
) -> SeamResult<Landed> {
    let (head, branch) = (at_head.revision(), at_head.branch());
    let landed = match Landed::check(seams.landing.as_ref(), branch, named) {
        Ok(landed) if named == landing || named == head => return Ok(landed),
        Err(not) if !matches!(not, SeamError::Refused(_)) => return Err(not),
        landed => landed,
    };
    let ahead = match history.reaches(named, head) {
        // A commit past the head that never landed is refused as such.
        Ok(ahead) => ahead && landed.is_ok(),
        Err(SeamError::Absent(_)) => true,
        Err(not) => return Err(not),
    };
    let source = Source::new(Seam::Policy, BOUND);
    if ahead {
        let why = Why::CloneBehind {
            named: named.clone(),
            branch: branch.clone(),
            remote: history.remote(branch)?,
        };
        // The landing's own no, where it gave one, since a commit that no
        // clone holds may be one that never landed.
        let said = landed.err().map(|not| not.to_string());
        return Err(SeamError::refused(&source, why, said));
    }
    let landed = landed?;
    if history.line_after(head, landing)?.contains(named) {
        return Ok(landed);
    }
    let why = Why::MovePolicy {
        named: named.clone(),
        landing: landing.clone(),
    };
    Err(SeamError::refused(&source, why, None))
}

/// What `asked` names judged for a move of a channel, under the policy for
/// it, in this
/// order: the version's name resolved where it is named, its tag's
/// revision landed, the claims each version requires read at its judging
/// revision (each-check-of-a-move-works-out-the-acceptance), the index and every claim of it read, and only then counted, so
/// nothing of the version is read before its name resolves and nothing
/// is written ([`Gathered::read`], [`Judging::judge`]).
pub fn judge(
    seams: &Seams,
    history: &History,
    asked: &Asked<'_>,
    channel: (&ChannelId, &Required),
) -> SeamResult<(Judging, Count)> {
    let gathered = Gathered::of(seams, history, asked);
    let judging = gathered.read()?;
    let count = judging.judge(&gathered.checking(), channel)?;
    Ok((judging, count))
}

/// A version found for a move: its index and the store it is read in, as
/// its record names them ([`stored`]), its version, and its tag's revision,
/// landed, with the judging revision its landing names.
pub struct Located<'a> {
    pub stored: Stored<'a>,
    pub version: Version,
    pub landed: Landed,
}

/// What `asked` names found, reading nothing of the version itself: its
/// index and store taken from its record, by its version where it is
/// named and by its index otherwise, and where no record names it, its
/// name resolved in the bound store, absent naming its tag where the
/// store holds none, or the index as given
/// (every-act-resolves-a-name-to-a-digest-first,
/// a-published-version-stays-where-it-was-published); then its tag's
/// revision found from the head and landed on the branch, refused naming
/// both otherwise (publish-refuses-a-revision-that-has-not-landed).
pub fn locate<'a>(
    seams: &'a Seams,
    history: &History,
    asked: &Asked<'_>,
) -> SeamResult<Located<'a>> {
    let Asked {
        branch,
        at_head,
        component,
        subject,
        ..
    } = *asked;
    let version = match subject {
        Subject::Named(version) | Subject::At(Moved { version, .. }) => version,
    };
    let tag = format!("{}{}", component.prefix, version);
    let stored = match subject {
        Subject::Named(version) => stored::of_version(seams, component, version)?,
        Subject::At(moved) => stored::of_index(seams, &component.name, &moved.index)?,
    };
    let head = at_head.revision();
    let revision = history
        .tagged(at_head, &component.prefix, &tag)?
        .ok_or_else(|| {
            SeamError::absent(
                &Source::history(LOCAL),
                format!("tag {tag} reached from {head}"),
            )
        })?;
    let landed = Landed::check(seams.landing.as_ref(), branch, &revision)?;
    Ok(Located {
        stored,
        version: version.clone(),
        landed,
    })
}
