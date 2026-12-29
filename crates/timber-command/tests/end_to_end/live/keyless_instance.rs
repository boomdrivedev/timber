//! The workflow identity signer, its run in a GitHub Actions job: the
//! conformance suite's signer group over the profile bound to Sigstore's
//! public-good instance, as the pinned Sigstore crates carry it, signing
//! as the job's own workflow identity with the job's own ID token. The
//! job's identity is `https://github.com/` and `GITHUB_WORKFLOW_REF`, and
//! its run `GITHUB_REF` at `GITHUB_SHA`, as GitHub Actions sets them. It
//! refuses to run, naming `ACTIONS_ID_TOKEN_REQUEST_URL`, where the job
//! gives no ID token, as on a person's host or in a job without the
//! `id-token: write` permission, rather than pass without running. Each
//! run logs the job's workflow identity in Sigstore's public log. A person
//! runs it by hand in such a job; timber's repository keeps no workflow
//! for it, only the pool's and timber's
//! (no-gate-check-needs-a-persons-sign-in).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use timber_command::profiles::signer::workflow::{Instance, Job, Workflow, TOKEN_URL};
use timber_conformance::seams::signer::{self, SignerRig};
use timber_conformance::{not_applicable, run, Rig};
use timber_seams::{
    Branch, Claim, ClaimKind, Envelope, NamedSigner, Ran, Revision, Signer, SignerId,
};

/// Why the scenario of an expired identity is not one a workflow
/// identity plays.
const EXPIRED: &str = "a workflow identity has no standing that lapses: its certificate lives \
                       minutes and is told at the time the log gives it, never expired";

/// Why the scenario of a signer that cannot be reached is not one a
/// workflow identity plays.
const UNREACHABLE: &str = "a workflow identity's verify reaches no service; a service that \
                           cannot be reached at sign is the profile's own test";

/// Why the scenarios of a pinned domain are not ones a workflow identity
/// plays.
const NO_DOMAIN: &str = "a workflow identity verifies under no domain: it is told under the root \
                         of the Sigstore instance the host binds";

/// A setting GitHub Actions gives the job; a panic naming it, and what
/// the run needs, where the job gives none.
fn given(name: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| {
            panic!(
                "the keyless run has no job's ID token: {name} is not set; run `moon run \
                 command:keyless` in a GitHub Actions job holding the id-token: write permission"
            )
        })
}

/// The job's run, as GitHub Actions names it.
struct JobRun {
    identity: String,
    ran: Ran,
}

impl JobRun {
    fn of_this_job() -> JobRun {
        given(TOKEN_URL);
        let workflow = given("GITHUB_WORKFLOW_REF");
        let reference = given("GITHUB_REF");
        JobRun {
            identity: format!("https://github.com/{workflow}"),
            ran: Ran {
                branch: reference.strip_prefix("refs/heads/").map(Branch::new),
                revision: Revision::new(given("GITHUB_SHA")),
            },
        }
    }
}

/// The signer group's rig over the public-good instance, the profile
/// bound to sign as `main` with the job's ID token, which the rig can
/// take away.
struct JobRig {
    job: Arc<JobRun>,
    taken: Arc<AtomicBool>,
    signer: Workflow,
}

impl JobRig {
    fn new(job: Arc<JobRun>) -> JobRig {
        let taken = Arc::new(AtomicBool::new(false));
        let gone = taken.clone();
        let signer = Workflow::new(SignerId::new("main"), Instance::public_good()).asking(
            Job::reading(move |name| {
                if gone.load(Ordering::SeqCst) {
                    None
                } else {
                    std::env::var(name).ok()
                }
            }),
        );
        JobRig { job, taken, signer }
    }

    fn listed(id: &str, identity: &str) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: identity.into(),
            kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }
}

impl Rig for JobRig {
    fn profile(&self) -> String {
        Workflow::source().profile
    }
}

impl SignerRig for JobRig {
    fn signer(&self) -> &dyn Signer {
        &self.signer
    }

    fn identity(&self) -> SignerId {
        SignerId::new("main")
    }

    fn named(&self, identity: &SignerId) -> NamedSigner {
        JobRig::listed(identity.as_str(), &self.job.identity)
    }

    fn ran(&self) -> Option<Ran> {
        Some(self.job.ran.clone())
    }

    fn stranger(&self) -> NamedSigner {
        let other = match self.job.identity.split_once('@') {
            Some((workflow, _)) => format!("{workflow}@refs/heads/a-stranger"),
            None => format!("{}@refs/heads/a-stranger", self.job.identity),
        };
        JobRig::listed("a stranger", &other)
    }

    fn no_identity(&self) {
        self.taken.store(true, Ordering::SeqCst);
    }

    fn expire(&self, _: &SignerId) {
        not_applicable(EXPIRED)
    }

    fn unreachable(&self) -> String {
        not_applicable(UNREACHABLE)
    }

    /// The public-good instance is no one's to stop, and verify reaches
    /// none of it.
    fn offline(&self) {}

    fn signed_elsewhere(&self, _: &Claim) -> Envelope {
        not_applicable(NO_DOMAIN)
    }

    fn revoke(&self) {
        not_applicable(NO_DOMAIN)
    }
}

#[test]
fn the_workflow_identity_keeps_the_signers_contract_in_a_job() {
    let job = Arc::new(JobRun::of_this_job());
    let report = run(signer::GROUP, &signer::scenarios(), &|| {
        Box::new(JobRig::new(job.clone()))
    });
    report.assert();
    assert_eq!(report.profile, "workflow identity");
    assert_eq!(report.ran, signer::scenarios().len());
    let not_applicable: Vec<(&str, &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect();
    assert_eq!(
        not_applicable,
        [
            ("an expired identity", EXPIRED),
            ("a signer that cannot be reached", UNREACHABLE),
            ("a domain the policy does not pin", NO_DOMAIN),
            ("a key revoked since it signed", NO_DOMAIN),
        ],
        "{report}"
    );
}
