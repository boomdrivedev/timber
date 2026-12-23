//! The one check of a move, which the policy's move, a person's move and
//! each apply call, so the three never differ
//! (a-channel-move-is-signed-by-whoever-makes-it): the version judged
//! artifact by artifact against the claims each version requires and
//! then the channel's own, at the governed branch's landed head
//! (the-policy-is-read-from-a-landed-revision,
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
//! first and once, by [`checks`], and each one not met is named at once,
//! before any claim on an artifact is judged; what met them is counted
//! before the claims found on the artifacts
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//!
//! A check writes nothing. timber signs no acceptance, and an acceptance a
//! store still holds counts for no claim and no check
//! (timber-signs-under-the-public-catalogue-of-claim-kinds).

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::Value;
use timber_seams::{
    Approvers, Asker, Audience, Branch, Cause, ChannelId, CheckStanding, CheckWanting, Claim,
    ClaimKind, Component, ComponentName, DeclaredChannel, Digest, DriveStore, Envelope, Held,
    Manifest, Moved, NamedSigner, Outcome, OutputName, Promotion, Required, RequiredClaim,
    Revision, Seam, SeamError, SeamResult, Seams, SignerId, Source, Standing, TestResult, Unbuilt,
    Version, Why, REPOSITORY_COMPONENT,
};

use crate::checks;
use crate::soak::{self, Soak, Soaking};
use crate::stored::{self, Stored};
use crate::verify::tell_run;
use crate::{merged, policy_at, tell, History, Landed, Provenance, BOUND, LOCAL};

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
    /// The rebuild that would count was made by `signer`, the maker of
    /// the artifact's provenance, or said the digests did not match.
    Unmatched { signer: SignerId },
    /// The soak required has not held as of the moment judged: its
    /// installation ran the version, or a later one, for `ran` seconds
    /// since its start, none where no counted report started it
    /// (a-soak-counts-the-versions-after-it).
    Soaking { ran: Option<u64> },
}

/// What one judgment of a version under a channel's policy came to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "count", rename_all = "snake_case")]
pub enum Count {
    /// Every artifact carries every claim required: the envelopes that
    /// satisfied them, once each, in the order found.
    Counted { claims: Vec<Digest> },
    /// `artifact`, the first found wanting in the index's order, lacks
    /// `wanting`, the first required claim in the policy's order it does
    /// not satisfy, for `why`.
    Wanting {
        artifact: Digest,
        wanting: RequiredClaim,
        why: WhyWanting,
    },
    /// `version`, whose tag names `revision`, does not meet every check
    /// the channel requires: how each stands, in the policy's order, and
    /// `wanting`, the first of them not met. No claim on an artifact was
    /// judged
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    ChecksWanting {
        version: Version,
        revision: Revision,
        standings: Vec<CheckStanding>,
        wanting: RequiredClaim,
    },
}

/// What a version judged and not counted lacks: a claim on an artifact, or
/// each check of it that is not met.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lacks {
    Claim {
        artifact: Digest,
        wanting: RequiredClaim,
        why: WhyWanting,
    },
    Checks {
        version: Version,
        revision: Revision,
        checks: Vec<CheckWanting>,
        wanting: RequiredClaim,
    },
}

impl Lacks {
    /// The refusal of a move of `channel` to the version that lacks this:
    /// the claim on its artifact ([`refused`]), or every check not met
    /// ([`Why::ChecksWanting`]), so a person learns of all of them at one
    /// ask.
    pub fn refused(&self, channel: &ChannelId) -> SeamError {
        match self {
            Lacks::Claim {
                artifact,
                wanting,
                why,
            } => refused(artifact, wanting, why),
            Lacks::Checks {
                version,
                revision,
                checks,
                ..
            } => SeamError::refused(
                &Source::new(Seam::Policy, BOUND),
                Why::ChecksWanting {
                    channel: channel.clone(),
                    version: version.clone(),
                    revision: revision.clone(),
                    checks: checks.clone(),
                },
                None,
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
                artifact,
                wanting,
                why,
            } => Err(Lacks::Claim {
                artifact,
                wanting,
                why,
            }),
            Count::ChecksWanting {
                version,
                revision,
                standings,
                wanting,
            } => Err(Lacks::Checks {
                version,
                revision,
                checks: standings
                    .iter()
                    .filter_map(CheckStanding::wanting)
                    .collect(),
                wanting,
            }),
        }
    }

    /// The claims that satisfied the policy, or the refusal of a move of
    /// `channel` that what the version lacks makes ([`Lacks::refused`]).
    pub fn counted(self, channel: &ChannelId) -> SeamResult<Vec<Digest>> {
        self.claims().map_err(|lacks| lacks.refused(channel))
    }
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
        WhyWanting::Unmatched { signer } => {
            format!("the rebuild by {signer} is the offerer's or did not match")
        }
        WhyWanting::Soaking { ran: Some(ran) } => {
            format!("it ran {}", timber_seams::time_run(*ran))
        }
        WhyWanting::Soaking { ran: None } => "no report started it".to_string(),
    };
    format!("{claim}: {why}")
}

/// The refusal of a move whose version lacks `wanting` on `artifact`:
/// [`Why::Wanting`] naming the claim, its suite, installation and soak
/// time, the signers that may make it and, for a soak, the time it ran,
/// as a wait names them, its words naming the artifact and why
/// (absent-refused-and-unreadable-are-three-answers, 57).
pub fn refused(artifact: &Digest, wanting: &RequiredClaim, why: &WhyWanting) -> SeamError {
    let ran = match why {
        WhyWanting::Soaking { ran } => *ran,
        _ => None,
    };
    SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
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
            "the artifact {artifact} lacks {}",
            wanting_words(wanting, why)
        )),
    )
}

/// The asker's kind `promotion`, held in `envelope`, names, the one
/// reading of it every check of a move makes before it tells the
/// signature; refused [`Why::NoAskersKind`] where it names none, naming
/// the channel and component the promotion names, the envelope's digest
/// and the signer its sole signature names, none where it names no one
/// signer. A move that names no kind names no maker and counts for no
/// move, whoever signed it, so no list of signers is asked for it and the
/// signer seam is asked nothing of it (offering-is-never-trusting,
/// a-channel-move-is-signed-by-whoever-makes-it).
pub fn kind(envelope: &Envelope, promotion: &Promotion) -> SeamResult<Asker> {
    if let Some(asker) = promotion.asker {
        return Ok(asker);
    }
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::NoAskersKind {
            channel: channel_of(promotion),
            claim: envelope.digest(),
            signer: envelope.sole().map(|s| s.signer.clone()),
        },
        None,
    ))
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
    from.is_some_and(|from| {
        crate::status::by_version(&to.version, &from.version) == std::cmp::Ordering::Less
    })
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
    seams: &Seams,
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
    let asker = kind(envelope, promotion).map_err(beside)?;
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
        seams,
        &signers,
        &promotion.to.index,
        envelope,
        Some(ClaimKind::Promotion),
        None,
        None,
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

/// The run `made`, a move of `asker`'s kind as the signer seam told it
/// ([`signed`]), was made in fits that kind: the policy's move, `ci`,
/// made in a CI job's run on `branch`, the branch whose landed head holds
/// the policy, refused [`Why::MoveRun`] naming its signer, the branch and
/// where it was made otherwise; and a person's move made in no CI job's
/// run, refused [`Why::PersonInRun`] naming its signer and the run, since
/// main's CI job never signs a move that waits on a person
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// offering-is-never-trusting,
/// a-channels-line-narrows-who-asks-and-never-widens-who-signs).
pub fn ran(branch: &Branch, asker: Asker, made: &timber_seams::Made) -> SeamResult<()> {
    let why = match (asker, &made.ran) {
        (Asker::Person, None) => return Ok(()),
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
/// otherwise the bound channel's chain is read, and the move counts where
/// one of its promotions moved to `index`, whether or not the bound
/// channel is still there, refused [`Why::NeverHeld`] naming the channel
/// and the channel it is bound to otherwise
/// (a-channel-is-its-component-and-its-name). A chain the drive store answers
/// as last read serves, since a chain only grows, and one it holds none
/// of holds nothing.
pub fn held_by(
    drive_store: &dyn DriveStore,
    listed: &DeclaredChannel,
    index: &Digest,
) -> SeamResult<()> {
    let Some(bound_to) = listed.bound_channel() else {
        return Ok(());
    };
    let claims = match drive_store.chain(&bound_to) {
        Ok(chain) => chain.claims,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    if claims
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|claim| Promotion::of(&claim))
        .any(|promotion| promotion.to.index == *index)
    {
        return Ok(());
    }
    Err(SeamError::refused(
        &Source::new(Seam::DriveStore, BOUND),
        Why::NeverHeld {
            channel: listed.channel.clone(),
            bound_to,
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

/// The outputs the policy at the landed head declares for the version's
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
/// index, the landed head the policy is read at, the claims each version
/// requires there, the claims attached to its index, each artifact in
/// the index's order with how it was made, the output its counted
/// provenances tell, and its own claims, the claims
/// a move counted already, whose expired signers still count
/// (a-lapsed-signers-signature-is-made-and-expired), the moment it is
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
    each_version: Vec<RequiredClaim>,
    on_index: Vec<Envelope>,
    artifacts: Vec<(Digest, Made, Option<OutputTold>, Vec<Envelope>)>,
    counted: Vec<Digest>,
    at: u64,
    acted: bool,
}

/// What a check is asked: the branch and its landed head the policy is
/// read at, the component, the version or index judged, the claims a
/// move counted already, whose signers count though they have since
/// expired (a-lapsed-signers-signature-is-made-and-expired): the head's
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
    pub counted: &'a [Digest],
    pub at: u64,
    pub acted: bool,
}

/// The index `stored` found, read in its store: where the store a record
/// names answers it absent, refused [`Why::Unserved`] naming that store
/// and the index, since the store no longer serves the version its record
/// names (a-published-version-stays-where-it-was-published); the bound
/// store's own answer otherwise.
pub fn served(stored: &Stored<'_>) -> SeamResult<Held> {
    match stored.store().read(&stored.index) {
        Err(SeamError::Absent(_)) if stored.recorded() => Err(SeamError::refused(
            &stored.name,
            Why::Unserved {
                store: stored.name.profile.clone(),
                index: stored.index.clone(),
            },
            None,
        )),
        read => read,
    }
}

/// What `asked` names judged under the policy for `channel`, in this
/// order: the version's name resolved where it is named, its tag's
/// revision landed, the claims each version requires read at the head,
/// the index and every claim of it read, and only then counted, so
/// nothing of the version is read before its name resolves and nothing
/// is written ([`Judging::read`], [`Judging::judge`]).
pub fn judge(
    seams: &Seams,
    history: &History,
    asked: &Asked<'_>,
    channel: &Required,
) -> SeamResult<(Judging, Count)> {
    let judging = Judging::read(seams, history, asked)?;
    let count = judging.judge(seams, channel)?;
    Ok((judging, count))
}

/// A version found for a move: its index and the store it is read in, as
/// its record names them ([`stored`]), its version, and its tag's revision,
/// landed.
pub struct Located<'a> {
    pub stored: Stored<'a>,
    pub version: Version,
    pub revision: Revision,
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
        .tags(at_head, &component.prefix)?
        .into_iter()
        .find(|t| t.name == tag)
        .map(|t| t.revision)
        .ok_or_else(|| {
            SeamError::absent(
                &Source::history(LOCAL),
                format!("tag {tag} reached from {head}"),
            )
        })?;
    Landed::check(seams.landing.as_ref(), branch, &revision)?;
    Ok(Located {
        stored,
        version: version.clone(),
        revision,
    })
}

impl Judging {
    /// What `asked` names read for judging at its landed head: the
    /// version's index taken from its record first, the version by its
    /// version where it is named and by its index otherwise, and read in
    /// the store the record names; where no record names it, its name
    /// resolved in the bound store where it is named, absent naming its
    /// tag where the store holds none, and the index as given otherwise
    /// (every-act-resolves-a-name-to-a-digest-first,
    /// a-published-version-stays-where-it-was-published); a recorded
    /// store that serves no such index refused [`Why::Unserved`] naming
    /// the store and the index; the tag's revision
    /// found from the head and landed on `branch`, refused naming both
    /// otherwise (publish-refuses-a-revision-that-has-not-landed); the
    /// claims each version requires read at the head, never at the
    /// version's revision, none where the policy declares none
    /// (the-policy-is-read-from-a-landed-revision); then the index, the
    /// claims attached to it and to each artifact, and each artifact's
    /// making, told once. No artifact's bytes are read.
    pub fn read(seams: &Seams, history: &History, asked: &Asked<'_>) -> SeamResult<Judging> {
        let Located {
            stored,
            version,
            revision,
        } = locate(seams, history, asked)?;
        let Asked {
            at_head,
            component,
            counted,
            at,
            acted,
            ..
        } = *asked;
        let index = stored.index.clone();
        let head = at_head.revision();
        let each_version = match policy_at(seams.policy.as_ref(), at_head, &Audience::Acceptance) {
            Ok(required) => required.claims().to_vec(),
            Err(SeamError::Absent(_)) => Vec::new(),
            Err(not) => return Err(not),
        };
        let Held::Manifest(Manifest::Index(meta)) = served(&stored)? else {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Store, BOUND),
                format!("{index} as an index"),
                Some(format!("{index} holds no index")),
            ));
        };
        let on_index = stored.store().claims_of(&index)?;
        let mut artifacts = Vec::new();
        for artifact in meta.artifacts() {
            let claims = stored.store().claims_of(&artifact.digest)?;
            let (made, output) = made(
                seams,
                &each_version,
                &revision,
                counted,
                &artifact.digest,
                &claims,
            )?;
            artifacts.push((artifact.digest.clone(), made, output, claims));
        }
        Ok(Judging {
            component: component.name.clone(),
            version,
            revision,
            index,
            store: stored.name.clone(),
            policy_at: head.clone(),
            each_version,
            on_index,
            artifacts,
            counted: counted.to_vec(),
            at,
            acted,
        })
    }

    /// The version's build record, which a move the policy makes counts
    /// on, asked of each artifact of its index through `promoters`, the
    /// channel's, at the version's revision on `branch`, the governed
    /// branch ([`build_record`]).
    pub fn built(
        &self,
        seams: &Seams,
        branch: &Branch,
        promoters: &[NamedSigner],
    ) -> SeamResult<()> {
        let artifacts: Vec<(&Digest, &[Envelope])> = self
            .artifacts
            .iter()
            .map(|(artifact, _, _, own)| (artifact, own.as_slice()))
            .collect();
        build_record(seams, branch, &self.revision, promoters, &artifacts)
    }

    /// The version's build record ([`Judging::built`]) where a move of
    /// `asker`'s kind of `channel` asks it, through the promoters of
    /// `required`, the channel's policy: the policy's move always, and a
    /// person's move of a channel bound to no other, since a version built
    /// anywhere but the governed branch's runs moves no channel; a bound
    /// channel's person's move asks none, its version asked it at its bound
    /// channel's move (a-channel-move-is-signed-by-whoever-makes-it,
    /// only-the-gate-accepts-or-promotes).
    pub fn built_for(
        &self,
        seams: &Seams,
        branch: &Branch,
        channel: &DeclaredChannel,
        required: &Required,
        asker: Asker,
    ) -> SeamResult<()> {
        let bound = channel.bound_to.is_some();
        match asker {
            Asker::Person if bound => Ok(()),
            Asker::Ci | Asker::Person => self.built(seams, branch, required.promoted_by()),
        }
    }

    /// The checks `channel` requires of the version, judged once by
    /// [`checks::judged`] whatever artifacts it has, each one not met
    /// answered at once ([`Count::ChecksWanting`]); then each artifact, in
    /// the index's order, against the claims each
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
    pub fn judge(&self, seams: &Seams, channel: &Required) -> SeamResult<Count> {
        Ok(self.judge_own(seams, channel)?.0)
    }

    /// [`Judging::judge`], and beside it the claims that met each of
    /// `channel`'s own requirements, in the policy's order, each once: a
    /// check by the signed result that passed it, and a soak by the report
    /// that started it. The policy's move on
    /// requirements names them as its cause
    /// (stable-moves-once-every-requirement-of-its-policy-holds).
    pub fn judge_own(&self, seams: &Seams, channel: &Required) -> SeamResult<(Count, Vec<Digest>)> {
        let wanted: Vec<&RequiredClaim> =
            self.each_version.iter().chain(channel.claims()).collect();
        let each_version = self.each_version.len();
        let mut met_by_place: Vec<Option<Digest>> = vec![None; channel.claims().len()];
        let named = merged(&Required::Acceptance {
            claims: wanted.iter().map(|c| (*c).clone()).collect(),
        });
        let mut claims: Vec<Digest> = Vec::new();
        // The checks of the version first, and once
        // (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
        match self.checked(seams, channel)? {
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
        let declared = self.declared(seams, &wanted)?;
        for (artifact, made, told, own) in &self.artifacts {
            for (place, wanted) in wanted
                .iter()
                .enumerate()
                .filter(|(_, c)| c.asked_of.asks(*made == Made::Built))
                .filter(|(_, c)| self.asks(&declared, c, told.as_ref()))
            {
                let from = told
                    .as_ref()
                    .filter(|_| of_a_task(&declared, wanted).is_some())
                    .map(|t| t.by.as_slice());
                let found = if wanted.soak_time.is_some() {
                    match soaks.iter().find(|(p, _)| *p == place) {
                        Some((_, soaked)) => soaked.clone(),
                        None => {
                            let soaked = self.soaked(seams, wanted)?;
                            soaks.push((place, soaked.clone()));
                            soaked
                        }
                    }
                } else {
                    self.found(seams, wanted, artifact, own, from, &named)?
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
    /// [`Count::ChecksWanting`] where one is not met. Unreadable naming the
    /// landing where it answers the results as last fetched and the move
    /// counted no pass of one ([`checks::Checks::acted_on`]).
    fn checked(
        &self,
        seams: &Seams,
        channel: &Required,
    ) -> SeamResult<Result<Vec<(usize, Digest)>, Count>> {
        let Some(judged) = checks::judged(seams, channel.claims(), &self.revision, &self.counted)?
        else {
            return Ok(Ok(Vec::new()));
        };
        let standings = judged.acted_on(&self.revision, &self.counted)?;
        let required = channel
            .claims()
            .iter()
            .enumerate()
            .filter(|(_, claim)| claim.kind == ClaimKind::Check);
        let mut met = Vec::new();
        for ((place, wanting), stands) in required.zip(&standings) {
            let Standing::Passed { envelope, .. } = &stands.standing else {
                return Ok(Err(Count::ChecksWanting {
                    version: self.version.clone(),
                    revision: self.revision.clone(),
                    standings: standings.clone(),
                    wanting: wanting.clone(),
                }));
            };
            met.push((place, envelope.clone()));
        }
        Ok(Ok(met))
    }

    /// What the policy at the landed head declares of its components'
    /// outputs ([`Declared`]), read only where one of `wanted` is a
    /// verdict of a check; none where the policy declares none
    /// (the-policy-names-the-artifacts-each-claim-is-asked-of,
    /// the-policy-is-read-from-a-landed-revision).
    fn declared(&self, seams: &Seams, wanted: &[&RequiredClaim]) -> SeamResult<Declared> {
        let verdict_of_a_check = wanted
            .iter()
            .any(|c| c.kind == ClaimKind::Verdict && c.check.is_some());
        if !verdict_of_a_check {
            return Ok(Declared::default());
        }
        let declarations = match seams.policy.declarations(&self.policy_at) {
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
        seams: &Seams,
        wanted: &RequiredClaim,
    ) -> SeamResult<Result<Digest, WhyWanting>> {
        let (Some(installation), Some(soak_time)) = (&wanted.installation, &wanted.soak_time)
        else {
            return Ok(Err(WhyWanting::Missing));
        };
        let follows = seams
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
            seams,
            &Soaking {
                installation,
                component: &self.component,
                follows: &follows,
                reporters: &wanted.signers,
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
    /// (a-claim-counts-only-through-a-signer-the-policy-names), never from
    /// an identity that has expired unless a move counted it
    /// (a-lapsed-signers-signature-is-made-and-expired), and a report only
    /// of the installation `wanted` names. A verdict counts carried in the
    /// provenance alone, for the check required and the provenance's
    /// build, passing, and only in a provenance among `from` where it is
    /// given, the provenances that told the artifact's output; a rebuild only from a signer other than the
    /// provenance's maker, saying the digests matched; and a test only
    /// where its body says it passed, of the suite and on the installation
    /// `wanted` names, where it names them, a body of another form counting
    /// for none (stable-moves-once-every-requirement-of-its-policy-holds).
    fn found(
        &self,
        seams: &Seams,
        wanted: &RequiredClaim,
        artifact: &Digest,
        own: &[Envelope],
        from: Option<&[Digest]>,
        named: &[NamedSigner],
    ) -> SeamResult<Result<Digest, WhyWanting>> {
        if wanted.kind == ClaimKind::Acceptance {
            return Ok(Err(WhyWanting::Missing));
        }
        let attached = own
            .iter()
            .map(|e| (artifact, e))
            .chain(self.on_index.iter().map(|e| (&self.index, e)));
        let mut near = None;
        for (on, envelope) in attached {
            let Some(claim) = Claim::from_envelope(envelope) else {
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
                    let mut told = Vec::new();
                    for carried in &provenance.carried {
                        if wanted.check.as_ref() != Some(&carried.check)
                            || claim.build.as_ref() != Some(&carried.build)
                            || carried.outcome != Outcome::Pass
                        {
                            continue;
                        }
                        told.push(tell(
                            seams,
                            &wanted.signers,
                            on,
                            &carried.envelope,
                            Some(ClaimKind::Verdict),
                            Some(carried.check.clone()),
                            Some(envelope.digest()),
                        )?);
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
                    vec![tell(
                        seams,
                        &wanted.signers,
                        on,
                        envelope,
                        Some(ClaimKind::Test),
                        None,
                        None,
                    )?]
                }
                kind if kind == claim.kind => {
                    vec![tell(
                        seams,
                        &wanted.signers,
                        on,
                        envelope,
                        Some(kind),
                        None,
                        None,
                    )?]
                }
                _ => continue,
            };
            for told in told {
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
                    && (self.offerers(seams, artifact, own, named)?.contains(&maker)
                        || claim.body.get("matched") != Some(&Value::Bool(true)))
                {
                    near.get_or_insert(WhyWanting::Unmatched { signer: maker });
                    continue;
                }
                return Ok(Ok(told.envelope));
            }
        }
        Ok(Err(near.unwrap_or(WhyWanting::Missing)))
    }

    /// Which of `named` made each provenance of the version's revision
    /// attached to `artifact`.
    fn offerers(
        &self,
        seams: &Seams,
        artifact: &Digest,
        own: &[Envelope],
        named: &[NamedSigner],
    ) -> SeamResult<Vec<SignerId>> {
        let mut makers = Vec::new();
        for envelope in own {
            let Some(claim) = Claim::from_envelope(envelope) else {
                continue;
            };
            if claim.kind != ClaimKind::Provenance || claim.revision != self.revision {
                continue;
            }
            let told = tell(
                seams,
                named,
                artifact,
                envelope,
                Some(claim.kind),
                None,
                None,
            )?;
            makers.extend(told.made_by);
        }
        Ok(makers)
    }
}

/// The build record of a version of `revision`, which a move the policy
/// makes counts on: each of `artifacts`, an artifact's digest with its
/// own claims in the index's order, carries a provenance naming
/// `revision` told through `promoters`, each given the kind of a
/// provenance, and made in a run on `branch`, the governed branch, at
/// that revision. The first artifact with none refuses the move
/// [`Why::BuildRecord`], naming it, the branch, the revision and why,
/// from the first provenance by a promoter that came nearest: made in no
/// run, on another branch, or at another revision; or no promoter's
/// provenance at all (a-channel-move-is-signed-by-whoever-makes-it,
/// offering-is-never-trusting). A promoter's identity that has since
/// expired still built what it built. It reads nothing itself: each
/// apply asks it through the channel's promoters ([`Judging::built`]),
/// and a layout through the signers its required promotion names, so the
/// two count a move alike
/// (a-given-layout-admits-what-a-counted-move-reached).
pub fn build_record(
    seams: &Seams,
    branch: &Branch,
    revision: &Revision,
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
        if let Some(why) = unbuilt(seams, branch, revision, &promoters, artifact, own)? {
            return Err(SeamError::refused(
                &Source::new(Seam::Policy, BOUND),
                Why::BuildRecord {
                    artifact: (*artifact).clone(),
                    branch: branch.clone(),
                    revision: revision.clone(),
                    why,
                },
                None,
            ));
        }
    }
    Ok(())
}

/// Why `artifact`, carrying `own`, has no build record of `revision` on
/// `branch` ([`build_record`]), none where it has one.
fn unbuilt(
    seams: &Seams,
    branch: &Branch,
    revision: &Revision,
    promoters: &[NamedSigner],
    artifact: &Digest,
    own: &[Envelope],
) -> SeamResult<Option<Unbuilt>> {
    let mut near = None;
    for envelope in own {
        let Some(claim) = Claim::from_envelope(envelope) else {
            continue;
        };
        if claim.kind != ClaimKind::Provenance || claim.revision != *revision {
            continue;
        }
        let (told, made) = tell_run(
            seams,
            promoters,
            artifact,
            envelope,
            Some(claim.kind),
            None,
            None,
        )?;
        let (true, Some(signer)) = (told.counts, told.made_by) else {
            continue;
        };
        let ran = made.and_then(|m| m.ran);
        let why = match ran {
            None => Unbuilt::NoRun { signer },
            Some(ran) if ran.branch.as_ref() != Some(branch) => {
                Unbuilt::OtherBranch { signer, ran }
            }
            Some(ran) if ran.revision != *revision => Unbuilt::OtherRevision { signer, ran },
            Some(_) => return Ok(None),
        };
        near.get_or_insert(why);
    }
    Ok(Some(near.unwrap_or(Unbuilt::NoProvenance)))
}

/// How `artifact` was made, told from the provenance of `revision`
/// attached to it alone (never to the index), counting only through a
/// signer the claims each version require name for a provenance, within
/// its reach, and not expired unless among `counted`
/// (a-claim-counts-only-through-a-signer-the-policy-names,
/// a-lapsed-signers-signature-is-made-and-expired): rendered
/// where such a provenance counts and none that counts names a build,
/// built otherwise, so a policy that asks no provenance judges every
/// artifact as built (every-claim-names-its-revision-and-its-build,
/// a-versions-notes-are-rendered-by-the-version-rules-tool). Beside it,
/// the output that every such provenance naming a build reads and names,
/// with each of those provenances; none where none counts, where one
/// reads no output, or where two name different outputs
/// (the-policy-names-the-artifacts-each-claim-is-asked-of).
fn made(
    seams: &Seams,
    each_version: &[RequiredClaim],
    revision: &Revision,
    counted: &[Digest],
    artifact: &Digest,
    own: &[Envelope],
) -> SeamResult<(Made, Option<OutputTold>)> {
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
    if signers.is_empty() {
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
        let told = tell(
            seams,
            &signers,
            artifact,
            envelope,
            Some(claim.kind),
            None,
            None,
        )?;
        if !told.counts || (told.expired && !counted.contains(&told.envelope)) {
            continue;
        }
        if claim.build.is_some() {
            built.push((envelope.digest(), Provenance::of(&claim).map(|p| p.output)));
            continue;
        }
        rendered = true;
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
