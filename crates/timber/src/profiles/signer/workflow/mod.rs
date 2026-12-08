//! The signer seam over a CI job's workflow identity (C.9): in a GitHub
//! Actions job, a claim signed with a short-lived certificate that a
//! Sigstore instance's certificate authority issues for the job's ID
//! token, logged in the instance's transparency log; and told apart
//! offline, under a trusted root timber is given, by the identity its
//! certificate names, naming the run it was made in.

mod listing;

use timber_seams::{Seam, Source};

pub use listing::{listed, means_workflow, WorkflowIdentity, ISSUER};

/// A signer bound to a CI job's workflow identity.
#[derive(Clone, Debug)]
pub struct Workflow {}

impl Workflow {
    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        Source::new(Seam::Signer, "workflow identity")
    }
}
