//! Which signer the policy names made a claim, and whether it counts: the
//! one telling that verify, a layout, a report's count and every check of
//! a move ask, whoever gathered the claim
//! (a-claim-counts-only-through-a-signer-the-policy-names,
//! a-lapsed-signers-signature-is-made-and-expired).

use std::fmt;

use serde::Serialize;
use timber_seams::{
    printable, BuildId, ChannelId, Check, Claim, ClaimKind, Digest, Envelope, InstallationName,
    Made, NamedSigner, Outcome, Policy, Replay, Required, RequiredClaim, Revision, Seam, SeamError,
    SeamResult, SignedAs, Signer, SignerId, Source, Verdict, BOUND,
};

use crate::entries::{Names, SignerEntries, Vouchers};
use crate::names::{self, tell_for, ReadFor, Repository};
use crate::profiles::signer::workflow::means_workflow;
use crate::provenance::Carried;
use crate::reports::Reported;
use crate::run::Run;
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
    /// Why it counts for nothing by what it names, where a listed signer made
    /// it for another repository or another component
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misnamed: Option<timber_seams::Misnamed>,
}

impl Told {
    /// The claim with why its names count for nothing, none where they do not
    /// stop it.
    pub fn is_misnamed(&self) -> Option<timber_seams::MisnamedClaim> {
        Some(timber_seams::MisnamedClaim {
            claim: self.envelope.clone(),
            kind: self.kind?,
            why: self.misnamed.clone()?,
        })
    }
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

/// Which of `signers` made `envelope`, a claim of timber's, asked of each of
/// `bound` in turn
/// until one says; none saying is no named signer, and one that cannot be
/// read ends the verify unreadable
/// (absent-refused-and-unreadable-are-three-answers). Before any is asked,
/// each of `signers` must be read by some bound signer profile: the first
/// listing that none reads ends it unreadable, naming the listing and its
/// signer, and nothing is told
/// (`a-listed-signer-that-cannot-be-read-is-unreadable`). For a report, the
/// installation it reports of `on`. It counts only when its maker may claim
/// its kind (a-claim-counts-only-through-a-signer-the-policy-names), and for a
/// report the installation and component its body names, where its maker
/// names installations
/// (a-report-signer-that-names-installations-counts-only-for-them); an
/// acceptance never counts, timber signing none
/// (timber-signs-under-the-public-catalogue-of-claim-kinds), and nor does a
/// verdict told so, a merge queue's result being told by [`result_by`]; an
/// expired maker is reported beside and still counts
/// (a-lapsed-signers-signature-is-made-and-expired). Every check of a move
/// tells by it too.
pub fn tell(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    on: &Digest,
    envelope: &Envelope,
    kind: Option<ClaimKind>,
) -> SeamResult<Told> {
    Ok(tell_run(bound, signers, on, envelope, kind)?.0)
}

/// Which of `signers` made `result`, a merge queue's, and whether it counts:
/// the one rule of whose result counts, for every reader of one, wherever it
/// found it. It counts where all of this holds:
///
/// - A listed signer that may claim a verdict of the check made it in the
///   merge queue's signing name
///   (a-claim-counts-only-through-a-signer-the-policy-names). A key listed
///   under two names counts by either that may.
/// - Its signed statement says that the check ran on the key and came to the
///   outcome that `result` gives: what is written around the envelope decides
///   nothing ([`Run`]).
/// - That statement names `repository`, or says that it has no address where
///   `repository` has none ([`names::of_result`],
///   each-claim-that-timber-signs-names-its-repository-and-its-component): one
///   key can sign for many repositories.
/// - Where it is a pass of another commit that replays of the landing's own
///   answer with, such a signer made one of them, and it says that check, that
///   key, the pass's system and `repository`
///   (a-replay-counts-only-through-a-trusted-pass-for-its-key).
///
/// `signers` are those that the policy lists at the revision that the caller
/// judges by, a landing's judging revision for a release: this reads no
/// policy, and the name that the envelope gives its signer decides nothing. It
/// is told on the envelope itself, for a caller that holds it attached to
/// nothing.
pub fn result_by(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    repository: &dyn Repository,
    result: Recorded<'_>,
) -> SeamResult<Told> {
    let Recorded {
        check, envelope, ..
    } = result;
    let able = able(bound, signers, check, envelope)?;
    let misnamed = match &able {
        Some(_) if result.is_said() => result.misnamed(repository)?,
        _ => None,
    };
    let counts = able.is_some()
        && result.is_said()
        && misnamed.is_none()
        && result.stands(bound, signers, repository)?;
    let made = match able {
        Some(made) => Some(made),
        None => made_by(bound, signers, envelope, SignedAs::Result)?,
    };
    let digest = envelope.digest();
    Ok(Told {
        on: digest.clone(),
        envelope: digest,
        kind: Some(ClaimKind::Verdict),
        check: Some(check.clone()),
        installation: None,
        expired: made.as_ref().is_some_and(|m| m.expired),
        made_by: made.map(|m| m.signer),
        counts,
        checked: signers.iter().map(|s| s.id.clone()).collect(),
        carried_in: None,
        misnamed: misnamed.map(|claim| claim.why),
    })
}

/// Which of `signers` that may claim a verdict of `check` made `envelope` as a
/// result, one whose identity has not expired before one whose has; none where
/// none did.
fn able(
    bound: &[Box<dyn Signer>],
    signers: &[NamedSigner],
    check: &Check,
    envelope: &Envelope,
) -> SeamResult<Option<Made>> {
    all_read(bound, signers)?;
    let mut able: Vec<NamedSigner> = signers
        .iter()
        .filter(|entry| may_claim(entry, check))
        .cloned()
        .collect();
    let mut lapsed = None;
    while !able.is_empty() {
        match made_by(bound, &able, envelope, SignedAs::Result)? {
            None => break,
            Some(made) if !made.expired => return Ok(Some(made)),
            Some(made) => {
                able.retain(|entry| entry.id != made.signer);
                lapsed.get_or_insert(made);
            }
        }
    }
    Ok(lapsed)
}

/// Whether `entry` may claim a verdict of `check`.
fn may_claim(entry: &NamedSigner, check: &Check) -> bool {
    entry.kinds.contains(&ClaimKind::Verdict) && entry.checks.contains(check)
}

/// A provenance that carries results, and whether it counts: what says that
/// the results are of the build that the artifact came from.
#[derive(Clone, Debug)]
pub struct Carrier {
    /// The provenance's envelope.
    pub envelope: Digest,
    build: Option<BuildId>,
    /// Whether it may say so of the artifact that it was found on.
    pub counts: bool,
    /// The signer that made it, where it counts and its identity has expired.
    pub expired: Option<SignerId>,
    /// Why it counts for nothing by what it names, where a signer that may
    /// vouch for its results made it for something else.
    pub misnamed: Option<timber_seams::MisnamedClaim>,
}

impl Carrier {
    /// `claim`, the provenance that `envelope` holds, found on `on`: it counts
    /// where it is about `on`, names `revision` where one is given, and one of
    /// `vouchers` made it for what `read_for` says. With none given there is
    /// nobody to ask, and it is held to the first two and to its names.
    pub fn told(
        bound: &[Box<dyn Signer>],
        vouchers: Option<&[NamedSigner]>,
        (on, revision): (&Digest, Option<&Revision>),
        (envelope, claim): (&Envelope, &Claim),
        read_for: &ReadFor<'_>,
    ) -> SeamResult<Carrier> {
        let of_it = claim.subject == *on && revision.is_none_or(|at| claim.revision == *at);
        let mut carrier = Carrier {
            envelope: envelope.digest(),
            build: claim.build.clone(),
            counts: of_it,
            expired: None,
            misnamed: None,
        };
        if !of_it {
            return Ok(carrier);
        }
        match vouchers {
            Some(vouchers) => {
                let kind = Some(ClaimKind::Provenance);
                let (told, _) = tell_for(bound, vouchers, on, envelope, kind, read_for)?;
                carrier.counts = told.counts;
                carrier.misnamed = told.is_misnamed();
                carrier.expired = told.made_by.filter(|_| told.counts && told.expired);
            }
            None => match names::held(envelope, read_for) {
                Err(SeamError::Refused(refused)) => {
                    carrier.counts = false;
                    if let timber_seams::Why::Misnamed(why) = refused.why {
                        carrier.misnamed = Some(why);
                    }
                }
                held => held?,
            },
        }
        Ok(carrier)
    }

    /// Whether `carried` is a result of this provenance's own build, in a
    /// provenance that counts.
    pub fn vouches(&self, carried: &Carried) -> bool {
        self.counts && self.build.as_ref() == Some(&carried.build)
    }
}

/// One provenance's word for the results it carries: it is told by the
/// signers that [`SignerEntries::vouching`] gives for each result, and once
/// for all the results that the same ones are given for.
pub struct Vouching<'a> {
    pub bound: &'a [Box<dyn Signer>],
    pub entries: &'a SignerEntries,
    pub vouchers: &'a Vouchers,
    /// What the provenance was found on.
    pub on: &'a Digest,
    pub revision: &'a Revision,
    pub envelope: &'a Envelope,
    pub claim: &'a Claim,
    /// What the provenance is read for, since it is timber's own claim that
    /// the result is this version's.
    pub read_for: ReadFor<'a>,
}

impl Vouching<'_> {
    /// Each of `carried`, in its order, with the provenance as it is told for
    /// it.
    pub fn each<'c>(
        &self,
        carried: impl IntoIterator<Item = &'c Carried>,
    ) -> SeamResult<Vec<(&'c Carried, Carrier)>> {
        let digest = self.envelope.digest();
        let mut told: Vec<(Option<Vec<NamedSigner>>, Carrier)> = Vec::new();
        let mut each = Vec::new();
        for result in carried {
            let result_digest = result.envelope.digest();
            let by = self
                .entries
                .vouching(self.vouchers, &digest, &result_digest);
            let held = told.iter().find(|(signers, _)| *signers == by);
            let carrier = match held {
                Some((_, carrier)) => carrier.clone(),
                None => {
                    let of = (self.on, Some(self.revision));
                    let held = (self.envelope, self.claim);
                    let carrier =
                        Carrier::told(self.bound, by.as_deref(), of, held, &self.read_for)?;
                    told.push((by, carrier.clone()));
                    carrier
                }
            };
            each.push((result, carrier));
        }
        Ok(each)
    }
}

/// The signers among `signers` that may claim a provenance, whom a
/// [`Carrier`] is told by.
pub fn publishers(signers: &[NamedSigner]) -> Vec<NamedSigner> {
    let may = |entry: &&NamedSigner| entry.kinds.contains(&ClaimKind::Provenance);
    signers.iter().filter(may).cloned().collect()
}

/// `carried`, a merge queue's result in the provenance `carrier` of `on`, told
/// by the entries of `names` that count it ([`SignerEntries::of`]), and, where
/// the requirement was read below the landed head, by the requirement's own
/// too ([`SignerEntries::judging`]): it counts only in a provenance that
/// counts, of that provenance's build, and where one signer counts it by both
/// policies, so no change has its own results counted by a key that it names
/// (the-policy-is-read-from-a-landed-revision,
/// a-claim-counts-only-through-a-signer-the-policy-names). It is read for
/// `repository`, as every result is ([`result_by`]). It is told as
/// expired where either entry tells it so.
pub fn tell_carried(
    bound: &[Box<dyn Signer>],
    (entries, names): (&SignerEntries, Names<'_>),
    repository: &dyn Repository,
    on: &Digest,
    carrier: &Carrier,
    carried: &Carried,
) -> SeamResult<Told> {
    let result = Recorded::from(carried);
    let by = |signers: &[NamedSigner]| -> SeamResult<Told> {
        let told = result_by(bound, signers, repository, result)?;
        Ok(Told {
            on: on.clone(),
            carried_in: Some(carrier.envelope.clone()),
            ..told
        })
    };
    let listed = entries.of(names, &carried.envelope);
    let mut told = by(&listed)?;
    if !carrier.vouches(carried) {
        told.counts = false;
    }
    let Some(judging) = entries.judging(names).filter(|_| told.counts) else {
        return Ok(told);
    };
    Ok(match by_both(&listed, judging, by)? {
        Some(counted) => Told {
            checked: told.checked,
            ..counted
        },
        None => Told {
            counts: false,
            ..told
        },
    })
}

/// What `by` tells of a claim that one signer counts by both of two policies'
/// entries, `listed` and `judging`: told as expired where either tells it so,
/// one that has not before one that has; none where no signer does.
fn by_both(
    listed: &[NamedSigner],
    judging: &[NamedSigner],
    by: impl Fn(&[NamedSigner]) -> SeamResult<Told>,
) -> SeamResult<Option<Told>> {
    // One key may be listed under two names: each name that both policies
    // list is asked by itself, so its entry in both is what counts it.
    let mut both: Option<Told> = None;
    for judge in judging {
        let Some(entry) = listed.iter().find(|entry| entry.id == judge.id) else {
            continue;
        };
        let (at_head, judged) = (
            by(std::slice::from_ref(entry))?,
            by(std::slice::from_ref(judge))?,
        );
        if at_head.counts && judged.counts {
            let expired = at_head.expired || judged.expired;
            let counted = Told { expired, ..at_head };
            if !expired {
                return Ok(Some(counted));
            }
            both.get_or_insert(counted);
        }
    }
    Ok(both)
}

/// What [`tell`] tells, a claim counting only on the digest that its signed
/// statement names, with what the signer seam told of the envelope's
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
) -> SeamResult<(Told, Option<Made>)> {
    let signers = &by_a_key(signers);
    let made = made_by(bound, signers, envelope, SignedAs::Claim)?;
    let claim = Claim::on(envelope, on);
    // What is signed names what it is about: where it hangs says nothing.
    let of_it = claim.as_ref().is_some_and(|claim| claim.subject == *on);
    // What a report reports of `on`, none where its body is no report's of
    // it; a maker that names installations counts for no such body.
    let reported = match kind {
        Some(ClaimKind::Report) => claim
            .as_ref()
            .and_then(Reported::of)
            .filter(|r| r.index == *on),
        _ => None,
    };
    // A verdict is told here for no check, and none that a signer's `checks`
    // name.
    let counts = of_it
        && kind != Some(ClaimKind::Verdict)
        && kind.is_some()
        && made.as_ref().is_some_and(|m| {
            signers.iter().any(|s| {
                s.id == m.signer
                    && kind.is_some_and(|k| s.kinds.contains(&k))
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
            check: None,
            // A report names the installation it reports, as a verdict its
            // check.
            installation: reported.map(|r| r.installation),
            expired: made.as_ref().is_some_and(|m| m.expired),
            made_by: made.as_ref().map(|m| m.signer.clone()),
            counts,
            checked: signers.iter().map(|s| s.id.clone()).collect(),
            carried_in: None,
            misnamed: None,
        },
        made,
    ))
}

/// Unreadable, naming the first of `signers` whose listing none of `bound`
/// reads (`a-listed-signer-that-cannot-be-read-is-unreadable`), but for a
/// signer of every machine, which no profile reads ([`by_a_key`]).
fn all_read(bound: &[Box<dyn Signer>], signers: &[NamedSigner]) -> SeamResult<()> {
    let Some(unread) = signers
        .iter()
        .filter(|listing| !listing.names_every_machine())
        .find(|listing| !bound.iter().any(|s| s.reads(listing)))
    else {
        return Ok(());
    };
    Err(SeamError::unreadable(
        &Source::new(Seam::Signer, BOUND),
        format!(
            "the listing {} of the signer {}",
            unread.verified_by, unread.id
        ),
        Some("no signer profile this host binds reads it".into()),
    ))
}

/// `signers` without those of every machine of a trust domain, which are set
/// aside before any profile is asked: the count of a machine's report lists
/// that machine's keys in their place
/// (a-policy-signer-names-every-machine-of-its-domain-for-reports).
fn by_a_key(signers: &[NamedSigner]) -> Vec<NamedSigner> {
    let one = |listing: &&NamedSigner| !listing.names_every_machine();
    signers.iter().filter(one).cloned().collect()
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
    let signers = &by_a_key(signers);
    all_read(bound, signers)?;
    for signer in bound {
        match signer.verify(envelope, signers, signed_as) {
            Ok(made) => return Ok(Some(made)),
            Err(SeamError::Refused(_)) => continue,
            Err(not) => return Err(not),
        }
    }
    Ok(None)
}

/// A merge queue's result as a landing recorded it, or as a provenance
/// carries it: the signer under whose name it was recorded, which decides
/// nothing, what the words around it say of it, its envelope, and each replay
/// that answers it for a landing, where it is a pass of another commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recorded<'a> {
    pub signer: &'a SignerId,
    pub check: &'a Check,
    pub build: &'a BuildId,
    pub outcome: Outcome,
    pub envelope: &'a Envelope,
    pub replays: &'a [Replay],
}

impl<'a> From<&'a Verdict> for Recorded<'a> {
    fn from(verdict: &'a Verdict) -> Self {
        Recorded {
            signer: &verdict.signer,
            check: &verdict.check,
            build: &verdict.build,
            outcome: verdict.outcome,
            envelope: &verdict.envelope,
            replays: &verdict.replays,
        }
    }
}

/// A carried result names no replay: the publish that made the provenance
/// carries no pass of another commit that stands by none.
impl<'a> From<&'a Carried> for Recorded<'a> {
    fn from(carried: &'a Carried) -> Self {
        Recorded {
            signer: &carried.signer,
            check: &carried.check,
            build: &carried.build,
            outcome: carried.outcome,
            envelope: &carried.envelope,
            replays: &[],
        }
    }
}

impl Recorded<'_> {
    /// The result with nothing asked of who made its replays, for a caller
    /// that asks it by other signers ([`Recorded::stands`]).
    pub fn by_itself(self) -> Self {
        Recorded {
            replays: &[],
            ..self
        }
    }

    /// Whether the signed statement says what the words around it do: that
    /// the check ran on the key and came to the outcome.
    pub(crate) fn is_said(&self) -> bool {
        Run::read(self.envelope)
            .is_ok_and(|run| run.ran(self.check, self.build) == Some(self.outcome))
    }

    /// Why its signed statement counts for nothing in `repository` by what it
    /// names ([`names::of_result`]); none where it is for that one, and for an
    /// envelope that states no run, which counts for nothing anywhere. A pass
    /// of another commit is asked of its replays too: where each is of another
    /// repository, the first one's answer is the pass's.
    pub fn misnamed(
        &self,
        repository: &dyn Repository,
    ) -> SeamResult<Option<timber_seams::MisnamedClaim>> {
        let of = |envelope: &Envelope| match Run::read(envelope) {
            Ok(run) => names::of_result(envelope, &run, repository),
            Err(_) => Ok(None),
        };
        if let Some(why) = of(self.envelope)? {
            return Ok(Some(why));
        }
        let mut first = None;
        for replay in self.replays {
            match of(&replay.envelope)? {
                None => return Ok(None),
                Some(why) => first = first.or(Some(why)),
            }
        }
        Ok(first)
    }

    /// Whether the result is the landing's own, or one of `signers` that may
    /// claim a verdict of the check made a replay that answers with it. The
    /// replay's signer may be another than the pass's, so `signers` are every
    /// one that the policy lists, and never a requirement's alone
    /// (a-replay-counts-only-through-a-trusted-pass-for-its-key). A pass of
    /// another commit and its replay are each of `repository`.
    pub fn stands(
        &self,
        bound: &[Box<dyn Signer>],
        signers: &[NamedSigner],
        repository: &dyn Repository,
    ) -> SeamResult<bool> {
        if self.replays.is_empty() {
            return Ok(true);
        }
        let Ok(ran) = Run::read(self.envelope) else {
            return Ok(false);
        };
        if names::of_result(self.envelope, &ran, repository)?.is_some() {
            return Ok(false);
        }
        for replay in self.replays {
            let Ok(run) = Run::read(&replay.envelope) else {
                continue;
            };
            if run.system == ran.system
                && run.replayed(self.check, self.build)
                && able(bound, signers, self.check, &replay.envelope)?.is_some()
                && names::of_result(&replay.envelope, &run, repository)?.is_none()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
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
    /// What its signed statement says of its repository, where that is why it
    /// does not count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misnamed: Option<timber_seams::MisnamedClaim>,
    /// The fingerprint of the key that made it, where a profile gives one, for
    /// a person to compare with the computer's; or the workflow that made it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made_with: Option<String>,
    /// The fingerprint of the key that the policy lists under the signer's
    /// name, where it is another, or the workflow that it lists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listed_with: Option<String>,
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
    /// Its signed statement does not say what is written around it.
    Statement,
    /// Its signed statement is of another repository, or names none.
    Repository,
    /// No entry of the policy lists what made it.
    Key,
    /// The policy lists the signer of its name by another key.
    OtherKey,
    /// The entry that lists its maker may claim no verdict.
    Kind,
    /// The entry that lists its maker may claim no verdict of the check.
    Check,
    /// The requirement names no signer that counts it.
    Requirement,
    /// It is a pass of another commit, and no signer that may claim a verdict
    /// of the check made a replay that answers with it.
    Replay,
}

/// One line of the policy file: the table's header it is under, and the
/// line, an entry of `require` as an inline table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyLine {
    pub table: String,
    pub line: String,
}

impl fmt::Display for Uncounted {
    /// Its words on one line, [`printable`], since whoever made the result
    /// chose the names in it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut words = String::new();
        self.words(&mut words)?;
        f.write_str(&printable(&words))
    }
}

impl Uncounted {
    /// Why the result does not count, and then the lines to write, those of
    /// one table together, with when they count.
    fn words(&self, f: &mut dyn fmt::Write) -> fmt::Result {
        let (signer, check, revision) = (&self.signer, &self.check, &self.revision);
        let workflow = self.made_with.as_deref().filter(|by| means_workflow(by));
        let what = workflow.map_or("key", |_| "workflow");
        write!(
            f,
            "a result recorded under the name {signer} does not count: "
        )?;
        match self.because {
            Because::Statement => write!(
                f,
                "its signed statement does not say that {check} passed on the build it is \
                 recorded for"
            )?,
            Because::Repository => {
                if let Some(misnamed) = &self.misnamed {
                    write!(f, "{misnamed}")?;
                }
            }
            Because::OtherKey => {
                let made = self.made_with.as_deref().unwrap_or("another");
                write!(
                    f,
                    "the {what} {made} made it, and this is NOT the {what} listed for {signer} in \
                     the policy at {revision}"
                )?;
                if let Some(listed) = &self.listed_with {
                    write!(f, ", {listed}")?;
                }
            }
            Because::Replay => write!(
                f,
                "it is a pass of another commit, and no signer that the policy at {revision} \
                 lets claim a verdict of {check} signed a replay that answers with it"
            )?,
            Because::SigningName => write!(
                f,
                "it was signed in timber's own signing name, and a result counts only in the \
                 merge queue's signing name"
            )?,
            Because::Key if self.lines.is_empty() => {
                write!(f, "the policy at {revision} lists no signer that made it")?;
            }
            Because::Key => {
                write!(f, "the policy at {revision} lists no {what} that made it. ")?;
                match &self.made_with {
                    Some(made) if workflow.is_some() => write!(
                        f,
                        "It was made by {made}: read that workflow and who may change it first"
                    )?,
                    Some(made) => write!(
                        f,
                        "It was made with {made}: compare it on that computer first"
                    )?,
                    None => write!(f, "Compare the key on that computer first")?,
                }
            }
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
///
/// The name that a result was recorded under is proved by nothing. A line is
/// given for a key only where the policy lists nobody of that name, with the
/// key's fingerprint to compare, and never in place of a key that it lists.
/// None is given for a result that is not of `repository`, whoever made it,
/// since no line would let it count.
pub fn uncounted(
    bound: &[Box<dyn Signer>],
    repository: &dyn Repository,
    (revision, signers): (&Revision, &[NamedSigner]),
    requirement: Option<Requirement<'_>>,
    result: Recorded<'_>,
) -> Option<Uncounted> {
    let Recorded {
        signer,
        check,
        envelope,
        ..
    } = result;
    let why = |because, lines| Uncounted {
        signer: signer.clone(),
        check: check.clone(),
        revision: revision.clone(),
        because,
        misnamed: None,
        made_with: None,
        listed_with: None,
        lines,
    };
    let mut unasked = false;
    let mut makers: Vec<&NamedSigner> = Vec::new();
    for entry in signers {
        let entries = std::slice::from_ref(entry);
        match made_by(bound, entries, envelope, SignedAs::Result) {
            Ok(Some(_)) => makers.push(entry),
            Ok(None) => {}
            Err(_) => unasked = true,
        }
    }
    let named = |id: &SignerId| {
        requirement.is_none_or(|asked| asked.claim.signers.iter().any(|named| named.id == *id))
    };
    // One key may be listed under two names: the entry nearest to counting
    // it is the one whose lack is told.
    let maker = makers
        .into_iter()
        .max_by_key(|entry| (may_claim(entry, check), named(&entry.id)));
    if maker.is_none() && unasked {
        return None;
    }
    if result.is_said() {
        if let Some(misnamed) = result.misnamed(repository).ok()? {
            return Some(Uncounted {
                misnamed: Some(misnamed),
                ..why(Because::Repository, Vec::new())
            });
        }
    }
    let under = |id: &SignerId, line: String| PolicyLine {
        table: format!("[signers.{}]", key(id.as_str())),
        line,
    };
    let (id, mut told) = match maker {
        Some(_) if !result.is_said() => return Some(why(Because::Statement, Vec::new())),
        Some(entry) if may_claim(entry, check) => {
            if named(&entry.id) {
                let stands = result.stands(bound, signers, repository).ok()?;
                return (!stands).then(|| why(Because::Replay, Vec::new()));
            }
            (&entry.id, why(Because::Requirement, Vec::new()))
        }
        Some(entry) => {
            let because = if entry.kinds.contains(&ClaimKind::Verdict) {
                Because::Check
            } else {
                Because::Kind
            };
            let lines = reach(entry, check).into_iter();
            let lines = lines.map(|line| under(&entry.id, line)).collect();
            (&entry.id, why(because, lines))
        }
        None => {
            let listing = |signed_as| bound.iter().find_map(|s| s.listing_of(envelope, signed_as));
            let Some(made) = listing(SignedAs::Result) else {
                let because = match listing(SignedAs::Claim) {
                    Some(_) => Because::SigningName,
                    None => Because::Key,
                };
                return Some(why(because, Vec::new()));
            };
            let fingerprint = |of: &str| {
                let workflow = || means_workflow(of).then(|| of.to_string());
                bound
                    .iter()
                    .find_map(|s| s.fingerprint_of(of))
                    .or_else(workflow)
            };
            let made_with = fingerprint(&made);
            if let Some(entry) = signers.iter().find(|entry| entry.id == *signer) {
                return Some(Uncounted {
                    made_with,
                    listed_with: fingerprint(&entry.verified_by),
                    ..why(Because::OtherKey, Vec::new())
                });
            }
            if !result.is_said() {
                return Some(why(Because::Statement, Vec::new()));
            }
            let form = if means_workflow(&made) {
                "workflow"
            } else {
                "ssh"
            };
            let lines = [
                format!("{form} = {}", text(&made)),
                format!("kinds = {}", list([ClaimKind::Verdict.name()])),
                format!("checks = {}", list([check.as_str()])),
            ];
            let lines = lines.map(|line| under(signer, line)).to_vec();
            let told = Uncounted {
                made_with,
                ..why(Because::Key, lines)
            };
            (signer, told)
        }
    };
    if let Some(Requirement { claim, table }) = requirement.filter(|_| !named(id)) {
        let ids = claim.signers.iter().map(|named| named.id.as_str());
        told.lines.push(PolicyLine {
            table: table.to_string(),
            line: format!(
                "{{ kind = {}, check = {}, signers = {} }}",
                text(claim.kind.name()),
                text(check.as_str()),
                list(ids.chain([id.as_str()]))
            ),
        });
    }
    Some(told)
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
