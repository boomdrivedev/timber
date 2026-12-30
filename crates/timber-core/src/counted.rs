//! The counted policy of a channel: the policy whose approvers timber
//! counts for a person's move of it. It starts at the repository's first
//! policy, the oldest revision on the landed head's first-parent line that
//! lets a member claim a promotion, which counts as it lands. A later
//! policy counts for the channel as it lands where its approvers of the
//! channel are the counted ones, and otherwise once the drive store holds a
//! signed policy over it that a member among the counted approvers made;
//! until then the change waits, and every check names it. A held signed
//! policy whose act counts for nothing is passed over, and one that counts
//! for good or waits counts ([`crate::standing`],
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//! Counted
//! approvers that are teams of the account hold no member timber reads,
//! so no signed policy moves them
//! (a-gate-counts-an-approval-only-from-its-teams). A signed policy names
//! each installation it moves too, by the approvers of the channel that the
//! installation follows in its counted policy ([`Installations`]). Every
//! other part of the policy counts as it lands, and no check of a move or an
//! apply reads an installation's counted policy yet
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it,
//! a-channels-line-narrows-who-asks-and-never-widens-who-signs).
//!
//! It is worked out at each check from the repository, through the policy
//! seam and the history, and from the signed policies the drive store holds, in
//! the order recorded, each told through the signer seam: no service is
//! called and nothing is cached.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use timber_seams::{
    Act, Approvers, Asker, Audience, Branch, ChannelId, Claim, ClaimKind, DeclaredChannel,
    DeclaredInstallation, Digest, Envelope, HeldSignedPolicies, InstallationId, Made, NamedSigner,
    Origin, Policy, PolicyChange, PolicyDigests, Promotion, Read, Record, Required, Revision, Seam,
    SeamError, SeamResult, Seams, SignedOver, SignedPolicy, SignerId, Source, UnknownKey, Waiting,
    Why, IN_TOTO,
};

use crate::check::{self, Signed};
use crate::heads;
use crate::moves::Moves;
use crate::names;
use crate::promotion::Statement;
use crate::standing::{stands, Stands};
use crate::tell_run;
use crate::{
    also, as_of, channels_at, policy_at, recorded, Governed, History, Landed, Refusing, BOUND,
};

/// A channel's counted policy at the landed head: the revision it was read
/// at, its approvers of the channel as read there, the head's change of
/// them where the head's differ, which waits for a signature, and the signed
/// policies that brought the approvers, in the order recorded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Counted {
    pub revision: Revision,
    pub approvers: Approvers,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waits: Option<Waits>,
    /// Each key that timber does not know and that the policy at
    /// `revision` was read without, where it is an earlier one
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_keys: Vec<UnknownKey>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on: Vec<Rest>,
}

/// A signed policy that a channel's counted policy rests on: how its act
/// stands, and each approver it brought, one that the approvers counted
/// before it did not name as it does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Rest {
    #[serde(flatten)]
    pub policy: Stands,
    pub brings: Vec<SignerId>,
}

/// A change of a channel's approvers that waits for a counted approver's
/// signature: the head it is at, what a signature of the policy there is
/// over, each approver it adds, removes or changes, by the name the policy
/// gives it, a team as `@<name>` or a member as `[signers]` names it, a
/// member changed being listed by another principal's id or under a root
/// that pins another domain, the counted members who may sign it, none where the counted
/// approvers are teams (a-gate-counts-an-approval-only-from-its-teams),
/// the statement they sign, the same for one head, and the bytes their key
/// signs of it ([`Statement::signs`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Waits {
    pub revision: Revision,
    pub over: SignedOver,
    pub adds: Vec<String>,
    pub removes: Vec<String>,
    pub changes: Vec<String>,
    pub may_sign: Vec<SignerId>,
    pub statement: Statement,
    pub signs: String,
}

impl Counted {
    /// `signed`, a move told through this policy's approvers, counts at a
    /// gate, which moves a channel's name or applies an installation: a
    /// person's only once it counts for good and the signed policy that
    /// brought its signer does ([`Counted::settled`]), and the policy's own
    /// as told (a-release-moves-only-on-a-yes-that-counts-for-good).
    pub fn for_good(&self, signed: &Signed) -> SeamResult<()> {
        let Some(stands) = &signed.stands else {
            return Ok(());
        };
        stands.for_good()?;
        self.settled(&stands.signer)
    }

    /// The signed policy that `signer`'s standing as an approver rests on,
    /// the last that brought them, counts for good: refused naming its
    /// signer and the store's head it waits for otherwise, and held where
    /// `signer` rests on the first policy alone. The signed policies before
    /// that one need no asking: each was recorded before it in the one
    /// store, so a head that holds it holds them
    /// (a-release-moves-only-on-a-yes-that-counts-for-good).
    pub fn settled(&self, signer: &SignerId) -> SeamResult<()> {
        self.rests_on
            .iter()
            .rev()
            .find(|rest| rest.brings.contains(signer))
            .map_or(Ok(()), |rest| rest.policy.for_good().map(drop))
    }

    /// The channel's policy at the head, `head`, with the counted
    /// approvers in place of the head's: its claims, its binding and its
    /// promoters stay the head's, since each part of the policy but a
    /// channel's approvers counts as it lands.
    pub fn required(&self, head: &Required) -> Required {
        match head {
            Required::Channel {
                claims,
                promotes_from,
                promoted_by,
                ..
            } => Required::Channel {
                claims: claims.clone(),
                promotes_from: promotes_from.clone(),
                promoted_by: promoted_by.clone(),
                approvers: self.approvers.clone(),
            },
            other => other.clone(),
        }
    }
}

/// The signed policies the drive store holds, in the order recorded, and how
/// they were read; none read from the source where it holds none.
pub fn signed_policies(seams: &Seams) -> SeamResult<HeldSignedPolicies> {
    match seams.drive_store.signed_policies() {
        Err(SeamError::Absent(_)) => Ok(HeldSignedPolicies {
            signed: vec![],
            read: Read::Source,
        }),
        answer => answer,
    }
}

/// The signed policies an act that counts a person's move reads: those the
/// drive store holds, unreadable naming them with the drive store's words where it
/// answers them as last read, since a copy behind may lack one another host
/// recorded (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
pub fn held(seams: &Seams) -> SeamResult<Vec<SignedPolicy>> {
    let held = signed_policies(seams)?;
    match held.read {
        Read::Source => Ok(held.signed),
        Read::Kept { said, .. } | Read::Merged { said, .. } => Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, BOUND),
            "the signed policies",
            Some(said),
        )),
    }
}

/// `channel`'s counted policy at `at_head`, whose policy for the channel
/// is `head`, read with the signed policies the drive store holds ([`held`]),
/// which are read only once there is a first policy for them to move on.
pub fn counted(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    channel: &ChannelId,
    head: &Required,
) -> SeamResult<Counted> {
    counted_from(seams, history, at_head, channel, head, &|| held(seams))
}

/// `channel`'s counted policy at `at_head`, whose policy for the channel
/// is `head`, with `signed` the signed policies in the order recorded. The
/// first policy is asked at the head and checked landed before anything is
/// read at it; where there is none, the head's approvers count and nothing
/// waits, since no person's move counts under them. Each signed policy then
/// counts in turn where its revision comes after the counted one and the
/// head reaches it, it is landed, its approvers of the channel differ from
/// the counted ones, its claim is a `policy_change` naming the digests of
/// the policy and its roots there, the signer seam tells it as made by a
/// member among the counted approvers, and its act counts for good or
/// waits; every other is passed over, one whose key was revoked before its
/// act's head or never held among them.
pub fn counted_with(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    channel: &ChannelId,
    head: &Required,
    signed: &[SignedPolicy],
) -> SeamResult<Counted> {
    counted_from(seams, history, at_head, channel, head, &|| {
        Ok(signed.to_vec())
    })
}

/// [`counted_with`], the signed policies asked of `signed` once the first
/// policy is found.
pub fn counted_from(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    channel: &ChannelId,
    head: &Required,
    signed: &dyn Fn() -> SeamResult<Vec<SignedPolicy>>,
) -> SeamResult<Counted> {
    let head_approvers = head
        .approvers()
        .cloned()
        .unwrap_or(Approvers::Named(vec![]));
    let Some(first) = seams.policy.first_counted(at_head.revision())? else {
        return Ok(Counted {
            revision: at_head.revision().clone(),
            approvers: head_approvers,
            waits: None,
            unknown_keys: Vec::new(),
            rests_on: vec![],
        });
    };
    let first = Landed::check(seams.landing.as_ref(), at_head.branch(), &first)?;
    let mut revision = first.revision().clone();
    let mut approvers = approvers_at(at(seams, at_head, &revision).as_ref(), &revision, channel)?;
    let mut rests_on = Vec::new();
    let own = names::own(seams);
    for policy in &signed()? {
        if let Some((moved, stands)) = counts(
            seams, &own, history, at_head, channel, &revision, &approvers, policy,
        )? {
            let before: BTreeSet<Key> = approvers.signers().iter().map(key).collect();
            rests_on.push(Rest {
                policy: stands,
                brings: moved
                    .signers()
                    .iter()
                    .filter(|signer| !before.contains(&key(signer)))
                    .map(|signer| signer.id.clone())
                    .collect(),
            });
            revision = policy.revision.clone();
            approvers = moved;
        }
    }
    if head_approvers.same(&approvers) {
        return Ok(Counted {
            revision: at_head.revision().clone(),
            approvers: head_approvers,
            waits: None,
            unknown_keys: Vec::new(),
            rests_on,
        });
    }
    let waits = waits(seams, at_head.revision(), &approvers, &head_approvers)?;
    Ok(Counted {
        unknown_keys: at(seams, at_head, &revision).unknown_keys(&revision)?,
        revision,
        approvers,
        waits: Some(waits),
        rests_on,
    })
}

/// The policy that a read at `revision` takes, `at_head` the branch's
/// landed head: the one in force at the head, and an older revision's
/// below it, which reads without its unknown keys, so a key that timber
/// does not know in an earlier policy never changes who may sign
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
fn at<'a>(seams: &'a Seams, at_head: &Landed, revision: &Revision) -> Box<dyn Policy + 'a> {
    as_of(seams.policy.as_ref(), at_head.revision(), revision)
}

/// The approvers of `channel` at `revision` where `policy`, a signed
/// policy over a revision after `counted` that the head reaches, counts
/// for the channel, its signer a member among `approvers`, the counted
/// ones, with how its act stands; none where it is passed over.
#[expect(
    clippy::too_many_arguments,
    reason = "each is read once by the caller, for every signed policy"
)]
fn counts(
    seams: &Seams,
    own: &names::Own<'_>,
    history: &History,
    at_head: &Landed,
    channel: &ChannelId,
    counted: &Revision,
    approvers: &Approvers,
    policy: &SignedPolicy,
) -> SeamResult<Option<(Approvers, Stands)>> {
    let revision = &policy.revision;
    if revision == counted
        || !reaches(history, revision, counted)?
        || !reaches(history, at_head.revision(), revision)?
    {
        return Ok(None);
    }
    match Landed::check(seams.landing.as_ref(), at_head.branch(), revision) {
        Ok(_) => {}
        Err(SeamError::Refused(_)) => return Ok(None),
        Err(not) => return Err(not),
    }
    let there = at(seams, at_head, revision);
    let moved = approvers_at(there.as_ref(), revision, channel)?;
    if moved.same(approvers) {
        return Ok(None);
    }
    let over = there.signed_over(revision)?;
    if policy.policy != over.policy {
        return Ok(None);
    }
    match is_over(own, &policy.envelope, revision, &over) {
        Ok(true) => {}
        Ok(false) | Err(SeamError::Refused(_)) => return Ok(None),
        Err(not) => return Err(not),
    }
    let made = signed_by(
        seams,
        channel,
        approvers.signers(),
        &policy.envelope,
        &over.policy,
    )?;
    Ok(made
        .filter(|stands| stands.standing.counts())
        .map(|stands| (moved, stands)))
}

/// Whether a landed revision on the head's first-parent line after `after`,
/// up to the head, names `approvers`, the counted ones, as its approvers
/// of `channel`. That revision counted for the channel as it landed, so a
/// signed policy over `after` is over a revision before the counted one and
/// counts for no channel, this one or another. Only the record asks it, since only the record
/// knows that every revision up to the head landed before the signed
/// policy was held: a check cannot tell a signed policy recorded while
/// `after` was the head, which a later revision naming `approvers` again
/// leaves counted, from one recorded after that revision, so it takes
/// each held as recorded where it counted. A revision the history lacks
/// is on no line.
fn landed_as_counted(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    channel: &ChannelId,
    after: &Revision,
    approvers: &Approvers,
) -> SeamResult<bool> {
    for later in &landed_after(seams, history, at_head, after)? {
        if approvers_at(at(seams, at_head, later).as_ref(), later, channel)?.same(approvers) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Each landed revision on the head's first-parent line after `after`, up to
/// the head; none for a revision the history lacks, which is on no line.
fn landed_after(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    after: &Revision,
) -> SeamResult<Vec<Revision>> {
    let line = match history.line_after(at_head.revision(), after) {
        Err(SeamError::Absent(_)) => vec![],
        answer => answer?,
    };
    let mut landed = Vec::new();
    for later in line {
        match Landed::check(seams.landing.as_ref(), at_head.branch(), &later) {
            Ok(_) => landed.push(later),
            Err(SeamError::Refused(_)) => {}
            Err(not) => return Err(not),
        }
    }
    Ok(landed)
}

/// An installation's counted policy: the revision it counts at, and the
/// installation as that policy declares it, none where it declares none.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stood {
    at: Revision,
    declares: Option<DeclaredInstallation>,
}

/// An installation whose change waits: the revision whose policy counts for
/// it, the channel whose approvers may sign the change, and those approvers,
/// as `waits` of a declared policy names them in `may_sign`. The channel is
/// the one that the installation follows in the counted policy, never the one
/// that the landed policy points it at; for an installation that the counted
/// policy lacks, it is the one that it follows in the landed policy
/// (a-changed-policy-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallationWaits {
    pub installation: InstallationId,
    pub counted: Revision,
    pub channel: ChannelId,
    pub approvers: Approvers,
}

/// A signature told as an approver's of a channel: the channel, its counted
/// approvers before the signature, and how the act stands.
type SignedAs = (ChannelId, Approvers, Stands);

/// What a signed policy moves of the installations: each installation, in
/// the order the policy at its revision answers them and then each that it
/// lacks, and the first approver's telling of it.
#[derive(Default)]
struct MovedInstallations {
    moved: Vec<InstallationId>,
    signed_as: Option<SignedAs>,
    /// Whether a landed revision after the signed one counted for one of
    /// them as it landed, so that the signature is over a revision before
    /// the counted one.
    stale: bool,
}

/// The counted policy of each installation, worked out from `signed`, the
/// signed policies in the order recorded, one after another. Until an
/// approver signed the policy each installation counts as it lands. The
/// first signed policy that counts for a channel fixes every installation as
/// the policy declares it there. From then on an installation's change
/// counts once an approver of the channel that it follows in its counted
/// policy signs it, and a new installation's once one of the channel that it
/// follows in the landed policy does
/// (a-changed-policy-counts-once-an-approver-signs-it,
/// timber-works-out-the-counted-policy-at-each-check).
struct Installations<'a> {
    seams: &'a Seams,
    history: &'a History,
    at_head: &'a Landed,
    own: &'a names::Own<'a>,
    signed: &'a [SignedPolicy],
    /// The revision of the first signed policy that counted.
    since: Option<Revision>,
    stood: BTreeMap<InstallationId, Stood>,
    /// Each channel's counted approvers with so many signed policies held.
    approvers: BTreeMap<(ChannelId, usize), Approvers>,
}

impl<'a> Installations<'a> {
    fn new(
        seams: &'a Seams,
        history: &'a History,
        at_head: &'a Landed,
        own: &'a names::Own<'a>,
        signed: &'a [SignedPolicy],
    ) -> Installations<'a> {
        Installations {
            seams,
            history,
            at_head,
            own,
            signed,
            since: None,
            stood: BTreeMap::new(),
            approvers: BTreeMap::new(),
        }
    }

    /// The installations that the policy at `revision` declares, in its order.
    fn declared(
        &self,
        revision: &Revision,
    ) -> SeamResult<Vec<(InstallationId, DeclaredInstallation)>> {
        Ok(at(self.seams, self.at_head, revision)
            .installations(revision)?
            .into_iter()
            .map(|declared| {
                (
                    InstallationId::of(&declared.channel, &declared.name),
                    declared,
                )
            })
            .collect())
    }

    /// `channel`'s counted approvers with the first `held` signed policies.
    fn approvers(&mut self, channel: &ChannelId, held: usize) -> SeamResult<Approvers> {
        let key = (channel.clone(), held);
        if let Some(approvers) = self.approvers.get(&key) {
            return Ok(approvers.clone());
        }
        let head = self.at_head.revision();
        let required = Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: approvers_at(self.seams.policy.as_ref(), head, channel)?,
        };
        let approvers = counted_with(
            self.seams,
            self.history,
            self.at_head,
            channel,
            &required,
            &self.signed[..held],
        )?
        .approvers;
        self.approvers.insert(key, approvers.clone());
        Ok(approvers)
    }

    /// The signed policy at `place` as a counted approver of `channel` made
    /// it, by a key that stands; none where none did.
    fn signed_for(&mut self, channel: &ChannelId, place: usize) -> SeamResult<Option<SignedAs>> {
        let approvers = self.approvers(channel, place)?;
        let policy = &self.signed[place];
        let told = signed_by(
            self.seams,
            channel,
            approvers.signers(),
            &policy.envelope,
            &policy.policy,
        )?;
        Ok(told
            .filter(|stands| stands.standing.counts())
            .map(|stands| (channel.clone(), approvers, stands)))
    }

    /// Whether the signed policy at `place` is over a landed revision that
    /// the head reaches, naming the digests of the policy and its roots there.
    fn is_of_the_line(&self, place: usize) -> SeamResult<bool> {
        let SignedPolicy {
            revision,
            policy,
            envelope,
            ..
        } = &self.signed[place];
        if !reaches(self.history, self.at_head.revision(), revision)? {
            return Ok(false);
        }
        match Landed::check(self.seams.landing.as_ref(), self.at_head.branch(), revision) {
            Ok(_) => {}
            Err(SeamError::Refused(_)) => return Ok(false),
            Err(not) => return Err(not),
        }
        let over = at(self.seams, self.at_head, revision).signed_over(revision)?;
        if *policy != over.policy {
            return Ok(false);
        }
        match is_over(self.own, envelope, revision, &over) {
            Err(SeamError::Refused(_)) => Ok(false),
            answer => answer,
        }
    }

    /// Takes the signed policy at `place`, the ones before it taken, and
    /// answers what it moves.
    fn take(&mut self, place: usize) -> SeamResult<MovedInstallations> {
        let mut answer = MovedInstallations::default();
        if !self.is_of_the_line(place)? {
            return Ok(answer);
        }
        let revision = self.signed[place].revision.clone();
        let there = self.declared(&revision)?;
        if self.since.is_none() {
            return self.take_first(place, revision, there);
        }
        let now: BTreeMap<InstallationId, DeclaredInstallation> = there.iter().cloned().collect();
        let gone = self.stood.keys().filter(|id| !now.contains_key(id));
        let every: Vec<InstallationId> = there
            .iter()
            .map(|(id, _)| id)
            .chain(gone)
            .cloned()
            .collect();
        for id in every {
            let (at, before) = self.counted(&id)?;
            let declares = now.get(&id).cloned();
            if declares == before || at == revision || !reaches(self.history, &revision, &at)? {
                continue;
            }
            let Some(channel) = signs_for(before.as_ref(), declares.as_ref()) else {
                continue;
            };
            let Some(signed_as) = self.signed_for(&channel, place)? else {
                continue;
            };
            answer.stale = answer.stale
                || self.landed_with(&revision, &id, |later| later == before.as_ref())?;
            answer.signed_as.get_or_insert(signed_as);
            self.stood.insert(
                id.clone(),
                Stood {
                    at: revision.clone(),
                    declares,
                },
            );
            answer.moved.push(id);
        }
        Ok(answer)
    }

    /// Takes the signed policy at `place` where none before it counted: it
    /// counts where a counted approver of some channel in force there signed
    /// it, and moves each installation that follows a channel that its
    /// signer approves.
    fn take_first(
        &mut self,
        place: usize,
        revision: Revision,
        there: Vec<(InstallationId, DeclaredInstallation)>,
    ) -> SeamResult<MovedInstallations> {
        let mut answer = MovedInstallations::default();
        let policy = at(self.seams, self.at_head, &revision);
        for listed in policy.channels(&revision)?.in_force {
            if answer.signed_as.is_none() {
                answer.signed_as = self.signed_for(&listed.channel, place)?;
            }
        }
        for (id, declared) in &there {
            if let Some(signed_as) = self.signed_for(&declared.channel, place)? {
                answer.stale = answer.stale
                    || self.landed_with(&revision, id, |later| later != Some(declared))?;
                answer.signed_as.get_or_insert(signed_as);
                answer.moved.push(id.clone());
            }
        }
        if answer.signed_as.is_none() {
            return Ok(answer);
        }
        for (id, declared) in there {
            self.stood.insert(
                id,
                Stood {
                    at: revision.clone(),
                    declares: Some(declared),
                },
            );
        }
        self.since = Some(revision);
        Ok(answer)
    }

    /// Whether a landed revision after `after`, up to the head, declares
    /// `id` so that `counts` says that it counted there as it landed.
    fn landed_with(
        &self,
        after: &Revision,
        id: &InstallationId,
        counts: impl Fn(Option<&DeclaredInstallation>) -> bool,
    ) -> SeamResult<bool> {
        for later in &landed_after(self.seams, self.history, self.at_head, after)? {
            let declared = self.declared(later)?;
            if counts(declared.iter().find(|(is, _)| is == id).map(|(_, d)| d)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `id`'s counted policy once an approver signed the policy: where it
    /// stood there or was signed since, and otherwise none, at the first
    /// signed policy.
    fn counted(&self, id: &InstallationId) -> SeamResult<(Revision, Option<DeclaredInstallation>)> {
        match (self.stood.get(id), &self.since) {
            (Some(stood), _) => Ok((stood.at.clone(), stood.declares.clone())),
            (None, Some(since)) => Ok((since.clone(), None)),
            (None, None) => Err(SeamError::absent(
                &Source::new(Seam::Policy, BOUND),
                format!("a counted policy of the installation {id}"),
            )),
        }
    }

    /// Each installation whose policy at the head differs from its counted
    /// one, with who may sign the change, once every signed policy up to
    /// `held` is taken: none until an approver signed the policy.
    fn waits(&mut self, held: usize) -> SeamResult<Vec<InstallationWaits>> {
        if self.since.is_none() {
            return Ok(Vec::new());
        }
        let head = self.declared(self.at_head.revision())?;
        let gone: Vec<InstallationId> = self
            .stood
            .keys()
            .filter(|id| !head.iter().any(|(is, _)| is == *id))
            .cloned()
            .collect();
        let every = head
            .into_iter()
            .map(|(id, declared)| (id, Some(declared)))
            .chain(gone.into_iter().map(|id| (id, None)));
        let mut waits = Vec::new();
        for (installation, declares) in every {
            let (counted, before) = self.counted(&installation)?;
            if declares == before {
                continue;
            }
            if let Some(channel) = signs_for(before.as_ref(), declares.as_ref()) {
                waits.push(InstallationWaits {
                    approvers: self.approvers(&channel, held)?,
                    installation,
                    counted,
                    channel,
                });
            }
        }
        Ok(waits)
    }
}

/// The channel whose approvers sign a change of an installation: the one
/// that it follows in its counted policy, `counted`, so that no merge hands
/// a live installation to the approvers of another channel; or, where it is
/// new, the one that it follows as it landed; none where neither declares it.
fn signs_for(
    counted: Option<&DeclaredInstallation>,
    landed: Option<&DeclaredInstallation>,
) -> Option<ChannelId> {
    counted.or(landed).map(|declared| declared.channel.clone())
}

/// Each installation whose change waits at the landed head, with who may
/// sign it, `signed` being the signed policies in the order recorded: what
/// `may_sign` of a declared policy's `waits` says of an installation.
pub fn installations_waiting(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    signed: &[SignedPolicy],
) -> SeamResult<Vec<InstallationWaits>> {
    let own = names::own(seams);
    let mut installations = Installations::new(seams, history, at_head, &own, signed);
    for place in 0..signed.len() {
        installations.take(place)?;
    }
    installations.waits(signed.len())
}

/// Whether `later` reaches `earlier`, a revision the history lacks
/// reaching none and reached by none.
fn reaches(history: &History, later: &Revision, earlier: &Revision) -> SeamResult<bool> {
    match history.reaches(later, earlier) {
        Err(SeamError::Absent(_)) => Ok(false),
        answer => answer,
    }
}

/// Whether `envelope` holds a claim of the kind `policy_change` about the
/// policy's digest at `revision`, naming `revision` and each of its roots
/// with its digest, as `over` answers them. One that does and that is not of
/// `own`, the repository whose policy is counted, is refused naming both: a
/// policy file of two repositories can have one digest
/// (each-claim-that-timber-signs-names-its-repository-and-its-component).
pub fn is_over(
    own: &names::Own<'_>,
    envelope: &Envelope,
    revision: &Revision,
    over: &SignedOver,
) -> SeamResult<bool> {
    let Some(claim) = Claim::on(envelope, &over.policy) else {
        return Ok(false);
    };
    let is_over = claim.kind == ClaimKind::PolicyChange
        && claim.subject == over.policy
        && claim.revision == *revision
        && PolicyChange::of(&claim).is_some_and(|change| change.roots == over.roots);
    if is_over {
        let read_for = names::ReadFor {
            repository: own,
            component: None,
        };
        names::held(envelope, &read_for)?;
    }
    Ok(is_over)
}

/// How the act in `envelope`, about `policy`, stands where the signer seam
/// tells it as made by a member among `approvers`, each listing let claim
/// `policy_change` for this telling alone, as [`check::signed`] lets an
/// approver claim a promotion; none where it is no such member's, which
/// asks no ledger (a-yes-that-moves-a-channel-is-the-members-signed-ask).
fn signed_by(
    seams: &Seams,
    channel: &ChannelId,
    approvers: &[NamedSigner],
    envelope: &Envelope,
    policy: &Digest,
) -> SeamResult<Option<Stands>> {
    let listings = with_policy_change(approvers);
    match made_by(seams, channel, &listings, envelope, policy)? {
        Some(made) => stands(seams, &listings, &made, &envelope.digest()).map(Some),
        None => Ok(None),
    }
}

/// What the signer seam tells of `envelope`, about `policy`, where a member
/// among `listings` made it; none where none did.
fn made_by(
    seams: &Seams,
    channel: &ChannelId,
    listings: &[NamedSigner],
    envelope: &Envelope,
    policy: &Digest,
) -> SeamResult<Option<Made>> {
    let (told, made) = tell_run(
        &seams.signers,
        listings,
        policy,
        envelope,
        Some(ClaimKind::PolicyChange),
    )?;
    Ok(made.filter(|made| told.counts && check::member(channel, Asker::Person, made).is_ok()))
}

/// `approvers`, each let claim `policy_change`.
fn with_policy_change(approvers: &[NamedSigner]) -> Vec<NamedSigner> {
    approvers
        .iter()
        .cloned()
        .map(|mut signer| {
            if !signer.kinds.contains(&ClaimKind::PolicyChange) {
                signer.kinds.push(ClaimKind::PolicyChange);
            }
            signer
        })
        .collect()
}

/// The approvers of `channel` the policy at `revision` names, or where it
/// does not declare the channel, each member it lets claim a promotion, as
/// for a channel that names none.
pub fn approvers_at(
    policy: &dyn Policy,
    revision: &Revision,
    channel: &ChannelId,
) -> SeamResult<Approvers> {
    match policy.policy_for(revision, &Audience::Channel(channel.clone())) {
        Ok(required) => Ok(required
            .approvers()
            .cloned()
            .unwrap_or(Approvers::Named(vec![]))),
        Err(SeamError::Absent(_)) => {
            Ok(Approvers::NoneNamed(policy.signed_over(revision)?.members))
        }
        Err(not) => Err(not),
    }
}

/// What two lists of approvers are compared by: each signer's id, its
/// listing, and its root's name with the domain the root pins.
type Key = (SignerId, String, Option<(String, Digest)>);

fn key(signer: &NamedSigner) -> Key {
    (
        signer.id.clone(),
        signer.verified_by.clone(),
        signer
            .root
            .as_ref()
            .map(|root| (root.name.clone(), root.domain.clone())),
    )
}

/// Each approver `approvers` names, by the name the policy gives it, with
/// what two lists compare it by: a team by its name alone, and a member
/// by its id, its listing and its root.
fn listed(approvers: &Approvers) -> Vec<(String, Option<Key>)> {
    match approvers {
        Approvers::Named(teams) => teams.iter().map(|t| (t.to_string(), None)).collect(),
        Approvers::NoneNamed(members) => members
            .iter()
            .map(|s| (s.id.to_string(), Some(key(s))))
            .collect(),
    }
}

/// The change at `head` of a channel whose counted approvers are
/// `counted` and whose head's are `at_head`: each approver the head adds,
/// removes or lists otherwise, and the counted members who may sign it.
fn waits(
    seams: &Seams,
    head: &Revision,
    counted: &Approvers,
    at_head: &Approvers,
) -> SeamResult<Waits> {
    let (was, is) = (listed(counted), listed(at_head));
    let find = |list: &[(String, Option<Key>)], name: &str| {
        list.iter().find(|(n, _)| n == name).map(|(_, k)| k.clone())
    };
    let adds = is
        .iter()
        .filter(|(name, _)| find(&was, name).is_none())
        .map(|(name, _)| name.clone())
        .collect();
    let removes = was
        .iter()
        .filter(|(name, _)| find(&is, name).is_none())
        .map(|(name, _)| name.clone())
        .collect();
    let changes = is
        .iter()
        .filter(|(name, k)| find(&was, name).is_some_and(|before| before != *k))
        .map(|(name, _)| name.clone())
        .collect();
    let origin = Origin {
        address: seams.roots.address()?,
        branch: None,
    };
    let statement = |head: &Revision, over: &SignedOver| statement(head, over, &origin);
    let over = seams.policy.signed_over(head)?;
    let statement = statement(head, &over);
    Ok(Waits {
        revision: head.clone(),
        adds,
        removes,
        changes,
        may_sign: counted.signers().iter().map(|s| s.id.clone()).collect(),
        signs: statement.signs(),
        statement,
        over,
    })
}

/// The statement a member signs to count the policy at `head`: the claim
/// of the kind `policy_change` about the policy file's digest there,
/// naming `head` and each root file, with no moment and no channel, so one
/// head gives one statement; it names `origin`, the repository that `head` is
/// of.
pub fn statement(head: &Revision, over: &SignedOver, origin: &Origin) -> Statement {
    let payload = PolicyChange {
        roots: over.roots.clone(),
    }
    .claim(over.policy.clone(), head.clone())
    .naming(origin, None)
    .payload();
    Statement {
        payload_type: IN_TOTO.into(),
        payload: String::from_utf8(payload).expect("a statement is UTF-8 JSON"),
    }
}

/// A person's move told as every check tells it ([`check::signed`]),
/// through `counted`'s approvers in place of the head's, `head` the
/// channel's policy at the landed head. Where it is refused as signed by
/// no counted approver while a change waits, and the signer seam tells it
/// as made by an approver of the head alone ([`head_alone`]), the refusal
/// names that approver and the change that waits.
pub fn signed(
    seams: &Seams,
    counted: &Counted,
    listed: &DeclaredChannel,
    head: &Required,
    envelope: &Envelope,
    promotion: &Promotion,
    said: Option<String>,
) -> SeamResult<Signed> {
    check::signed(
        seams,
        listed,
        &counted.required(head),
        envelope,
        promotion,
        said,
    )
    .map_err(|not| match not {
        SeamError::Refused(mut refused) => {
            if let Why::NotApprover { asker, waits, .. } = &mut refused.why {
                if let Some(made_by) =
                    head_alone(seams, counted, head, envelope, &promotion.to.index)
                {
                    *asker = made_by;
                    *waits = counted.waits.as_ref().map(|w| w.revision.clone());
                }
            }
            SeamError::Refused(refused)
        }
        other => other,
    })
}

/// The approver of the head's policy alone, `head`, that the signer seam
/// tells `envelope`, about `on`, as made by, where a change waits: one of
/// the head's approvers listed otherwise than every counted one, each let
/// claim a promotion for this telling alone, a member's signature; none
/// where no such approver made it, or the seam cannot tell it.
fn head_alone(
    seams: &Seams,
    counted: &Counted,
    head: &Required,
    envelope: &Envelope,
    on: &Digest,
) -> Option<SignerId> {
    counted.waits.as_ref()?;
    let kept: BTreeSet<Key> = counted.approvers.signers().iter().map(key).collect();
    let listings: Vec<NamedSigner> = head
        .approvers()?
        .signers()
        .iter()
        .filter(|s| !kept.contains(&key(s)))
        .cloned()
        .map(|mut signer| {
            if !signer.kinds.contains(&ClaimKind::Promotion) {
                signer.kinds.push(ClaimKind::Promotion);
            }
            signer
        })
        .collect();
    if listings.is_empty() {
        return None;
    }
    let (told, made) = tell_run(
        &seams.signers,
        &listings,
        on,
        envelope,
        Some(ClaimKind::Promotion),
    )
    .ok()?;
    made.filter(|m| told.counts && m.member.is_some())
        .map(|m| m.signer)
}

/// Whether `envelope`, a move of `channel` holding `promotion`, counts as an
/// apply tells it ([`Moves::for_good`]): made by one the channel's policy at
/// the head names for its kind, as its kind is made, by a key that stands; a
/// person's by a counted approver, for good by the ledger, the signed policy
/// that brought its signer too; refused as the check of it refuses
/// otherwise. The
/// signed policies serve as last read, as `timber policy` reads them, since
/// verify and status, which ask it, move nothing; and each key that the
/// counted policy was read without is the answer
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
pub(crate) fn move_counts(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    channel: &DeclaredChannel,
    envelope: &Envelope,
    promotion: &Promotion,
) -> SeamResult<Vec<UnknownKey>> {
    let of = Audience::Channel(channel.channel.clone());
    let required = policy_at(seams.policy.as_ref(), at_head, &of)?;
    let moves = Moves::of(seams, history, at_head, channel, &required).last_read(true);
    moves.for_good(envelope, promotion)?;
    Ok(moves.unknown_keys())
}

/// What the record of a signed policy is given: the branch whose landed
/// head holds the policy, the envelope a member signed, as made, and the
/// moment of the act, in seconds since the Unix epoch, so the core reads
/// no clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SignedPolicyAsk {
    pub branch: Branch,
    #[serde(with = "timber_seams::envelope::text")]
    pub envelope: Envelope,
    pub at: u64,
}

/// A signed policy held: the revision it is over, the policy file's
/// digest there, the counted approver who signed it, each channel in force
/// at the head and each installation whose counted policy it moves, and how its act stands; and
/// each key that timber does not know and that a policy it rests on was
/// read without, the one signed and the earlier one whose approvers its
/// signer is counted among
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyHeld {
    pub revision: Revision,
    pub policy: Digest,
    pub signer: SignerId,
    pub channels: Vec<ChannelId>,
    pub installations: Vec<InstallationId>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_keys: Vec<UnknownKey>,
    pub stands: Stands,
}

/// A member's signed policy recorded, in this order: its claim read, an
/// envelope holding none of timber's form unreadable naming its digest,
/// and a claim of another kind refused [`Why::NotAPolicyChange`]; the
/// branch's head and the claim's revision checked landed; the claim's
/// digests compared with the policy's and its roots' at that revision,
/// refused [`Why::SignedOther`] naming each where they differ; its key
/// standing at the ledger's last head, refused naming the signer, the key's
/// fingerprint and the entry that revoked it otherwise; each
/// channel in force at the head that the branch's policy governs
/// ([`Governed`]) worked out with the signed policies the
/// drive store holds, and with this one after them, refused
/// [`Why::CountsForNoChannel`] where no channel's counted policy moves and
/// no installation's that waits ([`Installations`]), or
/// where a landed revision after the claim's, up to the head, names again
/// the counted approvers of any channel it moves, or left nothing waiting
/// for an installation it moves, since that revision
/// counted as it landed ([`landed_as_counted`]) and each check counts a
/// held signed policy for every channel, naming its signer and each
/// channel and installation whose change waits with who may sign it; and
/// then held through the drive store as made, answering the channels and
/// the installations it counts for. A refusal at any step is the answer, nothing after it is
/// done, and it is recorded through the drive store as a refusal of the act
/// `policy`, naming the branch and the revision the claim names where it
/// was read
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
pub fn record(seams: &Seams, history: &History, ask: &SignedPolicyAsk) -> SeamResult<PolicyHeld> {
    let claim = Claim::from_envelope(&ask.envelope);
    let refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: claim.as_ref().map(|c| c.revision.clone()),
        ..Refusing::of(Act::Policy, ask.at)
    };
    let answer = recording(seams, history, ask, claim);
    recorded(seams, answer, refusing)
}

/// The signed policy `ask` gives, holding `claim`, recorded and
/// unrecorded as a refusal.
fn recording(
    seams: &Seams,
    history: &History,
    ask: &SignedPolicyAsk,
    claim: Option<Claim>,
) -> SeamResult<PolicyHeld> {
    let policy_source = Source::new(Seam::Policy, BOUND);
    let Some(claim) = claim else {
        let digest = ask.envelope.digest();
        return Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, BOUND),
            format!("the signed policy {digest}"),
            Some(format!("{digest} holds no claim of timber's form")),
        ));
    };
    if claim.kind != ClaimKind::PolicyChange {
        return Err(SeamError::refused(
            &policy_source,
            Why::NotAPolicyChange { kind: claim.kind },
            None,
        ));
    }

    // The head and the revision the claim names, each landed
    // (the-policy-is-read-from-a-landed-revision).
    let head = history.head(&ask.branch)?;
    let at_head = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let revision = Landed::check(seams.landing.as_ref(), &ask.branch, &claim.revision)?
        .revision()
        .clone();

    // The digests the claim names, the policy's and its roots', as the
    // policy answers them at that revision.
    let there = at(seams, &at_head, &revision);
    let over = there.signed_over(&revision)?;
    let mut unknown_keys = there.unknown_keys(&revision)?;
    let names = PolicyDigests {
        policy: claim.subject.clone(),
        roots: PolicyChange::of(&claim).map_or_else(Vec::new, |change| change.roots),
    };
    if names != over.digests() || !is_over(&names::own(seams), &ask.envelope, &revision, &over)? {
        return Err(SeamError::refused(
            &policy_source,
            Why::SignedOther {
                revision,
                names,
                is: over.digests(),
            },
            None,
        ));
    }

    // Each channel in force at the head, with the signed policies held and
    // with this one after them: held only where some channel's counted
    // policy moves, and no revision landed after this one's names the
    // counted approvers of any channel it moves again. Such a revision
    // makes it count for no channel, since each check counts a held signed
    // policy for every channel.
    let signed = SignedPolicy {
        branch: ask.branch.clone(),
        revision: revision.clone(),
        policy: over.policy.clone(),
        envelope: ask.envelope.clone(),
        channels: Vec::new(),
        installations: Vec::new(),
    };
    let held = held(seams)?;
    let with: Vec<SignedPolicy> = held.iter().cloned().chain([signed.clone()]).collect();
    let (mut channels, mut waiting, mut stale) = (Vec::new(), Vec::new(), false);
    let mut signed_as: Option<SignedAs> = None;
    let mut at_head_alone: Option<SignerId> = None;
    let governed = Governed::of(seams, &ask.branch)?;
    for listed in channels_at(seams.policy.as_ref(), &at_head)? {
        let channel = listed.channel;
        if !governed.governs(&channel) {
            continue;
        }
        let head_required = policy_at(
            seams.policy.as_ref(),
            &at_head,
            &Audience::Channel(channel.clone()),
        )?;
        let before = counted_with(seams, history, &at_head, &channel, &head_required, &held)?;
        if signed_as.is_none() {
            // Its key at the last head, told once, by the first channel one
            // of whose counted approvers made it.
            let told = signed_by(
                seams,
                &channel,
                before.approvers.signers(),
                &ask.envelope,
                &over.policy,
            )?;
            if let Some(stands) = told {
                stands.counts()?;
                signed_as = Some((channel.clone(), before.approvers.clone(), stands));
            } else if let (None, Some(approvers)) = (&at_head_alone, head_required.approvers()) {
                // No counted approver's: named as the head lists its signer,
                // where it does, in the refusal.
                let listings = with_policy_change(approvers.signers());
                at_head_alone = made_by(seams, &channel, &listings, &ask.envelope, &over.policy)
                    .ok()
                    .flatten()
                    .map(|made| made.signer);
            }
        }
        let after = counted_with(seams, history, &at_head, &channel, &head_required, &with)?;
        if after.revision != before.revision {
            stale = stale
                || landed_as_counted(
                    seams,
                    history,
                    &at_head,
                    &channel,
                    &revision,
                    &before.approvers,
                )?;
            channels.push(channel.clone());
            also(&mut unknown_keys, before.unknown_keys);
        }
        if let Some(waits) = before.waits {
            waiting.push(Waiting {
                channel,
                installation: None,
                may_sign: waits.may_sign,
            });
        }
    }

    // Each installation the same way: its counted policy with the signed
    // policies held, whose change waits, and what this one moves. The first
    // signed policy finds no installation waiting, since each counts as it
    // lands until then, so it is held only where it moves a channel.
    // Of another branch than the default one, it moves none, since the default
    // branch's policy says who approves each.
    let own = names::own(seams);
    let taken = match governed.is_the_default() {
        true => with.as_slice(),
        false => &[],
    };
    let before = held.len().min(taken.len());
    let mut installations = Installations::new(seams, history, &at_head, &own, taken);
    for place in 0..before {
        installations.take(place)?;
    }
    let was_signed = installations.since.is_some();
    for waits in installations.waits(before)? {
        waiting.push(Waiting {
            channel: waits.channel,
            installation: Some(waits.installation.name),
            may_sign: waits
                .approvers
                .signers()
                .iter()
                .map(|signer| signer.id.clone())
                .collect(),
        });
    }
    let moves = match before < taken.len() {
        true => installations.take(before)?,
        false => MovedInstallations::default(),
    };
    stale = stale || moves.stale;
    let counts = !channels.is_empty() || (was_signed && !moves.moved.is_empty());
    let signed_as = signed_as.or(moves.signed_as);
    let signer = match (&signed_as, ask.envelope.sole()) {
        (Some((_, _, stands)), _) => stands.signer.clone(),
        (None, Some(held)) => at_head_alone.unwrap_or_else(|| held.signer.clone()),
        (None, None) => SignerId::new(""),
    };
    let Some((channel, approvers, told)) = signed_as.filter(|_| !stale && counts) else {
        return Err(SeamError::refused(
            &policy_source,
            Why::CountsForNoChannel { signer, waiting },
            None,
        ));
    };
    seams
        .drive_store
        .record(&Record::SignedPolicy(SignedPolicy {
            channels: channels.clone(),
            installations: moves.moved.clone(),
            ..signed
        }))?;
    heads::after(seams);
    // How it stands by its place, now that the store holds it. It is held
    // whatever this answers, so where its place cannot be told it stands as
    // its key did before.
    let stands = signed_by(
        seams,
        &channel,
        approvers.signers(),
        &ask.envelope,
        &over.policy,
    )
    .ok()
    .flatten()
    .unwrap_or(told);
    Ok(PolicyHeld {
        revision,
        policy: over.policy,
        signer,
        channels,
        installations: moves.moved,
        unknown_keys,
        stands,
    })
}
