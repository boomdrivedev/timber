//! How each check that a channel requires stands for a version: the one
//! judgement of the signed results at the version's revision, which a
//! person's ask, their signed move, the policy's move and each apply make
//! through [`crate::check`], and which status shows
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//!
//! A required check is met by a pass of it, by its name, at the version's
//! own revision, by a signer the policy names for it and lets claim a
//! verdict of it, as the signer seam tells it
//! (a-claim-counts-only-through-a-signer-the-policy-names), by the
//! signer's entry at the landed head, or, for a result that a move counted,
//! at the revision that move names ([`SignerEntries`],
//! each-check-of-a-move-works-out-the-acceptance). A pass of another commit
//! meets it only through a replay at that revision that a signer signed whom
//! the policy lets claim a verdict of it, whether or not the check names that
//! signer ([`Recorded::stands`]). A failure
//! there by such a signer leaves it failed, on any system and beside any
//! pass, whether or not that signer has since expired; a failure by
//! another changes nothing. An expired signer's pass meets none
//! (a-lapsed-signers-signature-is-made-and-expired). A pass that the
//! channel's move counted keeps counting, whatever was recorded after it
//! and although its signer has since expired or is listed under another
//! key, so a move that was made keeps the results it names. The channel's
//! requirement is read at the head, so a result counts for it only by a
//! signer it names there.
//!
//! A record at the revision that cannot be read, under the name of a signer
//! that the check names, could be a failure, so it leaves the check
//! unreadable, unless a pass that the move counted meets it.
//!
//! The results are asked once, and only where a check is required. A copy
//! of it as last fetched proves no absence: it may lack a pass or a
//! failure, so an act counts from it only what its move counted already
//! ([`Checks::acted_on`]).

use timber_seams::{
    utc, Check, CheckStanding, ClaimKind, Digest, Outcome, Policy, Read, RequiredClaim, Revision,
    Seam, SeamError, SeamResult, Signer, SignerId, Source, Standing, UnreadRecord, Verdict,
    Verdicts, BOUND,
};

use crate::entries::{Names, SignerEntries};
use crate::names::Repository;
use crate::told::{result_by, Recorded};

/// How each check required stands at a revision, in the policy's order,
/// each pass of a missing one that did not count, in the landing's order,
/// for a refusal to say why, and how the landing read the results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checks {
    pub standings: Vec<CheckStanding>,
    pub uncounted: Vec<Verdict>,
    pub read: Read,
}

/// What the checks that a channel requires of a version are judged by: the
/// channel's own requirements, `required`, read at `read_at`; the version's
/// own `revision`; the claims that the channel's move `counted` already;
/// the bound signers and the entry that each result is told by; the
/// `repository` that each has to be of; and the
/// policy, asked who may have signed a replay only where there is one.
#[derive(Clone, Copy)]
pub struct Requiring<'a> {
    pub signers: &'a [Box<dyn Signer>],
    pub entries: &'a SignerEntries,
    pub policy: &'a dyn Policy,
    pub repository: &'a dyn Repository,
    pub required: &'a [RequiredClaim],
    pub read_at: &'a Revision,
    pub revision: &'a Revision,
    pub counted: &'a [Digest],
}

/// How each check among those `requiring` requires stands at the version's
/// revision, in their order, over what `results` answers for the checks it
/// is handed; `None`, and nothing asked of it, where none is required.
pub fn judged(
    requiring: &Requiring<'_>,
    results: impl FnOnce(&[Check]) -> SeamResult<Verdicts>,
) -> SeamResult<Option<Checks>> {
    let claims: Vec<(&RequiredClaim, Check)> = requiring
        .required
        .iter()
        .filter(|claim| claim.kind == ClaimKind::Check)
        .map(|claim| match &claim.check {
            Some(check) => Ok((claim, check.clone())),
            None => Err(unnamed(requiring.revision)),
        })
        .collect::<SeamResult<_>>()?;
    if claims.is_empty() {
        return Ok(None);
    }
    let checks: Vec<Check> = claims.iter().map(|(_, check)| check.clone()).collect();
    let results = results(&checks)?;
    let mut uncounted: Vec<Verdict> = Vec::new();
    let standings = claims
        .into_iter()
        .map(|(claim, check)| {
            let of_it: Vec<&Verdict> = results
                .verdicts
                .iter()
                .filter(|result| result.check == check)
                .collect();
            let (standing, passes) = standing(requiring, claim, &of_it)?;
            // One that cannot be read could be a failure by a signer whom the
            // check names, and only a pass that the move counted stands
            // beside a failure.
            let kept = matches!(&standing, Standing::Passed { envelope, .. }
                if requiring.counted.contains(envelope));
            let named = |record: &&UnreadRecord| {
                claim
                    .signers
                    .iter()
                    .any(|signer| signer.id == record.signer)
            };
            if let Some(record) = results.unread.iter().find(named).filter(|_| !kept) {
                return Err(record.why.clone());
            }
            for pass in passes {
                if !uncounted.contains(pass) {
                    uncounted.push(pass.clone());
                }
            }
            Ok(CheckStanding {
                check,
                signers: claim.signers.iter().map(|s| s.id.clone()).collect(),
                standing,
            })
        })
        .collect::<SeamResult<Vec<_>>>()?;
    Ok(Some(Checks {
        standings,
        uncounted,
        read: results.read,
    }))
}

/// A required check that names none, which no result could meet and which
/// is never read as met.
fn unnamed(revision: &Revision) -> SeamError {
    SeamError::unreadable(
        &Source::new(Seam::Policy, BOUND),
        format!("the check required at {revision}"),
        Some("a claim of the kind check names no check".into()),
    )
}

/// A result by a signer that counts for the check.
struct Counts {
    by: SignerId,
    envelope: Digest,
    passed: bool,
    expired: bool,
}

/// What `results`, those of `wanted`'s check in the landing's order, come
/// to: passed by one that a move counted, whatever else is recorded;
/// failed by the first failure that counts; passed by the first pass that
/// counts and whose signer has not expired; and missing otherwise, with each
/// pass that did not count.
fn standing<'v>(
    requiring: &Requiring<'_>,
    wanted: &RequiredClaim,
    results: &[&'v Verdict],
) -> SeamResult<(Standing, Vec<&'v Verdict>)> {
    let names = Names {
        signers: &wanted.signers,
        read_at: requiring.read_at,
    };
    let mut counts: Vec<Counts> = Vec::new();
    let mut uncounted: Vec<&Verdict> = Vec::new();
    for result in results {
        let envelope = result.envelope.digest();
        let recorded = Recorded::from(*result);
        let told = result_by(
            requiring.signers,
            &requiring.entries.of(names, &result.envelope),
            requiring.repository,
            recorded.by_itself(),
        )?;
        let counted = told.counts
            && (result.replays.is_empty() || {
                let listed = requiring.entries.all(requiring.policy, &result.envelope)?;
                recorded.stands(requiring.signers, &listed, requiring.repository)?
            });
        if let (true, Some(by)) = (counted, told.made_by) {
            counts.push(Counts {
                by,
                envelope,
                passed: result.outcome == Outcome::Pass,
                expired: told.expired,
            });
        } else if result.outcome == Outcome::Pass {
            uncounted.push(result);
        }
    }
    // One record may hold a pass and a failure of the check, which a move
    // counts for another check of it alone.
    let failed_in = |envelope: &Digest| {
        counts
            .iter()
            .any(|result| !result.passed && result.envelope == *envelope)
    };
    let kept = counts.iter().find(|result| {
        result.passed
            && requiring.counted.contains(&result.envelope)
            && !failed_in(&result.envelope)
    });
    let failed = counts.iter().find(|result| !result.passed);
    let passed = counts
        .iter()
        .find(|result| result.passed && !result.expired);
    let standing = match (kept, failed, passed) {
        (Some(pass), _, _) | (None, None, Some(pass)) => Standing::Passed {
            by: pass.by.clone(),
            envelope: pass.envelope.clone(),
        },
        (None, Some(failure), _) => Standing::Failed {
            by: failure.by.clone(),
        },
        (None, None, None) => Standing::Missing {
            expired: counts.first().map(|result| result.by.clone()),
        },
    };
    if !matches!(standing, Standing::Missing { .. }) {
        uncounted.clear();
    }
    Ok((standing, uncounted))
}

impl Checks {
    /// These standings as an act judges on them: as they are where the
    /// landing answered from its source. Where it answered as last
    /// fetched, only a pass among `counted`, which the channel's move
    /// counted, holds, and any other check makes the answer unreadable
    /// naming the results at `revision` and the landing, with its words,
    /// never missing and never passed, since a copy behind may lack a pass
    /// or a failure (absent-refused-and-unreadable-are-three-answers).
    pub fn acted_on(
        self,
        revision: &Revision,
        counted: &[Digest],
    ) -> SeamResult<Vec<CheckStanding>> {
        let (Read::Kept { at, said } | Read::Merged { at, said }) = self.read else {
            return Ok(self.standings);
        };
        let unproved = self.standings.iter().find(|check| match &check.standing {
            Standing::Passed { envelope, .. } => !counted.contains(envelope),
            Standing::Failed { .. } | Standing::Missing { .. } => true,
        });
        match unproved {
            None => Ok(self.standings),
            Some(check) => Err(SeamError::unreadable(
                &Source::new(Seam::Landing, BOUND),
                format!(
                    "the results of {} at {revision}, which the landing answers as last fetched at {}",
                    check.check,
                    utc(at)
                ),
                Some(said),
            )),
        }
    }
}
