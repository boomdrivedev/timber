//! `timber policy`: the policy in force at the governed branch's landed
//! head, as the policy seam answers it: what acceptance, as a move to the
//! head's own version is judged by it, and a layout
//! require, how long cache entries are kept
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed), each
//! trust domain it pins
//! (a-policy-pins-its-trust-domain-by-its-first-entry), and
//! every channel the channels answer lists, the givens beside the
//! repository's own, each with how it moves and its own policy, and apart
//! from them the givens held off, each with the line that switches it on,
//! from the same one answer (a-channel-is-its-component-and-its-name);
//! and each channel's counted approvers, who sign a person's move of it,
//! with the change of them that waits and its statement to sign
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
//!
//! It asks the landing, the policy, the drive store's signed policies, as last
//! read where the drive store answers them so, and the signer seam to tell
//! them, which signs nothing; it writes nothing
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). Each
//! part, and each channel's policy, carries its own answer, so an absent
//! layout, one channel whose policy cannot be read, or a channels answer
//! that cannot be read leaves the rest standing
//! (absent-refused-and-unreadable-are-three-answers), and every surface
//! renders the one answer made here
//! (every-surface-renders-the-one-cores-answer).

use serde::{Deserialize, Serialize, Serializer};
use timber_seams::{
    Audience, Branch, DeclaredChannel, HeldChannel, Keeping, PinnedDomain, Policy, Read,
    ReleaseBinding, Required, RequiredClaim, Revision, SeamError, SeamResult, Seams, UnknownKey,
};

use crate::counted::{self, Counted};
use crate::landed::Judging;
use crate::{
    answer_json, as_of, policy_at, policy_channels_at, At, Governed, History, Landed, Names,
    SignerEntries,
};

/// What the policy in force is asked: the branch whose landed head holds
/// the policy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InForceAsk {
    pub branch: Branch,
}

/// The policy in force at `revision`, the branch's landed head, each
/// part its own answer (a-channel-is-its-component-and-its-name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InForce {
    pub branch: Branch,
    pub revision: Revision,
    /// The revision acceptance was read at: the judging revision of the
    /// head's landing, or the head where the landing names none
    /// (each-check-of-a-move-works-out-the-acceptance).
    pub acceptance_at: Revision,
    /// What a new move to the head's own version is judged by: the claims
    /// at `acceptance_at`, each with its signers' entries at the head, a
    /// signer the head no longer lists left out.
    #[serde(serialize_with = "one_answer")]
    pub acceptance: SeamResult<Required>,
    #[serde(serialize_with = "one_answer")]
    pub layout: SeamResult<Required>,
    /// What starts the repository's publish, and the build in AWS that it
    /// names, shown and acted on by nothing here. A document holds the
    /// binding alone, as `publish`, in the policy file's own form, and no
    /// `publish` where the policy names none
    /// (a-publish-names-what-runs-it-as-an-apply-does).
    #[serde(
        rename = "publish",
        serialize_with = "the_binding",
        skip_serializing_if = "names_no_binding"
    )]
    pub release: SeamResult<ReleaseBinding>,
    /// How long the repository keeps its cache entries from their push,
    /// and whether that is the givens' time
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    #[serde(serialize_with = "one_answer")]
    pub cache: SeamResult<Keeping>,
    /// Each trust domain the policy pins, by the root that pins it, in
    /// order by the root's name
    /// (a-policy-pins-its-trust-domain-by-its-first-entry).
    #[serde(serialize_with = "one_answer")]
    pub domains: SeamResult<Vec<PinnedDomain>>,
    #[serde(serialize_with = "one_answer")]
    pub channels: SeamResult<ChannelsInForce>,
    /// How the drive store's signed policies were read, which each channel's
    /// counted approvers are worked out from: from the source, or as last
    /// read, saying when
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    #[serde(serialize_with = "one_answer")]
    pub signed_policies: SeamResult<Read>,
    /// Each key that timber does not know and that the policy at
    /// `acceptance_at` was read without, where it is below the head; what a
    /// channel's counted policy was read without stands beside it
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_keys: Vec<UnknownKey>,
}

/// The one channels answer, each channel in force given its policy, and
/// the givens held off as the answer carries them, apart
/// (a-channel-is-its-component-and-its-name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChannelsInForce {
    pub in_force: Vec<ChannelInForce>,
    pub held: Vec<HeldChannel>,
}

/// One channel as the channels answer lists it, with its component and
/// how it moves in the gate's words, its promotion policy under
/// `policy`, and what the policy for it requires, under `required`, its
/// own answer (absent-refused-and-unreadable-are-three-answers): the
/// claims it requires, the channel it is bound to, its promoters and the
/// approvers its policy names (offering-is-never-trusting,
/// a-channel-is-its-component-and-its-name,
/// every-tools-policy-spells-a-gate-with-require-policy-and-approvers);
/// and its counted policy, under `counted`, its own answer: who signs a
/// person's move of it, and the change of them that waits, with the
/// statement to sign
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChannelInForce {
    #[serde(flatten)]
    pub channel: DeclaredChannel,
    #[serde(serialize_with = "one_answer")]
    pub required: SeamResult<Required>,
    #[serde(serialize_with = "one_answer")]
    pub counted: SeamResult<Counted>,
}

/// An inner answer in the one form every surface renders.
fn one_answer<T: Serialize, S: Serializer>(
    answer: &SeamResult<T>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    answer_json(answer).serialize(serializer)
}

/// Whether `release` names nothing that starts a publish.
fn names_no_binding(release: &SeamResult<ReleaseBinding>) -> bool {
    matches!(release, Ok(release) if release.publish.is_none())
}

/// What starts a publish as the policy file writes it, or the answer that
/// was not one.
fn the_binding<S: Serializer>(
    release: &SeamResult<ReleaseBinding>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match release {
        Ok(release) => release.publish.serialize(serializer),
        Err(_) => one_answer(release, serializer),
    }
}

/// The policy in force at `ask.branch`'s head, once the landing says the
/// branch landed it; refused naming the branch and the revision before
/// the policy is asked where it has not
/// (publish-refuses-a-revision-that-has-not-landed), and the history's
/// or the landing's own answer where the head cannot be read
/// (the-policy-is-read-from-a-landed-revision,
/// a-channel-is-its-component-and-its-name). Acceptance is asked at the
/// head's judging revision ([`accepted`]). A layout, the
/// keeping time of cache entries, the trust domains pinned, the channels
/// with the givens held off, of another branch than the default one its own
/// alone ([`Governed`]), and each channel's policy are each asked of
/// the policy seam at the landed revision and answered as it answers
/// them; each channel's counted policy is worked out from them and the
/// drive store's signed policies, read once and as last read where the
/// drive store answers them so.
pub fn in_force(seams: &Seams, history: &History, ask: &InForceAsk) -> SeamResult<InForce> {
    let head = history.head(&ask.branch)?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let policy = seams.policy.as_ref();
    let signed = counted::signed_policies(seams);
    let governed = Governed::of(seams, &ask.branch)?;
    let channels = policy_channels_at(policy, &landed).map(|answer| ChannelsInForce {
        in_force: answer
            .in_force
            .into_iter()
            .filter(|channel| governed.governs(&channel.channel))
            .map(|channel| {
                let required =
                    policy_at(policy, &landed, &Audience::Channel(channel.channel.clone()));
                let counted = required.clone().and_then(|required| {
                    counted::counted_from(
                        seams,
                        history,
                        &landed,
                        &channel.channel,
                        &required,
                        &|| signed.clone().map(|held| held.signed),
                    )
                });
                ChannelInForce {
                    required,
                    counted,
                    channel,
                }
            })
            .collect(),
        held: answer
            .held
            .into_iter()
            .filter(|held| governed.governs(&held.channel.channel))
            .collect(),
    });
    let judging = landed.judging();
    let (acceptance, unknown_keys) = match accepted(policy, &landed, &judging) {
        Ok((required, unknown_keys)) => (Ok(required), unknown_keys),
        Err(not) => (Err(not), Vec::new()),
    };
    Ok(InForce {
        branch: ask.branch.clone(),
        revision: head,
        acceptance_at: judging.revision().clone(),
        acceptance,
        layout: policy_at(policy, &landed, &Audience::Layout),
        release: policy.release(landed.revision()),
        cache: policy.cache_kept(landed.revision()),
        domains: policy.domains(landed.revision()),
        channels,
        signed_policies: signed.map(|held| held.read),
        unknown_keys,
    })
}

/// What each version requires as a new move to the version at `at_head`
/// is judged by it: the claims at `judging`, its judging revision, absent
/// naming that revision where the policy there declares none, each with its
/// signers' entries at the head, passing over a signer the head no longer
/// lists, through which no new move counts a claim ([`SignerEntries`]).
/// Where the head's signers cannot be read, that is this part's answer.
/// Beside them, each key that the policy at `judging` was read without
/// (each-check-of-a-move-works-out-the-acceptance,
/// a-claim-counts-only-through-a-signer-the-policy-names).
fn accepted(
    policy: &dyn Policy,
    at_head: &Landed,
    judging: &Judging,
) -> SeamResult<(Required, Vec<UnknownKey>)> {
    let read_at = judging.revision();
    let judged = as_of(policy, at_head.revision(), read_at);
    let required =
        policy_at(judged.as_ref(), judging, &Audience::Acceptance).map_err(|not| match not {
            SeamError::Absent(a) => {
                SeamError::absent(&a.source, format!("{} at {read_at}", a.what))
            }
            other => other,
        })?;
    let unknown_keys = if read_at == at_head.revision() {
        Vec::new()
    } else {
        judged.unknown_keys(read_at)?
    };
    let entries = SignerEntries::at_head(policy, at_head.revision(), read_at)?;
    let claims = required.claims().iter().map(|claim| RequiredClaim {
        signers: entries.listed(Names {
            signers: &claim.signers,
            read_at,
        }),
        ..claim.clone()
    });
    let required = Required::Acceptance {
        claims: claims.collect(),
    };
    Ok((required, unknown_keys))
}
