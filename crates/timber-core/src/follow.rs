//! The policy's move on a publish, `timber follow <version>`, which a
//! host that signs as one of a channel's promoters, a computer or a
//! workflow, runs as a step of its own after a publish: each auto channel
//! of the version's component that comes after no installation moved to
//! the version's index, each judged as every move is
//! ([`check`](crate::check)) and signed by the host's signer as one of the
//! channel's promoters, naming `ci` and the publish as its cause
//! (a-channel-move-is-signed-by-whoever-makes-it,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing,
//! a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause,
//! every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
//! One bound to no other moves for a release, and for a prerelease only
//! where it takes prereleases; one bound to another moves after the
//! channel it is bound to, to the version where that channel's chain
//! holds it, and is left unanswered where that chain never held it
//! (a-channel-is-its-component-and-its-name). A manual channel moves by a
//! person's move alone. A version wanting a check its channel requires of
//! it, a test naming an installation, or a soak, waits, recording nothing,
//! since the check or the installation may yet run it; one wanting any
//! other claim is refused and recorded. A publish moves nothing, and nothing here starts on its own
//! (the-core-starts-nothing-after-an-offer-or-a-landing).
//!
//! The auto channels are learned through the policy seam alone, its
//! channels answer and the policy for each channel listed, never a key of
//! the policy file
//! (a-channel-is-its-component-and-its-name,
//! the-core-names-no-outside-system,
//! each-seam-is-reached-through-one-interface).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    Act, Audience, Branch, Cause, ChannelId, ComponentName, DeclaredChannel, Digest, Moved,
    PolicyChannels, Revision, SeamError, SeamResult, Seams, SignerId, Version, Why,
};

use crate::after::promotions;
use crate::check::{self, Subject};
use crate::moves::Counting;
use crate::promotion::{moved, Asking, Move, Moving};
use crate::release::{judged_at, newest_known, MOVE};
use crate::{
    answer_json, channels_at, chosen, declared, is_prerelease, policy_at, policy_channels_at,
    recorded, After, Governed, History, Landed, Refusing, VersionsOf,
};

/// What the policy's move on a publish is asked: the version, of the one
/// component named or the only one declared, on the branch whose newest
/// landing holds the policy; the identity of the host running it, which
/// signs each move as one of its channel's promoters and is recorded as who asked; and the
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
/// each auto channel of its component it moved answered on its own, in
/// the order [`following`] gives, a channel bound to another whose bound
/// channel never held the version left out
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
/// landed head says the policy's move moves on a publish, auto channels
/// that come after no installation, each as listed: one bound to none
/// where `version` is a release or it takes prereleases
/// (the-version-is-derived-from-history-after-the-landing), and one bound
/// to another whatever the version, since it takes what its bound channel
/// held. Each comes after the channel it is bound to where that one is
/// among them, and in the answer's order otherwise; a cycle, which the
/// profile refuses and a fake may script, is taken in the answer's order.
/// The answer's own where it cannot be read, so nothing is moved
/// (a-channel-is-its-component-and-its-name). Of another branch than the
/// default one, its own channel alone ([`Governed`]), which takes each version
/// of that branch, all of them prereleases. A version of one branch moves no
/// channel of another (each-bolt-moves-an-alpha-channel-of-its-own).
pub fn following(
    seams: &Seams,
    landed: &Landed,
    component: &ComponentName,
    version: &Version,
) -> SeamResult<Vec<DeclaredChannel>> {
    let of = VersionsOf::branch(seams.landing.as_ref(), landed.branch())?;
    let parsed = semver::Version::parse(version.as_str());
    if parsed.is_ok_and(|version| VersionsOf::version(&version) != of) {
        return Ok(Vec::new());
    }
    let governed = Governed::of(seams, landed.branch())?;
    let takes_it = !is_prerelease(version) || !governed.is_the_default();
    let PolicyChannels {
        in_force, patterns, ..
    } = policy_channels_at(seams.policy.as_ref(), landed)?;
    // A channel that a pattern makes takes its own branch's versions alone,
    // though the default branch's file writes it too.
    let is_a_branchs = |channel: &ChannelId| patterns.iter().any(|pattern| pattern.makes(channel));
    let mut left: Vec<DeclaredChannel> = in_force
        .into_iter()
        .filter(|c| governed.governs(&c.channel))
        .filter(|c| !governed.is_the_default() || !is_a_branchs(&c.channel))
        .filter(|c| {
            c.moves_on_publish()
                && c.channel.component_name() == *component
                && (c.promotes_from.is_some() || c.prereleases || takes_it)
        })
        .collect();
    let mut ordered = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let waits = |c: &DeclaredChannel| {
            c.bound_channel()
                .is_some_and(|to| left.iter().any(|other| other.channel == to))
        };
        let next = left.iter().position(|c| !waits(c)).unwrap_or(0);
        ordered.push(left.remove(next));
    }
    Ok(ordered)
}

/// What a person is told beside a publish of `branch`, or a move on one: the
/// channels that its policy moves on a publish, though the branch has no version,
/// and which branch decides. For a bolt, the channel of its own that its policy
/// lacks. None for the default branch and for a
/// branch with a channel of its own that its policy has, and none where a read
/// of it does not answer, since the act's own answer says that.
pub fn left_out(seams: &Seams, history: &History, branch: &Branch) -> Option<String> {
    if seams.landing.default_branch().ok()? == *branch {
        return None;
    }
    let governed = Governed::of(seams, branch).ok()?;
    let landed = newest_known(seams, history, branch, &MOVE).ok()?.landed;
    let channels = channels_at(seams.policy.as_ref(), &landed).ok()?;
    if let Some(lacks) = governed.lacks(&channels) {
        return Some(lacks);
    }
    let advice = governed.advice()?;
    let moves = channels.iter().filter(|c| c.moves_on_publish());
    let mut names: Vec<&str> = moves.map(|c| c.channel.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    (!names.is_empty()).then(|| {
        format!(
            "{branch} has no versions, so none moves these channels of its policy: {}. {advice}",
            names.join(", ")
        )
    })
}

/// The version `ask` names, its name resolved to its index first and its
/// tag's revision landed, then each auto channel of its component that
/// comes after no installation, in the order [`following`] gives, moved to
/// that index by the one move every move makes ([`moved`]): a channel
/// bound to another only where its bound channel's chain held the index,
/// read before it moves, so a move of that channel earlier in the same
/// run counts, and left out of the answer with nothing recorded where the
/// chain never held it ([`check::held_by`]); its signer checked for the
/// policy's move, the version
/// judged against the claims each version requires and the channel's own,
/// signed naming `ci` and the publish as its cause, held in the promotion chain
/// before the store is written, and a channel there already appending
/// nothing (a-channel-move-is-signed-by-whoever-makes-it,
/// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved). Each
/// channel is answered on its own, and a refusal of one is recorded
/// through the drive store as a refusal of the act `promote`, naming the
/// channel, the version and the revision its policy was read at, the
/// drive store's words beside it where the record fails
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
    let newest = newest_known(seams, history, &ask.branch, &MOVE);
    follow_publish_at(seams, history, ask, newest.map(|known| known.landed))
}

/// [`follow_publish`] by the policy at `newest`, which the caller read as the
/// newest landing of the branch that is known, to say as of when it is
/// ([`crate::release::newest_known`]).
pub fn follow_publish_at(
    seams: &Seams,
    history: &History,
    ask: &FollowPublish,
    newest: SeamResult<Landed>,
) -> SeamResult<PublishFollowed> {
    follow_as(seams, history, ask, Start::Asked, newest)
}

/// [`follow_publish`] for a publish that a clock may start again at one
/// commit ([`crate::release`]): a channel whose chain held the version and
/// was moved from it since is left out of the answer, with nothing recorded,
/// so a start of its own accord undoes no person's move. The policy is read at
/// `newest`, the branch's newest landing, and not at the checkout's own head of
/// the branch, which can be behind it.
pub(crate) fn follow_once(
    seams: &Seams,
    history: &History,
    ask: &FollowPublish,
    newest: &Landed,
) -> SeamResult<PublishFollowed> {
    follow_as(seams, history, ask, Start::Again, Ok(newest.clone()))
}

/// Whether the version's move is asked for by its name, or may be the start
/// again of a publish made before.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Start {
    Asked,
    Again,
}

fn follow_as(
    seams: &Seams,
    history: &History,
    ask: &FollowPublish,
    start: Start,
    head: SeamResult<Landed>,
) -> SeamResult<PublishFollowed> {
    let mut refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: judged_at(&head, history, &ask.branch),
        component: ask.component.clone(),
        version: Some(ask.version.clone()),
        ..Refusing::of(Act::Promote, ask.at)
    };
    let answer =
        head.and_then(|head| publish_followed(seams, history, ask, (start, head), &mut refusing));
    recorded(seams, answer, refusing)
}

/// Whether `channel`'s chain moved it to `index` and then to another.
fn moved_from(seams: &Seams, channel: &ChannelId, index: &Digest) -> SeamResult<bool> {
    let chain = promotions(seams.drive_store.as_ref(), channel)?;
    let at = chain.last().map(|(_, promotion)| &promotion.to.index);
    Ok(at != Some(index) && chain.iter().any(|(_, p)| p.to.index == *index))
}

/// The version the policy's move moves each channel to: its index, its
/// version and its tag's revision.
struct Found {
    index: Digest,
    version: Version,
    revision: Revision,
}

/// The policy's move `ask` names, under the policy at `at_head`, its refusals of
/// the whole act unrecorded, `refusing` naming the component and the index it resolved;
/// each channel's refusal recorded on its own.
fn publish_followed(
    seams: &Seams,
    history: &History,
    ask: &FollowPublish,
    (start, at_head): (Start, Landed),
    refusing: &mut Refusing,
) -> SeamResult<PublishFollowed> {
    // The head, landed
    // (the-policy-is-read-from-a-landed-revision), and the component it
    // declares (a-version-belongs-to-a-declared-component).
    let head = at_head.revision().clone();
    let declared = declared(seams.policy.as_ref(), &at_head)?;
    let component = chosen(&declared, ask.component.as_ref(), &head)?;
    refusing.component = Some(component.name.clone());

    // The version's index taken from its record, else its name resolved,
    // and its tag's revision landed, before anything else of it is read;
    // each channel's move reads it in the store its record names
    // (every-act-resolves-a-name-to-a-digest-first,
    // a-published-version-stays-where-it-was-published).
    let judging = check::locate(
        seams,
        history,
        &check::Asked {
            branch: &ask.branch,
            at_head: &at_head,
            component,
            subject: &Subject::Named(ask.version.clone()),
            counted: None,
            at: ask.at,
            acted: true,
        },
    )?;
    let judging = Found {
        index: judging.stored.index.clone(),
        version: judging.version,
        revision: judging.landed.revision().clone(),
    };
    refusing.index = Some(judging.index.clone());
    let to = Moved {
        version: judging.version.clone(),
        index: judging.index.clone(),
    };
    let cause = Cause::Publish {
        revision: judging.revision.clone(),
        index: judging.index.clone(),
    };

    // The auto channels, read from the policy seam
    // (a-channel-is-its-component-and-its-name), each moved on its own;
    // one bound to another only to what its bound channel's chain held,
    // read before it moves, left unanswered where it never held the
    // index, as a channel that takes no prerelease is left out of a
    // prerelease's answer.
    let channels = following(seams, &at_head, &component.name, &ask.version)?
        .into_iter()
        .filter_map(|listed| {
            let held = check::held_by(
                &Counting::of(seams, history, &at_head),
                &listed,
                &judging.index,
            );
            if let Err(SeamError::Refused(r)) = &held {
                if matches!(r.why, Why::NeverHeld { .. }) {
                    return None;
                }
            }
            let left = match start {
                Start::Asked => Ok(false),
                Start::Again => moved_from(seams, &listed.channel, &judging.index),
            };
            if left == Ok(true) {
                return None;
            }
            let mut refusing = Refusing {
                branch: Some(ask.branch.clone()),
                revision: Some(head.clone()),
                component: Some(component.name.clone()),
                version: Some(ask.version.clone()),
                channel: Some(listed.channel.name.clone()),
                index: Some(judging.index.clone()),
                ..Refusing::of(Act::Promote, ask.at)
            };
            let answer = held
                .and(left)
                .and_then(|_| {
                    policy_at(
                        seams.policy.as_ref(),
                        &at_head,
                        &Audience::Channel(listed.channel.clone()),
                    )
                })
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
                .and_then(|moving| match moving {
                    Moving::Promoted(promoted) => Ok(After::Promoted(promoted)),
                    Moving::Wants(wants) => wants.answered(&listed.channel, false),
                });
            let answer = recorded(seams, answer, refusing);
            Some((listed.channel, answer))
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
