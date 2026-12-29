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
//! (a-gate-counts-an-approval-only-from-its-teams). Every other part
//! of the policy counts as it lands
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it,
//! a-channels-line-narrows-who-asks-and-never-widens-who-signs).
//!
//! It is worked out at each check from the repository, through the policy
//! seam and the history, and from the signed policies the drive store holds, in
//! the order recorded, each told through the signer seam: no service is
//! called and nothing is cached.

use std::collections::BTreeSet;

use serde::Serialize;
use timber_seams::{
    Act, Approvers, Asker, Audience, Branch, ChannelId, Claim, ClaimKind, DeclaredChannel, Digest,
    Envelope, HeldSignedPolicies, Made, NamedSigner, Origin, Policy, PolicyChange, PolicyDigests,
    Promotion, Read, Record, Required, Revision, Seam, SeamError, SeamResult, Seams, SignedOver,
    SignedPolicy, SignerId, Source, UnknownKey, Waiting, Why, IN_TOTO,
};

use crate::check::{self, Signed};
use crate::heads;
use crate::moves::Moves;
use crate::names;
use crate::promotion::Statement;
use crate::standing::{stands, Stands};
use crate::tell_run;
use crate::{also, as_of, channels_at, policy_at, recorded, History, Landed, Refusing, BOUND};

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
                bound_to,
                promoted_by,
                ..
            } => Required::Channel {
                claims: claims.clone(),
                bound_to: bound_to.clone(),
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
        Read::Kept { said, .. } => Err(SeamError::unreadable(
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
    let line = match history.line_after(at_head.revision(), after) {
        Err(SeamError::Absent(_)) => vec![],
        answer => answer?,
    };
    for later in &line {
        match Landed::check(seams.landing.as_ref(), at_head.branch(), later) {
            Ok(_) => {}
            Err(SeamError::Refused(_)) => continue,
            Err(not) => return Err(not),
        }
        if approvers_at(at(seams, at_head, later).as_ref(), later, channel)?.same(approvers) {
            return Ok(true);
        }
    }
    Ok(false)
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
    let Some(claim) = Claim::from_envelope(envelope) else {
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
            version: None,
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
    let over = seams.policy.signed_over(head)?;
    let statement = if seams.roots.names_claims() {
        let origin = Origin {
            address: seams.roots.address()?,
            branch: None,
        };
        statement(head, &over, &origin)
    } else {
        stated(&change(head, &over))
    };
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
    stated(&change(head, over).naming(origin, None))
}

/// The claim that the policy at `head`, whose signature is about `over`, is
/// signed as.
fn change(head: &Revision, over: &SignedOver) -> Claim {
    PolicyChange {
        roots: over.roots.clone(),
    }
    .claim(over.policy.clone(), head.clone())
}

fn stated(claim: &Claim) -> Statement {
    Statement {
        payload_type: IN_TOTO.into(),
        payload: String::from_utf8(claim.payload()).expect("a statement is UTF-8 JSON"),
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
/// at the head whose counted policy it moves, and how its act stands; and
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
/// channel in force at the head worked out with the signed policies the
/// drive store holds, and with this one after them, refused
/// [`Why::CountsForNoChannel`] where no channel's counted policy moves, or
/// where a landed revision after the claim's, up to the head, names again
/// the counted approvers of any channel it moves, since that revision
/// counted as it landed ([`landed_as_counted`]) and each check counts a
/// held signed policy for every channel, naming its signer and each
/// channel whose change waits with who may sign it; and then held through
/// the drive store as made, answering the channels it counts for. A refusal at any step is the answer, nothing after it is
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
    };
    let held = held(seams)?;
    let with: Vec<SignedPolicy> = held.iter().cloned().chain([signed.clone()]).collect();
    let (mut channels, mut waiting, mut stale) = (Vec::new(), Vec::new(), false);
    let mut signed_as: Option<(ChannelId, Approvers, Stands)> = None;
    let mut at_head_alone: Option<SignerId> = None;
    for listed in channels_at(seams.policy.as_ref(), &at_head)? {
        let channel = listed.channel;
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
                may_sign: waits.may_sign,
            });
        }
    }
    let signer = match (&signed_as, ask.envelope.sole()) {
        (Some((_, _, stands)), _) => stands.signer.clone(),
        (None, Some(held)) => at_head_alone.unwrap_or_else(|| held.signer.clone()),
        (None, None) => SignerId::new(""),
    };
    let Some((channel, approvers, told)) = signed_as.filter(|_| !stale && !channels.is_empty())
    else {
        return Err(SeamError::refused(
            &policy_source,
            Why::CountsForNoChannel { signer, waiting },
            None,
        ));
    };
    seams.drive_store.record(&Record::SignedPolicy(signed))?;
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
        unknown_keys,
        stands,
    })
}
