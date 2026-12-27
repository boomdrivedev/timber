//! Which signer the policy names made a claim, and whether it counts: the
//! one telling that verify, a layout, a report's count and every check of
//! a move ask, whoever gathered the claim
//! (a-claim-counts-only-through-a-signer-the-policy-names,
//! a-lapsed-signers-signature-is-made-and-expired).

use std::fmt;

use serde::Serialize;
use timber_seams::{
    ChannelId, Check, Claim, ClaimKind, Digest, Envelope, InstallationName, Made, NamedSigner,
    Policy, Required, RequiredClaim, Revision, Seam, SeamError, SeamResult, SignedAs, Signer,
    SignerId, Source, BOUND,
};

use crate::entries::{Names, SignerEntries};
use crate::reports::Reported;
use crate::written::{key, list, text};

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
/// for its check, a landing's or one that a provenance carries, is told by
/// [`result_by`]'s one rule, and every other envelope as a claim of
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

/// Which of `signers` made `envelope`, a merge queue's result of `check`,
/// and whether it counts: the one rule of who may sign a result, and in
/// which signing name, for every reader of one, wherever it found it. A
/// result counts where a listed signer made it in the merge queue's signing
/// name and may claim a verdict of the check
/// (a-claim-counts-only-through-a-signer-the-policy-names). `signers` are
/// those that the policy lists at the revision that the caller judges by, a
/// landing's judging revision for a release: this reads no policy, and the
/// name that the envelope gives its signer decides nothing. It is told on
/// the envelope itself, for a caller that holds it attached to nothing.
pub fn result_by(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    check: &Check,
    envelope: &Envelope,
) -> SeamResult<Told> {
    Ok(result_run(bound, signers, check, envelope)?.0)
}

/// [`result_by`], with what the signer seam told of the signature.
fn result_run(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    check: &Check,
    envelope: &Envelope,
) -> SeamResult<(Told, Option<Made>)> {
    let made = made_by(bound, signers, envelope, SignedAs::Result)?;
    let counts = made.as_ref().is_some_and(|m| {
        signers.iter().any(|s| {
            s.id == m.signer && s.kinds.contains(&ClaimKind::Verdict) && s.checks.contains(check)
        })
    });
    let digest = envelope.digest();
    let told = Told {
        on: digest.clone(),
        envelope: digest,
        kind: Some(ClaimKind::Verdict),
        check: Some(check.clone()),
        installation: None,
        expired: made.as_ref().is_some_and(|m| m.expired),
        made_by: made.as_ref().map(|m| m.signer.clone()),
        counts,
        checked: signers.iter().map(|s| s.id.clone()).collect(),
        carried_in: None,
    };
    Ok((told, made))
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
    let by = |signers: &[NamedSigner]| -> SeamResult<Told> {
        let told = result_by(bound, signers, check, envelope)?;
        Ok(Told {
            on: on.clone(),
            carried_in: Some(carried_in.clone()),
            ..told
        })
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
    // Said by where the caller holds the envelope, never by what the envelope
    // says of itself.
    if let (Some(ClaimKind::Verdict), Some(check)) = (kind, &check) {
        let (told, made) = result_run(bound, signers, check, envelope)?;
        let on = on.clone();
        return Ok((
            Told {
                on,
                carried_in,
                ..told
            },
            made,
        ));
    }
    let made = made_by(bound, signers, envelope, SignedAs::Claim)?;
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
                    // A verdict told for no check is none that a signer's
                    // `checks` name.
                    && kind != Some(ClaimKind::Verdict)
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

/// Which of `signers` made `envelope` as `signed_as`, asked of each of
/// `bound` in turn, none where none did; unreadable where a listing is read
/// by none of them, or where one that is asked cannot answer ([`tell`]).
fn made_by(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    envelope: &Envelope,
    signed_as: SignedAs,
) -> SeamResult<Option<Made>> {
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
    for signer in bound {
        match signer.verify(envelope, signers, signed_as) {
            Ok(made) => return Ok(Some(made)),
            Err(SeamError::Refused(_)) => continue,
            Err(not) => return Err(not),
        }
    }
    Ok(None)
}

/// A merge queue's passing result as a landing recorded it, or as a
/// provenance carries it: the signer under whose name it was recorded,
/// which decides nothing, its check and its envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recorded<'a> {
    pub signer: &'a SignerId,
    pub check: &'a Check,
    pub envelope: &'a Envelope,
}

/// Why a passing result does not count under the policy at a revision, and
/// the lines of that policy that would let it count for a later landing. It
/// is worked out for the words of a refusal, and counts for nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Uncounted {
    /// The signer under whose name the result was recorded.
    pub signer: SignerId,
    pub check: Check,
    /// The revision of the policy that lacks it.
    pub revision: Revision,
    pub because: Because,
    /// Each line to write, in order; none where no line would let it count,
    /// or where no profile gives the listing of what made it.
    pub lines: Vec<PolicyLine>,
}

/// What a result that does not count lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Because {
    /// It was signed in timber's own signing name, and a result counts in
    /// the merge queue's alone.
    SigningName,
    /// No entry of the policy lists what made it.
    Key,
    /// The entry that lists its maker may claim no verdict.
    Kind,
    /// The entry that lists its maker may claim no verdict of the check.
    Check,
    /// The requirement names no signer that counts it.
    Requirement,
}

/// One line of the policy file: the table's header it is under, and the
/// line, an entry of `require` as an inline table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyLine {
    pub table: String,
    pub line: String,
}

impl fmt::Display for Uncounted {
    /// Why the result does not count, and then the lines to write, those of
    /// one table together, with when they count.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (signer, check, revision) = (&self.signer, &self.check, &self.revision);
        write!(f, "the result by {signer} does not count: ")?;
        match self.because {
            Because::SigningName => write!(
                f,
                "it was signed in timber's own signing name, and a result counts only in the \
                 merge queue's signing name"
            )?,
            Because::Key if self.lines.is_empty() => {
                write!(f, "the policy at {revision} lists no signer that made it")?;
            }
            Because::Key => write!(f, "the policy at {revision} lists no key that made it")?,
            Because::Kind => write!(
                f,
                "the policy at {revision} lets the signer that made it claim no verdict"
            )?,
            Because::Check => write!(
                f,
                "the policy at {revision} lets the signer that made it claim no verdict of {check}"
            )?,
            Because::Requirement => write!(
                f,
                "the requirement in the policy at {revision} does not name the signer that made it"
            )?,
        }
        let mut under: Option<&str> = None;
        for PolicyLine { table, line } in &self.lines {
            match under {
                None => write!(f, ". To name it, write under {table}: {line}")?,
                Some(before) if before == table => write!(f, ", {line}")?,
                Some(_) => write!(f, "; and under {table}: {line}")?,
            }
            under = Some(table);
        }
        if under.is_some() {
            write!(
                f,
                ". It counts for the landings after the one that writes it"
            )?;
        }
        Ok(())
    }
}

/// A requirement that a result was asked for, and the header of the table
/// that the policy writes it in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Requirement<'a> {
    pub claim: &'a RequiredClaim,
    pub table: &'a str,
}

/// The table that holds the requirements of each version.
pub const ACCEPTANCE_TABLE: &str = "[acceptance]";

/// The header of the table that `policy` at `revision` writes `channel`'s
/// requirements in: its installation's, where an installation's words make
/// the channel, and its own otherwise.
pub fn channel_table(policy: &dyn Policy, revision: &Revision, channel: &ChannelId) -> String {
    let made = policy.installations(revision).is_ok_and(|declared| {
        declared
            .iter()
            .any(|d| d.channel == *channel && d.name.as_str() == channel.name.as_str())
    });
    let tables = if made { "installations" } else { "channels" };
    let name = key(channel.name.as_str());
    match &channel.component {
        Some(component) => format!("[{tables}.{}.{name}]", key(component.as_str())),
        None => format!("[{tables}.{name}]"),
    }
}

/// Why `result` does not count by `signers`, every signer that the policy
/// at `revision` lists, and for `requirement` where there is one; none where
/// it counts there, and where an entry could not be asked, since what made
/// it is then unknown. An entry that could not be asked says nothing against
/// one that made the result, so each is asked on its own.
pub fn uncounted(
    bound: &[Box<dyn Signer>],
    (revision, signers): (&Revision, &[NamedSigner]),
    requirement: Option<Requirement<'_>>,
    result: Recorded<'_>,
) -> Option<Uncounted> {
    let Recorded {
        signer,
        check,
        envelope,
    } = result;
    let mut unasked = false;
    let mut makers: Vec<(&NamedSigner, bool)> = Vec::new();
    for entry in signers {
        let told = result_by(bound, std::slice::from_ref(entry), check, envelope);
        match told {
            Ok(told) if told.made_by.is_some() => makers.push((entry, told.counts)),
            Ok(_) => {}
            Err(_) => unasked = true,
        }
    }
    let named = |id: &SignerId| {
        requirement.is_none_or(|asked| asked.claim.signers.iter().any(|named| named.id == *id))
    };
    // One key may be listed under two names: the entry nearest to counting
    // it is the one whose lack is told.
    let maker = makers
        .iter()
        .max_by_key(|(entry, counts)| (*counts, named(&entry.id)));
    if maker.is_none() && unasked {
        return None;
    }
    let under = |id: &SignerId, line: String| PolicyLine {
        table: format!("[signers.{}]", key(id.as_str())),
        line,
    };
    let (because, id, mut lines) = match maker {
        Some((entry, true)) if named(&entry.id) => return None,
        Some((entry, true)) => (Because::Requirement, &entry.id, Vec::new()),
        Some((entry, false)) => {
            let lines = reach(entry, check);
            let because = if entry.kinds.contains(&ClaimKind::Verdict) {
                Because::Check
            } else {
                Because::Kind
            };
            let lines = lines.into_iter().map(|line| under(&entry.id, line));
            (because, &entry.id, lines.collect())
        }
        None => {
            let listing = |signed_as| bound.iter().find_map(|s| s.listing_of(envelope, signed_as));
            let Some(listing) = listing(SignedAs::Result) else {
                let because = match listing(SignedAs::Claim) {
                    Some(_) => Because::SigningName,
                    None => Because::Key,
                };
                return Some(Uncounted {
                    signer: signer.clone(),
                    check: check.clone(),
                    revision: revision.clone(),
                    because,
                    lines: Vec::new(),
                });
            };
            let ssh = format!("ssh = {}", text(&listing));
            let rest = match signers.iter().find(|entry| entry.id == *signer) {
                Some(entry) => reach(entry, check),
                None => vec![
                    format!("kinds = {}", list([ClaimKind::Verdict.name()])),
                    format!("checks = {}", list([check.as_str()])),
                ],
            };
            let lines = std::iter::once(ssh).chain(rest);
            (
                Because::Key,
                signer,
                lines.map(|line| under(signer, line)).collect(),
            )
        }
    };
    if let Some(Requirement { claim, table }) = requirement.filter(|_| !named(id)) {
        let ids = claim.signers.iter().map(|named| named.id.as_str());
        lines.push(PolicyLine {
            table: table.to_string(),
            line: format!(
                "{{ kind = {}, check = {}, signers = {} }}",
                text(claim.kind.name()),
                text(check.as_str()),
                list(ids.chain([id.as_str()]))
            ),
        });
    }
    Some(Uncounted {
        signer: signer.clone(),
        check: check.clone(),
        revision: revision.clone(),
        because,
        lines,
    })
}

/// The lines of `entry` that would let it claim a verdict of `check`: its
/// `kinds` and its `checks`, each only where it lacks one.
fn reach(entry: &NamedSigner, check: &Check) -> Vec<String> {
    let mut lines = Vec::new();
    if !entry.kinds.contains(&ClaimKind::Verdict) {
        let kinds = entry.kinds.iter().map(|kind| kind.name());
        lines.push(format!(
            "kinds = {}",
            list(kinds.chain([ClaimKind::Verdict.name()]))
        ));
    }
    if !entry.checks.contains(check) {
        let checks = entry.checks.iter().map(Check::as_str);
        lines.push(format!("checks = {}", list(checks.chain([check.as_str()]))));
    }
    lines
}

#[cfg(test)]
mod tests;
