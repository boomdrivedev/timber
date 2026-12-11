//! The policy's move on a publish, `timber follow <version>`, which main's
//! CI job runs as a step of its own after its publish: each channel of the
//! version's component that follows each publish moved to the version's
//! index, a prerelease moving only those that take one, each judged as
//! every move is ([`check`](crate::check)) and signed by the host's
//! signer as one of the channel's promoters, naming `ci` and the publish
//! as its cause (a-channel-move-is-signed-by-whoever-makes-it,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing,
//! a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
//! A publish moves nothing, and nothing here starts on its own
//! (the-core-starts-nothing-after-an-offer-or-a-landing).
//!
//! The channels that follow each publish are learned through the policy
//! seam alone, its channels answer and the policy for each channel
//! listed, never a key of the policy file
//! (a-channel-is-its-component-and-its-name,
//! the-core-names-no-outside-system,
//! each-seam-is-reached-through-one-interface).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    Act, Audience, Branch, Cause, ChannelId, ComponentName, Digest, Moved, Moves, Revision,
    SeamError, SeamResult, Seams, SignerId, Version,
};

use crate::check::{self, Judging, Subject};
use crate::ledger::{moved, Asking, Move};
use crate::{
    answer_json, channels_at, chosen, declared, is_prerelease, policy_at, recorded, After, History,
    Landed, Refusing,
};

/// What the policy's move on a publish is asked: the version, of the one
/// component named or the only one declared, on the branch whose landed
/// head holds the policy; the identity of the host running it, which
/// signs each move as main's CI job and is recorded as who asked; and the
/// moment of the act, in seconds since the Unix epoch, so the core reads
/// no clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FollowPublish {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub version: Version,
    pub signer: SignerId,
    pub at: u64,
}

/// What the policy's move on a publish came to: the version, the index
/// its name resolved to (every-act-resolves-a-name-to-a-digest-first),
/// its revision, the branch's landed head the policy was read at, and
/// each channel of its component that follows each publish answered on
/// its own, in the channels answer's order
/// (a-channel-moves-only-from-the-version-it-is-at).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PublishFollowed {
    pub component: ComponentName,
    pub version: Version,
    pub index: Digest,
    pub revision: Revision,
    pub policy_at: Revision,
    #[serde(serialize_with = "each_channel")]
    pub channels: Vec<(ChannelId, SeamResult<After>)>,
}

/// Each channel's answer in the one form, naming its channel with its
/// component (a-channel-is-its-component-and-its-name).
fn each_channel<S: Serializer>(
    channels: &[(ChannelId, SeamResult<After>)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let answers: Vec<Value> = channels
        .iter()
        .map(|(channel, answer)| {
            let mut value = answer_json(answer);
            value["channel"] = json!(channel);
            value
        })
        .collect();
    answers.serialize(serializer)
}

/// The channels of `component` that the policy's channels answer at the
/// landed head says move on each publish, each as listed, in the answer's
/// order, leaving out those that take releases alone where `version` is a
/// prerelease (the-version-is-derived-from-history-after-the-landing);
/// the answer's own where it cannot be read, so nothing is moved
/// (a-channel-is-its-component-and-its-name).
pub fn following(
    seams: &Seams,
    landed: &Landed,
    component: &ComponentName,
    version: &Version,
) -> SeamResult<Vec<timber_seams::DeclaredChannel>> {
    let prerelease = is_prerelease(version);
    Ok(channels_at(seams.policy.as_ref(), landed)?
        .into_iter()
        .filter(|c| match c.moves {
            Moves::EachPublish { prereleases } => {
                c.channel.component_name() == *component && (prereleases || !prerelease)
            }
            Moves::Promotion | Moves::Bound { .. } => false,
        })
        .collect())
}

/// The version `ask` names, its name resolved to its index first and its
/// tag's revision landed, then each channel of its component that follows
/// each publish moved to that index by the one move every move makes
/// ([`moved`]): its signer checked for the policy's move, the version
/// judged against the claims each version requires and the channel's own,
/// signed naming `ci` and the publish as its cause, held by the ledger
/// before the store is written, and a channel there already appending
/// nothing (a-channel-move-is-signed-by-whoever-makes-it,
/// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved). Each
/// channel is answered on its own, and a refusal of one is recorded
/// through the keeper as a refusal of the act `promote`, naming the
/// channel, the version and the revision its policy was read at, the
/// keeper's words beside it where the record fails
/// (timbers-records-are-events-of-its-store-for-each-drive). A name that
/// names nothing, a revision not landed, several components and none
/// named, and a channels answer that cannot be read move nothing and are
/// the answer; a refusal of these, of the whole act, is recorded as a
/// refusal of the act `promote` naming the branch, its head and the
/// version, and no channel ([`recorded`]).
pub fn follow_publish(
    seams: &Seams,
    history: &History,
    ask: &FollowPublish,
) -> SeamResult<PublishFollowed> {
    let mut refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: history.head(&ask.branch).ok(),
        component: ask.component.clone(),
        version: Some(ask.version.clone()),
        ..Refusing::of(Act::Promote, ask.at)
    };
    let answer = publish_followed(seams, history, ask, &mut refusing);
    recorded(seams.ledger.as_ref(), answer, refusing)
}

/// The policy's move `ask` names, its refusals of the whole act
/// unrecorded, `refusing` naming the component and the index it resolved;
/// each channel's refusal recorded on its own.
fn publish_followed(
    seams: &Seams,
    history: &History,
    ask: &FollowPublish,
    refusing: &mut Refusing,
) -> SeamResult<PublishFollowed> {
    // The branch's head, landed
    // (the-policy-is-read-from-a-landed-revision), and the component it
    // declares (a-version-belongs-to-a-declared-component).
    let head = history.head(&ask.branch)?;
    let at_head = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let declared = declared(seams, &at_head)?;
    let component = chosen(&declared, ask.component.as_ref(), &head)?;
    refusing.component = Some(component.name.clone());

    // The version's name resolved, and its tag's revision landed, before
    // anything else of it is read (every-act-resolves-a-name-to-a-digest-first).
    let judging = Judging::read(
        seams,
        history,
        &check::Asked {
            branch: &ask.branch,
            at_head: &at_head,
            component,
            subject: &Subject::Named(ask.version.clone()),
            counted: &[],
        },
    )?;
    refusing.index = Some(judging.index.clone());
    let to = Moved {
        version: judging.version.clone(),
        index: judging.index.clone(),
    };
    let cause = Cause::Publish {
        revision: judging.revision.clone(),
        index: judging.index.clone(),
    };

    // The channels that follow each publish, read from the policy seam
    // (a-channel-is-its-component-and-its-name), each moved on its own.
    let channels = following(seams, &at_head, &component.name, &ask.version)?
        .into_iter()
        .map(|listed| {
            let mut refusing = Refusing {
                branch: Some(ask.branch.clone()),
                revision: Some(head.clone()),
                component: Some(component.name.clone()),
                version: Some(ask.version.clone()),
                channel: Some(listed.channel.name.clone()),
                index: Some(judging.index.clone()),
                ..Refusing::of(Act::Promote, ask.at)
            };
            let answer = policy_at(
                seams.policy.as_ref(),
                &at_head,
                &Audience::Channel(listed.channel.clone()),
            )
            .map_err(|not| match not {
                SeamError::Absent(a) => {
                    SeamError::absent(&a.source, format!("{} at {head}", a.what))
                }
                other => other,
            })
            .and_then(|required| {
                moved(
                    seams,
                    history,
                    &Move {
                        branch: &ask.branch,
                        at_head: &at_head,
                        component,
                        listed: &listed,
                        required: &required,
                        asked: Asking::Policy {
                            to: &to,
                            cause: &cause,
                            signer: &ask.signer,
                        },
                        at: ask.at,
                    },
                    &mut refusing,
                )
            })
            .map(After::Promoted);
            let answer = recorded(seams.ledger.as_ref(), answer, refusing);
            (listed.channel, answer)
        })
        .collect();

    Ok(PublishFollowed {
        component: component.name.clone(),
        version: ask.version.clone(),
        index: judging.index,
        revision: judging.revision,
        policy_at: head,
        channels,
    })
}
