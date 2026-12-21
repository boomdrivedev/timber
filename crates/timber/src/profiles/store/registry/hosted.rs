//! A job's sign-in to the cloud's own registry: where a job's trade answer
//! marks its drive's registry hosted, the client of that registry's host
//! answers each `Bearer` challenge with the job's identity token for the
//! cloud's origin, asked at that moment, as the refresh token of the
//! challenge's realm, and reads no Docker configuration for the host, so a
//! password a job's step wrote for it is never sent
//! (docker-credential-timber-signs-in-to-the-clouds-registry,
//! a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
//! The token goes only to a realm at the cloud's origin, read as weir
//! reads a cloud's address: a realm anywhere else is refused, naming it
//! and the cloud's origin, before any token is asked. The token is held
//! only inside the `Bearer` the realm answers, in the client's memory,
//! and written nowhere (timber-keeps-no-credential).

use timber_seams::{SeamError, SeamResult, Source, Why};
use weir_attach::Origin;

use crate::profiles::drive_store::drive::job::JobSync;

/// The cloud's own registry a job signs in to as itself: the registry's
/// host, as a registry's root names it, the cloud's origin, and the job
/// whose identity token it asks.
#[derive(Clone, Debug)]
pub struct Hosted {
    host: String,
    cloud: Origin,
    job: JobSync,
}

impl Hosted {
    /// The registry at `host`, such as `registry.timber.dev`, signed in to
    /// as `job` with its identity token for `cloud`. Nothing is reached.
    pub fn new(host: &str, cloud: Origin, job: JobSync) -> Hosted {
        Hosted {
            host: host.to_string(),
            cloud,
            job,
        }
    }

    /// The hosted registry's host.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The cloud's origin, the one realm's origin the token goes to.
    pub fn cloud(&self) -> &Origin {
        &self.cloud
    }

    /// The job's identity token for the cloud's origin, asked now;
    /// unreadable naming the job's token for that origin, in the job's
    /// words, where it cannot be had.
    pub(super) fn token(&self, source: &Source) -> SeamResult<String> {
        self.job.identity_token().map_err(|unasked| {
            SeamError::unreadable(
                source,
                format!("the job's identity token for {}", self.cloud.as_str()),
                Some(unasked.to_string()),
            )
        })
    }

    /// That `realm`, a challenge's, is at the cloud's origin; refused
    /// naming the realm and the cloud's origin otherwise, a realm that is
    /// no origin weir takes among them, so no token is asked for it.
    pub(super) fn admits(&self, realm: &str, source: &Source) -> SeamResult<()> {
        match Origin::of_address(realm) {
            Ok(origin) if origin == self.cloud => Ok(()),
            _ => Err(SeamError::refused(
                source,
                Why::Said,
                Some(format!(
                    "the registry {} asks for its token at {realm}, which is not at the cloud's \
                     origin {}, and the job's identity token goes only to the cloud's token \
                     service",
                    self.host,
                    self.cloud.as_str()
                )),
            )),
        }
    }
}
