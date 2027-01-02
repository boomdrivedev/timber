//! What a check of a move is given: a version's index and claims, the
//! channels' chains and an installation's reports and refusals, the policy
//! seam, and the signers it tells each claim by. timber's own checks give
//! a version's store and the drive store, and a follower gives the signed
//! records it was handed, so the two run the one judgment
//! (a-follower-counts-a-followed-move-only-where-the-publishers-check-would).
//! Each read is asked call by call, as the judgment reaches it.

use serde::Serialize;
use timber_seams::{
    ActRefused, Chain, ChannelId, Check, ComponentName, Digest, Envelope, HeldReports, IndexMeta,
    InstallationName, Policy, Read, Revision, SeamResult, Signer, Verdicts, Version,
};

use crate::landed::{Judging, Landed};

/// A version's index and the claims attached to a digest of it, read and
/// never written.
pub trait Versions {
    /// The index at `digest`; unreadable where what is there is none.
    fn index(&self, digest: &Digest) -> SeamResult<IndexMeta>;
    /// Each attestation attached to `digest`, an index or an artifact.
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>>;
    /// The judging revision of the version's landed revision, where the
    /// claims each version requires are read
    /// (each-check-of-a-move-works-out-the-acceptance,
    /// the-policy-is-read-from-a-landed-revision); none where there is no
    /// landing to ask, as a follower has none, and they are then read at
    /// the head the check is given.
    fn judging(&self) -> SeamResult<Option<Judging>> {
        Ok(None)
    }
    /// `revision`, which a move names as its policy's, as landed on the
    /// branch, so the policy may be read there; refused naming both where
    /// the branch has not landed it, and where it is older than the version's
    /// own landing ([`Why::MovePolicy`](timber_seams::Why::MovePolicy)), and none where there is no landing to
    /// ask, as a follower has none, and a claim that move counted is then
    /// told by its signer's entry at the head
    /// (each-check-of-a-move-works-out-the-acceptance,
    /// the-policy-is-read-from-a-landed-revision).
    fn landed(&self, _revision: &Revision) -> SeamResult<Option<Landed>> {
        Ok(None)
    }
    /// The withdrawal that stops a move to `version` of `component`, read in
    /// the default branch's policy: for a move that is made now, at its
    /// newest landing, and for one that `named` the revision of its policy,
    /// at that revision, so a channel at a version that is withdrawn since
    /// stays there. None where no policy withdraws it. It has no answer of
    /// its own here: each reader says what it cannot tell
    /// (a-withdrawn-version-stays-published-and-no-channel-moves-to-it).
    fn withdrawn(
        &self,
        component: &ComponentName,
        version: &Version,
        named: Option<&Revision>,
    ) -> SeamResult<Option<Withdrawal>>;
    /// Every signed result recorded at `revision` itself, and how they were
    /// read, asked for `checks`, which a channel requires of the version
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    /// It has no answer of its own here: records that cannot show that no
    /// result was left out refuse it, naming the checks, since one left out
    /// could be a failure
    /// (a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record).
    fn checks_at(&self, revision: &Revision, checks: &[Check]) -> SeamResult<Verdicts>;
}

/// A version withdrawn: the revision whose policy lists it, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Withdrawal {
    pub revision: Revision,
    pub reason: String,
}

impl Withdrawal {
    /// The withdrawal of `version` of `component` by the policy at
    /// `revision`, as `policy` reads it; none where it lists none.
    pub fn at(
        policy: &dyn Policy,
        revision: &Revision,
        (component, version): (&ComponentName, &Version),
    ) -> SeamResult<Option<Withdrawal>> {
        let declared = policy.declarations(revision)?;
        let listed = declared.withdraws(component, version);
        Ok(listed.map(|entry| Withdrawal {
            revision: revision.clone(),
            reason: entry.reason.clone(),
        }))
    }
}

/// The channels' chains and what the installations did, as the drive store
/// answers them ([`DriveStore`](timber_seams::DriveStore)), read and never
/// written.
pub trait Chains {
    /// `channel`'s chain, oldest first.
    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain>;
    /// The reports held of `installation` of `component`.
    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports>;
    /// Every act refused.
    fn refusals(&self) -> SeamResult<Vec<ActRefused>>;
    /// Whether these are read from their source or as last read.
    fn read(&self) -> SeamResult<Read>;
}

/// The first move that counted of those that brought a channel to a version:
/// its claim, and the moment that it names, in seconds since the Unix epoch
/// and `moved_at` in its JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeldBefore {
    pub claim: Digest,
    #[serde(
        rename = "moved_at",
        serialize_with = "timber_seams::utc_text::serialize"
    )]
    pub at: u64,
}

/// What a channel held by its moves that count: one that the channel moved is
/// bound to (a-channel-is-its-component-and-its-name), and the channel moved
/// itself, before the move that is judged
/// (stable-moves-once-every-requirement-of-its-policy-holds).
pub trait Bound {
    /// Whether `bound` held the index `index`: a move of its chain to it
    /// counts by the check that each move of `bound` is told by, whether or
    /// not `bound` is still there. One that does not count held nothing.
    fn held(&self, bound: &ChannelId, index: &Digest) -> SeamResult<bool>;
    /// The oldest move of `channel`'s own chain to the index `index` that
    /// counts, among `last`, the move before the one judged, and those before
    /// it; none where no move of them names the index. Each is judged under
    /// everything that its policy required and as of its own moment
    /// ([`first`](crate::check::first)), so no move back rests on another.
    /// Where some name the index and none counts, the answer is why.
    fn held_before(
        &self,
        channel: &ChannelId,
        index: &Digest,
        last: &Digest,
    ) -> SeamResult<Option<HeldBefore>>;
}

/// The view every check of a move judges over.
#[derive(Clone, Copy)]
pub struct Checking<'a> {
    pub versions: &'a dyn Versions,
    pub chains: &'a dyn Chains,
    /// The repository that each claim is read for.
    pub repository: &'a dyn crate::names::Repository,
    pub bound: &'a dyn Bound,
    pub policy: &'a dyn Policy,
    pub signers: &'a [Box<dyn Signer>],
}
