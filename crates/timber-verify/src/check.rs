//! The one check of a move, which the policy's move, a person's move and
//! each apply call, so the three never differ
//! (a-channel-move-is-signed-by-whoever-makes-it): the version judged
//! artifact by artifact against the claims each version requires, read at
//! the judging revision of the version's landed revision, and then the
//! channel's own, read at the governed branch's landed head
//! (each-check-of-a-move-works-out-the-acceptance,
//! the-policy-is-read-from-a-landed-revision,
//! a-version-with-one-refused-artifact-is-refused-whole,
//! every-act-resolves-a-name-to-a-digest-first,
//! a-claim-counts-only-through-a-signer-the-policy-names). Each
//! artifact's making and its output are told once, from its own
//! provenances that count under the claims each version requires
//! (a-versions-notes-are-rendered-by-the-version-rules-tool), and a
//! verdict of the task the policy names for an output is asked of that
//! output's artifacts alone, and of every built artifact told as no
//! output the policy declares; it counts for an artifact told as an
//! output only carried in the provenances that told it
//! (the-policy-names-the-artifacts-each-claim-is-asked-of,
//! a-policy-names-an-outputs-task-never-where-its-files-land).
//!
//! Each check judges as of a moment: the policy's move and a person's ask
//! as of the act's moment, and an apply and a person's move recorded as of
//! the moment the head's promotion names, so a failed apply after a move
//! never undoes a move that counted. A required test counts only a test
//! claim that says it passed, of the suite and on the installation the
//! requirement names where it names them; a required soak is judged once
//! for the version's index through the one reading of a soak ([`soak`]),
//! its report among the claims counted
//! (stable-moves-once-every-requirement-of-its-policy-holds,
//! a-soak-counts-the-versions-after-it).
//!
//! The checks that a channel requires of the version itself are judged
//! once by [`checks`], after the question of whether the version was made
//! under another policy and before any claim on an artifact. Each one not
//! met is named at once, and what met them is counted before the claims
//! found on the artifacts
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//!
//! A check writes nothing. timber signs no acceptance, and an acceptance a
//! store still holds counts for no claim and no check
//! (timber-signs-under-the-public-catalogue-of-claim-kinds).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::Serialize;
use timber_seams::catalogue;
use timber_seams::{
    Approvers, Asker, Audience, Branch, Cause, ChannelId, CheckStanding, CheckWanting, Claim,
    ClaimKind, ComponentName, DeclaredChannel, Digest, Envelope, LandedResult, Moved,
    NamedRepository, NamedSigner, Outcome, OutputName, Policy, Promotion, Required, RequiredClaim,
    Revision, Satisfied, Seam, SeamError, SeamResult, Signer, SignerId, Source, Standing,
    TestResult, Unbuilt, UnknownKey, Version, Why, BOUND, REPOSITORY_COMPONENT,
};

use crate::checking::{Bound, Checking, HeldBefore};
use crate::checks::{self, Requiring};
use crate::entries::{Names, SignerEntries, Vouchers};
use crate::landed::{also, as_of, policy_at, At, Landed};
use crate::names::{self, tell_for, Beside, ReadFor, Repository};
use crate::provenance::{self, Provenance};
use crate::run::Run;
use crate::soak::{self, Soak, Soaking};
use crate::told::{
    channel_table, merged, result_by, tell, tell_carried, tell_run, uncounted, Recorded,
    Requirement, Uncounted, Vouching, ACCEPTANCE_TABLE,
};

/// The first part of a bolt's prerelease, `bolt.<bolt>.<count>`.
pub const BOLT: &str = "bolt";

/// The bolt that `version` is of and its count, where it is a bolt's
/// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count).
pub fn of_a_bolt(version: &semver::Version) -> Option<(&str, u64)> {
    let rest = version.pre.as_str().strip_prefix(BOLT)?.strip_prefix('.')?;
    let (bolt, count) = rest.rsplit_once('.')?;
    Some((bolt, count.parse().ok()?))
}

/// Semantic version precedence, but each bolt's version before every other
/// prerelease of its number, whatever that one's prerelease is named
/// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@84c9893f6c6c).
pub fn by_precedence(a: &semver::Version, b: &semver::Version) -> std::cmp::Ordering {
    let number = |v: &semver::Version| (v.major, v.minor, v.patch);
    let mains = |v: &semver::Version| of_a_bolt(v).is_none();
    number(a)
        .cmp(&number(b))
        .then_with(|| mains(a).cmp(&mains(b)))
        .then_with(|| a.cmp_precedence(b))
}

/// [`by_precedence`], a version the rules do not read after every one they
/// do, by its text.
pub fn by_version(a: &Version, b: &Version) -> std::cmp::Ordering {
    match (
        semver::Version::parse(a.as_str()),
        semver::Version::parse(b.as_str()),
    ) {
        (Ok(a), Ok(b)) => by_precedence(&a, &b).then_with(|| a.cmp(&b)),
        (Ok(_), Err(_)) => std::cmp::Ordering::Less,
        (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
        (Err(_), Err(_)) => a.cmp(b),
    }
}

/// The promotion `envelope` holds, unreadable naming its digest where it
/// holds no promotion claim of timber's form.
pub fn promotion_of(channel: &ChannelId, envelope: &Envelope) -> SeamResult<Promotion> {
    Ok(move_of(channel, envelope)?.0)
}

/// The promotion `envelope` holds and the revision its claim names, as
/// [`promotion_of`] answers it.
pub fn move_of(channel: &ChannelId, envelope: &Envelope) -> SeamResult<(Promotion, Revision)> {
    Claim::from_envelope(envelope)
        .and_then(|claim| Some((Promotion::of(&claim)?, claim.revision)))
        .ok_or_else(|| {
            let digest = envelope.digest();
            SeamError::unreadable(
                &Source::new(Seam::DriveStore, BOUND),
                format!("the claim {digest} of the chain of {channel}"),
                Some(format!(
                    "{digest} holds no promotion claim of timber's form"
                )),
            )
        })
}

/// Why a required claim found no claim that counts for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WhyWanting {
    /// No claim attached counts for it
    /// (a-claim-counts-only-through-a-signer-the-policy-names,
    /// every-claim-names-its-revision-and-its-build).
    Missing,
    /// The one claim that would count was made by `signer`, whose
    /// identity has expired, and no move counted it
    /// (a-lapsed-signers-signature-is-made-and-expired).
    Expired { signer: SignerId },
    /// The one claim that would count is for another repository or another
    /// component, or names no repository
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    Misnamed(timber_seams::MisnamedClaim),
    /// The rebuild that would count was made by `signer`, the maker of
    /// the artifact's provenance, or said the digests did not match.
    Unmatched { signer: SignerId },
    /// The soak required has not held as of the moment judged: its
    /// installation ran the version, or a later one, for `ran` seconds
    /// since its start, none where no counted report started it
    /// (a-soak-counts-the-versions-after-it).
    Soaking { ran: Option<u64> },
    /// A passing verdict of the check and the build is carried and does not
    /// count: whose it was, what the policy lacks and the lines that would
    /// name its signer
    /// (a-claim-counts-only-through-a-signer-the-policy-names).
    Uncounted(Uncounted),
    /// A passing verdict of the check and the build counts, and the
    /// provenance that carries it is none of this artifact by `signers`, who
    /// may vouch for it, so nothing says that the build is this artifact's
    /// (a-claim-counts-only-through-a-signer-the-policy-names).
    Unvouched {
        signers: Vec<SignerId>,
        /// The revision at which `[acceptance]` names them, none where it
        /// requires no provenance and they are all that the policy lists.
        named_at: Option<Revision>,
    },
    /// No claim came nearer, and the policy at `revision`, the landed head,
    /// lists no entry of `signer`, whom the requirement names, so no claim
    /// it made counts for a new move
    /// (each-check-of-a-move-works-out-the-acceptance).
    Unlisted {
        signer: SignerId,
        revision: Revision,
    },
    /// `signer`'s provenance counts and names a policy other than the
    /// policy file at `revision`, whose digest is `read` and which the
    /// claims each version requires were read from: `named`, or none where
    /// its entry gives no SHA-256 digest. No later claim mends it, so such
    /// a version is refused and never waited on
    /// (each-check-of-a-move-works-out-the-acceptance).
    OtherPolicy {
        signer: SignerId,
        named: Option<Digest>,
        read: Digest,
        revision: Revision,
    },
}

/// What one judgment of a version under a channel's policy came to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "count", rename_all = "snake_case")]
pub enum Count {
    /// Every artifact carries every claim required: the envelopes that
    /// satisfied them, once each, in the order found.
    Counted { claims: Vec<Digest> },
    /// Of `version`, `artifact`, the first found wanting in the index's
    /// order, lacks
    /// `wanting`, the first required claim in the policy's order it does
    /// not satisfy, for `why`.
    Wanting {
        version: Version,
        artifact: Digest,
        wanting: RequiredClaim,
        why: WhyWanting,
    },
    /// `version`, whose tag names `revision`, does not meet every check
    /// the channel requires: how each stands, in the policy's order,
    /// `wanting`, the first of them not met, and why each pass of a missing
    /// one does not count. No claim on an artifact was judged
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    ChecksWanting {
        version: Version,
        revision: Revision,
        standings: Vec<CheckStanding>,
        wanting: RequiredClaim,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        uncounted: Vec<Uncounted>,
    },
}

/// What a version judged and not counted lacks: a claim on an artifact, or
/// each check of it that is not met.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lacks {
    Claim {
        version: Version,
        artifact: Digest,
        wanting: RequiredClaim,
        why: WhyWanting,
    },
    Checks {
        version: Version,
        revision: Revision,
        checks: Vec<CheckWanting>,
        wanting: RequiredClaim,
        uncounted: Vec<Uncounted>,
    },
}

impl Lacks {
    /// The refusal of a move of `channel` to the version that lacks this:
    /// the claim on its artifact ([`refused`]), or every check not met
    /// ([`Why::ChecksWanting`]), so a person learns of all of them at one
    /// ask, its words saying why each pass of a missing one does not count,
    /// and none where there is no such pass.
    pub fn refused(&self, channel: &ChannelId) -> SeamError {
        match self {
            Lacks::Claim {
                version,
                artifact,
                wanting,
                why,
            } => refused(version, artifact, wanting, why),
            Lacks::Checks {
                version,
                revision,
                checks,
                uncounted,
                ..
            } => SeamError::refused(
                &Source::new(Seam::Policy, BOUND),
                Why::ChecksWanting {
                    channel: channel.clone(),
                    version: version.clone(),
                    revision: revision.clone(),
                    checks: checks.clone(),
                },
                words_of(uncounted),
            ),
        }
    }
}

impl Count {
    /// The claims that satisfied the policy, or what the version lacks.
    pub fn claims(self) -> Result<Vec<Digest>, Lacks> {
        match self {
            Count::Counted { claims } => Ok(claims),
            Count::Wanting {
                version,
                artifact,
                wanting,
                why,
            } => Err(Lacks::Claim {
                version,
                artifact,
                wanting,
                why,
            }),
            Count::ChecksWanting {
                version,
                revision,
                standings,
                wanting,
                uncounted,
            } => Err(Lacks::Checks {
                version,
                revision,
                checks: standings
                    .iter()
                    .filter_map(CheckStanding::wanting)
                    .collect(),
                wanting,
                uncounted,
            }),
        }
    }

    /// The claims that satisfied the policy, or the refusal of a move of
    /// `channel` that what the version lacks makes ([`Lacks::refused`]).
    pub fn counted(self, channel: &ChannelId) -> SeamResult<Vec<Digest>> {
        self.claims().map_err(|lacks| lacks.refused(channel))
    }
}

/// Why each of `uncounted` does not count, in a refusal's words; none where
/// there is none.
pub fn words_of(uncounted: &[Uncounted]) -> Option<String> {
    let words: Vec<String> = uncounted.iter().map(Uncounted::to_string).collect();
    (!words.is_empty()).then(|| words.join("; "))
}

/// A required claim found wanting and why, in words, as the command line
/// prints it and a refusal records it: the claim in its kind's words, a
/// test of its suite on its installation and a soak of its installation
/// for its soak time among them, and for a soak the time it ran or that
/// no report started it.
pub fn wanting_words(wanting: &RequiredClaim, why: &WhyWanting) -> String {
    let claim = wanting.words();
    let why = match why {
        WhyWanting::Missing => "no claim attached counts for it".to_string(),
        WhyWanting::Expired { signer } => format!("{signer}'s identity has expired"),
        WhyWanting::Misnamed(misnamed) => misnamed.to_string(),
        WhyWanting::Unmatched { signer } => {
            format!("the rebuild by {signer} is the offerer's or did not match")
        }
        WhyWanting::Soaking { ran: Some(ran) } => {
            format!("it ran {}", timber_seams::time_run(*ran))
        }
        WhyWanting::Soaking { ran: None } => "no report started it".to_string(),
        WhyWanting::Uncounted(uncounted) => uncounted.to_string(),
        WhyWanting::Unvouched { signers, named_at } => {
            let signers: Vec<&str> = signers.iter().map(SignerId::as_str).collect();
            let who = named_at.as_ref().map_or_else(
                || "the policy lists for a provenance".to_string(),
                |at| format!("the policy at {at} names for a provenance in {ACCEPTANCE_TABLE}"),
            );
            format!(
                "the provenance that carries it is not this artifact's by a signer {who}: {}",
                signers.join(", ")
            )
        }
        WhyWanting::Unlisted { signer, revision } => {
            format!("the policy at {revision} lists no signer {signer}")
        }
        WhyWanting::OtherPolicy {
            signer,
            named,
            read,
            revision,
        } => {
            let named = named.as_ref().map_or_else(
                || "a policy by no SHA-256 digest".to_string(),
                |named| format!("the policy {named}"),
            );
            format!("the one by {signer} names {named}, and the policy at {revision} is {read}")
        }
    };
    format!("{claim}: {why}")
}

/// The refusal of a move whose version lacks `wanting` on `artifact`:
/// [`Why::Wanting`] naming the claim, its suite, installation and soak
/// time, the signers that may make it and, for a soak, the time it ran,
/// as a wait names them, its words naming the version, the artifact and why;
/// and [`Why::Misnamed`] where the one claim that would count is for something
/// else
/// (absent-refused-and-unreadable-are-three-answers, 57).
pub fn refused(
    version: &Version,
    artifact: &Digest,
    wanting: &RequiredClaim,
    why: &WhyWanting,
) -> SeamError {
    let ran = match why {
        WhyWanting::Soaking { ran } => *ran,
        _ => None,
    };
    let source = Source::new(Seam::Policy, BOUND);
    if let WhyWanting::Misnamed(misnamed) = why {
        let lacks = format!(
            "the artifact {artifact} of {version} lacks {}",
            wanting.words()
        );
        return SeamError::refused(&source, Why::Misnamed(misnamed.clone()), Some(lacks));
    }
    SeamError::refused(
        &source,
        Why::Wanting {
            kind: wanting.kind,
            check: wanting.check.clone(),
            installation: wanting.installation.clone(),
            signers: wanting.signers.iter().map(|s| s.id.clone()).collect(),
            suite: wanting.suite.clone(),
            soak_time: wanting.soak_time.clone(),
            ran,
        },
        Some(format!(
            "the artifact {artifact} of {version} lacks {}",
            wanting_words(wanting, why)
        )),
    )
}

/// The channel `promotion` moves, by the component and the channel it
/// names, the repository's own component naming none
/// (a-channel-is-its-component-and-its-name).
pub fn channel_of(promotion: &Promotion) -> ChannelId {
    let component =
        (promotion.component.as_str() != REPOSITORY_COMPONENT).then(|| promotion.component.clone());
    ChannelId::new(component, promotion.channel.clone())
}

/// The signers the policy for `channel`, `required`, names for a move of
/// `asker`'s kind naming `cause`, once the kind fits the channel
/// (a-channel-move-is-signed-by-whoever-makes-it): for the policy's move,
/// `ci`, its promoters, where its cause fits how the channel moves, a
/// publish an auto channel that comes after no installation, bound or
/// not, reports one an `after` makes, which a channel that soaks still
/// follows back on, and requirements an auto channel bound to another for which
/// [`DeclaredChannel::moves_on_requirements`] holds, a manual channel
/// fitting none, since a person's move alone moves it, refused
/// [`Why::CauseUnfit`] otherwise
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers);
/// for a person's move, where it names no approvers, each signer the
/// policy lets claim a promotion, refused [`Why::NoTeamMember`] where it
/// names teams, whose members timber does not read
/// (a-gate-counts-an-approval-only-from-its-teams), and
/// [`Why::MovesOnReports`] for a channel an `after`
/// makes, naming `signer`, since the policy's move alone moves it
/// (an-after-channel-moves-only-to-what-every-environment-last-reported).
/// A move that names no asker's kind has no list: [`kind`] refuses it
/// before any is asked.
pub fn signers_for<'a>(
    channel: &DeclaredChannel,
    required: &'a Required,
    signer: &SignerId,
    asker: Asker,
    cause: Option<&Cause>,
) -> SeamResult<&'a [NamedSigner]> {
    let after = channel.after.as_slice();
    match asker {
        Asker::Ci => {
            let fits = match cause {
                Some(Cause::Publish { .. }) => channel.moves_on_publish(),
                Some(Cause::Reports(_)) => !channel.after.is_empty(),
                Some(Cause::Requirements(_)) => channel.moves_on_requirements(),
                None => false,
            };
            if fits {
                Ok(required.promoted_by())
            } else {
                Err(SeamError::refused(
                    &Source::new(Seam::Policy, BOUND),
                    Why::CauseUnfit {
                        channel: channel.channel.clone(),
                        cause: cause.cloned(),
                        policy: channel.policy,
                        after: channel.after.clone(),
                    },
                    None,
                ))
            }
        }
        Asker::Person if !after.is_empty() => Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::MovesOnReports {
                channel: channel.channel.clone(),
                after: after.to_vec(),
            },
            Some(format!("{signer} signed a person's move of it")),
        )),
        Asker::Person => person_signers(channel, required),
    }
}

/// A move from `from` to `to` is a move back: `from` names a version newer,
/// by semantic version, than `to`'s. The one reading of a move back, which
/// ends a soak ([`soak`]) and which a move on reports judges each soak on
/// as a report ([`for_cause`]) (a-soak-counts-the-versions-after-it).
pub fn back(from: Option<&Moved>, to: &Moved) -> bool {
    from.is_some_and(|from| by_version(&to.version, &from.version) == std::cmp::Ordering::Less)
}

/// The policy a move naming `cause`, `back` where it moves back
/// ([`back`]), is judged under: `required` itself, but for the policy's
/// move back on reports, under which each soak a channel an `after` makes
/// requires is judged as a report of its installation, since a soak gates
/// only a move forward and a channel follows its installations back at
/// once, as the move on reports moves it, whether or not its installation
/// names a soak time (a-soak-counts-the-versions-after-it). A move forward
/// on reports judges each soak as a soak, so a channel an `after` makes
/// with no soak time whose policy requires one waits on it. Every check of
/// such a move, the policy's own and an apply's, judges under it alike.
pub fn for_cause(required: &Required, cause: Option<&Cause>, back: bool) -> Required {
    let mut under = required.clone();
    if let (true, Some(Cause::Reports(_)), Required::Channel { claims, .. }) =
        (back, cause, &mut under)
    {
        for claim in claims.iter_mut() {
            claim.soak_time = None;
        }
    }
    under
}

/// What a person's move to a version that the channel held before asks of
/// `required`: none of the channel's own claims, its suites, checks and soaks
/// among them, which held when the channel first moved to the version. A build
/// record stays, since it is the version's own proof, as do the claims that
/// each version requires, which are not the channel's
/// (stable-moves-once-every-requirement-of-its-policy-holds).
fn on_approval(required: &Required) -> Required {
    let mut under = required.clone();
    if let Required::Channel { claims, .. } = &mut under {
        claims.retain(|claim| claim.kind == ClaimKind::Provenance);
    }
    under
}

/// `not`, the refusal of a move under everything that its policy requires,
/// with why no earlier move to the version opens a way back. Where that could
/// not be read, it is the answer, since the move may be a way back.
fn beside_the_earlier(not: SeamError, earlier: SeamError) -> SeamError {
    match (not, earlier) {
        (SeamError::Refused(mut refused), SeamError::Refused(earlier)) => {
            let earlier = SeamError::Refused(earlier).to_string();
            refused.said = Some(match refused.said {
                Some(said) => format!("{said}; {earlier}"),
                None => earlier,
            });
            SeamError::Refused(refused)
        }
        (SeamError::Refused(_), earlier) => earlier,
        (not, _) => not,
    }
}

/// The members whose signature counts for a person's move of `channel`
/// under `required`: each member the policy lets claim a promotion where
/// it names no approvers; refused [`Why::NoTeamMember`] naming its teams
/// where it names teams, whose members timber does not read, so none of
/// them counts (a-gate-counts-an-approval-only-from-its-teams).
fn person_signers<'a>(
    channel: &DeclaredChannel,
    required: &'a Required,
) -> SeamResult<&'a [NamedSigner]> {
    match required.approvers() {
        Some(Approvers::Named(teams)) => Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::NoTeamMember {
                channel: channel.channel.clone(),
                teams: teams.clone(),
            },
            None,
        )),
        approvers => Ok(approvers.map_or(&[], Approvers::signers)),
    }
}

/// The members who may sign a person's move of `channel` under its policy,
/// `required`: where it names no approvers, each member the policy lets
/// claim a promotion, as the policy seam answers them; refused
/// [`Why::NoTeamMember`] naming its teams where it names teams
/// (a-gate-counts-an-approval-only-from-its-teams), [`Why::NoMember`]
/// naming the channel where there is none, since no signature of the move
/// would count, and [`Why::MovesOnReports`] for a
/// channel an `after` makes, which the policy's move alone moves
/// (a-yes-that-moves-a-channel-is-the-members-signed-ask,
/// an-after-channel-moves-only-to-what-every-environment-last-reported).
pub fn members_for<'a>(
    channel: &DeclaredChannel,
    required: &'a Required,
) -> SeamResult<&'a [NamedSigner]> {
    if !channel.after.is_empty() {
        return Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::MovesOnReports {
                channel: channel.channel.clone(),
                after: channel.after.clone(),
            },
            Some("a person's move of it was asked".into()),
        ));
    }
    let members = person_signers(channel, required)?;
    if members.is_empty() {
        return Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::NoMember {
                channel: channel.channel.clone(),
            },
            None,
        ));
    }
    Ok(members)
}

/// `signer` is one the policy for `channel`, `required`, names for a move
/// of `asker`'s kind naming `cause` ([`signers_for`]); refused naming the
/// signer and who may sign otherwise: [`Why::NotApprover`] for a person's
/// move, and [`Why::NotPromoter`] for the policy's move
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// offering-is-never-trusting).
pub fn may_sign(
    channel: &DeclaredChannel,
    required: &Required,
    signer: &SignerId,
    asker: Asker,
    cause: Option<&Cause>,
) -> SeamResult<()> {
    let signers = signers_for(channel, required, signer, asker, cause)?;
    if signers.iter().any(|s| s.id == *signer) {
        return Ok(());
    }
    Err(not_on(channel, signer, asker, signers, None))
}

/// The refusal of a move of `asker`'s kind signed by `signer`, which is
/// none of `signers`, those the channel's policy names for that kind:
/// [`Why::NotApprover`] for a person's move, and [`Why::NotPromoter`] for
/// the policy's move; `said` beside it where given.
pub fn not_on(
    channel: &DeclaredChannel,
    signer: &SignerId,
    asker: Asker,
    signers: &[NamedSigner],
    said: Option<String>,
) -> SeamError {
    let ids = signers.iter().map(|s| s.id.clone()).collect();
    let why = match asker {
        Asker::Person => Why::NotApprover {
            channel: channel.channel.clone(),
            asker: signer.clone(),
            approvers: ids,
            waits: None,
        },
        Asker::Ci => Why::NotPromoter {
            channel: channel.channel.clone(),
            signer: signer.clone(),
            promoters: ids,
        },
    };
    SeamError::refused(&Source::new(Seam::Policy, BOUND), why, said)
}

/// `envelope`, a move of `channel` holding `promotion`, names its asker's
/// kind ([`kind`]), refused before anything else is asked where it names
/// none, and was signed by one of the signers the channel's policy,
/// `required`, names for that kind ([`signers_for`]), as the signer seam
/// verifies it: the signer named for the kind counts whatever else it may
/// claim, and the kind and what the seam told of the signature are the
/// answer, the run it was made in and the member it was made by among it.
/// Refused naming the signer the envelope names and who may sign otherwise
/// ([`not_on`]); and a person's move the seam tells as made by no member,
/// a host key's, a key service's or a workflow identity's, refused
/// [`Why::NotAMember`] naming the channel and its signer, whatever list it
/// is on, since a person's move counts only through a member's signature
/// (only-the-gate-accepts-or-promotes,
/// a-yes-that-moves-a-channel-is-the-members-signed-ask). `said` is beside
/// every refusal (a-channel-move-is-signed-by-whoever-makes-it,
/// a-claim-counts-only-through-a-signer-the-policy-names,
/// offering-is-never-trusting). Every caller asks [`ran`] of what it
/// answers, and reads the kind from the answer, never from the promotion.
pub fn signed(
    bound: &[Box<dyn Signer>],
    channel: &DeclaredChannel,
    required: &Required,
    envelope: &Envelope,
    promotion: &Promotion,
    said: Option<String>,
) -> SeamResult<(Asker, timber_seams::Made)> {
    let beside = |not: SeamError| match (not, &said) {
        (SeamError::Refused(mut r), Some(said)) => {
            r.said = Some(said.clone());
            SeamError::Refused(r)
        }
        (not, _) => not,
    };
    let asker = promotion.asker;
    let claimed = envelope
        .sole()
        .map_or_else(|| SignerId::new(""), |s| s.signer.clone());
    let signers = signers_for(channel, required, &claimed, asker, promotion.cause.as_ref())
        .map_err(beside)?;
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
    let (told, made) = tell_run(
        bound,
        &signers,
        &promotion.to.index,
        envelope,
        Some(ClaimKind::Promotion),
    )?;
    match made {
        Some(made) if told.counts => {
            member(&channel.channel, asker, &made).map_err(beside)?;
            Ok((asker, made))
        }
        made => {
            let signer = made.map_or(claimed, |m| m.signer);
            Err(not_on(channel, &signer, asker, &signers, said))
        }
    }
}

/// `made`, a move of `channel` of `asker`'s kind as the signer seam told
/// it, was made by a member where it is a person's: a person's move the
/// seam tells as made by no member, a host key's, a key service's or a
/// workflow identity's, is refused [`Why::NotAMember`] naming the channel
/// and its signer, since a person's move counts only through a member's
/// signature; the policy's move, `ci`, asks no member
/// (only-the-gate-accepts-or-promotes,
/// a-yes-that-moves-a-channel-is-the-members-signed-ask,
/// offering-is-never-trusting). [`signed`] asks it of each move, and a
/// layout of each promotion it counts
/// (a-given-layout-admits-what-a-counted-move-reached).
pub fn member(channel: &ChannelId, asker: Asker, made: &timber_seams::Made) -> SeamResult<()> {
    if asker == Asker::Person && made.member.is_none() {
        return Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::NotAMember {
                channel: channel.clone(),
                signer: made.signer.clone(),
            },
            None,
        ));
    }
    Ok(())
}

/// Whether `listings` list `signer` by a key, as a bound profile reads its
/// listing ([`Signer::lists_a_key`]): a signature by one is made in no run,
/// and proves its signer with none. No for a signer that they do not list,
/// for one of two listings that are not both a key's, and for each listing
/// that no bound profile says is a key's, so a workflow whose signature
/// names no run is never taken for a key
/// (a-channels-policy-says-which-executors-it-trusts).
pub fn by_key(bound: &[Box<dyn Signer>], listings: &[NamedSigner], signer: &SignerId) -> bool {
    let mut own = listings.iter().filter(|l| l.id == *signer).peekable();
    own.peek().is_some()
        && own.all(|listing| bound.iter().any(|profile| profile.lists_a_key(listing)))
}

/// What a check holds a version's landing to: the landing itself, read from
/// history that the check holds, or a signature that proves the branch of its
/// run, which is all that a drive that follows and a layout in another
/// repository have. A key proves no branch, so what it signs counts only by
/// the first
/// (a-layout-counts-a-move-on-the-branch-its-sync-runs-for,
/// a-machine-that-the-policy-names-vouches-for-the-publishers-ledger).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reads {
    Landings,
    SignaturesAlone,
}

impl Reads {
    /// What a check reads whose landing names `results`, none where it read
    /// no landing ([`Landed::results`]).
    pub fn of(results: Option<&[LandedResult]>) -> Reads {
        match results {
            Some(_) => Reads::Landings,
            None => Reads::SignaturesAlone,
        }
    }

    /// What a check reads whose governed branch landed `landed`: a landing
    /// where one said so, and signatures alone where a policy record did.
    pub fn at(landed: &Landed) -> Reads {
        if landed.is_asked() {
            Reads::Landings
        } else {
            Reads::SignaturesAlone
        }
    }
}

/// Whether `not` refuses what a key signed only because the check read no
/// landing, so a check that can read one asks it and judges again.
pub fn wants_the_landing(not: &SeamError) -> bool {
    matches!(
        not,
        SeamError::Refused(refused) if matches!(
            refused.why,
            Why::LandingUnread { .. }
                | Why::BuildRecord {
                    why: Unbuilt::LandingUnread { .. },
                    ..
                }
        )
    )
}

/// `made`, a move of `asker`'s kind as the signer seam told it through
/// `listings` ([`signed`]), was made as that kind is. The policy's move,
/// `ci`, is made by an executor that the policy lists, and each proves
/// itself its own way: one listed by a key by its signature alone
/// ([`by_key`]), where the check `reads` landings, refused
/// [`Why::LandingUnread`] naming it and the branch otherwise; and a workflow
/// by a run on `branch`, the branch whose
/// landed head holds the policy; refused [`Why::MoveRun`] naming its signer,
/// the branch and where it was made otherwise. A person's move is made in no
/// run, refused [`Why::PersonInRun`] naming its signer and the run
/// otherwise, since no workflow signs a move that waits on a person
/// (a-policys-move-counts-only-for-a-version-that-landed-on-its-branch,
/// a-channels-policy-says-which-executors-it-trusts,
/// a-channel-move-is-signed-by-whoever-makes-it,
/// a-channels-line-narrows-who-asks-and-never-widens-who-signs).
pub fn ran(
    bound: &[Box<dyn Signer>],
    listings: &[NamedSigner],
    (branch, reads): (&Branch, Reads),
    asker: Asker,
    made: &timber_seams::Made,
) -> SeamResult<()> {
    let why = match (asker, &made.ran) {
        (Asker::Person, None) => return Ok(()),
        (Asker::Ci, None) if by_key(bound, listings, &made.signer) => match reads {
            Reads::Landings => return Ok(()),
            Reads::SignaturesAlone => Why::LandingUnread {
                signer: made.signer.clone(),
                branch: branch.clone(),
            },
        },
        (Asker::Ci, Some(ran)) if ran.branch.as_ref() == Some(branch) => return Ok(()),
        (Asker::Ci, ran) => Why::MoveRun {
            signer: made.signer.clone(),
            branch: branch.clone(),
            ran: ran.clone(),
        },
        (Asker::Person, Some(ran)) => Why::PersonInRun {
            signer: made.signer.clone(),
            ran: ran.clone(),
        },
    };
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        why,
        None,
    ))
}

/// `head` moves `channel` from where `before`, the claim before it in the
/// chain, moved it to, or, where `head` is the chain's first and there is
/// none before it, from nothing; refused [`Why::MovesFrom`] naming the
/// index it should move from and the one it names otherwise
/// (a-channel-moves-only-from-the-version-it-is-at).
pub fn moves_from(
    channel: &ChannelId,
    before: Option<&Promotion>,
    head: &Promotion,
) -> SeamResult<()> {
    let should = before.map(|p| p.to.index.clone());
    let names = head.from.as_ref().map(|from| from.index.clone());
    if should == names {
        return Ok(());
    }
    Err(SeamError::refused(
        &Source::new(Seam::DriveStore, BOUND),
        Why::MovesFrom {
            channel: channel.clone(),
            should,
            names,
        },
        None,
    ))
}

/// A move of `listed` to `index` is one its bound channel, of its own
/// component, held: nothing is read where `listed` is bound to none;
/// otherwise the bound channel is asked ([`Bound::held`]), and the move
/// counts where one of its moves that count moved to `index`, whether or not
/// the bound channel is still there, refused [`Why::NeverHeld`] naming the
/// channel and the channel it is bound to otherwise
/// (a-channel-is-its-component-and-its-name). A chain the drive store answers
/// as last read serves, since a chain only grows, and one it holds none
/// of holds nothing.
pub fn held_by(bound: &dyn Bound, listed: &DeclaredChannel, index: &Digest) -> SeamResult<()> {
    let Some(promotes_from) = listed.bound_channel() else {
        return Ok(());
    };
    if bound.held(&promotes_from, index)? {
        return Ok(());
    }
    Err(SeamError::refused(
        &Source::new(Seam::DriveStore, BOUND),
        Why::NeverHeld {
            channel: listed.channel.clone(),
            promotes_from,
        },
        None,
    ))
}

/// How an artifact of a version was made, as a check tells it
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Made {
    /// A build made it: a provenance that counts names its build, or none
    /// says it was rendered.
    Built,
    /// Rendered with no build behind it, as a version's notes are: a
    /// provenance that counts names no build, and none names one.
    Rendered,
}

/// The output an artifact's counted provenances name, and the envelope of
/// each of them: told only where every provenance that counts and names a
/// build reads and names that one output, so the output and the verdicts
/// that count for it are read from the same provenances
/// (the-policy-names-the-artifacts-each-claim-is-asked-of).
#[derive(Clone, Debug)]
struct OutputTold {
    output: OutputName,
    by: Vec<Digest>,
}

/// The outputs the policy at one revision declares for the version's
/// component, those of each task it names for them, by the task's name,
/// and the tasks it names for outputs of other components alone
/// (a-policy-names-an-outputs-task-never-where-its-files-land).
#[derive(Debug, Default)]
struct Declared {
    outputs: Vec<OutputName>,
    by_task: BTreeMap<String, Vec<OutputName>>,
    elsewhere: BTreeSet<String>,
}

/// A version read for judging: its component, version, revision and
/// index, the landed head the channel's policy is read at, the judging
/// revision the claims each version requires are read at, those claims, the
/// claims attached to its index, each artifact in
/// the index's order with how it was made, the output its counted
/// provenances tell, and its own claims, the claims
/// a move counted already, whose expired signers still count
/// (a-lapsed-signers-signature-is-made-and-expired), the entry each claim's
/// signer is told by ([`SignerEntries`]), the moment it is
/// judged as of, and whether the policy's move asks.
#[derive(Clone, Debug)]
pub struct Judging {
    pub component: ComponentName,
    pub version: Version,
    pub revision: Revision,
    pub index: Digest,
    /// The store the version was read in: the one its record names, as
    /// the record keeps it, or the bound store, named [`BOUND`], for a
    /// version no record names
    /// (a-published-version-stays-where-it-was-published).
    pub store: Source,
    pub policy_at: Revision,
    /// The judging revision of the version's landed revision, which its
    /// acceptance and what that names of the declarations are read at
    /// (each-check-of-a-move-works-out-the-acceptance); the head, where
    /// the check has no landing to ask.
    pub acceptance_at: Revision,
    /// Whether the check has a landing to ask, so `acceptance_at` is the
    /// version's own judging revision, which a policy its provenance names
    /// is held to ([`Judging::other_policy`]).
    judged: bool,
    /// The signed results that the landing commit of the version's revision
    /// names, which its build record is held to ([`build_record`]); none
    /// where the check has no landing to ask ([`Found`]).
    results: Option<Vec<LandedResult>>,
    each_version: Vec<RequiredClaim>,
    on_index: Vec<Envelope>,
    artifacts: Vec<(Digest, Made, Option<OutputTold>, Vec<Envelope>)>,
    counted: Vec<Digest>,
    /// The signers by a key whose word is taken for the version's landing.
    vouched: Vec<SignerId>,
    entries: SignerEntries,
    /// Who may vouch for a result, once a verdict asked for them
    /// ([`Judging::vouchers`]).
    vouchers: OnceLock<Vouchers>,
    /// Each key that timber does not know and that the policy was read
    /// without, at the judging revision or at the one a move names, where
    /// it is below the landed head
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub unknown_keys: Vec<UnknownKey>,
    at: u64,
    acted: bool,
}

/// Where a version was found: its revision, the one its tag names where
/// the check has the repository, the signed results that the revision's
/// landing commit names, and the store it is read in. The results are not
/// known, and none, where the check has no history of the branch to read a
/// landing from, as a follower's has not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub revision: Revision,
    pub results: Option<Vec<LandedResult>>,
    pub store: Source,
}

/// A version to read for judging: its component, version and index, where
/// it was found, the landed head the channel's policy is read at, the claims a move
/// counted already, the moment judged as of, and whether the policy's
/// move asks ([`Judging`]).
#[derive(Clone, Debug)]
pub struct Reading<'a> {
    pub at_head: &'a Landed,
    pub component: &'a ComponentName,
    pub version: &'a Version,
    pub index: &'a Digest,
    pub found: Found,
    pub counted: Option<&'a Satisfied>,
    pub at: u64,
    pub acted: bool,
}

/// The head of a channel's chain, a move whose signer is told
/// ([`signed`]), as [`head`] checks it: the landed head the policy is read
/// at, the channel as the policy lists it and the policy for it, the
/// move's envelope and maker, its promotion and the revision its claim names, the
/// promotion before it in the chain, none where it is the first, and where
/// its version is found, asked once the check comes to the version.
#[derive(Clone, Copy)]
pub struct Head<'a> {
    pub at_head: &'a Landed,
    pub listed: &'a DeclaredChannel,
    pub required: &'a Required,
    pub asker: Asker,
    pub envelope: &'a Envelope,
    pub made: &'a timber_seams::Made,
    pub promotion: &'a Promotion,
    pub revision: &'a Revision,
    pub before: Option<&'a Promotion>,
    pub found: &'a dyn Fn() -> SeamResult<Found>,
}

/// A move that counted: its version as read and judged, and the claims
/// that satisfied the policy.
#[derive(Clone, Debug)]
pub struct Counted {
    pub judging: Judging,
    pub claims: Vec<Digest>,
}

/// The place of a move in its channel's chain, as [`placed`] checks it: the
/// channel as the policy lists it, the move's promotion and the revision
/// that its claim names, and the promotion before it in the chain, none
/// where it is the first.
#[derive(Clone, Copy)]
pub struct Placing<'a> {
    pub listed: &'a DeclaredChannel,
    pub promotion: &'a Promotion,
    pub revision: &'a Revision,
    pub before: Option<&'a Promotion>,
}

/// `moved` is where a move of its channel can be, checked in this order:
/// from where the claim before it moved the channel to ([`moves_from`]),
/// for a bound channel to a version its bound channel held ([`held_by`]),
/// and to a version whose revision its claim names ([`names_revision`]),
/// as `found`, asked once the two before hold, finds the version, which is
/// the answer. [`head`] asks it of each move that is checked, and status of
/// the move whose results it counts, so the two tell one place alike
/// (a-channel-moves-only-from-the-version-it-is-at,
/// a-channel-is-its-component-and-its-name,
/// every-claim-names-its-revision-and-its-build).
pub fn placed(
    bound: &dyn Bound,
    moved: &Placing<'_>,
    found: &dyn Fn() -> SeamResult<Found>,
) -> SeamResult<Found> {
    moves_from(&moved.listed.channel, moved.before, moved.promotion)?;
    held_by(bound, moved.listed, &moved.promotion.to.index)?;
    let found = found()?;
    names_revision(moved.revision, &found.revision)?;
    Ok(found)
}

/// `head`, a move whose signer is told, checked as every check of a move
/// checks it, in this order: made as its kind is ([`ran`]), at a
/// place in its chain that a move can be at ([`placed`]), to a version that
/// is not withdrawn ([`Judging::not_withdrawn`]), whose
/// build record it asks ([`Judging::built_for`]) and names an address
/// ([`Judging::addressed`]), and the version judged
/// against the claims each version requires and the channel's own, as of
/// the moment the move names, a claim the move counted counting though its
/// signer has since expired or the head lists it no longer, through its
/// entry at the revision the move names ([`Judging::judge`],
/// [`for_cause`], [`SignerEntries`]). A test result counts where it names the
/// address that the move names ([`Beside`]), so a move that was made before
/// its repository had a new address counts by the results it was made on. An apply
/// and a follower's check both ask it, so neither judges a move by rules
/// of its own. A person's move to a version that the channel held before is
/// judged on its approval and the version's own proof
/// ([`Judging::judge_a_persons`], [`Bound::held_before`])
/// (a-reconciler-verifies-before-every-apply,
/// a-follower-counts-a-followed-move-only-where-the-publishers-check-would,
/// a-channel-moves-only-from-the-version-it-is-at,
/// each-check-of-a-move-works-out-the-acceptance,
/// a-lapsed-signers-signature-is-made-and-expired).
pub fn head(checking: &Checking<'_>, head: &Head<'_>) -> SeamResult<Counted> {
    checked(checking, head, true)
}

/// [`head`] for an earlier move that may open a way back: judged under
/// everything that its policy requires, a person's too, so it rests on no
/// other move back.
pub fn first(checking: &Checking<'_>, head: &Head<'_>) -> SeamResult<Counted> {
    checked(checking, head, false)
}

/// `head` checked, a person's move as a way back where `may_go_back` and the
/// channel held the version before.
fn checked(checking: &Checking<'_>, head: &Head<'_>, may_go_back: bool) -> SeamResult<Counted> {
    let beside = Beside::claim(checking.repository, head.envelope);
    let checking = &Checking {
        repository: &beside,
        ..*checking
    };
    let (branch, promotion) = (head.at_head.branch(), head.promotion);
    let promoters = head.required.promoted_by();
    let reads = match head.at_head.vouched().contains(&head.made.signer) {
        true if !head.made.expired => Reads::Landings,
        _ => Reads::at(head.at_head),
    };
    let governed = (branch, reads);
    ran(checking.signers, promoters, governed, head.asker, head.made)?;
    let moved = Placing {
        listed: head.listed,
        promotion,
        revision: head.revision,
        before: head.before,
    };
    let found = placed(checking.bound, &moved, head.found)?;
    let judging = Judging::read(
        checking,
        Reading {
            at_head: head.at_head,
            component: &head.listed.channel.component_name(),
            version: &promotion.to.version,
            index: &promotion.to.index,
            found,
            counted: Some(&promotion.policy),
            at: promotion.at,
            acted: false,
        },
    )?;
    let channel = &head.listed.channel;
    judging.not_withdrawn(checking, channel, Some(&promotion.policy.revision))?;
    judging.addressed(checking)?;
    judging.built_for(
        checking.signers,
        checking.repository,
        branch,
        head.listed,
        head.required,
        head.asker,
    )?;
    if may_go_back && head.asker == Asker::Person {
        let earlier = match &promotion.predecessor {
            Some(last) => checking
                .bound
                .held_before(channel, &promotion.to.index, last),
            None => Ok(None),
        };
        let (claims, _) = judging.judge_a_persons(checking, (channel, head.required), earlier)?;
        return Ok(Counted { judging, claims });
    }
    let under = for_cause(
        head.required,
        promotion.cause.as_ref(),
        back(promotion.from.as_ref(), &promotion.to),
    );
    let claims = judging
        .judge(checking, (channel, &under))?
        .counted(channel)?;
    Ok(Counted { judging, claims })
}

/// The revision a move's claim names, `named`, is its version's,
/// `revision`; refused [`Why::MoveRevision`] naming both otherwise
/// (every-claim-names-its-revision-and-its-build).
pub fn names_revision(named: &Revision, revision: &Revision) -> SeamResult<()> {
    if named == revision {
        return Ok(());
    }
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::MoveRevision {
            named: named.clone(),
            revision: revision.clone(),
        },
        None,
    ))
}

/// One claim asked of a version: the claim, the revision its policy was read
/// at, and the channel that requires it, none where each version does.
struct Asking<'a> {
    wanted: &'a RequiredClaim,
    read_at: &'a Revision,
    channel: Option<&'a ChannelId>,
}

impl<'a> Asking<'a> {
    fn names(&self) -> Names<'a> {
        Names {
            signers: &self.wanted.signers,
            read_at: self.read_at,
        }
    }
}

impl Judging {
    /// `version` read for judging: the claims each version requires read at
    /// the judging revision of its landed revision
    /// ([`Versions::judging`](crate::checking::Versions::judging)), so an
    /// acceptance that lands later binds no version published before it,
    /// none where the policy there declares none
    /// (each-check-of-a-move-works-out-the-acceptance,
    /// the-policy-is-read-from-a-landed-revision); then the entry each
    /// claim's signer is told by, the head's, or, for a claim a move
    /// counted already, the one at the revision that move names, once the
    /// branch is known to have landed it ([`SignerEntries`]); then the
    /// index, the claims attached to it and to each artifact, and each artifact's
    /// making, told once. No artifact's bytes are read.
    pub fn read(checking: &Checking<'_>, version: Reading<'_>) -> SeamResult<Judging> {
        let Reading {
            at_head,
            component,
            version,
            index,
            found:
                Found {
                    revision,
                    results,
                    store,
                },
            counted,
            at,
            acted,
        } = version;
        let judging = checking.versions.judging()?;
        let accepted_at: &dyn At = match &judging {
            Some(judging) => judging,
            None => at_head,
        };
        let head = at_head.revision();
        let acceptance_at = accepted_at.revision().clone();
        let accepting = as_of(checking.policy, head, &acceptance_at);
        let each_version = match policy_at(accepting.as_ref(), accepted_at, &Audience::Acceptance) {
            Ok(required) => required.claims().to_vec(),
            Err(SeamError::Absent(_)) => Vec::new(),
            Err(not) => return Err(not),
        };
        let mut unknown_keys = if acceptance_at == *head {
            Vec::new()
        } else {
            accepting.unknown_keys(&acceptance_at)?
        };
        let mut entries = SignerEntries::at_head(checking.policy, head, &acceptance_at)?;
        if let Some(satisfied) = counted {
            let landed = if satisfied.revision == *head {
                Some(at_head.clone())
            } else {
                checking.versions.landed(&satisfied.revision)?
            };
            if let Some(landed) = landed {
                entries.counted_by(checking.policy, &landed, &satisfied.claims)?;
                also(&mut unknown_keys, entries.unknown_keys().to_vec());
            }
        }
        let counted = counted.map_or_else(Vec::new, |satisfied| satisfied.claims.clone());
        let publishers = publishers(&each_version);
        let publishers = Names {
            signers: &publishers,
            read_at: &acceptance_at,
        };
        let meta = checking.versions.index(index)?;
        let on_index = checking.versions.claims_of(index)?;
        let mut artifacts = Vec::new();
        for artifact in meta.artifacts() {
            let claims = checking.versions.claims_of(&artifact.digest)?;
            let read_for = ReadFor {
                repository: checking.repository,
                component: Some(component),
            };
            let (made, output) = made(
                checking.signers,
                &read_for,
                &entries,
                publishers,
                &revision,
                &counted,
                &artifact.digest,
                &claims,
            )?;
            artifacts.push((artifact.digest.clone(), made, output, claims));
        }
        Ok(Judging {
            component: component.clone(),
            version: version.clone(),
            revision,
            results,
            index: index.clone(),
            store,
            policy_at: head.clone(),
            acceptance_at,
            judged: judging.is_some(),
            each_version,
            on_index,
            artifacts,
            counted,
            vouched: at_head.vouched().to_vec(),
            entries,
            vouchers: OnceLock::new(),
            unknown_keys,
            at,
            acted,
        })
    }

    /// What each claim of the version is read for.
    fn read_for<'a>(&'a self, repository: &'a dyn Repository) -> ReadFor<'a> {
        ReadFor {
            repository,
            component: Some(&self.component),
        }
    }

    /// No channel moves to a version that the default branch's policy
    /// withdraws: refused [`Why::Withdrawn`] naming `channel`, the version,
    /// the policy's revision and its reason. Every move of a channel asks it,
    /// the policy's and a person's, forward and back: a new one with no
    /// `named`, and a recorded one with the revision of the policy that it
    /// names ([`Versions::withdrawn`](crate::checking::Versions::withdrawn))
    /// (a-withdrawn-version-stays-published-and-no-channel-moves-to-it).
    pub fn not_withdrawn(
        &self,
        checking: &Checking<'_>,
        channel: &ChannelId,
        named: Option<&Revision>,
    ) -> SeamResult<()> {
        let versions = checking.versions;
        let Some(withdrawal) = versions.withdrawn(&self.component, &self.version, named)? else {
            return Ok(());
        };
        Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::Withdrawn {
                channel: channel.clone(),
                version: self.version.clone(),
                revision: withdrawal.revision,
                reason: withdrawal.reason,
            },
            None,
        ))
    }

    /// The version names where it was built from: refused
    /// [`Why::Misnamed`] where an artifact's build records, by signers that
    /// the policy at the landed head names, say that their repository has no
    /// address, and none names the one that is read for. Every move of a
    /// channel asks it, the policy's and a person's, whether or not a build
    /// record is required, and one of a repository with no address too, since
    /// a version tried on a computer alone reaches no channel
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    pub fn addressed(&self, checking: &Checking<'_>) -> SeamResult<()> {
        let mut signers: Option<Vec<NamedSigner>> = None;
        for (artifact, _, _, own) in &self.artifacts {
            let records: Vec<(&Envelope, Claim)> = own
                .iter()
                .filter_map(|envelope| Some((envelope, Claim::from_envelope(envelope)?)))
                .filter(|(_, claim)| {
                    claim.kind == ClaimKind::Provenance
                        && claim.revision == self.revision
                        && names::is_timbers(claim)
                })
                .collect();
            let says_none = |claim: &Claim| claim.names() == NamedRepository::NoAddress;
            if !records.iter().any(|(_, claim)| says_none(claim)) {
                continue;
            }
            let signers = match &signers {
                Some(signers) => signers,
                None => signers.insert(builders(checking.policy, &self.policy_at)?),
            };
            let mut none = None;
            let mut named = false;
            for (envelope, claim) in &records {
                let kind = Some(claim.kind);
                let told = tell(checking.signers, signers, artifact, envelope, kind)?;
                if !told.counts {
                    continue;
                }
                match claim.names() {
                    NamedRepository::NoAddress => {
                        none.get_or_insert(told.envelope);
                    }
                    NamedRepository::At(at) => named |= checking.repository.has(&at)?,
                    NamedRepository::NotSaid => {}
                }
            }
            if let (Some(claim), false) = (none, named) {
                return Err(names::refused(timber_seams::MisnamedClaim {
                    claim,
                    kind: ClaimKind::Provenance,
                    why: timber_seams::Misnamed::NoAddress {
                        read_for: checking.repository.called()?,
                    },
                }));
            }
        }
        Ok(())
    }

    /// The version's build record, which a move the policy makes counts
    /// on, asked of each artifact of its index through `promoters`, the
    /// channel's, at the version's revision on `branch`, the governed
    /// branch, for `repository` and the version's component
    /// ([`build_record`]).
    pub fn built(
        &self,
        bound: &[Box<dyn Signer>],
        repository: &dyn Repository,
        branch: &Branch,
        promoters: &[NamedSigner],
    ) -> SeamResult<()> {
        let artifacts: Vec<(&Digest, &[Envelope])> = self
            .artifacts
            .iter()
            .map(|(artifact, _, _, own)| (artifact, own.as_slice()))
            .collect();
        let landed = Landing {
            branch,
            revision: &self.revision,
            results: self.results.as_deref(),
            vouched: &self.vouched,
            counted: &self.counted,
        };
        let read_for = self.read_for(repository);
        build_record(bound, &read_for, &landed, promoters, &artifacts)
    }

    /// The version's build record ([`Judging::built`]) where a move of
    /// `asker`'s kind of `channel` asks it, through the promoters of
    /// `required`, the channel's policy: the policy's move always, and a
    /// person's move of a channel bound to no other, since a version that no
    /// executor the channel trusts built moves no channel; a bound
    /// channel's person's move asks none, since a person's move rests on its
    /// signature and on the version that the bound channel held (a-channel-move-is-signed-by-whoever-makes-it,
    /// only-the-gate-accepts-or-promotes).
    pub fn built_for(
        &self,
        bound: &[Box<dyn Signer>],
        repository: &dyn Repository,
        branch: &Branch,
        channel: &DeclaredChannel,
        required: &Required,
        asker: Asker,
    ) -> SeamResult<()> {
        let is_bound = channel.promotes_from.is_some();
        match asker {
            Asker::Person if is_bound => Ok(()),
            Asker::Ci | Asker::Person => {
                self.built(bound, repository, branch, required.promoted_by())
            }
        }
    }

    /// The version, asked to move to the channel `id`, whose policy is
    /// `channel`, held to the policy its provenance names
    /// ([`Judging::other_policy`]); then the checks `channel` requires of
    /// it, judged once by [`checks::judged`] whatever artifacts it has, each
    /// one not met answered at once ([`Count::ChecksWanting`]); then each
    /// artifact, in the index's order, against the claims each
    /// version requires and then `channel`'s own, each in the policy's
    /// order and asked of artifacts made its way, a verdict of an
    /// output's task as [`Judging::asks`] says, and found for an artifact
    /// told as an output only in the provenances that told it;
    /// the first wanting refuses the whole
    /// (a-version-with-one-refused-artifact-is-refused-whole,
    /// a-versions-notes-are-rendered-by-the-version-rules-tool). An
    /// acceptance counts for no claim
    /// (timber-signs-under-the-public-catalogue-of-claim-kinds). A soak is
    /// judged once for the version's index, as of the moment judged, and
    /// its answer stands for every artifact ([`Judging::soaked`]).
    pub fn judge(
        &self,
        checking: &Checking<'_>,
        channel: (&ChannelId, &Required),
    ) -> SeamResult<Count> {
        Ok(self.judge_own(checking, channel)?.0)
    }

    /// A person's move of `channel` judged: the claims that met what it asks,
    /// and the earlier move it goes back to. `earlier` is what the channel's
    /// own chain answers of the version ([`Bound::held_before`]). Where an
    /// earlier move counted, the approval that signs this one is enough beside
    /// the version's own proof ([`on_approval`]), and the move is judged under
    /// everything that `required` asks otherwise
    /// (stable-moves-once-every-requirement-of-its-policy-holds,
    /// each-apply-checks-the-whole-move-it-runs).
    pub fn judge_a_persons(
        &self,
        checking: &Checking<'_>,
        (channel, required): (&ChannelId, &Required),
        earlier: SeamResult<Option<HeldBefore>>,
    ) -> SeamResult<(Vec<Digest>, Option<HeldBefore>)> {
        let judged = |under: &Required| self.judge(checking, (channel, under))?.counted(channel);
        match earlier {
            Ok(Some(held)) => Ok((judged(&on_approval(required))?, Some(held))),
            Ok(None) => Ok((judged(required)?, None)),
            Err(earlier) => judged(required)
                .map(|claims| (claims, None))
                .map_err(|not| beside_the_earlier(not, earlier)),
        }
    }

    /// Takes `wanting`, which a reader of a file answers for itself, out of
    /// what each version requires and out of `channel`'s own requirements.
    pub(crate) fn ask_no_more(&mut self, wanting: &RequiredClaim, channel: &mut Required) {
        self.each_version.retain(|claim| claim != wanting);
        if let Required::Channel { claims, .. } = channel {
            claims.retain(|claim| claim != wanting);
        }
    }

    /// [`Judging::judge`], and beside it the claims that met each of
    /// `channel`'s own requirements, in the policy's order, each once: a
    /// check by the signed result that passed it, and a soak by the report
    /// that started it. The policy's move on requirements names them as its cause
    /// (stable-moves-once-every-requirement-of-its-policy-holds).
    pub fn judge_own(
        &self,
        checking: &Checking<'_>,
        (id, channel): (&ChannelId, &Required),
    ) -> SeamResult<(Count, Vec<Digest>)> {
        let wanted: Vec<&RequiredClaim> =
            self.each_version.iter().chain(channel.claims()).collect();
        let each_version = self.each_version.len();
        if let Some(refused) = self.other_policy(checking, channel)? {
            return Ok((refused, Vec::new()));
        }
        let mut met_by_place: Vec<Option<Digest>> = vec![None; channel.claims().len()];
        let read_at = |place: usize| {
            if place < each_version {
                &self.acceptance_at
            } else {
                &self.policy_at
            }
        };
        // Who may have offered an artifact, as each side's claims name them.
        let accepted = merged(&Required::Acceptance {
            claims: self.each_version.clone(),
        });
        let own_named = merged(channel);
        let named = [
            Names {
                signers: &accepted,
                read_at: &self.acceptance_at,
            },
            Names {
                signers: &own_named,
                read_at: &self.policy_at,
            },
        ];
        let mut claims: Vec<Digest> = Vec::new();
        // The checks of the version before any claim on an artifact, and once
        // (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
        match self.checked(checking, (id, channel))? {
            Ok(met) => {
                for (place, envelope) in met {
                    if let Some(met) = met_by_place.get_mut(place) {
                        *met = Some(envelope.clone());
                    }
                    if !claims.contains(&envelope) {
                        claims.push(envelope);
                    }
                }
            }
            Err(wanting) => return Ok((wanting, Vec::new())),
        }
        let mut soaks: Vec<(usize, Result<Digest, WhyWanting>)> = Vec::new();
        let (at_judging, at_head) = self.declared_for(checking.policy, &wanted, each_version)?;
        let declared_by = |place: usize| match &at_head {
            Some(at_head) if place >= each_version => at_head,
            _ => &at_judging,
        };
        for (artifact, made, told, own) in &self.artifacts {
            for (place, wanted) in wanted
                .iter()
                .enumerate()
                .filter(|(_, c)| c.asked_of.asks(*made == Made::Built))
                .filter(|(place, c)| self.asks(declared_by(*place), c, told.as_ref()))
            {
                let from = told
                    .as_ref()
                    .filter(|_| of_a_task(declared_by(place), wanted).is_some())
                    .map(|t| t.by.as_slice());
                let found = if wanted.soak_time.is_some() {
                    match soaks.iter().find(|(p, _)| *p == place) {
                        Some((_, soaked)) => soaked.clone(),
                        None => {
                            let soaked = self.soaked(checking, wanted, read_at(place))?;
                            soaks.push((place, soaked.clone()));
                            soaked
                        }
                    }
                } else {
                    self.found(
                        checking,
                        &Asking {
                            wanted,
                            read_at: read_at(place),
                            channel: (place >= each_version).then_some(id),
                        },
                        (artifact, own),
                        from,
                        &named,
                    )?
                };
                match found {
                    Ok(envelope) => {
                        if let Some(met) = place
                            .checked_sub(each_version)
                            .and_then(|at| met_by_place.get_mut(at))
                        {
                            met.get_or_insert_with(|| envelope.clone());
                        }
                        if !claims.contains(&envelope) {
                            claims.push(envelope);
                        }
                    }
                    Err(why) => {
                        return Ok((
                            Count::Wanting {
                                version: self.version.clone(),
                                artifact: artifact.clone(),
                                wanting: (*wanted).clone(),
                                why,
                            },
                            Vec::new(),
                        ))
                    }
                }
            }
        }
        let mut met: Vec<Digest> = Vec::new();
        for envelope in met_by_place.into_iter().flatten() {
            if !met.contains(&envelope) {
                met.push(envelope);
            }
        }
        Ok((Count::Counted { claims }, met))
    }

    /// The checks among `channel`'s own requirements judged at the
    /// version's revision, with the claims its move counted: each one's
    /// place there and the signed result that passed it, or
    /// [`Count::ChecksWanting`] where one is not met, with why each pass of a
    /// missing one does not count ([`Judging::lacking`]). Unreadable naming the
    /// landing where it answers the results as last fetched and the move
    /// counted no pass of one ([`checks::Checks::acted_on`]).
    fn checked(
        &self,
        checking: &Checking<'_>,
        (id, channel): (&ChannelId, &Required),
    ) -> SeamResult<Result<Vec<(usize, Digest)>, Count>> {
        let requiring = Requiring {
            signers: checking.signers,
            entries: &self.entries,
            policy: checking.policy,
            repository: checking.repository,
            required: channel.claims(),
            read_at: &self.policy_at,
            revision: &self.revision,
            counted: &self.counted,
        };
        let Some(mut judged) = checks::judged(&requiring, |checks| {
            checking.versions.checks_at(&self.revision, checks)
        })?
        else {
            return Ok(Ok(Vec::new()));
        };
        let passes = std::mem::take(&mut judged.uncounted);
        let standings = judged.acted_on(&self.revision, &self.counted)?;
        let required = channel
            .claims()
            .iter()
            .enumerate()
            .filter(|(_, claim)| claim.kind == ClaimKind::Check);
        let mut met = Vec::new();
        for ((place, wanting), stands) in required.clone().zip(&standings) {
            let Standing::Passed { envelope, .. } = &stands.standing else {
                let mut uncounted = Vec::new();
                for ((_, wanted), stands) in required.zip(&standings) {
                    let asking = Asking {
                        wanted,
                        read_at: &self.policy_at,
                        channel: Some(id),
                    };
                    for pass in passes.iter().filter(|pass| pass.check == stands.check) {
                        if !matches!(stands.standing, Standing::Missing { .. }) {
                            continue;
                        }
                        let result = Recorded::from(pass);
                        match self.lacking(checking, &asking, result)? {
                            Some(WhyWanting::Uncounted(why)) if !uncounted.contains(&why) => {
                                uncounted.push(why);
                            }
                            _ => {}
                        }
                    }
                }
                return Ok(Err(Count::ChecksWanting {
                    version: self.version.clone(),
                    revision: self.revision.clone(),
                    standings: standings.clone(),
                    wanting: wanting.clone(),
                    uncounted,
                }));
            };
            met.push((place, envelope.clone()));
        }
        Ok(Ok(met))
    }

    /// The refusal of a version whose provenance names another policy than
    /// the file its acceptance was read from, asked before any claim: the
    /// first provenance of the version's revision, in the index's order,
    /// that names a policy, counts for a provenance required, and gives
    /// another digest than that file's or none. None where each names that
    /// file, where no provenance that counts names a policy, whose digest is
    /// then not asked, and where the check has no landing to ask
    /// (each-check-of-a-move-works-out-the-acceptance).
    fn other_policy(
        &self,
        checking: &Checking<'_>,
        channel: &Required,
    ) -> SeamResult<Option<Count>> {
        if !self.judged {
            return Ok(None);
        }
        let required: Vec<(&RequiredClaim, &Revision)> = self
            .each_version
            .iter()
            .map(|wanted| (wanted, &self.acceptance_at))
            .chain(channel.claims().iter().map(|own| (own, &self.policy_at)))
            .filter(|(wanted, _)| wanted.kind == ClaimKind::Provenance)
            .collect();
        let mut read: Option<Digest> = None;
        for (artifact, _, _, own) in &self.artifacts {
            for envelope in own {
                let Some(claim) = Claim::from_envelope(envelope) else {
                    continue;
                };
                if claim.kind != ClaimKind::Provenance || claim.revision != self.revision {
                    continue;
                }
                let policies = provenance::policies(&claim);
                if policies.is_empty() {
                    continue;
                }
                for (wanted, read_at) in &required {
                    let names = Names {
                        signers: &wanted.signers,
                        read_at,
                    };
                    let (told, _) = tell_for(
                        checking.signers,
                        &self.entries.of(names, envelope),
                        artifact,
                        envelope,
                        Some(claim.kind),
                        &self.read_for(checking.repository),
                    )?;
                    let (true, Some(signer)) = (told.counts, told.made_by) else {
                        continue;
                    };
                    if told.expired && !self.counted.contains(&told.envelope) {
                        continue;
                    }
                    let read = match &read {
                        Some(read) => read,
                        None => {
                            let over = self
                                .policy_as_of(checking.policy, &self.acceptance_at)
                                .signed_over(&self.acceptance_at)?;
                            read.insert(over.policy)
                        }
                    };
                    if let Some(named) = policies.iter().find(|named| named.as_ref() != Some(read))
                    {
                        return Ok(Some(Count::Wanting {
                            version: self.version.clone(),
                            artifact: artifact.clone(),
                            wanting: (*wanted).clone(),
                            why: WhyWanting::OtherPolicy {
                                signer,
                                named: named.clone(),
                                read: read.clone(),
                                revision: self.acceptance_at.clone(),
                            },
                        }));
                    }
                    break;
                }
            }
        }
        Ok(None)
    }

    /// The policy that this check reads at `revision` ([`as_of`]).
    fn policy_as_of<'a>(
        &self,
        policy: &'a dyn Policy,
        revision: &Revision,
    ) -> Box<dyn Policy + 'a> {
        as_of(policy, &self.policy_at, revision)
    }

    /// What the declarations say of `wanted`, the claims each version
    /// requires, the first `each_version` of them, and then the channel's
    /// own: those at the judging revision for the first, and those at the
    /// landed head for the second, none where the two revisions are one,
    /// read once, so each claim is asked by the declarations of the policy
    /// that requires it (each-check-of-a-move-works-out-the-acceptance,
    /// the-policy-names-the-artifacts-each-claim-is-asked-of).
    fn declared_for(
        &self,
        policy: &dyn Policy,
        wanted: &[&RequiredClaim],
        each_version: usize,
    ) -> SeamResult<(Declared, Option<Declared>)> {
        if self.acceptance_at == self.policy_at {
            return Ok((self.declared(policy, &self.policy_at, wanted)?, None));
        }
        let (accepted, own) = wanted.split_at(each_version);
        Ok((
            self.declared(policy, &self.acceptance_at, accepted)?,
            Some(self.declared(policy, &self.policy_at, own)?),
        ))
    }

    /// What the policy at `at` declares of its components' outputs
    /// ([`Declared`]), read only where one of `wanted` is a
    /// verdict of a check; none where the policy declares none
    /// (the-policy-names-the-artifacts-each-claim-is-asked-of,
    /// the-policy-is-read-from-a-landed-revision).
    fn declared(
        &self,
        policy: &dyn Policy,
        at: &Revision,
        wanted: &[&RequiredClaim],
    ) -> SeamResult<Declared> {
        let verdict_of_a_check = wanted
            .iter()
            .any(|c| c.kind == ClaimKind::Verdict && c.check.is_some());
        if !verdict_of_a_check {
            return Ok(Declared::default());
        }
        let declarations = match self.policy_as_of(policy, at).declarations(at) {
            Ok(declarations) => declarations,
            Err(SeamError::Absent(_)) => return Ok(Declared::default()),
            Err(not) => return Err(not),
        };
        let outputs = declarations
            .components
            .iter()
            .find(|c| c.name == self.component)
            .map_or_else(Vec::new, |c| c.outputs.clone());
        let mut by_task: BTreeMap<String, Vec<OutputName>> = BTreeMap::new();
        for output in &outputs {
            if let Some(task) = declarations.tasks.get(output) {
                by_task
                    .entry(task.as_str().to_string())
                    .or_default()
                    .push(output.clone());
            }
        }
        let elsewhere = declarations
            .components
            .iter()
            .filter(|c| c.name != self.component)
            .flat_map(|c| &c.outputs)
            .filter_map(|output| declarations.tasks.get(output))
            .map(|task| task.as_str().to_string())
            .filter(|task| !by_task.contains_key(task))
            .collect();
        Ok(Declared {
            outputs,
            by_task,
            elsewhere,
        })
    }

    /// Whether `wanted` is asked of an artifact `told` as an output. A
    /// verdict whose check is the task the policy names for outputs of
    /// the version's component ([`of_a_task`]) is asked of those outputs'
    /// artifacts, and of every built artifact told as no output the
    /// policy declares for the component, an artifact whose counted
    /// provenances tell none among them. Where one of those outputs has
    /// no artifact told as it, it is asked of every artifact. A verdict
    /// whose check is a task the policy names for outputs of other
    /// components alone is asked of no artifact of the version, since
    /// none of them is such an output's artifact. Every other claim is
    /// asked of every artifact
    /// (the-policy-names-the-artifacts-each-claim-is-asked-of).
    fn asks(&self, declared: &Declared, wanted: &RequiredClaim, told: Option<&OutputTold>) -> bool {
        if of_another_components_task(declared, wanted) {
            return false;
        }
        let Some(outputs) = of_a_task(declared, wanted) else {
            return true;
        };
        let each_told = outputs.iter().all(|output| {
            self.artifacts
                .iter()
                .any(|(_, _, t, _)| t.as_ref().is_some_and(|t| t.output == *output))
        });
        !each_told
            || told.is_none_or(|t| {
                outputs.contains(&t.output) || !declared.outputs.contains(&t.output)
            })
    }

    /// The soak `wanted` requires of the version, judged once through the
    /// one reading of a soak ([`soak::judged`]) as of the moment judged: of
    /// the installation it names, following the channel the policy at the
    /// landed head declares it on, its own where it has one, counted
    /// through the signers `wanted` names; the report that met it, or
    /// [`WhyWanting::Soaking`] with the time it ran. Absent naming the
    /// installation where the policy declares none of that name in the
    /// version's component (a-soak-counts-the-versions-after-it).
    fn soaked(
        &self,
        checking: &Checking<'_>,
        wanted: &RequiredClaim,
        read_at: &Revision,
    ) -> SeamResult<Result<Digest, WhyWanting>> {
        let (Some(installation), Some(soak_time)) = (&wanted.installation, &wanted.soak_time)
        else {
            return Ok(Err(WhyWanting::Missing));
        };
        let follows = checking
            .policy
            .installations(&self.policy_at)?
            .into_iter()
            .find(|d| d.name == *installation && d.channel.component_name() == self.component)
            .map(|d| d.channel)
            .ok_or_else(|| {
                SeamError::absent(
                    &Source::new(Seam::Policy, BOUND),
                    format!(
                        "installation {installation} of {} at {}",
                        self.component, self.policy_at
                    ),
                )
            })?;
        let soaked = soak::judged(
            checking.chains,
            checking.signers,
            checking.repository,
            &Soaking {
                installation,
                component: &self.component,
                follows: &follows,
                reporters: Names {
                    signers: &wanted.signers,
                    read_at,
                },
                entries: &self.entries,
                version: &self.version,
                soak_time,
                at: self.at,
                acted: self.acted,
            },
        )?;
        Ok(match soaked {
            Soak::Holds { report } => Ok(report),
            Soak::Wanting { ran } => Err(WhyWanting::Soaking { ran }),
        })
    }

    /// The envelope of the first claim that counts for `wanted`, among
    /// those attached to `artifact` and then to the index, which a claim
    /// about the version is, or why none does: a claim counts only for
    /// the revision it names
    /// (every-claim-names-its-revision-and-its-build), through a signer
    /// `wanted` names within its reach
    /// (a-claim-counts-only-through-a-signer-the-policy-names), by the entry
    /// the head gives it, or the move that counted the claim already
    /// ([`SignerEntries`]), a verdict by the entry that `wanted` carries
    /// too where the policy it was read from is another ([`tell_carried`]),
    /// never from an identity that has expired unless a move counted it
    /// (a-lapsed-signers-signature-is-made-and-expired), and a report only
    /// of the installation `wanted` names. A verdict counts carried in the
    /// provenance alone, one of this artifact by a signer that may
    /// vouch for it ([`Vouching`]), for the check required and the
    /// provenance's build, passing, and only in a provenance among `from` where it is
    /// given, the provenances that told the artifact's output; a rebuild only from a signer other than the
    /// provenance's maker, saying the digests matched; and a test only
    /// where its body says it passed, of the suite and on the installation
    /// `wanted` names, where it names them, a body of another form counting
    /// for none (stable-moves-once-every-requirement-of-its-policy-holds).
    /// Where no claim came nearer, a pass that is carried and does not count
    /// is why ([`Judging::lacking`]), and then that the head no longer lists
    /// a signer `wanted` names ([`WhyWanting::Unlisted`]).
    fn found(
        &self,
        checking: &Checking<'_>,
        asking: &Asking<'_>,
        (artifact, own): (&Digest, &[Envelope]),
        from: Option<&[Digest]>,
        named: &[Names<'_>],
    ) -> SeamResult<Result<Digest, WhyWanting>> {
        let (bound, wanted) = (checking.signers, asking.wanted);
        let names = asking.names();
        let read_for = self.read_for(checking.repository);
        let attached = own
            .iter()
            .map(|e| (artifact, e))
            .chain(self.on_index.iter().map(|e| (&self.index, e)));
        let mut near = None;
        let mut passes: Vec<(provenance::Carried, bool)> = Vec::new();
        for (on, envelope) in attached {
            let Some(claim) = Claim::on(envelope, on) else {
                continue;
            };
            if claim.revision != self.revision {
                continue;
            }
            let told = match wanted.kind {
                ClaimKind::Verdict => {
                    if from.is_some_and(|from| on != artifact || !from.contains(&envelope.digest()))
                    {
                        continue;
                    }
                    let Some(provenance) = Provenance::of(&claim) else {
                        continue;
                    };
                    let of_it = provenance.carried.iter().filter(|carried| {
                        wanted.check.as_ref() == Some(&carried.check)
                            && claim.build.as_ref() == Some(&carried.build)
                            && carried.outcome == Outcome::Pass
                    });
                    let vouching = Vouching {
                        bound,
                        entries: &self.entries,
                        vouchers: self.vouchers(checking.policy)?,
                        on,
                        revision: &self.revision,
                        envelope,
                        claim: &claim,
                        read_for,
                    };
                    let mut told = Vec::new();
                    for (carried, carrier) in vouching.each(of_it)? {
                        let result = tell_carried(
                            bound,
                            (&self.entries, names),
                            checking.repository,
                            on,
                            &carrier,
                            carried,
                        )?;
                        if let Some(misnamed) = carrier.misnamed {
                            near.get_or_insert(WhyWanting::Misnamed(misnamed));
                        } else if !result.counts {
                            passes.push((carried.clone(), carrier.counts));
                        } else if let Some(signer) = carrier
                            .expired
                            .filter(|_| !self.counted.contains(&carrier.envelope))
                            .filter(|_| !self.counted.contains(&result.envelope))
                        {
                            near.get_or_insert(WhyWanting::Expired { signer });
                            continue;
                        }
                        told.push(result);
                    }
                    told
                }
                ClaimKind::Test => {
                    let passed = claim.kind == ClaimKind::Test
                        && TestResult::of(&claim).is_some_and(|test| {
                            test.passed()
                                && wanted
                                    .suite
                                    .as_ref()
                                    .is_none_or(|suite| test.suite.as_ref() == Some(suite))
                                && wanted.installation.as_ref().is_none_or(|installation| {
                                    test.installation.as_ref() == Some(installation)
                                })
                        });
                    if !passed {
                        continue;
                    }
                    let entries = self.entries.of(names, envelope);
                    let kind = Some(ClaimKind::Test);
                    vec![tell_for(bound, &entries, on, envelope, kind, &read_for)?.0]
                }
                kind if kind == claim.kind => {
                    let entries = self.entries.of(names, envelope);
                    vec![tell_for(bound, &entries, on, envelope, Some(kind), &read_for)?.0]
                }
                _ => continue,
            };
            for told in told {
                if let Some(misnamed) = told.is_misnamed() {
                    near.get_or_insert(WhyWanting::Misnamed(misnamed));
                }
                let (true, Some(maker)) = (told.counts, told.made_by) else {
                    continue;
                };
                if wanted.kind == ClaimKind::Report
                    && (wanted.installation.is_none() || told.installation != wanted.installation)
                {
                    continue;
                }
                if told.expired && !self.counted.contains(&told.envelope) {
                    near.get_or_insert(WhyWanting::Expired { signer: maker });
                    continue;
                }
                if wanted.kind == ClaimKind::Rebuild
                    && (self.offerers(bound, artifact, own, named)?.contains(&maker)
                        || !catalogue::matched(&claim))
                {
                    near.get_or_insert(WhyWanting::Unmatched { signer: maker });
                    continue;
                }
                return Ok(Ok(told.envelope));
            }
        }
        if let Some(near) = near {
            return Ok(Err(near));
        }
        // One that a move counted is what a person asks about first.
        let counted = |(pass, _): &(provenance::Carried, bool)| {
            self.counted.contains(&pass.envelope.digest())
        };
        passes.sort_by_key(|pass| !counted(pass));
        for (pass, _) in &passes {
            if let Some(why) = self.lacking(checking, asking, Recorded::from(pass))? {
                return Ok(Err(why));
            }
        }
        if passes.iter().any(|(_, vouched)| !vouched) {
            let (signers, named_at) = self.vouchers(checking.policy)?.asked();
            return Ok(Err(WhyWanting::Unvouched { signers, named_at }));
        }
        Ok(Err(match self.entries.unlisted(names) {
            Some((signer, revision)) => WhyWanting::Unlisted { signer, revision },
            None => WhyWanting::Missing,
        }))
    }

    /// Who may vouch for a result of the version
    /// ([`SignerEntries::vouchers`]), read the first time that a verdict is
    /// wanted, and once.
    fn vouchers(&self, policy: &dyn Policy) -> SeamResult<&Vouchers> {
        if let Some(vouchers) = self.vouchers.get() {
            return Ok(vouchers);
        }
        let named = publishers(&self.each_version);
        let names = Names {
            signers: &named,
            read_at: &self.acceptance_at,
        };
        let vouchers = self.entries.vouchers(policy, names)?;
        Ok(self.vouchers.get_or_init(|| vouchers))
    }

    /// Why `result`, a pass that does not count for `asking`, does not: by
    /// the policy that the requirement was read at first
    /// ([`WhyWanting::Uncounted`]); and where that one counts it, by the
    /// landed head's, which may list no entry of the signer that made it
    /// ([`WhyWanting::Unlisted`]) or lack something of it. None where either
    /// policy is absent, or no entry could be asked. It is asked on a
    /// refusal's path alone, so an answer that counts asks nothing more.
    fn lacking(
        &self,
        checking: &Checking<'_>,
        asking: &Asking<'_>,
        result: Recorded<'_>,
    ) -> SeamResult<Option<WhyWanting>> {
        let table = asking.channel.map_or_else(
            || ACCEPTANCE_TABLE.to_string(),
            |channel| channel_table(checking.policy, &self.policy_at, channel),
        );
        let requirement = Requirement {
            claim: asking.wanted,
            table: &table,
        };
        let why = |revision: &Revision, signers: &[NamedSigner]| {
            uncounted(
                checking.signers,
                checking.repository,
                (revision, signers),
                Some(requirement),
                result,
            )
        };
        let signers_at = |revision: &Revision| match self
            .policy_as_of(checking.policy, revision)
            .signers(revision)
        {
            Ok(signers) => Ok(Some(signers)),
            Err(SeamError::Absent(_)) => Ok(None),
            Err(not) => Err(not),
        };
        let Some(signers) = signers_at(asking.read_at)? else {
            return Ok(None);
        };
        if let Some(why) = why(asking.read_at, &signers) {
            return Ok(Some(WhyWanting::Uncounted(why)));
        }
        if *asking.read_at == self.policy_at {
            return Ok(None);
        }
        let told = result_by(
            checking.signers,
            &asking.wanted.signers,
            checking.repository,
            result,
        )?;
        let (Some(maker), Some(signers)) = (told.made_by, signers_at(&self.policy_at)?) else {
            return Ok(None);
        };
        if !signers.iter().any(|entry| entry.id == maker) {
            return Ok(Some(WhyWanting::Unlisted {
                signer: maker,
                revision: self.policy_at.clone(),
            }));
        }
        Ok(why(&self.policy_at, &signers).map(WhyWanting::Uncounted))
    }

    /// Which of `named` made each provenance of the version's revision
    /// attached to `artifact`, each told by its entry ([`SignerEntries`]).
    fn offerers(
        &self,
        bound: &[Box<dyn Signer>],
        artifact: &Digest,
        own: &[Envelope],
        named: &[Names<'_>],
    ) -> SeamResult<Vec<SignerId>> {
        let mut makers = Vec::new();
        for envelope in own {
            let Some(claim) = Claim::on(envelope, artifact) else {
                continue;
            };
            let of_it = claim.subject == *artifact && claim.revision == self.revision;
            if claim.kind != ClaimKind::Provenance || !of_it {
                continue;
            }
            let mut entries: Vec<NamedSigner> = Vec::new();
            for entry in named.iter().flat_map(|n| self.entries.of(*n, envelope)) {
                if !entries.iter().any(|held| held.id == entry.id) {
                    entries.push(entry);
                }
            }
            // Who offered it, which counts no claim, so no name is asked.
            let told = tell(bound, &entries, artifact, envelope, Some(claim.kind))?;
            makers.extend(told.made_by);
        }
        Ok(makers)
    }
}

/// The build record of a version of `revision`, which a move the policy
/// makes counts on: each of `artifacts`, an artifact's digest with its
/// own claims in the index's order, carries a provenance naming
/// `revision` told through `promoters`, each given the kind of a
/// provenance: by one listed by a key ([`by_key`]), where the check read the
/// landing, or by a workflow in a
/// run on `branch`, the governed branch, at that revision. The first
/// artifact with none refuses the move [`Why::BuildRecord`], naming it, the
/// branch, the revision and why, from the first provenance by a promoter
/// that came nearest: a key's where the check read no landing
/// ([`Unbuilt::LandingUnread`]) before any other, a workflow's made in no run, on another branch, or at
/// another revision, or one whose file is not of the signed result that the
/// landing commit names ([`off_the_result`]), or one that is not for the
/// repository and the component of `read_for`; or no promoter's provenance at
/// all (a-policys-move-counts-only-for-a-version-that-landed-on-its-branch,
/// a-channels-policy-says-which-executors-it-trusts,
/// offering-is-never-trusting). A promoter's identity that has since
/// expired still built what it built. It reads nothing itself: each
/// apply asks it through the channel's promoters ([`Judging::built`]),
/// and a layout through the signers its required promotion names, so the
/// two count a move alike
/// (a-given-layout-admits-what-a-counted-move-reached).
pub fn build_record(
    bound: &[Box<dyn Signer>],
    read_for: &ReadFor<'_>,
    landed: &Landing<'_>,
    promoters: &[NamedSigner],
    artifacts: &[(&Digest, &[Envelope])],
) -> SeamResult<()> {
    let promoters: Vec<NamedSigner> = promoters
        .iter()
        .cloned()
        .map(|mut signer| {
            if !signer.kinds.contains(&ClaimKind::Provenance) {
                signer.kinds.push(ClaimKind::Provenance);
            }
            signer
        })
        .collect();
    for (artifact, own) in artifacts {
        if let Some(why) = unbuilt(bound, read_for, landed, &promoters, artifact, own)? {
            return Err(SeamError::refused(
                &Source::new(Seam::Policy, BOUND),
                Why::BuildRecord {
                    artifact: (*artifact).clone(),
                    branch: landed.branch.clone(),
                    revision: landed.revision.clone(),
                    why,
                },
                None,
            ));
        }
    }
    Ok(())
}

/// The landing that a version's build record is held to ([`build_record`]):
/// the governed branch, the version's revision there, and the signed results
/// that its landing commit names, none where the check read no landing
/// ([`Reads`]); the signers by a key whose word a proof's reader takes in
/// place of a landing; and the claims that a move counted already, whose
/// signers' word stands though their key has ended since
/// (a-lapsed-signers-signature-is-made-and-expired).
#[derive(Clone, Copy, Debug)]
pub struct Landing<'a> {
    pub branch: &'a Branch,
    pub revision: &'a Revision,
    pub results: Option<&'a [LandedResult]>,
    pub vouched: &'a [SignerId],
    pub counted: &'a [Digest],
}

/// Why `artifact`, carrying `own`, has no build record of the landing
/// `landed` ([`build_record`]), none where it has one. No promoter's
/// provenance is told as one made in no run only where no promoter is listed
/// by a key, so a policy that lists one is told nothing untrue of it.
fn unbuilt(
    bound: &[Box<dyn Signer>],
    read_for: &ReadFor<'_>,
    landed: &Landing<'_>,
    promoters: &[NamedSigner],
    artifact: &Digest,
    own: &[Envelope],
) -> SeamResult<Option<Unbuilt>> {
    let mut near = None;
    for envelope in own {
        let Some(claim) = Claim::from_envelope(envelope) else {
            continue;
        };
        if claim.kind != ClaimKind::Provenance || claim.revision != *landed.revision {
            continue;
        }
        let kind = Some(claim.kind);
        let (told, made) = tell_for(bound, promoters, artifact, envelope, kind, read_for)?;
        if let Some(misnamed) = told.is_misnamed() {
            near.get_or_insert(Unbuilt::Misnamed(misnamed));
        }
        let stands = !told.expired || landed.counted.contains(&told.envelope);
        let (true, Some(signer)) = (told.counts, told.made_by) else {
            continue;
        };
        let ran = made.and_then(|m| m.ran);
        let vouched = stands && landed.vouched.contains(&signer);
        let why = match ran {
            None if !by_key(bound, promoters, &signer) => Unbuilt::NoRun { signer },
            // Told before a nearer one, since a check that can read the
            // landing asks it and judges again ([`wants_the_landing`]).
            None if !vouched && Reads::of(landed.results) == Reads::SignaturesAlone => {
                near = Some(Unbuilt::LandingUnread { signer });
                continue;
            }
            Some(ran) if ran.branch.as_ref() != Some(landed.branch) => {
                Unbuilt::OtherBranch { signer, ran }
            }
            Some(ran) if ran.revision != *landed.revision => Unbuilt::OtherRevision { signer, ran },
            _ => match off_the_result(&claim, signer, read_for.repository, landed.results)? {
                None => return Ok(None),
                Some(why) => why,
            },
        };
        near.get_or_insert(why);
    }
    let any_by_key = promoters.iter().any(|p| by_key(bound, promoters, &p.id));
    Ok(Some(near.unwrap_or(if any_by_key {
        Unbuilt::NoPromotersProvenance
    } else {
        Unbuilt::NoProvenance
    })))
}

/// Why `claim`, a provenance by `signer`, a promoter, is not of the file that
/// the landing's signed result names, none where it is or where nothing asks
/// it, by one test for every promoter:
///
/// - Where the landing commit names a signed result, the provenance of an
///   output names the check that made it. Where the commit names one for that
///   check, the provenance names it by its digest, carries it, and names as
///   its file one that the result pushed for the output's build. The notes
///   are made by no check, and are asked none.
/// - Where `results` is none, the check has no landing to read. A provenance
///   that names a signed result is held to that one in the same way, and one
///   that names none is asked none.
/// - The signed result that it carries is of `repository` and names the same
///   address as the provenance, which may be an earlier one of a build
///   ([`names::of_result`], [`Beside`]).
///
/// It says what the promoter signed for and no more: no artifact's bytes are
/// read
/// (a-policys-move-counts-only-for-a-version-that-landed-on-its-branch).
fn off_the_result(
    claim: &Claim,
    signer: SignerId,
    repository: &dyn Repository,
    results: Option<&[LandedResult]>,
) -> SeamResult<Option<Unbuilt>> {
    let provenance = Provenance::of(claim);
    let made_by = provenance.as_ref().and_then(|p| p.made_by.as_ref());
    let named: Vec<Digest> = match results {
        Some([]) => return Ok(None),
        Some(_) if provenance::is_of_notes(claim) => return Ok(None),
        Some(results) => {
            let Some(made_by) = made_by else {
                return Ok(Some(Unbuilt::NoResult { signer }));
            };
            let of_it = results.iter().filter(|r| r.check == made_by.check);
            of_it.map(|r| r.digest.clone()).collect()
        }
        None => {
            let from = made_by.and_then(|made_by| made_by.from.as_ref());
            from.map(|from| from.result.clone()).into_iter().collect()
        }
    };
    let (Some(provenance), Some(made_by), false) = (&provenance, made_by, named.is_empty()) else {
        return Ok(None);
    };
    let check = made_by.check.clone();
    let from = made_by
        .from
        .as_ref()
        .filter(|from| named.contains(&from.result));
    let carried = from.and_then(|from| {
        let mut carried = provenance.carried.iter().map(|c| &c.envelope);
        Some((from, carried.find(|c| c.digest() == from.result)?))
    });
    let Some((from, result)) = carried else {
        return Ok(Some(Unbuilt::OtherResult {
            signer,
            check,
            named,
            result: made_by.from.as_ref().map(|from| from.result.clone()),
        }));
    };
    let run = Run::read(result).ok();
    if let Some(run) = &run {
        let beside = Beside::of(repository, claim.names());
        if let Some(misnamed) = names::of_result(result, run, &beside)? {
            return Ok(Some(Unbuilt::Misnamed(misnamed)));
        }
    }
    let made = run.is_some_and(|run| {
        run.results
            .iter()
            .filter(|r| r.check == check.as_str())
            .filter(|r| claim.build.as_ref().is_some_and(|b| r.key == b.as_str()))
            .any(|r| r.files.digests().contains(&from.file))
    });
    Ok((!made).then(|| Unbuilt::OtherFile {
        signer,
        check,
        file: from.file.clone(),
    }))
}

/// Every signer that the policy at `head` lists, each let claim a
/// provenance, since a promoter may build under its own listing.
fn builders(policy: &dyn Policy, head: &Revision) -> SeamResult<Vec<NamedSigner>> {
    let mut signers = policy.signers(head)?;
    for signer in &mut signers {
        if !signer.kinds.contains(&ClaimKind::Provenance) {
            signer.kinds.push(ClaimKind::Provenance);
        }
    }
    Ok(signers)
}

/// The signers `each_version`, the claims each version requires, names for
/// a provenance, one each.
pub fn publishers(each_version: &[RequiredClaim]) -> Vec<NamedSigner> {
    let mut signers: Vec<NamedSigner> = Vec::new();
    for signer in each_version
        .iter()
        .filter(|c| c.kind == ClaimKind::Provenance)
        .flat_map(|c| &c.signers)
    {
        if !signers.iter().any(|s| s.id == signer.id) {
            signers.push(signer.clone());
        }
    }
    signers
}

/// How `artifact` was made, told from the provenance of `revision`
/// attached to it alone (never to the index), counting only through one of
/// `publishers`, the signers the claims each version requires name for a
/// provenance, by its entry ([`SignerEntries`]), within
/// its reach, and not expired unless among `counted`
/// (a-claim-counts-only-through-a-signer-the-policy-names,
/// a-lapsed-signers-signature-is-made-and-expired): rendered
/// where such a provenance counts and each that counts is of notes that
/// timber rendered ([`provenance::is_of_notes`]), another builder's never
/// being one, built otherwise, so a policy that asks no provenance judges every
/// artifact as built (every-claim-names-its-revision-and-its-build,
/// a-versions-notes-are-rendered-by-the-version-rules-tool). Beside it,
/// the output that every other such provenance reads and names,
/// with each of those provenances; none where none counts, where one
/// reads no output, or where two name different outputs
/// (the-policy-names-the-artifacts-each-claim-is-asked-of).
fn made(
    bound: &[Box<dyn Signer>],
    read_for: &ReadFor<'_>,
    entries: &SignerEntries,
    publishers: Names<'_>,
    revision: &Revision,
    counted: &[Digest],
    artifact: &Digest,
    own: &[Envelope],
) -> SeamResult<(Made, Option<OutputTold>)> {
    if publishers.signers.is_empty() {
        return Ok((Made::Built, None));
    }
    let mut rendered = false;
    let mut built: Vec<(Digest, Option<OutputName>)> = Vec::new();
    for envelope in own {
        let Some(claim) = Claim::from_envelope(envelope) else {
            continue;
        };
        if claim.kind != ClaimKind::Provenance || claim.revision != *revision {
            continue;
        }
        let (told, _) = tell_for(
            bound,
            &entries.of(publishers, envelope),
            artifact,
            envelope,
            Some(claim.kind),
            read_for,
        )?;
        if !told.counts || (told.expired && !counted.contains(&told.envelope)) {
            continue;
        }
        if provenance::is_of_notes(&claim) {
            rendered = true;
            continue;
        }
        built.push((envelope.digest(), Provenance::of(&claim).map(|p| p.output)));
    }
    if let Some((_, first)) = built.first() {
        let first = first.clone();
        let told = first
            .filter(|output| built.iter().all(|(_, o)| o.as_ref() == Some(output)))
            .map(|output| OutputTold {
                output,
                by: built.into_iter().map(|(by, _)| by).collect(),
            });
        return Ok((Made::Built, told));
    }
    Ok(if rendered {
        (Made::Rendered, None)
    } else {
        (Made::Built, None)
    })
}

/// The outputs whose task is `wanted`'s check, where `wanted` is a verdict
/// and the policy names that task for an output of the version's
/// component ([`Declared`]); none otherwise
/// (the-policy-names-the-artifacts-each-claim-is-asked-of).
fn of_a_task<'a>(declared: &'a Declared, wanted: &RequiredClaim) -> Option<&'a [OutputName]> {
    wanted
        .check
        .as_ref()
        .filter(|_| wanted.kind == ClaimKind::Verdict)
        .and_then(|check| declared.by_task.get(check.as_str()))
        .map(Vec::as_slice)
}

/// Whether `wanted` is a verdict whose check is a task the policy names
/// for outputs of other components alone, and for no output of the
/// version's ([`Declared`]), so that no artifact of the version is that
/// output's artifact (the-policy-names-the-artifacts-each-claim-is-asked-of).
fn of_another_components_task(declared: &Declared, wanted: &RequiredClaim) -> bool {
    wanted.kind == ClaimKind::Verdict
        && wanted
            .check
            .as_ref()
            .is_some_and(|check| declared.elsewhere.contains(check.as_str()))
}
