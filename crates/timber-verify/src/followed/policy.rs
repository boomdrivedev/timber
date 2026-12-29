//! The policy a channel's moves are judged under, from the records of the
//! policy's landings: each told as signed by the repository's timber
//! workflow in a run on the governed branch, the newest of the one chain
//! they form, and the files it names, each held to its digest
//! (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).

use std::collections::BTreeMap;

use timber_seams::{
    Branch, Claim, ClaimKind, Digest, Envelope, NamedSigner, PolicyLanding, Revision, Seam,
    SeamError, SeamResult, Signer, SignerId, Source, Why,
};

use super::order::chained;
use super::reader::Reader;
use super::{bytes_of, Records};
use crate::landed::Landed;
use crate::names::{self, ReadFor};
use crate::policy::{roots_named, Givens, Parsed, ReadFrom, POLICY_FILE};
use crate::profiles::signer::workflow::{named_identity, WorkflowIdentity};
use crate::told::tell_run;

/// The workflow that records a policy's landing, in the publisher's
/// `.github/workflows/`, and the name its listing has here, which this
/// check makes and no policy gives.
pub(super) const WORKFLOW: &str = "timber.yml";

/// The source an answer about the policy records names.
pub(super) fn source() -> Source {
    Source::new(Seam::Policy, "policy records")
}

/// The newest policy record: its digest, the policy file's, the revision
/// it landed at, and the policy file read there.
pub(super) struct Newest {
    pub record: Digest,
    pub file: Digest,
    pub landed: Landed,
    pub policy: Parsed,
}

/// A policy record told: the policy file's digest and the revision its
/// claim names, and its body.
struct Record {
    file: Digest,
    revision: Revision,
    landing: PolicyLanding,
}

/// The newest policy record of `records` and the policy it names: absent
/// naming the repository where no record is given; each record told
/// ([`told`]); their chain without a gap or a fork, refused
/// [`Why::NoPredecessor`] naming the missing record and the one that names
/// it, or [`Why::Fork`] naming both; each one for `records`' repository
/// ([`named_for`]); and the newest one's files held to
/// their digests ([`read`]).
pub(super) fn newest(records: &Records, signers: &[Box<dyn Signer>]) -> SeamResult<Newest> {
    let Records {
        repository, branch, ..
    } = records;
    if records.policies.is_empty() {
        return Err(SeamError::absent(
            &source(),
            format!("the policy records of {repository} on {branch}"),
        ));
    }
    let given: BTreeMap<Digest, &Envelope> =
        records.policies.iter().map(|e| (e.digest(), e)).collect();
    let mut read = BTreeMap::new();
    for (digest, envelope) in &given {
        let record = told(repository, branch, signers, digest, envelope)?;
        read.insert(digest.clone(), record);
    }
    let predecessors = read
        .iter()
        .map(|(digest, record)| (digest.clone(), record.landing.predecessor.clone()))
        .collect();
    let refused = |why| SeamError::refused(&source(), why, None);
    let segments = chained(&predecessors).map_err(refused)?;
    for of in segments.iter().filter_map(|segment| segment.first()) {
        if let Some(missing) = &read[of].landing.predecessor {
            return Err(refused(Why::NoPredecessor {
                of: of.clone(),
                missing: missing.clone(),
            }));
        }
    }
    named_for(repository, &segments, &given)?;
    let digest = segments
        .last()
        .and_then(|segment| segment.last())
        .expect("records that are given form a chain")
        .clone();
    let record = &read[&digest];
    Ok(Newest {
        policy: file(records, &digest, record)?,
        landed: Landed::recorded(branch, &record.revision),
        file: record.file.clone(),
        record: digest,
    })
}

/// Each record of `segments`, whose envelopes are `given`, names `repository`,
/// or none where no record before it in the chain names one: the first that
/// does not refuses the whole answer, one of an earlier address for want of a
/// signed head ([`Reader`]).
fn named_for(
    repository: &str,
    segments: &[Vec<Digest>],
    given: &BTreeMap<Digest, &Envelope>,
) -> SeamResult<()> {
    let mut reader = Reader::of(repository, &source())?;
    let chains: Vec<Vec<&Envelope>> = segments
        .iter()
        .map(|segment| segment.iter().map(|digest| given[digest]).collect())
        .collect();
    for chain in &chains {
        reader.chain(true, chain.iter().map(|envelope| (*envelope, None)));
    }
    let read_for = ReadFor {
        repository: &reader,
        component: None,
        version: None,
    };
    for envelope in chains.iter().flatten() {
        names::held(envelope, &read_for).map_err(|not| reader.for_want_of_a_head(not))?;
    }
    Ok(())
}

/// The identity of `repository`'s timber workflow on `branch`, in the form
/// a policy lists one; unreadable naming the repository where the two make
/// none, as one that is no `<owner>/<repo>`.
fn workflow_of(repository: &str, branch: &Branch) -> SeamResult<String> {
    let unreadable = |said: String| {
        SeamError::unreadable(
            &source(),
            format!("the repository {repository:?} on the branch {branch}"),
            Some(said),
        )
    };
    if repository.split('/').count() != 2 {
        return Err(unreadable("a repository is written <owner>/<repo>".into()));
    }
    WorkflowIdentity::parse(&format!(
        "https://github.com/{repository}/.github/workflows/{WORKFLOW}@refs/heads/{branch}"
    ))
    .map(|identity| identity.to_string())
    .map_err(unreadable)
}

/// The listing a policy record is told by: `workflow` alone, let claim a
/// policy's landing and nothing else.
fn listing(workflow: &str) -> [NamedSigner; 1] {
    [NamedSigner {
        id: SignerId::new(WORKFLOW),
        verified_by: workflow.to_string(),
        kinds: vec![ClaimKind::PolicyLanding],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }]
}

/// The record `envelope` holds, whose digest is `digest`, once it is told
/// as signed by `repository`'s timber workflow on `branch`, refused
/// [`Why::RecordSigner`] naming the workflow otherwise, in a run on
/// `branch`, refused [`Why::RecordRun`] naming the run otherwise; and
/// refused in words where the workflow signed something else. The
/// workflow's identity names its branch, so a run of it on another branch
/// is told by the identity that its own certificate names, for the
/// refusal alone.
fn told(
    repository: &str,
    branch: &Branch,
    signers: &[Box<dyn Signer>],
    digest: &Digest,
    envelope: &Envelope,
) -> SeamResult<Record> {
    let workflow = workflow_of(repository, branch)?;
    let made_by = |workflow: &str| {
        tell_run(
            signers,
            &listing(workflow),
            digest,
            envelope,
            Some(ClaimKind::PolicyLanding),
        )
        .map(|(_, made)| made)
    };
    let refused = |why, said| Err(SeamError::refused(&source(), why, said));
    let mut made = made_by(&workflow)?;
    let identity = named_identity(envelope);
    if made.is_none() {
        let same_file = workflow.split('@').next();
        if let Some(other) = identity
            .as_deref()
            .filter(|other| other.split('@').next() == same_file)
        {
            // Told under its own identity, it counts for nothing but the
            // run that the refusal names; where it tells none, the
            // refusal names the workflow that may sign.
            if let Ok(Some(ran)) = made_by(other).map(|made| made.and_then(|made| made.ran)) {
                return refused(
                    Why::RecordRun {
                        record: digest.clone(),
                        branch: branch.clone(),
                        ran: Some(ran),
                    },
                    None,
                );
            }
        }
    }
    let Some(made) = made.take() else {
        return refused(
            Why::RecordSigner {
                record: digest.clone(),
                workflow,
            },
            identity.map(|identity| format!("its certificate names {identity}")),
        );
    };
    if made.ran.as_ref().and_then(|ran| ran.branch.as_ref()) != Some(branch) {
        return refused(
            Why::RecordRun {
                record: digest.clone(),
                branch: branch.clone(),
                ran: made.ran,
            },
            None,
        );
    }
    let read = Claim::from_envelope(envelope).and_then(|claim| {
        Some(Record {
            landing: PolicyLanding::of(&claim)?,
            file: claim.subject,
            revision: claim.revision,
        })
    });
    match read {
        Some(record) => Ok(record),
        None => refused(
            Why::Said,
            Some(format!(
                "{digest}, given as a policy record, was signed by {workflow} and holds no \
                 policy_landing claim of timber's form"
            )),
        ),
    }
}

/// The policy file that `record`, whose digest is `digest`, names, read at
/// its revision with each root file it names, every one held to its digest
/// ([`bytes_of`]). The roots that the file and the record name are the
/// same, by name and path, refused [`Why::RecordRoots`] naming the first
/// that is not. A record of no bytes, a revision with no policy file, asks
/// no file.
fn file(records: &Records, digest: &Digest, record: &Record) -> SeamResult<Parsed> {
    let text = if record.file == Digest::of(b"") {
        None
    } else {
        let what = || format!("{POLICY_FILE} at {}, {}", record.revision, record.file);
        Some(bytes_of(&records.files, &record.file, &source(), what)?.to_vec())
    };
    let roots = &record.landing.roots;
    if let Some(named) = text.as_deref().map_or(Some(BTreeMap::new()), roots_named) {
        let recorded: BTreeMap<String, String> = roots
            .iter()
            .map(|root| (root.name.clone(), root.path.clone()))
            .collect();
        if let Some(root) = named
            .keys()
            .chain(recorded.keys())
            .find(|name| named.get(*name) != recorded.get(*name))
        {
            return Err(SeamError::refused(
                &source(),
                Why::RecordRoots {
                    record: digest.clone(),
                    root: root.clone(),
                },
                None,
            ));
        }
    }
    Parsed::new(
        ReadFrom::Revision(record.revision.clone()),
        Givens::shipped()?,
        text,
        &|path| {
            let Some(root) = roots.iter().find(|root| root.path == path) else {
                return Ok(None);
            };
            let what = || {
                format!(
                    "{path}, the file of the root {} at {}, {}",
                    root.name, record.revision, root.digest
                )
            };
            bytes_of(&records.files, &root.digest, &source(), what)
                .map(|bytes| Some(bytes.to_vec()))
        },
    )
}

#[cfg(test)]
mod tests;
