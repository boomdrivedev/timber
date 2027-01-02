//! `timber promote`: a person's move of a channel to a version of its
//! component, or back, asked and judged under the channel's policy and its
//! binding, and answered for a member to sign; the move a member signed
//! recorded as made, checked as every check checks it, held in the promotion chain
//! before anything is written to the store; the policy's move, which
//! one of the channel's promoters signs; the store rewritten from the promotion chain; and a channel
//! read from its chain alone
//! (a-yes-that-moves-a-channel-is-the-members-signed-ask, (a-claim-counts-only-through-a-signer-the-policy-names,
//! offering-is-never-trusting,
//! a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-channel-is-its-component-and-its-name,
//! absent-refused-and-unreadable-are-three-answers,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head,
//! a-store-profile-declares-whether-its-names-take-a-condition,
//! every-act-resolves-a-name-to-a-digest-first,
//! a-name-moves-only-from-the-digest-it-is-expected-at).
//!
//! The chain is reached through the drive store alone, and nothing here
//! names how a drive store holds it, a ref, a table or the store's own claims
//! (the-core-names-no-outside-system,
//! each-seam-is-reached-through-one-interface). The channel, how it moves
//! and who may sign its promotion are learned through the policy seam
//! alone, its channels answer and the policy for the channel
//! (a-channel-is-its-component-and-its-name). A chain the drive store answers
//! as last read is never moved from, and moves nothing in the store
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
//!
//! A person's move is recorded where its key stands, and the store follows
//! it only once it counts for good in the ledger that the policy pins
//! ([`mirror`], a-release-moves-only-on-a-yes-that-counts-for-good): by the
//! ask of the version the channel is at, by the same signed move given
//! again, or by the next move.

use std::ops::Deref;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    channel_name, utc, Act, Asker, Audience, Branch, Cause, Chain, ChannelId, ChannelName, Claim,
    ClaimKind, Component, ComponentName, DeclaredChannel, Digest, DriveStore, Envelope, Executor,
    Misnamed, MisnamedClaim, Moved, NamedRepository, Publish, Read, Required, Revision, Satisfied,
    Seam, SeamError, SeamResult, Seams, Signature, SignerId, Source, Unbuilt, UnknownKey, Version,
    Why, IN_TOTO,
};
use timber_verify::checking::{HeldBefore, Versions};

use timber_verify::profiles::signer::host_key::pae;

pub use timber_seams::Promotion;

use crate::attached;
use crate::carry;
use crate::check::{self, promotion_of, Gathered, Lacks, Subject, WhyWanting};
use crate::counted::{self, Counted, Waits};
use crate::heads;
use crate::moves::{dropped, Counting, Moves};
use crate::names;
use crate::release::{judged_at, newest_known, MOVE};
use crate::repair::brought;
use crate::standing::{stands, Stands};
use crate::stored::{self, Stored};
use crate::After;
use crate::{
    also, answer_json, chosen, declared, policy_at, recorded, Followed, Governed, History, Landed,
    Refusing, BOUND,
};

/// Where a promotion moves its channel: to a version of its component,
/// or back to the version the channel's head moved from
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum To {
    Version(Version),
    Back,
}

/// What a person's move is asked: the channel and where it moves it, of
/// the one component named or the only one declared, the branch whose
/// landed head holds the policy, the version the asker expects the channel
/// at where it expects one (a-channel-moves-only-from-the-version-it-is-at),
/// and the moment of the act, in seconds since the Unix epoch, so the core
/// reads no clock. It names no signer: a member signs the move it answers
/// on their own device (a-yes-that-moves-a-channel-is-the-members-signed-ask).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PromoteAsk {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub channel: ChannelName,
    pub to: To,
    pub from: Option<Version>,
    pub at: u64,
}

/// What a person's move asked answers
/// (a-yes-that-moves-a-channel-is-the-members-signed-ask): the move for a
/// member to sign, or the channel at the version asked already; each
/// naming the change of the channel's approvers that waits, where one does
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "asked", rename_all = "snake_case")]
pub enum Asked {
    /// The move of `channel` `from` the version its head is at, none for
    /// its first, `to` the version asked, after `predecessor`, under
    /// `policy`: the promotion claim, naming `person`, no cause and no one
    /// who asked, the statement a member signs, and beside it the bytes
    /// their key signs of it ([`Statement::signs`]).
    Move {
        channel: ChannelName,
        component: ComponentName,
        to: Moved,
        from: Option<Moved>,
        predecessor: Option<Digest>,
        policy: Satisfied,
        /// The earlier move that took the channel to `to` and counted, where
        /// one did, so this one asks for a person's approval alone.
        #[serde(skip_serializing_if = "Option::is_none")]
        held_before: Option<HeldBefore>,
        #[serde(serialize_with = "one_promotion")]
        promotion: Promotion,
        statement: Statement,
        signs: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        waits: Option<Waits>,
        /// Each key that a policy below the head, the counted one or the
        /// one at the judging revision, was read without.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        unknown_keys: Vec<UnknownKey>,
    },
    /// The channel's head is at `at` already, and there is nothing to
    /// sign: the chain the store's claims project brought, and the store
    /// brought to the promotion chain, its answer beside; and how the head
    /// stands where it is a person's move.
    There {
        channel: ChannelName,
        component: ComponentName,
        at: Moved,
        #[serde(serialize_with = "one_answer")]
        store: SeamResult<Mirrored>,
        #[serde(skip_serializing_if = "Option::is_none")]
        waits: Option<Waits>,
        #[serde(skip_serializing_if = "Option::is_none")]
        stands: Option<Stands>,
        /// Each key that a policy below the head, the counted one or the
        /// one at the judging revision, was read without.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        unknown_keys: Vec<UnknownKey>,
    },
}

/// The statement a member signs: the promotion claim's in-toto statement,
/// its payload type and its payload's text, exactly the bytes a signature
/// over it covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Statement {
    pub payload_type: String,
    pub payload: String,
}

impl Statement {
    /// The bytes a person's key signs, in standard base64: DSSE's encoding
    /// of the payload's type and the payload
    /// (a-person-signs-each-act-with-the-key-itself).
    pub fn signs(&self) -> String {
        STANDARD.encode(pae(&self.payload_type, self.payload.as_bytes()))
    }
}

/// What the record of a signed move is given: the branch whose landed
/// head holds the policy, the envelope a member signed, as made, and the
/// moment of the act.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RecordAsk {
    pub branch: Branch,
    #[serde(with = "timber_seams::envelope::text")]
    pub envelope: Envelope,
    pub at: u64,
}

/// What a promotion answers, with how the store was brought to the
/// promotion chain beside it, which a store write that failed after the drive store
/// held the promotion does not undo
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved); a
/// person's move recorded names the change of the channel's approvers
/// that waits, where one does
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it),
/// and how it stands
/// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "promoted", rename_all = "snake_case")]
pub enum Promoted {
    /// The drive store holds `claim`, the promotion of `channel` `from` the
    /// version its head was at, none for its first, `to` the version
    /// asked, after `predecessor`, under `policy`.
    Moved {
        channel: ChannelName,
        component: ComponentName,
        to: Moved,
        from: Option<Moved>,
        claim: Digest,
        predecessor: Option<Digest>,
        policy: Satisfied,
        #[serde(serialize_with = "one_answer")]
        store: SeamResult<Mirrored>,
        #[serde(skip_serializing_if = "Option::is_none")]
        waits: Option<Waits>,
        #[serde(skip_serializing_if = "Option::is_none")]
        stands: Option<Stands>,
        /// Each key that a policy below the head, the counted one or the
        /// one at the judging revision, was read without.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        unknown_keys: Vec<UnknownKey>,
    },
    /// The channel's head is at `at` already, and nothing was appended.
    There {
        channel: ChannelName,
        component: ComponentName,
        at: Moved,
        #[serde(serialize_with = "one_answer")]
        store: SeamResult<Mirrored>,
        #[serde(skip_serializing_if = "Option::is_none")]
        waits: Option<Waits>,
        #[serde(skip_serializing_if = "Option::is_none")]
        stands: Option<Stands>,
        /// Each key that a policy below the head, the counted one or the
        /// one at the judging revision, was read without.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        unknown_keys: Vec<UnknownKey>,
    },
}

/// The store brought to a channel's chain: the envelopes of the claims
/// it did not hold, attached to the indexes they are about; how the
/// channel's name followed the head
/// (a-store-profile-declares-whether-its-names-take-a-condition), none
/// where the head is a person's move that does not count for good, so the
/// name was not moved; each person's move held back, with why: the head,
/// and one before it that may yet count for good
/// (a-release-moves-only-on-a-yes-that-counts-for-good); and the first refusal
/// of another store than the head's, an earlier version's, to take that
/// version's claim, which holds back nothing here
/// (a-published-version-stays-where-it-was-published).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mirrored {
    pub attached: Vec<Digest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Followed>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub held_back: Vec<HeldBack>,
    #[serde(
        serialize_with = "one_refusal_where_any",
        skip_serializing_if = "Option::is_none"
    )]
    pub refused: Option<SeamError>,
}

/// A move of a chain that the store does not follow, by its envelope's
/// digest, and why it does not count at a gate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeldBack {
    pub claim: Digest,
    #[serde(serialize_with = "one_refusal")]
    pub why: SeamError,
}

impl HeldBack {
    /// The move may yet count for good: it waits for its store's head or a
    /// policy's, or how it stands could not be read here.
    fn may_yet(&self) -> bool {
        match &self.why {
            SeamError::Refused(refused) => matches!(refused.why, Why::ActWaits { .. }),
            SeamError::Absent(_) | SeamError::Unreadable(_) => true,
        }
    }
}

/// A channel as its chain holds it: empty, which is an answer and not
/// an error, or at its head's version, with every promotion in order by
/// its envelope's digest; either with how the chain was read, an empty
/// one from the source or as last read, saying when
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Channel {
    Empty {
        read: Read,
    },
    At {
        #[serde(serialize_with = "one_promotion")]
        head: AskedMove,
        #[serde(serialize_with = "each_promotion")]
        chain: Vec<(Digest, AskedMove)>,
        read: Read,
    },
}

/// A move of a channel as a person is shown it: the promotion as its signer
/// made it, and beside it the signer that asked for it, which the envelope
/// names and the promotion does not
/// (the-asker-of-a-promotion-is-a-signer-the-gate-verified).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AskedMove {
    #[serde(flatten)]
    pub promotion: Promotion,
    /// None where the envelope names no one signer.
    pub asked_by: Option<SignerId>,
}

impl Deref for AskedMove {
    type Target = Promotion;

    fn deref(&self) -> &Promotion {
        &self.promotion
    }
}

impl AskedMove {
    /// `promotion`, which `envelope` holds: a person's move as asked by the
    /// key that made its one signature, named by its fingerprint, and every
    /// other as asked by the signer that its envelope names. No signature is
    /// verified.
    fn of(promotion: Promotion, envelope: &Envelope) -> AskedMove {
        let asked_by = envelope.sole().map(|made| {
            let key = (promotion.asker == Asker::Person).then(|| key_of(made));
            key.flatten().unwrap_or_else(|| made.signer.clone())
        });
        AskedMove {
            promotion,
            asked_by: asked_by.filter(|signer| !signer.as_str().is_empty()),
        }
    }
}

/// The store's answer in the one form every surface renders.
fn one_answer<S: Serializer>(
    answer: &SeamResult<Mirrored>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    answer_json(answer).serialize(serializer)
}

/// Why, in the one form every surface renders.
fn one_refusal<S: Serializer>(why: &SeamError, serializer: S) -> Result<S::Ok, S::Error> {
    answer_json::<()>(&Err(why.clone())).serialize(serializer)
}

/// [`one_refusal`] of `not`, or null where there is none.
pub(crate) fn one_refusal_where_any<S: Serializer>(
    not: &Option<SeamError>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let not = not.as_ref();
    not.map(|not| answer_json::<()>(&Err(not.clone())))
        .serialize(serializer)
}

/// A move as an answer shows it: the claim's body with its moment `at` as
/// text in UTC under `moved_at` in its place, and beside it who asked where
/// the move names that.
fn one_promotion<P, S>(promotion: &P, serializer: S) -> Result<S::Ok, S::Error>
where
    P: Serialize + Moment,
    S: Serializer,
{
    promotion_json(promotion).serialize(serializer)
}

fn promotion_json<P: Serialize + Moment>(promotion: &P) -> Value {
    timed(json!(promotion), "moved_at", promotion.moment())
}

/// What an answer shows as a move, by the moment it was made.
trait Moment {
    fn moment(&self) -> u64;
}

impl Moment for Promotion {
    fn moment(&self) -> u64 {
        self.at
    }
}

impl Moment for AskedMove {
    fn moment(&self) -> u64 {
        self.promotion.at
    }
}

/// Each promotion of a chain beside its claim's digest.
fn each_promotion<S: Serializer>(
    chain: &[(Digest, AskedMove)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(
        chain
            .iter()
            .map(|(claim, promotion)| (claim, promotion_json(promotion))),
    )
}

/// `body`, a claim's body as JSON, as an answer shows it: its own moment
/// `at` taken out, and `at` given as text in UTC under `name`, which says
/// what happened then (a-recorded-time-is-rfc-3339-in-a-field-named-at).
pub(crate) fn timed(mut body: Value, name: &str, at: u64) -> Value {
    if let Value::Object(members) = &mut body {
        members.remove("at");
        members.insert(name.into(), Value::String(utc(at)));
    }
    body
}

fn drive_store_source() -> Source {
    Source::new(Seam::DriveStore, BOUND)
}

/// The channel named `name` of `component` as the policy lists it at
/// `landed` ([`landed::listed`](crate::landed::listed)).
pub(crate) fn listed(
    seams: &Seams,
    landed: &Landed,
    name: &ChannelName,
    component: &ComponentName,
) -> SeamResult<DeclaredChannel> {
    crate::landed::listed(seams.policy.as_ref(), landed, name, component)
}

/// The claims of `channel`'s chain as the drive store holds them now, none
/// for a channel never promoted, refused naming a fork as the drive store
/// answers it
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head);
/// unreadable naming the chain, with the drive store's words, where the
/// drive store answered it as last read, whose head may be behind the one
/// held (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// a-name-moves-only-from-the-digest-it-is-expected-at).
pub(crate) fn held(drive_store: &dyn DriveStore, channel: &ChannelId) -> SeamResult<Vec<Envelope>> {
    match drive_store.chain(channel) {
        Ok(Chain {
            read: Read::Kept { said, .. },
            ..
        }) => Err(SeamError::unreadable(
            &drive_store_source(),
            format!("the chain of {channel}"),
            Some(said),
        )),
        Ok(chain) => Ok(chain.claims),
        Err(SeamError::Absent(_)) => Ok(Vec::new()),
        Err(not) => Err(not),
    }
}

/// A person's move asked, in this order: the channel found among those
/// the policy lists for the component
/// (a-channel-is-its-component-and-its-name) and its policy read at the
/// branch's landed head, then the move checked as every check checks it
/// but for its signature ([`prepare`]), and answered for a member to sign
/// (a-yes-that-moves-a-channel-is-the-members-signed-ask): nothing is
/// signed, appended, attached or named for it. A channel at the version
/// asked already is answered as there, with nothing to sign, the chain the
/// store's claims project brought and the store brought to the promotion chain, as
/// a move to where its channel is brings them
/// (timbers-gate-brings-a-channels-attached-chain-before-its-first-append);
/// but a channel whose head is a person's move that counts for nothing is
/// answered a move to sign after that head, even to its version, so an
/// approver repairs it. A refusal at any
/// step is the answer, nothing after it is done, and it is recorded
/// through the drive store as a refusal of the act `promote`, the one write an
/// ask makes ([`recorded`]).
pub fn promote(seams: &Seams, history: &History, ask: &PromoteAsk) -> SeamResult<Asked> {
    let newest = newest_known(seams, history, &ask.branch, &MOVE);
    promote_at(seams, history, ask, newest.map(|known| known.landed))
}

/// [`promote`] by the policy at `newest`, which the caller read as the newest
/// landing of the branch that is known, to say as of when it is
/// ([`crate::release::newest_known`]).
pub fn promote_at(
    seams: &Seams,
    history: &History,
    ask: &PromoteAsk,
    newest: SeamResult<Landed>,
) -> SeamResult<Asked> {
    let mut refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: judged_at(&newest, history, &ask.branch),
        component: ask.component.clone(),
        version: match &ask.to {
            To::Version(version) => Some(version.clone()),
            To::Back => None,
        },
        channel: Some(ask.channel.clone()),
        ..Refusing::of(Act::Promote, ask.at)
    };
    let answer = newest.and_then(|at_head| asking(seams, history, ask, at_head, &mut refusing));
    recorded(seams, answer, refusing)
}

/// The move `ask` names, unrecorded, `refusing` naming the component it
/// resolved.
fn asking(
    seams: &Seams,
    history: &History,
    ask: &PromoteAsk,
    at_head: Landed,
    refusing: &mut Refusing,
) -> SeamResult<Asked> {
    let found = found(seams, at_head, ask.component.as_ref(), &ask.channel)?;
    refusing.component = Some(found.component.name.clone());
    let own = |version: &Version| {
        let (policy, channel) = (seams.policy.as_ref(), &found.listed.channel);
        found
            .governed
            .takes(policy, &found.at_head, channel, version)
    };
    if let To::Version(version) = &ask.to {
        own(version)?;
    }
    let m = Move {
        branch: &ask.branch,
        at_head: &found.at_head,
        component: &found.component,
        listed: &found.listed,
        required: &found.required,
        asked: Asking::Person {
            to: &ask.to,
            from: ask.from.as_ref(),
        },
        at: ask.at,
    };

    // No member may sign a person's move of a channel whose counted
    // policy names no approver and lets no member claim a promotion, so the
    // move is refused before anything of the version is read; and a channel
    // an `after` makes moves by the policy's move alone
    // (a-yes-that-moves-a-channel-is-the-members-signed-ask,
    // a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it,
    // an-after-channel-moves-only-to-what-every-environment-last-reported).
    let counted = counted::counted(
        seams,
        history,
        &found.at_head,
        &found.listed.channel,
        &found.required,
    )?;
    check::members_for(m.listed, &counted.required(m.required))?;
    let mut unknown_keys = counted.unknown_keys.clone();

    let prepared = match prepare(seams, history, &m, Some(&counted), refusing)? {
        // The channel there already: nothing to sign, and nothing appended
        // but the chain the store's claims project, the store brought to
        // the drive store, as a move to where its channel is brings them.
        Ready::There { kept, at, stands } => {
            let channel = &m.listed.channel;
            kept.bring(seams, channel)?;
            also(&mut unknown_keys, kept.unknown_keys);
            return Ok(Asked::There {
                channel: channel.name.clone(),
                component: m.component.name.clone(),
                at,
                store: mirror(seams, history, m.at_head, m.listed, m.required),
                waits: counted.waits,
                unknown_keys,
                stands,
            });
        }
        Ready::Judged(prepared) => prepared,
        Ready::Wanting(w) => return Err(w.lacks.refused(&m.listed.channel)),
    };

    // The claim a member signs: a person's, naming no cause, its asker the
    // member its signature names
    // (the-asker-of-a-promotion-is-a-signer-the-gate-verified), the head
    // its predecessor, and the statement it is signed as.
    own(&prepared.to.version)?;
    let promotion = Promotion {
        channel: m.listed.channel.name.clone(),
        component: m.component.name.clone(),
        to: prepared.to.clone(),
        from: prepared.at.clone(),
        predecessor: prepared.last.as_ref().map(|(digest, _)| digest.clone()),
        asker: Asker::Person,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: m.at_head.revision().clone(),
            claims: prepared.claims,
        },
        at: m.at,
    };
    let payload = promotion
        .claim(prepared.revision)
        .naming(&names::origin(seams, m.branch)?, Some(&m.component.name))
        .payload();
    also(&mut unknown_keys, prepared.kept.unknown_keys);
    let statement = Statement {
        payload_type: IN_TOTO.into(),
        payload: String::from_utf8(payload).expect("a statement is UTF-8 JSON"),
    };
    Ok(Asked::Move {
        channel: promotion.channel.clone(),
        component: promotion.component.clone(),
        to: promotion.to.clone(),
        from: promotion.from.clone(),
        predecessor: promotion.predecessor.clone(),
        policy: promotion.policy.clone(),
        held_before: prepared.held_before,
        signs: statement.signs(),
        statement,
        promotion,
        waits: counted.waits,
        unknown_keys,
    })
}

/// A move a member signed recorded, in this order: its promotion read
/// from the envelope, refused unless it names `person` as its asker's
/// kind, and refused where it names a cause or one who asked
/// ([`Why::PersonsMoveFilled`]); the channel it names found among those
/// the policy lists at the
/// branch's landed head for its component, and its policy read there;
/// the channel's chain read; and the move checked as every check checks
/// it, as an apply does: its signature told through the channel's
/// approvers, a member's made in no run ([`check::signed`],
/// [`check::ran`]); one that is the chain's head already answered as
/// recorded, with how it stands, the store brought to the chain and nothing
/// appended; its key standing at the ledger's last head, refused naming the
/// key's fingerprint and why otherwise ([`check::Signed::counts`]); the
/// predecessor it names the chain's head, refused
/// [`Why::NotHead`] naming the head and the move otherwise and never
/// retried, the
/// member signing a move asked again; the move from where the head moved
/// the channel ([`check::moves_from`]); for a bound channel a version its
/// bound channel held ([`check::held_by`]), and for one bound to no other
/// the version's build record ([`Judging::built_for`]); and the index the
/// move names judged ([`Judging::judge_a_persons`]), no name
/// resolved. The chain the store's claims project brought, the envelope
/// appended as the member made it, never signed again or countersigned,
/// before the store is written, how it stands asked again by its place, and
/// the store brought to the promotion chain last, which follows the move only
/// once it counts for good ([`mirror`])
/// (a-yes-that-moves-a-channel-is-the-members-signed-ask,
/// timber-signs-only-what-its-own-party-observed,
/// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head). A
/// refusal at any step is the answer, nothing after it is done, and it is
/// recorded through the drive store as a refusal of the act `promote`: an
/// append the drive store refuses, of the walk or of the member's move, names
/// that promotion and the head, and the appends before it stand
/// (each-promotion-of-one-act-is-appended-after-its-own-predecessor).
pub fn record_signed(seams: &Seams, history: &History, ask: &RecordAsk) -> SeamResult<Promoted> {
    let newest = newest_known(seams, history, &ask.branch, &MOVE);
    record_signed_at(seams, history, ask, newest.map(|known| known.landed))
}

/// [`record_signed`] by the policy at `newest`, as [`promote_at`] takes it.
pub fn record_signed_at(
    seams: &Seams,
    history: &History,
    ask: &RecordAsk,
    newest: SeamResult<Landed>,
) -> SeamResult<Promoted> {
    let signed = Claim::from_envelope(&ask.envelope)
        .and_then(|claim| Some((Promotion::of(&claim)?, claim.revision)));
    let promotion = signed.as_ref().map(|(promotion, _)| promotion);
    let refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: judged_at(&newest, history, &ask.branch),
        component: promotion.as_ref().map(|p| p.component.clone()),
        version: promotion.as_ref().map(|p| p.to.version.clone()),
        channel: promotion.as_ref().map(|p| p.channel.clone()),
        index: promotion.as_ref().map(|p| p.to.index.clone()),
        ..Refusing::of(Act::Promote, ask.at)
    };
    let answer = recording(seams, history, ask, signed, newest);
    recorded(seams, answer, refusing)
}

/// The signed move `ask` gives, holding `promotion`, recorded and
/// unrecorded as a refusal.
fn recording(
    seams: &Seams,
    history: &History,
    ask: &RecordAsk,
    signed: Option<(Promotion, Revision)>,
    newest: SeamResult<Landed>,
) -> SeamResult<Promoted> {
    let envelope = &ask.envelope;
    let Some((promotion, revision)) = signed else {
        let digest = envelope.digest();
        return Err(SeamError::unreadable(
            &drive_store_source(),
            format!("the signed move {digest}"),
            Some(format!(
                "{digest} holds no promotion claim of timber's form"
            )),
        ));
    };
    if promotion.asker != Asker::Person {
        return Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::NotAPersonsMove {
                asker: promotion.asker,
            },
            None,
        ));
    }
    // No field of a person's move is a name its asker fills: its asker is
    // the member its signature names
    // (the-asker-of-a-promotion-is-a-signer-the-gate-verified).
    if let Some(cause) = promotion.cause {
        return Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::PersonsMoveFilled { cause },
            None,
        ));
    }
    let found = found(
        seams,
        newest?,
        Some(&promotion.component),
        &promotion.channel,
    )?;
    let channel = &found.listed.channel;
    let (policy, to) = (seams.policy.as_ref(), &promotion.to.version);
    found.governed.takes(policy, &found.at_head, channel, to)?;
    let counted = counted::counted(seams, history, &found.at_head, channel, &found.required)?;
    carry::hand_known_roots(seams, history, &found.at_head)?;
    let kept = kept(
        seams,
        history,
        &found.at_head,
        &found.listed,
        &found.required,
        Some(&counted),
    )?;
    let last = match kept.chain.last() {
        Some(envelope) => Some((envelope.digest(), promotion_of(channel, envelope)?)),
        None => None,
    };

    // The signature, a member's through the counted approvers, made in no
    // run (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    let signed = counted::signed(
        seams,
        &counted,
        &found.listed,
        &found.required,
        envelope,
        &promotion,
        None,
    )?;
    let promoters = found.required.promoted_by();
    // The statement is of this repository and this component
    // (each-claim-that-timber-signs-names-its-repository-and-its-component).
    let own = names::own(seams);
    names::held(
        envelope,
        &names::ReadFor {
            repository: &own,
            component: Some(&channel.component_name()),
        },
    )
    .map_err(names::asked_again)?;
    let governed = (&ask.branch, check::Reads::Landings);
    check::ran(
        &seams.signers,
        promoters,
        governed,
        signed.asker,
        &signed.made,
    )?;
    let following = || {
        mirror(
            seams,
            history,
            &found.at_head,
            &found.listed,
            &found.required,
        )
    };

    // The move given again while it is the chain's head: recorded already,
    // so nothing is appended, and the store follows it where it now counts
    // for good.
    let digest = envelope.digest();
    if last.as_ref().is_some_and(|(head, _)| *head == digest) {
        kept.bring(seams, channel)?;
        return Ok(Promoted::There {
            channel: promotion.channel,
            component: promotion.component,
            at: promotion.to,
            store: following(),
            waits: counted.waits,
            unknown_keys: counted.unknown_keys,
            stands: signed.stands,
        });
    }

    // Its key stands at the ledger's last head, and its signer's listing has
    // not ended, or nothing is appended.
    signed.counts()?;
    check::not_lapsed(&signed.made)?;

    // It is a move from now on, so it names the address that the repository
    // has now, which each test result beside it names.
    if let Some(NamedRepository::At(named)) = Claim::from_envelope(envelope).map(|c| c.names()) {
        if own.present()? != Some(&named) {
            return Err(names::asked_again(names::refused(MisnamedClaim {
                claim: digest,
                kind: ClaimKind::Promotion,
                why: Misnamed::Repository {
                    named,
                    read_for: names::Repository::called(&own)?,
                },
            })));
        }
    }

    // The predecessor it names the chain's head, and the move from where
    // the head moved the channel.
    let head = last.as_ref().map(|(digest, _)| digest.clone());
    if promotion.predecessor != head {
        return Err(SeamError::refused(
            &drive_store_source(),
            Why::NotHead {
                head,
                promotion: envelope.digest(),
            },
            Some(format!(
                "the signed move of {channel} follows {}; a member signs a move asked again",
                promotion
                    .predecessor
                    .as_ref()
                    .map_or("nothing".to_string(), Digest::to_string)
            )),
        ));
    }
    check::moves_from(channel, last.as_ref().map(|(_, p)| p), &promotion)?;

    // The version: for a bound channel one its bound channel held, for one
    // bound to no other its build record, and the index the move names
    // judged, no name resolved.
    check::held_by(
        &Counting::of(seams, history, &found.at_head),
        &found.listed,
        &promotion.to.index,
    )?;
    let subject = Subject::At(promotion.to.clone());
    let gathered = Gathered::of(
        seams,
        history,
        &check::Asked {
            branch: &ask.branch,
            at_head: &found.at_head,
            component: &found.component,
            subject: &subject,
            counted: None,
            at: promotion.at,
            acted: false,
        },
    );
    check::names_revision(&revision, gathered.located()?.landed.revision())?;
    let judging = gathered.read()?;
    judging.addressed(&gathered.checking())?;
    judging.built_for(
        &seams.signers,
        gathered.checking().repository,
        &ask.branch,
        &found.listed,
        &found.required,
        Asker::Person,
    )?;
    let earlier = gathered.held_in(&kept.chain, channel, &promotion.to.index);
    judging.judge_a_persons(&gathered.checking(), (channel, &found.required), earlier)?;
    let mut unknown_keys = counted.unknown_keys;
    also(&mut unknown_keys, judging.unknown_keys);

    // Held by the drive store as made, before the store is written, after the
    // chain the store's claims project where the drive store held none of it.
    kept.bring(seams, channel)?;
    let claim = seams
        .drive_store
        .append(channel, envelope, promotion.predecessor.as_ref())?;
    heads::after(seams);
    // How it stands by its place, now that the store holds it. It is
    // recorded whatever this answers, so where its place cannot be told it
    // stands as its key did before the append.
    let approvers = counted.approvers.signers();
    let stands = stands(seams, approvers, &signed.made, &claim)
        .ok()
        .or(signed.stands);
    let store = following();
    Ok(Promoted::Moved {
        channel: promotion.channel,
        component: promotion.component,
        to: promotion.to,
        from: promotion.from,
        claim,
        predecessor: promotion.predecessor,
        policy: promotion.policy,
        store,
        waits: counted.waits,
        unknown_keys,
        stands,
    })
}

/// A channel found for a move: the landed head that the caller read
/// (the-policy-is-read-from-a-landed-revision), the component it declares
/// named or the only one, the channel among those the policy lists for
/// the component, absent naming both where it lists none
/// (a-channel-is-its-component-and-its-name), refused where the branch's
/// policy does not govern it ([`Governed`]), and its policy at the
/// head, absent where none is declared for it.
pub(crate) struct Found {
    pub at_head: Landed,
    pub component: Component,
    pub listed: DeclaredChannel,
    pub required: Required,
    pub governed: Governed,
}

pub(crate) fn found(
    seams: &Seams,
    at_head: Landed,
    component: Option<&ComponentName>,
    channel: &ChannelName,
) -> SeamResult<Found> {
    let head = at_head.revision().clone();
    let declared = declared(seams.policy.as_ref(), &at_head)?;
    let component = chosen(&declared, component, &head)?.clone();
    let listed = listed(seams, &at_head, channel, &component.name)?;
    let governed = Governed::of(seams, at_head.branch())?;
    governed.channel(&listed.channel)?;
    governed.gate(seams.policy.as_ref(), &listed.channel)?;
    let audience = Audience::Channel(listed.channel.clone());
    let required =
        policy_at(seams.policy.as_ref(), &at_head, &audience).map_err(|not| match not {
            SeamError::Absent(a) => SeamError::absent(&a.source, format!("{} at {head}", a.what)),
            other => other,
        })?;
    Ok(Found {
        at_head,
        component,
        listed,
        required,
        governed,
    })
}

/// Who asks a move of a channel, and how the asking is judged.
pub(crate) enum Asking<'a> {
    /// A person's move `to` a version or back, the channel expected at
    /// `from` where given, which a member signs once it is asked
    /// (a-yes-that-moves-a-channel-is-the-members-signed-ask,
    /// a-channel-moves-only-from-the-version-it-is-at).
    Person {
        to: &'a To,
        from: Option<&'a Version>,
    },
    /// The policy's move, which a promoter makes, `to` the version and
    /// index a publish resolved or the installations' reports named, read
    /// with no name resolved; `signer`, the host's, one of the channel's
    /// promoters, recorded as who asked whatever approvers the channel
    /// names, and the claim naming `ci` and `cause`
    /// (a-channel-move-is-signed-by-whoever-makes-it,
    /// a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
    Policy {
        to: &'a Moved,
        cause: &'a Cause,
        signer: &'a SignerId,
    },
}

/// A move of a channel once the channel and its policy are read at the
/// branch's landed head: the branch, the head and the component, the
/// channel as the policy lists it and the policy for it, who asks, and
/// the moment of the act.
pub(crate) struct Move<'a> {
    pub branch: &'a Branch,
    pub at_head: &'a Landed,
    pub component: &'a Component,
    pub listed: &'a DeclaredChannel,
    pub required: &'a Required,
    pub asked: Asking<'a>,
    pub at: u64,
}

/// A move checked but for its signature, ready to sign or to answer: the
/// chain as the move acts on it and its head, where the channel is, the
/// version moved to, its tag's revision, the claims that counted, and the
/// earlier move that a person's goes back to.
struct Prepared {
    kept: Kept,
    last: Option<(Digest, Promotion)>,
    at: Option<Moved>,
    to: Moved,
    revision: Revision,
    claims: Vec<Digest>,
    held_before: Option<HeldBefore>,
}

/// What [`prepare`] answers: the channel at the version asked already,
/// with the chain as the move acts on it and how its head stands where a
/// person's ask found a person's move there, the move judged, or the version
/// found wanting a claim its policy requires.
enum Ready {
    There {
        kept: Kept,
        at: Moved,
        stands: Option<Stands>,
    },
    Judged(Prepared),
    Wanting(Wants),
}

/// A version the policy's move judged and found wanting: the version and
/// index judged, what it lacks: the first claim an artifact of it wants in
/// the policy's order, or each check of it that is not met; and each key
/// that a policy below the head was read without.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Wants {
    pub to: Moved,
    pub lacks: Lacks,
    pub unknown_keys: Vec<UnknownKey>,
}

impl Wants {
    /// What is wanted comes after the publish by its nature, so a move on
    /// a publish or on reports waits for it: a check of the version, which
    /// runs at its revision once it is asked for; or a claim asking
    /// something of an installation, a test naming the installation it ran
    /// on or a soak, which may yet hold as the installation runs the
    /// version (stable-moves-once-every-requirement-of-its-policy-holds).
    fn comes_later(&self) -> bool {
        match &self.lacks {
            Lacks::Checks { .. } => true,
            Lacks::Claim { wanting, .. } => {
                wanting.soak_time.is_some()
                    || (wanting.kind == ClaimKind::Test && wanting.installation.is_some())
            }
        }
    }

    /// The channel's answer: waiting where `every` wanting claim waits, as
    /// on the move on requirements, or where what is wanted comes later
    /// ([`Wants::comes_later`]), naming the version, the first requirement
    /// wanted and, for a soak, the time it ran, or each check not met;
    /// refused naming the claim otherwise, as every check refuses a version
    /// wanting one ([`check::refused`]). A version whose
    /// provenance names another policy than the one it is judged by is
    /// refused always, since no later claim mends it
    /// (each-check-of-a-move-works-out-the-acceptance). A wait signs,
    /// appends and records nothing (57).
    pub(crate) fn answered(self, channel: &ChannelId, every: bool) -> SeamResult<After> {
        let another_policy = matches!(
            &self.lacks,
            Lacks::Claim {
                why: WhyWanting::OtherPolicy { .. },
                ..
            }
        );
        if another_policy || (!every && !self.comes_later()) {
            return Err(self.lacks.refused(channel));
        }
        let (wanting, ran, checks) = match self.lacks {
            Lacks::Claim { wanting, why, .. } => match why {
                WhyWanting::Soaking { ran } => (wanting, ran, vec![]),
                _ => (wanting, None, vec![]),
            },
            Lacks::Checks {
                wanting, checks, ..
            } => (wanting, None, checks),
        };
        Ok(After::Waits {
            waits: timber_seams::Waits {
                version: self.to.version,
                index: self.to.index,
                wanting,
                ran,
                checks,
            },
            unknown_keys: self.unknown_keys,
        })
    }
}

/// What the policy's move of a channel came to: moved or there already,
/// or its version found wanting a claim, which the caller answers
/// ([`Wants::answered`]).
pub(crate) enum Moving {
    Promoted(Promoted),
    Wants(Wants),
}

/// The one move of a channel a person's ask and the policy's move share,
/// once its signer's list is asked: the chain's head read from the drive store
/// itself, the version's name resolved in the store before anything of it
/// is read where an asker names it
/// (every-act-resolves-a-name-to-a-digest-first), the channel moved only
/// from where it is (a-channel-moves-only-from-the-version-it-is-at) and,
/// where bound, only to a version its bound channel held
/// (a-channel-is-its-component-and-its-name), the version's build record
/// where the move's kind asks it ([`Judging::built_for`]), and the
/// version judged. A refusal at any step is the answer, and nothing after
/// it is done. `refusing` names the version once it is known, a move
/// back's as the chain names it among them, so a refusal after is
/// recorded naming it. The channel is there already only where its head
/// counts ([`head_counts`]), whoever asks, `counted` being the channel's
/// counted policy where the caller has it; a head that counts for nothing is
/// moved from as any other, to its own version too
/// (each-apply-checks-the-whole-move-it-runs).
fn prepare(
    seams: &Seams,
    history: &History,
    m: &Move<'_>,
    counted: Option<&Counted>,
    refusing: &mut Refusing,
) -> SeamResult<Ready> {
    let channel = &m.listed.channel;
    let component = m.component;

    // The chain, read from the drive store itself, and its head
    // (a-promotion-is-appended-only-after-its-predecessor-is-the-head);
    // where the drive store holds none of it while the channel's name in the
    // store names an index, the chain the claims attached there project,
    // brought into the drive store with the move
    // (timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
    carry::hand_known_roots(seams, history, m.at_head)?;
    let mut kept = kept(seams, history, m.at_head, m.listed, m.required, counted)?;
    let last = match kept.chain.last() {
        Some(envelope) => Some((envelope.digest(), promotion_of(channel, envelope)?)),
        None => None,
    };
    let at = last.as_ref().map(|(_, p)| p.to.clone());

    // The version, its name resolved in the store where an asker names
    // it (every-act-resolves-a-name-to-a-digest-first), or the index the
    // policy's move was given read with no name resolved, and its tag's
    // revision, landed (publish-refuses-a-revision-that-has-not-landed).
    let subject = match &m.asked {
        Asking::Person {
            to: To::Version(version),
            ..
        } => Subject::Named(version.clone()),
        Asking::Person { to: To::Back, .. } => Subject::Named(
            last.as_ref()
                .and_then(|(_, p)| p.from.as_ref())
                .map(|from| from.version.clone())
                .ok_or_else(|| {
                    SeamError::absent(
                        &drive_store_source(),
                        format!("a version {channel} moved from"),
                    )
                })?,
        ),
        Asking::Policy { to, .. } => Subject::At((*to).clone()),
    };
    refusing.version = Some(match &subject {
        Subject::Named(version) | Subject::At(Moved { version, .. }) => version.clone(),
    });
    let gathered = Gathered::of(
        seams,
        history,
        &check::Asked {
            branch: m.branch,
            at_head: m.at_head,
            component,
            subject: &subject,
            counted: None,
            at: m.at,
            acted: matches!(m.asked, Asking::Policy { .. }),
        },
    );
    let judging = gathered.read()?;
    also(&mut kept.unknown_keys, judging.unknown_keys.clone());
    let revision = judging.revision.clone();
    let to = Moved {
        version: judging.version.clone(),
        index: judging.index.clone(),
    };

    // The version the asker expects the channel at
    // (a-channel-moves-only-from-the-version-it-is-at).
    if let Asking::Person {
        from: Some(from), ..
    } = &m.asked
    {
        if at.as_ref().map(|a| &a.version) != Some(*from) {
            return Err(SeamError::refused(
                &drive_store_source(),
                Why::ChannelAt {
                    channel: channel.clone(),
                    at,
                },
                None,
            ));
        }
    }

    // The channel there already, by a head that counts.
    if let Some(at) = at.as_ref().filter(|a| a.index == to.index) {
        let of = (m.listed, m.required);
        let head = head_counts(seams, history, m.at_head, of, counted, &kept.chain)?;
        if let HeadCounts::Yes(stands, unknown_keys) = head {
            also(&mut kept.unknown_keys, unknown_keys);
            return Ok(Ready::There {
                kept,
                at: at.clone(),
                stands,
            });
        }
    }

    // A bound channel takes only what its bound channel, of its own
    // component, held, as every check of a move tells it
    // ([`check::held_by`]; a-channel-is-its-component-and-its-name).
    let bound = Counting::of(seams, history, m.at_head);
    check::held_by(&bound, m.listed, &to.index)?;

    // For the policy's move, and a person's of a channel bound to no
    // other, the version's build record: each artifact built from the
    // version's revision by one of the channel's promoters
    // ([`Judging::built_for`])
    // (a-channel-move-is-signed-by-whoever-makes-it,
    // offering-is-never-trusting).
    let kind = match &m.asked {
        Asking::Person { .. } => Asker::Person,
        Asking::Policy { .. } => Asker::Ci,
    };
    // And its build records name an address, whoever asks and whatever the
    // channel requires ([`Judging::addressed`]).
    judging.addressed(&gathered.checking())?;
    judging
        .built_for(
            &seams.signers,
            gathered.checking().repository,
            m.branch,
            m.listed,
            m.required,
            kind,
        )
        .map_err(|not| builder_dropped(seams, history, m, &gathered, (&kept.chain, &to), not))?;

    // The version judged artifact by artifact against the claims each
    // version requires and then the channel's own, as every check judges
    // it ([`check::judge`])
    // (a-claim-counts-only-through-a-signer-the-policy-names); one wanting
    // a claim answered so, for the caller to wait or refuse. A person's move
    // to a version that the channel held before asks for their approval and
    // the version's own proof ([`Judging::judge_a_persons`])
    // (stable-moves-once-every-requirement-of-its-policy-holds).
    let (claims, held_before) = match &m.asked {
        Asking::Person { .. } => {
            let earlier = gathered.held_in(&kept.chain, channel, &to.index);
            judging.judge_a_persons(&gathered.checking(), (channel, m.required), earlier)?
        }
        Asking::Policy { cause, .. } => {
            let back = check::back(at.as_ref(), &to);
            let under = check::for_cause(m.required, Some(cause), back);
            let count = judging.judge(&gathered.checking(), (channel, &under))?;
            match count.claims() {
                Ok(claims) => (claims, None),
                Err(lacks) => {
                    return Ok(Ready::Wanting(Wants {
                        to,
                        lacks,
                        unknown_keys: kept.unknown_keys,
                    }))
                }
            }
        }
    };
    Ok(Ready::Judged(Prepared {
        kept,
        last,
        at,
        to,
        revision,
        claims,
        held_before,
    }))
}

/// Whether the head of a channel's chain counts where a move to the version
/// it is at is asked: with how it stands where it is a person's move, and
/// each key that the counted policy worked out for it was read without.
pub(crate) enum HeadCounts {
    Yes(Option<Stands>, Vec<UnknownKey>),
    ForNothing,
}

/// Whether the head of `chain`, `listed`'s channel's, counts on its host:
/// told as every check of a recorded move tells it, whatever its body says,
/// a person's for good or while it waits ([`Moves::counts`]). One refused
/// counts for nothing, and so does the head of an empty chain; what cannot be
/// read is the answer, since a move is never made anew over a head that may
/// count. `counted` is the channel's counted policy where the caller, a
/// person's ask, has it. The policy's move of a person's head works it out,
/// and where that or the standing cannot be read, as in a CI job, the head
/// may count, so it is taken as one that does.
pub(crate) fn head_counts(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    (listed, required): (&DeclaredChannel, &Required),
    counted: Option<&Counted>,
    chain: &[Envelope],
) -> SeamResult<HeadCounts> {
    let Some(envelope) = chain.last() else {
        return Ok(HeadCounts::ForNothing);
    };
    let promotion = promotion_of(&listed.channel, envelope)?;
    let by_person = promotion.asker == Asker::Person;
    let moves = Moves::of(seams, history, at_head, listed, required).through(counted);
    match moves.counts(envelope, &promotion) {
        Ok(signed) => Ok(HeadCounts::Yes(signed.stands, moves.unknown_keys())),
        Err(SeamError::Refused(_)) => Ok(HeadCounts::ForNothing),
        Err(_) if by_person && counted.is_none() => Ok(HeadCounts::Yes(None, Vec::new())),
        Err(not) => Err(not),
    }
}

/// `not`, with, where it refuses a move back to `to`, a version that a move
/// of `chain` took the channel to, since no promoter made an artifact's build
/// record, the signer that made it and the head has dropped, and the lines
/// that list it again ([`dropped`]).
fn builder_dropped(
    seams: &Seams,
    history: &History,
    m: &Move<'_>,
    gathered: &Gathered<'_>,
    (chain, to): (&[Envelope], &Moved),
    not: SeamError,
) -> SeamError {
    let SeamError::Refused(mut refused) = not else {
        return not;
    };
    if let Why::BuildRecord {
        artifact,
        why: Unbuilt::NoProvenance | Unbuilt::NoPromotersProvenance,
        ..
    } = &refused.why
    {
        let channel = &m.listed.channel;
        let again = || {
            let (moved, revision) = chain
                .iter()
                .rev()
                .filter_map(|envelope| check::move_of(channel, envelope).ok())
                .find(|(moved, _)| moved.to.index == to.index)?;
            let named = &moved.policy.revision;
            let there = check::policy_of_move(seams, history, m.at_head, named, &revision).ok()?;
            let own = gathered.claims_of(artifact).ok()?;
            own.iter()
                .filter(|envelope| {
                    Claim::from_envelope(envelope)
                        .is_some_and(|claim| claim.kind == ClaimKind::Provenance)
                })
                .filter_map(|envelope| envelope.sole())
                .find_map(|made| {
                    let revisions = (m.at_head, &there);
                    dropped(seams, revisions, &made.signer, channel, &to.version)
                })
        };
        if let Some(again) = again() {
            refused.said = Some(again);
        }
    }
    SeamError::Refused(refused)
}

/// The policy's move of a channel, which an executor that the policy trusts
/// makes: its signer one of the channel's promoters, its cause fitting how the channel
/// moves, checked before the chain is read ([`check::may_sign`]); then the
/// move checked ([`prepare`]), the claim naming `ci` and its cause,
/// signed by the host's signer, told as every check tells it, and
/// appended naming the head as predecessor before anything is written to
/// the store
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved), the
/// store brought to the promotion chain last
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head). A
/// channel at the version already has the chain the store's claims
/// project brought and the store brought to it, and nothing appended. A
/// refusal at any step is the answer, nothing after it is done, and
/// nothing is retried
/// (a-name-moves-only-from-the-digest-it-is-expected-at): an append the
/// drive store refuses, of the walk or of the move's own promotion, is
/// answered naming that promotion and the head, and the appends before
/// it stand
/// (each-promotion-of-one-act-is-appended-after-its-own-predecessor). A
/// version found wanting a claim is answered so, nothing signed or
/// appended, for the caller to wait or refuse ([`Wants::answered`]).
pub(crate) fn moved(
    seams: &Seams,
    history: &History,
    m: &Move<'_>,
    refusing: &mut Refusing,
) -> SeamResult<Moving> {
    let channel = &m.listed.channel;
    let component = m.component;
    let head = m.at_head.revision();
    let Asking::Policy {
        cause,
        signer: promoter,
        ..
    } = &m.asked
    else {
        return Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::Said,
            Some("a person's move is asked and recorded, never signed by a host".into()),
        ));
    };

    // The move's signer one of the channel's promoters, its cause fitting
    // how the channel moves, before anything of the channel is read
    // (a-channel-move-is-signed-by-whoever-makes-it,
    // an-after-channel-moves-only-to-what-every-environment-last-reported).
    check::may_sign(m.listed, m.required, promoter, Asker::Ci, Some(cause))?;

    let prepared = match prepare(seams, history, m, None, refusing)? {
        // The channel there already: nothing appended but the chain the
        // store's claims project, the store brought to the promotion chain.
        Ready::There { kept, at, .. } => {
            kept.bring(seams, channel)?;
            return Ok(Moving::Promoted(Promoted::There {
                channel: channel.name.clone(),
                component: component.name.clone(),
                at,
                store: mirror(seams, history, m.at_head, m.listed, m.required),
                waits: None,
                unknown_keys: kept.unknown_keys,
                stands: None,
            }));
        }
        Ready::Judged(prepared) => prepared,
        Ready::Wanting(wants) => return Ok(Moving::Wants(wants)),
    };

    // The claim, naming the head as its predecessor
    // (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
    // a-promotion-is-appended-only-after-its-predecessor-is-the-head),
    // signed as publish signs.
    let promotion = Promotion {
        channel: channel.name.clone(),
        component: component.name.clone(),
        to: prepared.to.clone(),
        from: prepared.at.clone(),
        predecessor: prepared.last.map(|(digest, _)| digest),
        asker: Asker::Ci,
        cause: Some((*cause).clone()),
        // Stated, and read by no check: the signature says who made it
        // (a-channels-policy-says-which-executors-it-trusts).
        executor: Some(Executor::open(promoter)),
        policy: Satisfied {
            revision: head.clone(),
            claims: prepared.claims,
        },
        at: m.at,
    };
    let envelope = names::sign(
        seams,
        promotion.claim(prepared.revision),
        &names::origin(seams, m.branch)?,
        Some(&component.name),
        promoter,
    )?;

    // The move told as every check of it tells it, before the drive store is
    // asked to append it: its signature by one the list its kind names
    // ([`check::signed`]), made as its kind is
    // ([`check::ran`]), by a listing that has not ended and a key that stands,
    // so no move is appended that no apply would count.
    // A host can name in `[signing]` a signer whose listing its key or
    // identity does not match, and a move's run is known only once it is
    // signed (a-channel-move-is-signed-by-whoever-makes-it).
    let signed = check::signed(seams, m.listed, m.required, &envelope, &promotion, None)?;
    let promoters = m.required.promoted_by();
    let governed = (m.branch, check::Reads::Landings);
    check::ran(
        &seams.signers,
        promoters,
        governed,
        signed.asker,
        &signed.made,
    )?;
    check::not_lapsed(&signed.made)?;
    check::by_a_standing_key(
        seams,
        Some(m.at_head.revision()),
        promoters,
        &envelope,
        &signed,
        check::MadeAt::Now,
    )?;

    // Held by the drive store before the store is written, after the chain
    // the store's claims project where the drive store held none of it, never
    // retried
    // (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
    // a-name-moves-only-from-the-digest-it-is-expected-at,
    // a-promotion-is-appended-only-after-its-predecessor-is-the-head,
    // timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
    prepared.kept.bring(seams, channel)?;
    let claim = seams
        .drive_store
        .append(channel, &envelope, promotion.predecessor.as_ref())?;
    heads::after(seams);

    // The store brought to the promotion chain, its answer beside
    // (a-store-profile-declares-whether-its-names-take-a-condition).
    let store = mirror(seams, history, m.at_head, m.listed, m.required);
    Ok(Moving::Promoted(Promoted::Moved {
        channel: promotion.channel,
        component: promotion.component,
        to: promotion.to,
        from: promotion.from,
        claim,
        predecessor: promotion.predecessor,
        policy: promotion.policy,
        store,
        waits: None,
        unknown_keys: prepared.kept.unknown_keys,
        stands: None,
    }))
}

/// A channel's chain as a move acts on it: the claims the drive store holds,
/// or, where it holds none while the channel's name in the store names an
/// index, the claims attached in the store project, each counted, which
/// the drive store is not yet appended
/// (timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
pub(crate) struct Kept {
    pub chain: Vec<Envelope>,
    attached: Vec<attached::Link>,
    /// Each key that the counted policy was read without, where the walk
    /// worked one out to count a person's move among those claims, and, once
    /// the version is read ([`prepare`]), those of the policy at its judging
    /// revision.
    unknown_keys: Vec<UnknownKey>,
}

impl Kept {
    /// The claims the store's claims project, appended to the drive store as
    /// signed, in order, each after its predecessor: nothing where the
    /// drive store held the chain already. A move calls it only once its
    /// promotion is to be appended, or the channel is at its index already,
    /// so a promotion refused or answered absent appends nothing. It stops
    /// at the first append the drive store refuses and answers that refusal,
    /// which names the claim refused and the head; the appends before it
    /// stand, and nothing is undone or retried, since no drive store holds
    /// several appends as one
    /// (each-promotion-of-one-act-is-appended-after-its-own-predecessor).
    pub(crate) fn bring(&self, seams: &Seams, channel: &ChannelId) -> SeamResult<()> {
        for link in &self.attached {
            seams.drive_store.append(
                channel,
                &link.envelope,
                link.promotion.predecessor.as_ref(),
            )?;
            heads::after(seams);
        }
        Ok(())
    }
}

/// `channel`'s chain as a move acts on it, the policy's or a person's,
/// the one walk both call: read from the drive store itself ([`held`]); where
/// the drive store holds none of it while the channel's name in the store
/// names an index, the chain the claims attached there project, walked
/// back ([`attached::walk`]) and each claim counted through the signers
/// the channel's policy, `required`, names for the kind of move it names
/// ([`check::signed`]), a person's through the channel's counted
/// approvers, `counted` where given and worked out where not
/// ([`counted::signed`]), made as its kind is on the branch of
/// `at_head` ([`check::ran`]) and, a person's, standing for good or waiting
/// ([`check::Signed::counts`]), and its version held to each check that the
/// channel required by the policy that the move names
/// ([`Counting::met_its_checks`]), but for a person's move to a version that
/// an earlier claim of the walk moved to, which asks for their approval alone:
/// a claim that names no asker's kind or does not count
/// refuses the move naming it and its signer, and a fork among them naming
/// both; nothing is appended either way, and the walk is appended only
/// with the move's own promotion ([`Kept::bring`])
/// (timbers-gate-brings-a-channels-attached-chain-before-its-first-append,
/// a-channel-move-is-signed-by-whoever-makes-it,
/// a-claim-counts-only-through-a-signer-the-policy-names,
/// offering-is-never-trusting).
pub(crate) fn kept(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    listed: &DeclaredChannel,
    required: &Required,
    counted: Option<&Counted>,
) -> SeamResult<Kept> {
    let channel = &listed.channel;
    let chain = held(seams.drive_store.as_ref(), channel)?;
    if !chain.is_empty() {
        return Ok(Kept {
            chain,
            attached: Vec::new(),
            unknown_keys: Vec::new(),
        });
    }
    let Some(attached) = attached::walk(seams.store.as_ref(), channel)? else {
        return Ok(Kept {
            chain,
            attached: Vec::new(),
            unknown_keys: Vec::new(),
        });
    };
    let moves = Moves::of(seams, history, at_head, listed, required).through(counted);
    let counting = Counting::of(seams, history, at_head);
    let mut unknown_keys = Vec::new();
    for (place, link) in attached.iter().enumerate() {
        let said = Some(format!(
            "the promotion {} attached to {} does not count",
            link.envelope.digest(),
            link.promotion.to.index
        ));
        let signed = moves.told(&link.envelope, &link.promotion, said.clone())?;
        signed.counts().map_err(|not| match not {
            SeamError::Refused(mut refused) => {
                refused.said = said.clone();
                SeamError::Refused(refused)
            }
            not => not,
        })?;
        // Each claim before this one counted, or the walk was refused there.
        let to = &link.promotion.to.index;
        let held_before = attached[..place]
            .iter()
            .any(|earlier| earlier.promotion.to.index == *to);
        if link.promotion.asker == Asker::Person && held_before {
            continue;
        }
        let named = check::move_of(channel, &link.envelope)?;
        let left_out = counting
            .met_its_checks(channel, &link.envelope, (&named.0, &named.1))
            .map_err(|not| match not {
                SeamError::Refused(mut refused) => {
                    let words = said.into_iter().chain(refused.said.take());
                    refused.said = Some(words.collect::<Vec<_>>().join("; "));
                    SeamError::Refused(refused)
                }
                not => not,
            })?;
        also(&mut unknown_keys, left_out);
    }
    also(&mut unknown_keys, moves.unknown_keys());
    Ok(Kept {
        chain: attached.iter().map(|link| link.envelope.clone()).collect(),
        attached,
        unknown_keys,
    })
}

/// The stores brought to the chain of `listed`'s channel as the drive store
/// holds it, once its head counts as every gate tells it, whatever its body
/// says: by its signature, a person's through the channel's counted
/// approvers at `at_head`, by its run, by its key and, a person's, for good
/// in the ledger, the signed policy that brought its signer too
/// ([`Moves::for_good`], a-release-moves-only-on-a-yes-that-counts-for-good).
/// A head that does not count is held back, the answer says why, and nothing
/// is written (each-apply-checks-the-whole-move-it-runs,
/// offering-is-never-trusting).
///
/// Then each claim of the chain not attached to the index it is about is
/// attached there, in the store the index's record names, and in no other
/// (a-published-version-stays-where-it-was-published,
/// an-attestation-is-kept-only-beside-its-digest). A claim before the head
/// is asked whether it counts only while it is not attached; one that does
/// not is passed over and holds back nothing after it, and one that may yet
/// count is said in the answer.
///
/// Then the channel's name is moved to the head's index in the store the
/// head's record names, from the index of the last move before it that the
/// store followed where that version's record names the same store, and from
/// where that store names it otherwise, a race lost on it reported and
/// repaired from the head read and checked anew, so a later move of the
/// channel is never written over ([`brought`])
/// (a-name-moves-only-from-the-digest-it-is-expected-at,
/// a-store-profile-declares-whether-its-names-take-a-condition). Where that
/// later head does not count, it is held back, and the name stays where the
/// store has it.
///
/// A store that takes no write answers in its own words, naming it, and
/// nothing is written to another in its place. Where that is the store of an
/// earlier move's version alone, as the registry an account has left, the
/// head's own store is brought to the chain all the same, and the refusal
/// stands beside that (a-published-version-stays-where-it-was-published). The
/// drive store is written nothing, and a chain it answers as last read writes
/// nothing to any store
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). A ledger
/// that cannot be read holds a person's move back too, so a CI job, which
/// holds none, brings the policy's own move and leaves a person's to a host
/// that can tell it.
pub fn mirror(
    seams: &Seams,
    history: &History,
    at_head: &Landed,
    listed: &DeclaredChannel,
    required: &Required,
) -> SeamResult<Mirrored> {
    let channel = &listed.channel;
    let drive_store = seams.drive_store.as_ref();
    let (mut attached, mut held_back) = (Vec::new(), Vec::new());
    let mut bring = |chain: Vec<Envelope>| {
        let moves = Moves::of(seams, history, at_head, listed, required);
        headed(
            seams,
            channel,
            &moves,
            &chain,
            (&mut attached, &mut held_back),
        )
    };
    let Some(Headed {
        mut claim,
        index,
        left,
        records,
        at,
        mut refused,
    }) = bring(held(drive_store, channel)?)?
    else {
        return Ok(Mirrored {
            attached,
            name: None,
            held_back,
            refused: None,
        });
    };
    let name = channel_name(channel);
    let expected = match left {
        None => None,
        Some(left) if stored::of_index_among(seams, &records, &left)?.name == at.name => Some(left),
        Some(_) => match at.store().resolve(&name) {
            Ok(there) => Some(there),
            Err(SeamError::Absent(_)) => None,
            Err(not) => return Err(not),
        },
    };
    // The index that the chain's head is about now, none where another store
    // holds it or the head does not count. A head recorded since the last read
    // is checked, and its claim attached, before a name moves to it.
    let mut newest = Some(index.clone());
    let mut waits = false;
    let now = || {
        let chain = held(drive_store, channel)?;
        let last = chain.last().map(Envelope::digest);
        if last.as_ref() != Some(&claim) {
            let later = bring(chain)?;
            waits = later.is_none();
            if let Some(later) = &later {
                refused = refused.take().or_else(|| later.refused.clone());
            }
            newest = later
                .filter(|later| later.at.name == at.name)
                .map(|later| later.index);
            claim = last.unwrap_or_else(|| claim.clone());
        }
        Ok(newest.clone())
    };
    let name = match brought(at.store(), &name, index, expected.as_ref(), now) {
        // The race was lost while a later head was recorded that does not
        // count, so no name moves on it.
        Err(SeamError::Refused(_)) if waits => None,
        answer => Some(answer?),
    };
    Ok(Mirrored {
        attached,
        name,
        held_back,
        refused,
    })
}

/// A chain's head once it counts and the store holds each claim of its chain
/// that counts, but for one that another store refused: its claim's digest,
/// the index that it is about, the index that the last move before it left
/// the channel's name at, the component's records, and the version in the
/// store its record names; and the first refusal of another store than that
/// one to take an earlier move's claim.
struct Headed<'a> {
    claim: Digest,
    index: Digest,
    left: Option<Digest>,
    records: Vec<Publish>,
    at: Stored<'a>,
    refused: Option<SeamError>,
}

/// The head of `chain`, `channel`'s, checked by `moves` before anything is
/// written, and each claim of the chain that counts attached where it is not,
/// its digest added to `attached`; `held_back` is each move that this read
/// holds back. None where the head is held back, with nothing written, and
/// absent for an empty chain.
fn headed<'a>(
    seams: &'a Seams,
    channel: &ChannelId,
    moves: &Moves<'_>,
    chain: &[Envelope],
    (attached, held_back): (&mut Vec<Digest>, &mut Vec<HeldBack>),
) -> SeamResult<Option<Headed<'a>>> {
    held_back.clear();
    let Some((last, before)) = chain.split_last() else {
        return Err(SeamError::absent(
            &drive_store_source(),
            format!("chain of {channel}"),
        ));
    };
    let (claim, promotion) = (last.digest(), promotion_of(channel, last)?);
    if let Err(why) = moves.for_good(last, &promotion) {
        held_back.push(HeldBack { claim, why });
        return Ok(None);
    }
    let records = stored::records(seams, &channel.component_name())?;
    let is_on = |index: &Digest, digest: &Digest| -> SeamResult<bool> {
        let to = stored::of_index_among(seams, &records, index)?;
        let on = to.store().claims_of(index)?;
        Ok(on.iter().any(|envelope| envelope.digest() == *digest))
    };
    let mut attach = |index: &Digest, envelope: &Envelope| -> SeamResult<()> {
        let to = stored::of_index_among(seams, &records, index)?;
        to.store().attach(index, envelope)?;
        let digest = envelope.digest();
        if !attached.contains(&digest) {
            attached.push(digest);
        }
        Ok(())
    };
    let index = promotion.to.index;
    let (mut left, mut refused) = (None, None);
    for envelope in before {
        let (digest, earlier) = (envelope.digest(), promotion_of(channel, envelope)?);
        if !is_on(&earlier.to.index, &digest)? {
            if let Err(why) = moves.for_good(envelope, &earlier) {
                let held = HeldBack { claim: digest, why };
                if held.may_yet() {
                    held_back.push(held);
                }
                continue;
            }
            match attach(&earlier.to.index, envelope) {
                Err(not @ SeamError::Refused(_))
                    if stored::of_index_among(seams, &records, &earlier.to.index)?.name
                        != stored::of_index_among(seams, &records, &index)?.name =>
                {
                    refused.get_or_insert(not);
                }
                answer => answer?,
            }
        }
        left = Some(earlier.to.index);
    }
    if !is_on(&index, &claim)? {
        attach(&index, last)?;
    }
    let at = stored::of_index_among(seams, &records, &index)?;
    Ok(Some(Headed {
        claim,
        index,
        left,
        records,
        at,
        refused,
    }))
}

/// `channel` as its chain holds it, asked of the drive store alone: nothing
/// of the store is read, and nothing is written
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). A
/// chain the drive store answers as last read is answered so, saying when
/// and with its words, an empty one among them, and one the drive store
/// answers absent is empty as the source holds it; a claim of it
/// holding no promotion of timber's form is unreadable naming its
/// digest. Each move is shown with who asked for it ([`AskedMove`]), and no
/// signer and no ledger is reached to tell it.
pub fn channel(drive_store: &dyn DriveStore, channel: &ChannelId) -> SeamResult<Channel> {
    Ok(channel_and_head(drive_store, channel)?.0)
}

/// `channel` as [`channel`] answers it, and beside it the move at its
/// chain's head as its signer made it, both from one read of the chain; no
/// move where the chain is empty.
pub(crate) fn channel_and_head(
    drive_store: &dyn DriveStore,
    channel: &ChannelId,
) -> SeamResult<(Channel, Option<HeadMove>)> {
    let chain = match drive_store.chain(channel) {
        Ok(chain) => chain,
        Err(SeamError::Absent(_)) => return Ok((Channel::Empty { read: Read::Source }, None)),
        Err(not) => return Err(not),
    };
    let mut read = Vec::new();
    for envelope in &chain.claims {
        let promotion = promotion_of(channel, envelope)?;
        read.push((envelope.digest(), AskedMove::of(promotion, envelope)));
    }
    let head = head_move(channel, &chain.claims)?;
    let at = match read.last() {
        None => Channel::Empty { read: chain.read },
        Some((_, head)) => Channel::At {
            head: head.clone(),
            chain: read,
            read: chain.read,
        },
    };
    Ok((at, head))
}

/// The move at the head of a channel's chain: its envelope, its promotion
/// as its signer made it, the revision its claim names, its number in the
/// chain, the first being 1, and the promotion before it, none where it is
/// the first.
pub(crate) struct HeadMove {
    pub envelope: Envelope,
    pub revision: Revision,
    pub number: u64,
    pub promotion: Promotion,
    pub before: Option<Promotion>,
}

/// The move at the head of `claims`, the chain of `channel`, none where it
/// holds none; unreadable naming the claim where one of the two read holds
/// no promotion of timber's form.
pub(crate) fn head_move(channel: &ChannelId, claims: &[Envelope]) -> SeamResult<Option<HeadMove>> {
    let Some((envelope, before)) = claims.split_last() else {
        return Ok(None);
    };
    let (promotion, revision) = check::move_of(channel, envelope)?;
    Ok(Some(HeadMove {
        promotion,
        revision,
        number: claims.len() as u64,
        before: before
            .last()
            .map(|envelope| promotion_of(channel, envelope))
            .transpose()?,
        envelope: envelope.clone(),
    }))
}

/// The fingerprint of the key that `made`, an SSH signature, carries, read
/// and not verified; none where it carries none.
fn key_of(made: &Signature) -> Option<SignerId> {
    let key = weir_sign::signing_key(std::str::from_utf8(&made.sig).ok()?)?;
    Some(SignerId::new(weir_sign::fingerprint(&key)))
}
