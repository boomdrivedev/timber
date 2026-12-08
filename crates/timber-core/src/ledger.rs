//! `timber promote`: a channel moved to an accepted version of its
//! component by a promotion claim the host's signer makes, judged under
//! the channel's policy and its binding, held by the ledger before
//! anything is written to the store, and undone by a promotion back; the
//! store rewritten from the ledger; and a channel read from the ledger
//! alone (a-claim-counts-only-through-a-signer-the-policy-names,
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
//! The chain is reached through the ledger seam alone, and nothing here
//! names how a ledger holds it, a ref, a table or the store's own claims
//! (the-core-names-no-outside-system,
//! each-seam-is-reached-through-one-interface). The channel, how it moves
//! and who may sign its promotion are learned through the policy seam
//! alone, its channels answer and the policy for the channel
//! (a-channel-is-its-component-and-its-name). A chain the ledger answers
//! as last read is never moved from, and moves nothing in the store
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).

use serde::{Serialize, Serializer};
use timber_seams::{
    channel_name, Act, Approvers, AskedOf, Asker, Audience, Branch, Cause, Chain, ChannelId,
    ChannelName, Claim, ClaimKind, Component, ComponentName, DeclaredChannel, Digest, Envelope,
    Ledger, Moved, Moves, NamedSigner, Read, Required, RequiredClaim, Satisfied, Seam, SeamError,
    SeamResult, Seams, SignerId, Source, Store, Version, Why,
};

pub use timber_seams::Promotion;

use crate::attached;
use crate::carry;
use crate::check::{self, Judging, Subject};
use crate::{
    answer_json, channels_at, chosen, declared, follow, merged, policy_at, recorded, tell,
    Followed, History, Landed, Provenance, Refusing, BOUND,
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

/// What a promotion is asked: the channel and where it moves it, of the
/// one component named or the only one declared, the branch whose landed
/// head holds the policy, the version the asker expects the channel at
/// where it expects one (a-channel-moves-only-from-the-version-it-is-at),
/// the identity of the party running it, which signs and is recorded as
/// who asked
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved), and
/// the moment of the act, in seconds since the Unix epoch, so the core
/// reads no clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PromoteAsk {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub channel: ChannelName,
    pub to: To,
    pub from: Option<Version>,
    pub signer: SignerId,
    pub at: u64,
}

/// What a promotion answers, with how the store was brought to the
/// ledger beside it, which a store write that failed after the ledger
/// held the promotion does not undo
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "promoted", rename_all = "snake_case")]
pub enum Promoted {
    /// The ledger holds `claim`, the promotion of `channel` `from` the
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
    },
    /// The channel's head is at `at` already, and nothing was appended.
    There {
        channel: ChannelName,
        component: ComponentName,
        at: Moved,
        #[serde(serialize_with = "one_answer")]
        store: SeamResult<Mirrored>,
    },
}

/// The store brought to a channel's chain: the envelopes of the claims
/// it did not hold, attached to the indexes they are about, and how the
/// channel's name followed the head
/// (a-store-profile-declares-whether-its-names-take-a-condition).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mirrored {
    pub attached: Vec<Digest>,
    pub name: Followed,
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
        head: Promotion,
        chain: Vec<(Digest, Promotion)>,
        read: Read,
    },
}

/// The store's answer in the one form every surface renders.
fn one_answer<S: Serializer>(
    answer: &SeamResult<Mirrored>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    answer_json(answer).serialize(serializer)
}

fn ledger_source() -> Source {
    Source::new(Seam::Ledger, BOUND)
}

/// The channel named `name` of `component` as the policy lists it at
/// `landed`; absent naming both where it lists none
/// (a-channel-is-its-component-and-its-name).
pub(crate) fn listed(
    seams: &Seams,
    landed: &Landed,
    name: &ChannelName,
    component: &ComponentName,
) -> SeamResult<DeclaredChannel> {
    channels_at(seams.policy.as_ref(), landed)?
        .into_iter()
        .find(|c| c.channel.name == *name && c.channel.component_name() == *component)
        .ok_or_else(|| {
            SeamError::absent(
                &Source::new(Seam::Policy, BOUND),
                format!("channel {name} of {component} at {}", landed.revision()),
            )
        })
}

/// The claims of `channel`'s chain as the ledger holds them now, none
/// for a channel never promoted, refused naming a fork as the ledger
/// answers it
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head);
/// unreadable naming the chain, with the ledger's words, where the
/// ledger answered it as last read, whose head may be behind the one
/// held (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// a-name-moves-only-from-the-digest-it-is-expected-at).
pub(crate) fn held(ledger: &dyn Ledger, channel: &ChannelId) -> SeamResult<Vec<Envelope>> {
    match ledger.chain(channel) {
        Ok(Chain {
            read: Read::Kept { said, .. },
            ..
        }) => Err(SeamError::unreadable(
            &ledger_source(),
            format!("the chain of {channel}"),
            Some(said),
        )),
        Ok(chain) => Ok(chain.claims),
        Err(SeamError::Absent(_)) => Ok(Vec::new()),
        Err(not) => Err(not),
    }
}

/// The promotion `envelope` holds, unreadable naming its digest where it
/// holds no promotion claim of timber's form.
pub(crate) fn promotion_of(channel: &ChannelId, envelope: &Envelope) -> SeamResult<Promotion> {
    Claim::from_envelope(envelope)
        .as_ref()
        .and_then(Promotion::of)
        .ok_or_else(|| {
            let digest = envelope.digest();
            SeamError::unreadable(
                &ledger_source(),
                format!("the claim {digest} of the chain of {channel}"),
                Some(format!(
                    "{digest} holds no promotion claim of timber's form"
                )),
            )
        })
}

/// The promotion `ask` names, in this order: the channel found among
/// those the policy lists for the component
/// (a-channel-is-its-component-and-its-name) and its policy read at the
/// branch's landed head, then the move an asker asks of it ([`moved`])
/// (offering-is-never-trusting,
/// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// a-channel-moves-only-from-the-version-it-is-at,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head). A
/// refusal at any step is the answer, nothing after it is done, and
/// nothing is retried
/// (a-name-moves-only-from-the-digest-it-is-expected-at). A refusal is
/// recorded through the keeper as a refusal of the act `promote`, the
/// ledger's refusal of an append as not after the head among them, after
/// the answer is made ([`recorded`]).
pub fn promote(seams: &Seams, history: &History, ask: &PromoteAsk) -> SeamResult<Promoted> {
    let mut refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: history.head(&ask.branch).ok(),
        component: ask.component.clone(),
        version: match &ask.to {
            To::Version(version) => Some(version.clone()),
            To::Back => None,
        },
        channel: Some(ask.channel.clone()),
        ..Refusing::of(Act::Promote, ask.at)
    };
    let answer = promoting(seams, history, ask, &mut refusing);
    recorded(seams.ledger.as_ref(), answer, refusing)
}

/// The promotion `ask` names, unrecorded, `refusing` naming the
/// component it resolved.
fn promoting(
    seams: &Seams,
    history: &History,
    ask: &PromoteAsk,
    refusing: &mut Refusing,
) -> SeamResult<Promoted> {
    // The branch's head, landed
    // (the-policy-is-read-from-a-landed-revision), and the component it
    // declares.
    let head = history.head(&ask.branch)?;
    let at_head = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let declared = declared(seams, &at_head)?;
    let component = chosen(&declared, ask.component.as_ref(), &head)?;
    refusing.component = Some(component.name.clone());

    // The channel among those the policy lists for the component, absent
    // naming both where it lists none
    // (a-channel-is-its-component-and-its-name), and its policy at the
    // head; absent where none is declared for it.
    let listed = listed(seams, &at_head, &ask.channel, &component.name)?;
    let audience = Audience::Channel(listed.channel.clone());
    let required =
        policy_at(seams.policy.as_ref(), &at_head, &audience).map_err(|not| match not {
            SeamError::Absent(a) => SeamError::absent(&a.source, format!("{} at {head}", a.what)),
            other => other,
        })?;

    // 3 to 11: the move, as the asker asks it.
    moved(
        seams,
        history,
        &Move {
            branch: &ask.branch,
            at_head: &at_head,
            component,
            listed: &listed,
            required: &required,
            asked: Asked::By {
                to: &ask.to,
                from: ask.from.as_ref(),
                asker: &ask.signer,
            },
            at: ask.at,
        },
        refusing,
    )
}

/// Who asks a move of a channel, and how the asking is judged.
pub(crate) enum Asked<'a> {
    /// A promotion `to` a version or back, the channel expected at `from`
    /// where given, asked by `asker`, which must be one the channel's
    /// approvers admit and is recorded as who asked
    /// (offering-is-never-trusting,
    /// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
    /// a-channel-moves-only-from-the-version-it-is-at).
    By {
        to: &'a To,
        from: Option<&'a Version>,
        asker: &'a SignerId,
    },
    /// The policy's move, which main's CI job makes, `to` the version and
    /// index a publish resolved or the environments' reports named, read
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
    pub asked: Asked<'a>,
    pub at: u64,
}

/// The one move of a channel a promotion and the policy's move share: an
/// asked move of a channel an `after` makes refused, since the policy's
/// move alone moves it, and the policy's move's signer checked for its
/// kind before the chain is read ([`check::may_sign`]); then
/// (an-after-channel-moves-only-to-what-every-environment-last-reported),
/// the chain's head read from the ledger itself, the version's name
/// resolved in the store before anything of it is read
/// (every-act-resolves-a-name-to-a-digest-first), the channel moved only
/// from where it is (a-channel-moves-only-from-the-version-it-is-at)
/// and, where bound, only to a version its bound channel held
/// (a-channel-is-its-component-and-its-name), the asker one the
/// channel's approvers admit where an asker asks
/// (offering-is-never-trusting), judged, the host's signer one of the
/// channel's promoters, signed, and appended naming the head as
/// predecessor before anything is written to the store
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved), the
/// store brought to the ledger last
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head). A
/// refusal at any step is the answer, nothing after it is done, and
/// nothing is retried
/// (a-name-moves-only-from-the-digest-it-is-expected-at). `refusing`
/// names the version once it is known, a move back's as the chain names
/// it among them, so a refusal after is recorded naming it.
pub(crate) fn moved(
    seams: &Seams,
    history: &History,
    m: &Move<'_>,
    refusing: &mut Refusing,
) -> SeamResult<Promoted> {
    let channel = &m.listed.channel;
    let component = m.component;
    let head = m.at_head.revision();

    // The policy's move signed by one of the channel's promoters, its
    // cause fitting how the channel moves, before anything of it is read
    // (a-channel-move-is-signed-by-whoever-makes-it).
    if let Asked::Policy { cause, signer, .. } = &m.asked {
        check::may_sign(m.listed, m.required, signer, Some(Asker::Ci), Some(cause))?;
    }

    // A channel an `after` makes moved by no asking but the policy's
    // move, on the reports of the environments it comes after, refused
    // before anything of it is read (a-channel-is-its-component-and-its-name,
    // an-after-channel-moves-only-to-what-every-environment-last-reported).
    if let (Asked::By { .. }, Moves::Bound { after, .. }) = (&m.asked, &m.listed.moves) {
        if !after.is_empty() {
            return Err(SeamError::refused(
                &Source::new(Seam::Policy, BOUND),
                Why::MovesOnReports {
                    channel: channel.clone(),
                    after: after.clone(),
                },
                None,
            ));
        }
    }

    // The chain, read from the ledger itself, and its head
    // (a-promotion-is-appended-only-after-its-predecessor-is-the-head);
    // where the keeper holds none of it while the channel's name in the
    // store names an index, the chain the claims attached there project,
    // brought into the keeper first
    // (timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
    carry::hand_roots(seams, history, m.at_head)?;
    let kept = kept(seams, m.listed, m.required)?;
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
        Asked::By {
            to: To::Version(version),
            ..
        } => Subject::Named(version.clone()),
        Asked::By { to: To::Back, .. } => Subject::Named(
            last.as_ref()
                .and_then(|(_, p)| p.from.as_ref())
                .map(|from| from.version.clone())
                .ok_or_else(|| {
                    SeamError::absent(&ledger_source(), format!("a version {channel} moved from"))
                })?,
        ),
        Asked::Policy { to, .. } => Subject::At((*to).clone()),
    };
    refusing.version = Some(match &subject {
        Subject::Named(version) | Subject::At(Moved { version, .. }) => version.clone(),
    });
    let judging = Judging::read(
        seams,
        history,
        &check::Asked {
            branch: m.branch,
            at_head: m.at_head,
            component,
            subject: &subject,
            counted: &[],
        },
    )?;
    let revision = judging.revision.clone();
    let to = Moved {
        version: judging.version.clone(),
        index: judging.index.clone(),
    };

    // The version the asker expects the channel at
    // (a-channel-moves-only-from-the-version-it-is-at).
    if let Asked::By {
        from: Some(from), ..
    } = &m.asked
    {
        if at.as_ref().map(|a| &a.version) != Some(*from) {
            return Err(SeamError::refused(
                &ledger_source(),
                Why::ChannelAt {
                    channel: channel.clone(),
                    at,
                },
                None,
            ));
        }
    }

    // The channel there already: nothing appended but the chain the
    // store's claims project, the store brought to the ledger.
    if at.as_ref().is_some_and(|a| a.index == to.index) {
        kept.bring(seams.ledger.as_ref(), channel)?;
        return Ok(Promoted::There {
            channel: channel.name.clone(),
            component: component.name.clone(),
            at: to,
            store: mirror(seams.store.as_ref(), seams.ledger.as_ref(), channel),
        });
    }

    // A bound channel takes only what its bound channel, of its own
    // component, held (a-channel-is-its-component-and-its-name).
    if let Some(bound_to) = m.listed.bound_to() {
        if !held_by(seams.ledger.as_ref(), &bound_to, &to.index)? {
            return Err(SeamError::refused(
                &ledger_source(),
                Why::NeverHeld {
                    channel: channel.clone(),
                    bound_to,
                },
                None,
            ));
        }
    }

    // The asker one the channel's policy lets ask, where an asker asks,
    // the version judged, and the host's signer one the channel's policy
    // names among its promoters; the policy's move judged artifact by
    // artifact as every check is ([`check::judge`])
    // (a-claim-counts-only-through-a-signer-the-policy-names,
    // offering-is-never-trusting).
    let (asked_by, asker, cause, claims) = match &m.asked {
        Asked::By { asker, .. } => {
            may_ask(m.required, channel, asker)?;
            let claims = judge(seams, m.required, &to.index)?;
            may_promote(m.required, asker)?;
            (*asker, None, None, claims)
        }
        Asked::Policy { cause, signer, .. } => {
            let claims = judging.judge(seams, m.required)?.counted()?;
            (*signer, Some(Asker::Ci), Some((*cause).clone()), claims)
        }
    };

    // The claim, naming the head as its predecessor
    // (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
    // a-promotion-is-appended-only-after-its-predecessor-is-the-head),
    // signed as publish signs.
    let promotion = Promotion {
        channel: channel.name.clone(),
        component: component.name.clone(),
        to: to.clone(),
        from: at.clone(),
        predecessor: last.map(|(digest, _)| digest),
        asked_by: asked_by.clone(),
        asker,
        cause,
        policy: Satisfied {
            revision: head.clone(),
            claims,
        },
        at: m.at,
    };
    let signer = seams
        .signers
        .first()
        .ok_or_else(|| SeamError::absent(&Source::new(Seam::Signer, BOUND), "signer bound"))?;
    let envelope = signer.sign(&promotion.claim(revision), asked_by)?;

    // Held by the ledger before the store is written, after the chain
    // the store's claims project where the keeper held none of it, never
    // retried
    // (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
    // a-name-moves-only-from-the-digest-it-is-expected-at,
    // a-promotion-is-appended-only-after-its-predecessor-is-the-head,
    // timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
    kept.bring(seams.ledger.as_ref(), channel)?;
    let claim = seams
        .ledger
        .append(channel, &envelope, promotion.predecessor.as_ref())?;

    // The store brought to the ledger, its answer beside
    // (a-store-profile-declares-whether-its-names-take-a-condition).
    let store = mirror(seams.store.as_ref(), seams.ledger.as_ref(), channel);
    Ok(Promoted::Moved {
        channel: promotion.channel,
        component: promotion.component,
        to: promotion.to,
        from: promotion.from,
        claim,
        predecessor: promotion.predecessor,
        policy: promotion.policy,
        store,
    })
}

/// A channel's chain as a move acts on it: the claims the keeper holds,
/// or, where it holds none while the channel's name in the store names an
/// index, the claims attached in the store project, each counted, which
/// the keeper is not yet appended
/// (timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
pub(crate) struct Kept {
    pub chain: Vec<Envelope>,
    attached: Vec<attached::Link>,
}

impl Kept {
    /// The claims the store's claims project, appended to the keeper as
    /// signed, in order, each after its predecessor: nothing where the
    /// keeper held the chain already. A move calls it only once its
    /// promotion is to be appended, or the channel is at its index already,
    /// so a promotion refused or answered absent appends nothing.
    pub(crate) fn bring(&self, ledger: &dyn Ledger, channel: &ChannelId) -> SeamResult<()> {
        for link in &self.attached {
            ledger.append(channel, &link.envelope, link.promotion.predecessor.as_ref())?;
        }
        Ok(())
    }
}

/// `channel`'s chain as a move acts on it, the policy's or a person's,
/// the one walk both call: read from the ledger itself ([`held`]); where
/// the keeper holds none of it while the channel's name in the store
/// names an index, the chain the claims attached there project, walked
/// back ([`attached::walk`]) and each claim counted through the signers
/// the channel's policy, `required`, names for its kind of move
/// ([`check::signers_for`]): a claim that does not count refuses the move
/// naming it and its signer, and a fork among them naming both; nothing is
/// appended either way, and the walk is appended only with the move's own
/// promotion ([`Kept::bring`])
/// (timbers-gate-brings-a-channels-attached-chain-before-its-first-append,
/// a-channel-move-is-signed-by-whoever-makes-it,
/// a-claim-counts-only-through-a-signer-the-policy-names).
pub(crate) fn kept(
    seams: &Seams,
    listed: &DeclaredChannel,
    required: &Required,
) -> SeamResult<Kept> {
    let channel = &listed.channel;
    let chain = held(seams.ledger.as_ref(), channel)?;
    if !chain.is_empty() {
        return Ok(Kept {
            chain,
            attached: Vec::new(),
        });
    }
    let Some(attached) = attached::walk(seams.store.as_ref(), channel)? else {
        return Ok(Kept {
            chain,
            attached: Vec::new(),
        });
    };
    for link in &attached {
        let promotion = &link.promotion;
        let claimed = link
            .envelope
            .sole()
            .map_or_else(|| SignerId::new(""), |s| s.signer.clone());
        let said = Some(format!(
            "the promotion {} attached to {} does not count",
            link.envelope.digest(),
            promotion.to.index
        ));
        let signers = check::signers_for(
            listed,
            required,
            &claimed,
            promotion.asker,
            promotion.cause.as_ref(),
        )
        .map_err(|not| match not {
            SeamError::Refused(mut r) => {
                r.said = said.clone();
                SeamError::Refused(r)
            }
            other => other,
        })?;
        // Each signer the policy names for the claim's kind is one whose
        // move of it counts, whatever else it may claim.
        let signers: Vec<NamedSigner> = signers
            .iter()
            .cloned()
            .map(|mut signer| {
                if !signer.kinds.contains(&ClaimKind::Promotion) {
                    signer.kinds.push(ClaimKind::Promotion);
                }
                signer
            })
            .collect();
        let told = tell(
            seams,
            &signers,
            &promotion.to.index,
            &link.envelope,
            Some(ClaimKind::Promotion),
            None,
            None,
        )?;
        if !told.counts {
            let signer = told.made_by.unwrap_or(claimed);
            return Err(check::not_on(
                listed,
                &signer,
                promotion.asker,
                &signers,
                said,
            ));
        }
    }
    Ok(Kept {
        chain: attached.iter().map(|link| link.envelope.clone()).collect(),
        attached,
    })
}

/// Whether `index` is the subject of a promotion in `bound_to`'s chain,
/// whether or not the channel is still at it
/// (a-channel-is-its-component-and-its-name). A chain the ledger answers
/// as last read serves, since a chain only grows.
fn held_by(ledger: &dyn Ledger, bound_to: &ChannelId, index: &Digest) -> SeamResult<bool> {
    let claims = match ledger.chain(bound_to) {
        Ok(chain) => chain.claims,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    Ok(claims
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|claim| Promotion::of(&claim))
        .any(|promotion| promotion.to.index == *index))
}

fn wanting(wanted: &RequiredClaim) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Wanting {
            kind: wanted.kind,
            check: wanted.check.clone(),
            environment: wanted.environment.clone(),
            signers: wanted.signers.iter().map(|s| s.id.clone()).collect(),
        },
        None,
    )
}

/// The signers of `signers` that may claim `kind`, as a claim required.
fn of_kind(signers: &[NamedSigner], kind: ClaimKind) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        environment: None,
        signers: signers
            .iter()
            .filter(|s| s.kinds.contains(&kind))
            .cloned()
            .collect(),
        asked_of: AskedOf::Every,
    }
}

/// The digests of the envelopes on `index` that satisfy, in order, an
/// acceptance that counts under the channel's policy, whether or not the
/// policy lists one, then each claim the policy requires, its check where
/// it is a verdict and its environment where it is a report; refused
/// [`Why::Wanting`] naming the first found wanting and the signers that
/// may make it, so a report the policy lets nobody make is refused naming
/// its environment
/// (a-claim-counts-only-through-a-signer-the-policy-names,
/// absent-refused-and-unreadable-are-three-answers). Each attestation is
/// told as verify tells it, under the signers the policy names merged as
/// verify merges them, and counts for a claim required only when made by
/// a signer that claim names. Only the index's claims are judged: a claim
/// about a version is a claim about its index, and a report on it counts
/// only where it reports that index of the environment required.
pub fn judge(seams: &Seams, required: &Required, index: &Digest) -> SeamResult<Vec<Digest>> {
    let signers = merged(required);
    let mut told = Vec::new();
    for envelope in seams.store.claims_of(index)? {
        let claim = Claim::from_envelope(&envelope);
        let one = tell(
            seams,
            &signers,
            index,
            &envelope,
            claim.as_ref().map(|c| c.kind),
            None,
            None,
        )?;
        let carried_in = one.envelope.clone();
        told.push(one);
        let Some(provenance) = claim.as_ref().and_then(Provenance::of) else {
            continue;
        };
        for carried in &provenance.carried {
            told.push(tell(
                seams,
                &signers,
                index,
                &carried.envelope,
                Some(ClaimKind::Verdict),
                Some(carried.check.clone()),
                Some(carried_in.clone()),
            )?);
        }
    }

    let acceptance = of_kind(&signers, ClaimKind::Acceptance);
    let mut satisfied: Vec<Digest> = Vec::new();
    for wanted in std::iter::once(&acceptance).chain(required.claims()) {
        let found = told.iter().find(|t| {
            t.counts
                && t.kind == Some(wanted.kind)
                && (wanted.kind != ClaimKind::Verdict || t.check == wanted.check)
                && (wanted.kind != ClaimKind::Report
                    || (wanted.environment.is_some() && t.environment == wanted.environment))
                && t.made_by
                    .as_ref()
                    .is_some_and(|maker| wanted.signers.iter().any(|s| s.id == *maker))
        });
        match found {
            Some(t) if satisfied.contains(&t.envelope) => {}
            Some(t) => satisfied.push(t.envelope.clone()),
            None => return Err(wanting(wanted)),
        }
    }
    Ok(satisfied)
}

/// `asker`, the host's own signer while no identity provider stands
/// (the-asker-of-a-promotion-is-a-signer-the-gate-verified), is among
/// the signers the policy for `channel` lets ask, or the policy names
/// none, so any asker the gate verifies may; refused
/// [`Why::NotApprover`], naming the asker and who may ask, otherwise
/// (offering-is-never-trusting).
fn may_ask(required: &Required, channel: &ChannelId, asker: &SignerId) -> SeamResult<()> {
    let Some(approvers) = required.approvers().and_then(Approvers::named) else {
        return Ok(());
    };
    if approvers.iter().any(|s| s.id == *asker) {
        return Ok(());
    }
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::NotApprover {
            channel: channel.clone(),
            asker: asker.clone(),
            approvers: approvers.iter().map(|s| s.id.clone()).collect(),
        },
        None,
    ))
}

/// `signer` is among the signers the channel's policy names as its
/// promoters (a-claim-counts-only-through-a-signer-the-policy-names);
/// refused [`Why::Wanting`] a promotion, naming them, otherwise
/// (offering-is-never-trusting).
pub(crate) fn may_promote(required: &Required, signer: &SignerId) -> SeamResult<()> {
    if required.promoted_by().iter().any(|s| s.id == *signer) {
        Ok(())
    } else {
        Err(wanting(&RequiredClaim {
            kind: ClaimKind::Promotion,
            check: None,
            environment: None,
            signers: required.promoted_by().to_vec(),
            asked_of: AskedOf::Every,
        }))
    }
}

/// The store brought to `channel`'s chain as the ledger holds it: each
/// claim of the chain not attached to the index it is about attached,
/// then the channel's name moved to the head's index from the index the
/// head moved from, a race lost on it reported and repaired
/// (a-name-moves-only-from-the-digest-it-is-expected-at,
/// a-store-profile-declares-whether-its-names-take-a-condition). The
/// ledger is written nothing, and a chain it answers as last read
/// writes nothing to the store
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
pub fn mirror(store: &dyn Store, ledger: &dyn Ledger, channel: &ChannelId) -> SeamResult<Mirrored> {
    let mut attached = Vec::new();
    let mut head = None;
    for envelope in held(ledger, channel)? {
        let promotion = promotion_of(channel, &envelope)?;
        let digest = envelope.digest();
        let on = store.claims_of(&promotion.to.index)?;
        if !on.iter().any(|e| e.digest() == digest) {
            store.attach(&promotion.to.index, &envelope)?;
            attached.push(digest);
        }
        head = Some(promotion);
    }
    let Some(head) = head else {
        return Err(SeamError::absent(
            &ledger_source(),
            format!("chain of {channel}"),
        ));
    };
    let expected = head.from.as_ref().map(|from| &from.index);
    let name = follow(store, ledger, channel, &channel_name(channel), expected)?;
    Ok(Mirrored { attached, name })
}

/// `channel` as its chain holds it, asked of the ledger alone: nothing
/// of the store is read, and nothing is written
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). A
/// chain the ledger answers as last read is answered so, saying when
/// and with its words, an empty one among them, and one the ledger
/// answers absent is empty as the source holds it; a claim of it
/// holding no promotion of timber's form is unreadable naming its
/// digest.
pub fn channel(ledger: &dyn Ledger, channel: &ChannelId) -> SeamResult<Channel> {
    let chain = match ledger.chain(channel) {
        Ok(chain) => chain,
        Err(SeamError::Absent(_)) => return Ok(Channel::Empty { read: Read::Source }),
        Err(not) => return Err(not),
    };
    let mut read = Vec::new();
    for envelope in &chain.claims {
        read.push((envelope.digest(), promotion_of(channel, envelope)?));
    }
    Ok(match read.last() {
        None => Channel::Empty { read: chain.read },
        Some((_, head)) => Channel::At {
            head: head.clone(),
            chain: read,
            read: chain.read,
        },
    })
}
