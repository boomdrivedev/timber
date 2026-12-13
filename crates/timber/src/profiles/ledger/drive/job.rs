//! A CI job's sync of its drive's store: in a GitHub Actions job, a
//! process where `GITHUB_ACTIONS` is `true`, the store of a drive other
//! than `local` syncs with its object at the cloud's address, as the job's
//! principal, with sync tokens that timber trades for the job's identity
//! token. timber reads no `host.toml`, reads and makes no host key, and
//! keeps each token in memory alone
//! (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity,
//! a-store-syncs-with-the-sync-its-tool-gives).
//!
//! The cloud's address is `TIMBER_CLOUD`, else timber's cloud,
//! `https://app.timber.dev`, taken as weir takes a cloud's address: an
//! `https` origin, or an `http` one on the loopback. The job's principal
//! is `job:gh-repo-<GITHUB_REPOSITORY_ID>`, as the cloud names it. The
//! job's identity token is asked as the workflow signer asks it, of the
//! job's token URL, which a job gives only with the `id-token: write`
//! permission.

use std::fmt;
use std::sync::Arc;

use timber_seams::{Seam, SeamError, SeamResult, Source, Why};
use weir_attach::Origin;

use crate::profiles::signer::workflow::{Job, Unasked};

/// The setting GitHub Actions gives every step of a job, `true`.
pub const GITHUB_ACTIONS: &str = "GITHUB_ACTIONS";

/// The setting that names the cloud's address in a job.
pub const TIMBER_CLOUD: &str = "TIMBER_CLOUD";

/// The setting GitHub Actions gives a job, its repository's id.
pub const GITHUB_REPOSITORY_ID: &str = "GITHUB_REPOSITORY_ID";

/// timber's cloud, the address of a job that sets no `TIMBER_CLOUD`.
pub const CLOUD: &str = "https://app.timber.dev";

/// The source a cloud's address that weir does not take is refused as.
pub fn cloud_source() -> Source {
    Source::new(Seam::Host, "cloud")
}

/// A GitHub Actions job's sync of its drive's store: the cloud's origin,
/// or the words that refuse `TIMBER_CLOUD`; the job's principal, or the
/// words that name `GITHUB_REPOSITORY_ID`; and how the job's identity
/// token is asked.
#[derive(Clone)]
pub struct JobSync {
    cloud: Result<Origin, String>,
    principal: Result<String, String>,
    job: Job,
}

impl fmt::Debug for JobSync {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JobSync")
            .field("cloud", &self.cloud)
            .field("principal", &self.principal)
            .finish_non_exhaustive()
    }
}

impl JobSync {
    /// The job of this process's settings: none outside a job.
    pub fn process() -> Option<JobSync> {
        JobSync::reading(|name| std::env::var(name).ok())
    }

    /// The job whose settings `setting` answers, as [`Job::reading`] reads
    /// them: none where `GITHUB_ACTIONS` is not `true`. The cloud's
    /// origin is `TIMBER_CLOUD`'s, else [`CLOUD`] where it is unset or
    /// empty, and refused naming `TIMBER_CLOUD`, the address and weir's
    /// words where weir does not take it. The principal is
    /// `job:gh-repo-<GITHUB_REPOSITORY_ID>`, and words naming
    /// `GITHUB_REPOSITORY_ID` where it is not digits. Nothing is reached.
    pub fn reading(
        setting: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
    ) -> Option<JobSync> {
        let setting = Arc::new(setting);
        if setting(GITHUB_ACTIONS).as_deref() != Some("true") {
            return None;
        }
        let cloud = match setting(TIMBER_CLOUD).filter(|address| !address.is_empty()) {
            None => Ok(Origin::of_address(CLOUD).expect("timber's cloud is an origin weir takes")),
            Some(address) => {
                Origin::of_address(&address).map_err(|error| format!("{TIMBER_CLOUD}: {error}"))
            }
        };
        let principal = match setting(GITHUB_REPOSITORY_ID) {
            Some(id) if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => {
                Ok(format!("job:gh-repo-{id}"))
            }
            Some(id) => Err(format!(
                "{GITHUB_REPOSITORY_ID} is `{id}`, which is no repository's id of digits, and the \
                 job's principal is job:gh-repo- and that id"
            )),
            None => Err(format!(
                "{GITHUB_REPOSITORY_ID} is not set, and the job's principal is job:gh-repo- and \
                 the repository's id it gives"
            )),
        };
        let job = Job::reading(move |name| setting(name));
        Some(JobSync {
            cloud,
            principal,
            job,
        })
    }

    /// The cloud's origin; refused naming `TIMBER_CLOUD`, the address and
    /// weir's words where weir does not take the address.
    pub fn cloud(&self) -> SeamResult<&Origin> {
        self.cloud
            .as_ref()
            .map_err(|words| SeamError::refused(&cloud_source(), Why::Said, Some(words.clone())))
    }

    /// The job's principal, `job:gh-repo-<id>`; or words naming
    /// `GITHUB_REPOSITORY_ID` where it gives no id of digits.
    pub fn principal(&self) -> Result<&str, &str> {
        self.principal.as_deref().map_err(String::as_str)
    }

    /// Whether the job gives the means to ask its identity token: nothing,
    /// or the setting not set where it does not, as in a job without the
    /// `id-token: write` permission. Nothing is reached.
    pub fn gives_token(&self) -> Result<(), Unasked> {
        self.job.gives_token()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::profiles::signer::workflow::{TOKEN_BEARER, TOKEN_URL};

    /// The job of `settings`, each a name and its value.
    fn job(settings: &[(&str, &str)]) -> Option<JobSync> {
        let settings: BTreeMap<String, String> = settings
            .iter()
            .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
            .collect();
        JobSync::reading(move |name| settings.get(name).cloned())
    }

    /// A job's settings: `GITHUB_ACTIONS`, its repository's id `7`, and
    /// the means to ask its identity token, with `more` after them.
    fn in_a_job(more: &[(&'static str, &'static str)]) -> JobSync {
        let mut settings = vec![
            (GITHUB_ACTIONS, "true"),
            (GITHUB_REPOSITORY_ID, "7"),
            (TOKEN_URL, "http://127.0.0.1:9/token?api-version=2.0"),
            (TOKEN_BEARER, "the job's bearer"),
        ];
        settings.extend_from_slice(more);
        job(&settings).expect("GITHUB_ACTIONS is true")
    }

    #[test]
    fn a_process_where_github_actions_is_not_true_is_no_job() {
        assert!(job(&[]).is_none());
        assert!(job(&[(GITHUB_ACTIONS, "false"), (GITHUB_REPOSITORY_ID, "7")]).is_none());
        assert!(job(&[(GITHUB_ACTIONS, "")]).is_none());
        assert!(job(&[(GITHUB_ACTIONS, "true")]).is_some());
    }

    #[test]
    fn a_job_that_sets_no_timber_cloud_syncs_at_timbers_cloud() {
        let job = in_a_job(&[]);
        assert_eq!(job.cloud().unwrap().as_str(), "https://app.timber.dev");
        let empty = in_a_job(&[(TIMBER_CLOUD, "")]);
        assert_eq!(empty.cloud().unwrap().as_str(), "https://app.timber.dev");
        let named = in_a_job(&[(TIMBER_CLOUD, "https://Cloud.Example/console/")]);
        assert_eq!(named.cloud().unwrap().as_str(), "https://cloud.example");
    }

    #[test]
    fn an_address_over_plain_http_is_refused_naming_timber_cloud_and_the_address() {
        let job = in_a_job(&[(TIMBER_CLOUD, "http://cloud.example")]);
        match job.cloud() {
            Err(SeamError::Refused(refusal)) => {
                assert_eq!(refusal.source, cloud_source());
                let said = refusal.said.unwrap_or_default();
                assert!(said.starts_with("TIMBER_CLOUD: "), "{said}");
                assert!(said.contains("`http://cloud.example`"), "{said}");
                assert!(said.contains("plain HTTP"), "{said}");
            }
            other => panic!("plain http answered {other:?}"),
        }
    }

    #[test]
    fn an_http_address_on_the_loopback_is_taken() {
        let job = in_a_job(&[(TIMBER_CLOUD, "http://127.0.0.1:8787")]);
        assert_eq!(job.cloud().unwrap().as_str(), "http://127.0.0.1:8787");
    }

    #[test]
    fn the_jobs_principal_is_its_repositorys_id() {
        assert_eq!(in_a_job(&[]).principal(), Ok("job:gh-repo-7"));
        for id in ["", "7a", "-7", " 7"] {
            let job = in_a_job(&[(GITHUB_REPOSITORY_ID, id)]);
            let words = job.principal().expect_err("the id was taken");
            assert!(words.contains(GITHUB_REPOSITORY_ID), "{words}");
        }
        let unset = job(&[(GITHUB_ACTIONS, "true")]).unwrap();
        let words = unset.principal().expect_err("no id was taken");
        assert!(words.contains("GITHUB_REPOSITORY_ID is not set"), "{words}");
    }

    #[test]
    fn a_job_that_gives_no_token_url_names_it() {
        assert_eq!(in_a_job(&[]).gives_token(), Ok(()));
        let job = job(&[
            (GITHUB_ACTIONS, "true"),
            (GITHUB_REPOSITORY_ID, "7"),
            (TOKEN_BEARER, "the job's bearer"),
        ])
        .unwrap();
        let not = job.gives_token().expect_err("the job gave a token");
        assert_eq!(not, Unasked::NotSet(TOKEN_URL));
        assert!(
            not.to_string().contains("ACTIONS_ID_TOKEN_REQUEST_URL"),
            "{not}"
        );
    }
}
