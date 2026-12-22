//! How each check that a channel requires stands for a version: the one
//! judgement of the signed results at the version's revision, which a
//! person's ask, their signed move, the policy's move and each apply make
//! through [`crate::check`], and which status shows
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//!
//! A required check is met by a pass of it, by its name, at the version's
//! own revision, by a signer the policy names for it and lets claim a
//! verdict of it, as the signer seam tells it
//! (a-claim-counts-only-through-a-signer-the-policy-names). A failure
//! there by such a signer leaves it failed, on any system and beside any
//! pass, whether or not that signer has since expired; a failure by
//! another changes nothing. An expired signer's pass meets none
//! (a-lapsed-signers-signature-is-made-and-expired). A pass that the
//! channel's move counted keeps counting, whatever was recorded after it
//! and although its signer has since expired, so a move that was made keeps
//! the results it names.
//!
//! The landing is asked once, and only where a check is required. A copy
//! of it as last fetched proves no absence: it may lack a pass or a
//! failure, so an act counts from it only what its move counted already
//! ([`Checks::acted_on`]).

use timber_seams::{
    utc, CheckStanding, ClaimKind, Digest, Outcome, Read, RequiredClaim, Revision, Seam, SeamError,
    SeamResult, Seams, SignerId, Source, Standing, Verdict,
};

use crate::{tell, BOUND};

/// How each check required stands at a revision, in the policy's order,
/// and how the landing read the results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checks {
    pub standings: Vec<CheckStanding>,
    pub read: Read,
}

/// How each check among `required` stands at `revision`, in their order,
/// the claims `counted` counted at the channel's move already; `None`,
/// and the landing asked nothing, where `required` holds no check.
pub fn judged(
    seams: &Seams,
    required: &[RequiredClaim],
    revision: &Revision,
    counted: &[Digest],
) -> SeamResult<Option<Checks>> {
    let checks: Vec<&RequiredClaim> = required
        .iter()
        .filter(|claim| claim.kind == ClaimKind::Check)
        .collect();
    if checks.is_empty() {
        return Ok(None);
    }
    let results = seams.landing.checks_at(revision)?;
    let standings = checks
        .into_iter()
        .map(|claim| {
            let check = claim.check.as_ref().ok_or_else(|| unnamed(revision))?;
            let of_it: Vec<&Verdict> = results
                .verdicts
                .iter()
                .filter(|result| result.check == *check)
                .collect();
            Ok(CheckStanding {
                check: check.clone(),
                signers: claim.signers.iter().map(|s| s.id.clone()).collect(),
                standing: standing(seams, claim, &of_it, counted)?,
            })
        })
        .collect::<SeamResult<Vec<_>>>()?;
    Ok(Some(Checks {
        standings,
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
/// to: passed by one that `counted` holds, whatever else is recorded;
/// failed by the first failure that counts; passed by the first pass that
/// counts and whose signer has not expired; and missing otherwise.
fn standing(
    seams: &Seams,
    wanted: &RequiredClaim,
    results: &[&Verdict],
    counted: &[Digest],
) -> SeamResult<Standing> {
    let mut counts: Vec<Counts> = Vec::new();
    for result in results {
        let envelope = result.envelope.digest();
        let told = tell(
            seams,
            &wanted.signers,
            &envelope,
            &result.envelope,
            Some(ClaimKind::Verdict),
            Some(result.check.clone()),
            None,
        )?;
        if let (true, Some(by)) = (told.counts, told.made_by) {
            counts.push(Counts {
                by,
                envelope,
                passed: result.outcome == Outcome::Pass,
                expired: told.expired,
            });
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
        result.passed && counted.contains(&result.envelope) && !failed_in(&result.envelope)
    });
    let failed = counts.iter().find(|result| !result.passed);
    let passed = counts
        .iter()
        .find(|result| result.passed && !result.expired);
    Ok(match (kept, failed, passed) {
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
    })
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
        let Read::Kept { at, said } = self.read else {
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
