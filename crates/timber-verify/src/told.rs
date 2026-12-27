//! Which signer the policy names made a claim, and whether it counts: the
//! one telling that verify, a layout, a report's count and every check of
//! a move ask, whoever gathered the claim
//! (a-claim-counts-only-through-a-signer-the-policy-names,
//! a-lapsed-signers-signature-is-made-and-expired).

use serde::Serialize;
use timber_seams::{
    Check, Claim, ClaimKind, Digest, Envelope, InstallationName, Made, NamedSigner, Required, Seam,
    SeamError, SeamResult, SignedAs, Signer, SignerId, Source, BOUND,
};

use crate::entries::{Names, SignerEntries};
use crate::reports::Reported;

/// One attestation told: the digest it is attached to, its envelope's
/// digest, its kind and check where timber reads them, and for a report
/// the installation it reports, which named signer made it and whether
/// that identity has expired
/// (a-lapsed-signers-signature-is-made-and-expired), whether it counts
/// (a-claim-counts-only-through-a-signer-the-policy-names), the signers
/// it was checked against, and the provenance it was carried in, for a
/// verdict carried (timber-signs-only-what-its-own-party-observed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Told {
    pub on: Digest,
    pub envelope: Digest,
    pub kind: Option<ClaimKind>,
    pub check: Option<Check>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation: Option<InstallationName>,
    pub made_by: Option<SignerId>,
    pub expired: bool,
    pub counts: bool,
    pub checked: Vec<SignerId>,
    pub carried_in: Option<Digest>,
}

/// The signers `required` names, one each, with all it lets each claim
/// across the claims it requires
/// (a-claim-counts-only-through-a-signer-the-policy-names). A
/// promotion's judgment tells by them too.
pub fn merged(required: &Required) -> Vec<NamedSigner> {
    let mut signers: Vec<NamedSigner> = Vec::new();
    for named in required.claims().iter().flat_map(|c| &c.signers) {
        match signers.iter_mut().find(|s| s.id == named.id) {
            Some(held) => {
                for kind in &named.kinds {
                    if !held.kinds.contains(kind) {
                        held.kinds.push(*kind);
                    }
                }
                for check in &named.checks {
                    if !held.checks.contains(check) {
                        held.checks.push(check.clone());
                    }
                }
            }
            None => signers.push(named.clone()),
        }
    }
    signers
}

/// Which of `signers` made `envelope`, asked of each of `bound` in turn
/// until one says; none saying is no named signer, and one that cannot be
/// read ends the verify unreadable
/// (absent-refused-and-unreadable-are-three-answers). Before any is asked,
/// each of `signers` must be read by some bound signer profile: the first
/// listing that none reads ends it unreadable, naming the listing and its
/// signer, and nothing is told
/// (`a-listed-signer-that-cannot-be-read-is-unreadable`). A verdict told
/// for its check, a landing's or one that a provenance carries, is asked as
/// the merge queue's result, and every other envelope as a claim of
/// timber's ([`SignedAs`]). For a report, the
/// installation it reports of `on`. It counts only when its maker may claim
/// its kind, and for a verdict its check
/// (a-claim-counts-only-through-a-signer-the-policy-names), and for a
/// report the installation and component its body names, where its maker
/// names installations
/// (a-report-signer-that-names-installations-counts-only-for-them); an
/// acceptance never counts, timber signing none
/// (timber-signs-under-the-public-catalogue-of-claim-kinds); an expired
/// maker is reported beside and still counts
/// (a-lapsed-signers-signature-is-made-and-expired). Every check of a move
/// tells by it too.
pub fn tell(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    on: &Digest,
    envelope: &Envelope,
    kind: Option<ClaimKind>,
    check: Option<Check>,
    carried_in: Option<Digest>,
) -> SeamResult<Told> {
    Ok(tell_run(bound, signers, on, envelope, kind, check, carried_in)?.0)
}

/// `envelope`, a merge queue's result of `check` carried in the provenance
/// `carried_in` of `on`, told by the entries of `names` that count it
/// ([`SignerEntries::of`]), and, where the requirement was read below the
/// landed head and no move counted the result, by the requirement's own too
/// ([`SignerEntries::judging`]): it counts only where one signer counts it
/// by both, so no change has its own results counted by a key that it names
/// (the-policy-is-read-from-a-landed-revision,
/// a-claim-counts-only-through-a-signer-the-policy-names). It is told as
/// expired where either entry tells it so.
pub fn tell_result(
    bound: &[Box<dyn Signer>],
    (entries, names): (&SignerEntries, Names<'_>),
    on: &Digest,
    envelope: &Envelope,
    check: &Check,
    carried_in: &Digest,
) -> SeamResult<Told> {
    let by = |signers: &[NamedSigner]| {
        tell(
            bound,
            signers,
            on,
            envelope,
            Some(ClaimKind::Verdict),
            Some(check.clone()),
            Some(carried_in.clone()),
        )
    };
    let listed = entries.of(names, envelope);
    let mut told = by(&listed)?;
    let Some(judging) = entries.judging(names, envelope).filter(|_| told.counts) else {
        return Ok(told);
    };
    let judged = by(judging)?;
    if judged.counts && judged.made_by != told.made_by {
        // One key under two names: the head's entry of the signer that the
        // judging policy counts it by decides.
        let same: Vec<NamedSigner> = listed
            .into_iter()
            .filter(|entry| Some(&entry.id) == judged.made_by.as_ref())
            .collect();
        let again = by(&same)?;
        if again.counts {
            told = Told {
                checked: told.checked,
                ..again
            };
        }
    }
    told.counts = judged.counts && judged.made_by == told.made_by;
    told.expired |= judged.expired;
    Ok(told)
}

/// What [`tell`] tells, with what the signer seam told of the envelope's
/// signature, none where no signer says it made it: the run of a CI job it
/// was made in, none where it tells none
/// (a-channel-move-is-signed-by-whoever-makes-it), and the member it was
/// made by, none where it is no member's
/// (a-yes-that-moves-a-channel-is-the-members-signed-ask).
pub fn tell_run(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    on: &Digest,
    envelope: &Envelope,
    kind: Option<ClaimKind>,
    check: Option<Check>,
    carried_in: Option<Digest>,
) -> SeamResult<(Told, Option<Made>)> {
    if let Some(unread) = signers
        .iter()
        .find(|listing| !bound.iter().any(|s| s.reads(listing)))
    {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Signer, BOUND),
            format!(
                "the listing {} of the signer {}",
                unread.verified_by, unread.id
            ),
            Some("no signer profile this host binds reads it".into()),
        ));
    }
    // Said by where the caller holds the envelope, never by what the envelope
    // says of itself.
    let signed_as = match (kind, &check) {
        (Some(ClaimKind::Verdict), Some(_)) => SignedAs::Result,
        _ => SignedAs::Claim,
    };
    let mut made = None;
    for signer in bound {
        match signer.verify(envelope, signers, signed_as) {
            Ok(m) => {
                made = Some(m);
                break;
            }
            Err(SeamError::Refused(_)) => continue,
            Err(not) => return Err(not),
        }
    }
    // What a report reports of `on`, none where its body is no report's of
    // it; a maker that names installations counts for no such body.
    let reported = match kind {
        Some(ClaimKind::Report) => Claim::from_envelope(envelope)
            .as_ref()
            .and_then(Reported::of)
            .filter(|r| r.index == *on),
        _ => None,
    };
    let counts = kind != Some(ClaimKind::Acceptance)
        && made.as_ref().is_some_and(|m| {
            signers.iter().any(|s| {
                s.id == m.signer
                    && kind.is_some_and(|k| s.kinds.contains(&k))
                    && (kind != Some(ClaimKind::Verdict)
                        || check.as_ref().is_some_and(|c| s.checks.contains(c)))
                    && (kind != Some(ClaimKind::Report)
                        || s.installations.is_none()
                        || reported
                            .as_ref()
                            .is_some_and(|r| s.may_report(&r.component, &r.installation)))
            })
        });
    Ok((
        Told {
            on: on.clone(),
            envelope: envelope.digest(),
            kind,
            check,
            // A report names the installation it reports, as a verdict its
            // check.
            installation: reported.map(|r| r.installation),
            expired: made.as_ref().is_some_and(|m| m.expired),
            made_by: made.as_ref().map(|m| m.signer.clone()),
            counts,
            checked: signers.iter().map(|s| s.id.clone()).collect(),
            carried_in,
        },
        made,
    ))
}
