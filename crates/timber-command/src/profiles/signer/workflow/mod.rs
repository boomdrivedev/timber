//! The signer seam over a CI job's workflow identity (C.9): in a GitHub
//! Actions job, a claim signed with a short-lived certificate that a
//! Sigstore instance's certificate authority issues for the job's ID
//! token, logged in the instance's transparency log; and told apart
//! offline, under a trusted root timber is given, by the identity its
//! certificate names, naming the run it was made in.
//!
//! The profile is sigstore-rust's crates under timber's seam. Each
//! signature asks the job's ID token at that moment, and the crate makes a
//! key for that one signature, gets its certificate and logs the entry;
//! the token, the key and the certificate are kept nowhere once the
//! signature is made (timber-keeps-no-credential). The signature carries
//! its certificate and the log's entry in its material, as Sigstore's
//! bundle writes its verification material, and verify, timber-verify's
//! half, which the page runs too, rebuilds the bundle from the envelope and
//! that material and tells it under the bound trusted root, reaching no
//! service (a-bundle-is-verified-under-a-given-root-with-no-service).
//!
//! A signature whose certificate authority, log or timestamp authority
//! could not be reached within [`WITHIN`], did not answer within
//! [`ANSWERED_WITHIN`], or answered that it is busy is made again, whole,
//! on the family's backoff ([`Retry`]); a service's refusal is never tried
//! again.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use backon::{ExponentialBuilder, Retryable as _};
use sigstore_sign::oidc::IdentityToken;
use sigstore_sign::{SigningContext, SigningServices};
use sigstore_trust_root::{SigningConfig, SigstoreInstance, TrustedRoot};
use sigstore_types::SignatureContent;
use timber_seams::{
    Claim, Envelope, Made, NamedSigner, SeamError, SeamResult, Signature, SignedAs, Signer,
    SignerId, Source, IN_TOTO,
};
use timber_verify::profiles::signer::workflow::{self as half, words, Material, Root};

pub use half::{listed, means_workflow, WorkflowIdentity, ISSUER};

/// The setting a GitHub Actions job gives the URL it hands its ID token
/// at, set only in a job that holds the `id-token: write` permission.
pub const TOKEN_URL: &str = "ACTIONS_ID_TOKEN_REQUEST_URL";

/// The setting a GitHub Actions job gives the bearer its token URL asks.
pub const TOKEN_BEARER: &str = "ACTIONS_ID_TOKEN_REQUEST_TOKEN";

/// The audience the job's ID token is asked for, Sigstore's.
const AUDIENCE: &str = "sigstore";

/// How long a connection to a service of the instance's is waited on, and
/// how long a whole ask for a token is, the job's ID token or the cloud's
/// for a drive's store, before the service is told as one that cannot be
/// reached.
pub const WITHIN: Duration = Duration::from_secs(5);

/// How long one call to the certificate authority, the log or the
/// timestamp authority is waited on, its connection included: the limit
/// sigstore-rust's own clients take where their caller names none. The log
/// answers an upload only once it holds the entry, so a shorter limit cuts
/// off uploads that may still be logged.
const ANSWERED_WITHIN: Duration = Duration::from_secs(30);

/// The longest base of a wait between two tries of a signature, and the
/// waits' bound in all.
const LONGEST_WAIT: Duration = Duration::from_secs(30);

/// The most waits a signature takes, so it makes five tries at most.
const WAITS: usize = 4;

/// The retry policy of a signature's calls to the instance's services:
/// backon's exponential backoff with jitter, the family's crate at the
/// numbers weir-attach's calls to the cloud take
/// (weirs-retry-policy-is-the-familys-backon,
/// weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy). A
/// signature makes five tries at most; the wait after the n-th is drawn
/// from 2^(n-1) seconds up to twice that, and the waits add up to thirty
/// seconds at most.
#[derive(Clone, Copy, Debug)]
pub struct Retry(pub(crate) ExponentialBuilder);

impl Default for Retry {
    /// The family's policy: from one second, twice as long after each
    /// try, with jitter, four waits at most and thirty seconds in all.
    fn default() -> Retry {
        Retry(
            ExponentialBuilder::new()
                .with_jitter()
                .with_factor(2.0)
                .with_min_delay(Duration::from_secs(1))
                .with_max_delay(LONGEST_WAIT)
                .with_max_times(WAITS)
                .with_total_delay(Some(LONGEST_WAIT)),
        )
    }
}

impl Retry {
    /// A test's policy: `tries` tries at most, with the one wait `wait`
    /// between each two and no jitter.
    pub fn fixed(tries: usize, wait: Duration) -> Retry {
        Retry(
            ExponentialBuilder::new()
                .with_factor(1.0)
                .with_min_delay(wait)
                .with_max_delay(wait)
                .with_max_times(tries.saturating_sub(1)),
        )
    }
}

/// Whether a signature that failed with `error` is made again: where the
/// certificate authority, the log or the timestamp authority could not be
/// reached within [`WITHIN`], did not answer within [`ANSWERED_WITHIN`], or
/// answered that it is busy, 429, 502, 503 or 504, as weir-attach's calls
/// are tried again; and never where a service refused it or answered what
/// does not read. Each try is a whole signature, with a key, a certificate
/// and a log entry of its own: an upload that ran out may still have been
/// logged, and an entry that no envelope carries vouches for nothing.
fn tried_again(error: &sigstore_sign::Error) -> bool {
    use sigstore_sign::{fulcio, rekor, tsa, Error};
    let busy = |status: &u16| matches!(status, 429 | 502 | 503 | 504);
    match error {
        Error::Fulcio(fulcio::Error::Transport(_))
        | Error::Rekor(rekor::Error::Transport(_))
        | Error::Tsa(tsa::Error::Transport(_)) => true,
        Error::Fulcio(fulcio::Error::Status { status, .. })
        | Error::Rekor(rekor::Error::Status { status, .. })
        | Error::Tsa(tsa::Error::Status { status, .. }) => busy(status),
        _ => false,
    }
}

/// A Sigstore instance: the trusted root a signature is told under,
/// timber-verify's, and the signing configuration that names its
/// certificate authority and its log (C.9, 118).
#[derive(Clone)]
pub struct Instance {
    root: Root,
    signing: Arc<SigningConfig>,
}

impl fmt::Debug for Instance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.root.named())
    }
}

impl Instance {
    /// Sigstore's public-good instance, its trusted root and signing
    /// configuration as the pinned Sigstore crates carry them; no file is
    /// read and nothing is reached.
    pub fn public_good() -> Instance {
        Instance {
            root: Root::public_good(),
            signing: Arc::new(
                SigstoreInstance::PublicGood
                    .embedded_signing_config()
                    .expect("the pinned crates carry the public-good signing configuration"),
            ),
        }
    }

    /// The instance whose trusted root is the file `root` and whose
    /// signing configuration is the file `signing`, each in Sigstore's own
    /// JSON; or the file that cannot be read or does not parse as its form,
    /// with the operating system's or the parser's words.
    pub fn read(root: &Path, signing: &Path) -> Result<Instance, (PathBuf, String)> {
        let text =
            |path: &Path| fs::read_to_string(path).map_err(|e| (path.to_path_buf(), e.to_string()));
        let trusted = TrustedRoot::from_json(&text(root)?)
            .map_err(|e| (root.to_path_buf(), format!("no trusted root: {e}")))?;
        let config = SigningConfig::from_json(&text(signing)?).map_err(|e| {
            (
                signing.to_path_buf(),
                format!("no signing configuration: {e}"),
            )
        })?;
        Ok(Instance {
            root: Root::new(
                trusted,
                format!(
                    "the Sigstore instance whose trusted root is {}",
                    root.display()
                ),
            ),
            signing: Arc::new(config),
        })
    }

    /// The trusted root a signature is told under, which timber-verify's
    /// half verifies by.
    pub fn root(&self) -> &Root {
        &self.root
    }

    /// The services a signature is made through: the certificate
    /// authority, the log and, where the configuration names one, the
    /// timestamp authority, each the one the configuration gives now.
    fn services(&self) -> Result<SigningServices, String> {
        let config = &self.signing;
        let fulcio = config
            .fulcio_url()
            .ok_or("the signing configuration names no certificate authority")?;
        let rekor = config
            .rekor_url(None)
            .ok_or("the signing configuration names no log")?;
        let version = sigstore_sign::rekor::RekorApiVersion::from_major(rekor.major_api_version)
            .ok_or_else(|| {
                format!(
                    "the signing configuration's log speaks version {} of its API, which no \
                     client here speaks",
                    rekor.major_api_version
                )
            })?;
        let mut services = SigningServices::new(fulcio.url.clone(), rekor.url.clone())
            .with_rekor(rekor.url.clone(), version);
        if let Some(tsa) = config.tsa_url() {
            services = services.with_tsa_url(tsa.url.clone());
        }
        services.validate().map_err(|e| e.to_string())?;
        Ok(services)
    }
}

/// How the job's ID token is asked: through the settings of the process,
/// as a GitHub Actions job sets them, or through settings a test gives,
/// read at each signature.
#[derive(Clone)]
pub struct Job {
    setting: Arc<dyn Fn(&str) -> Option<String> + Send + Sync>,
}

impl fmt::Debug for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a job's settings")
    }
}

impl Job {
    /// The process's own settings, read at each signature.
    pub fn process() -> Job {
        Job::reading(|name| std::env::var(name).ok())
    }

    /// The settings `setting` answers, read at each signature.
    pub fn reading(setting: impl Fn(&str) -> Option<String> + Send + Sync + 'static) -> Job {
        Job {
            setting: Arc::new(setting),
        }
    }

    /// The job's token URL and the bearer it asks, as the job gives them;
    /// or the first of them not set, as outside GitHub Actions or in a job
    /// without the `id-token: write` permission.
    fn means(&self) -> Result<(String, String), Unasked> {
        let given = |name: &'static str| {
            (self.setting)(name)
                .filter(|value| !value.is_empty())
                .ok_or(Unasked::NotSet(name))
        };
        Ok((given(TOKEN_URL)?, given(TOKEN_BEARER)?))
    }

    /// Whether the job gives the means to ask its ID token: nothing, or
    /// the setting not set where it does not. Nothing is reached.
    pub fn gives_token(&self) -> Result<(), Unasked> {
        self.means().map(drop)
    }

    /// The job's ID token for `audience`, asked now of its token URL with
    /// the job's bearer, within [`WITHIN`]: the token as the endpoint
    /// gives it; or the setting not set where the job gives no means to
    /// ask one, and why where the endpoint cannot be reached or answers no
    /// token: an answer that is not a success by its status alone, since its
    /// body can repeat what it was asked with
    /// (no-tool-repeats-a-secret-or-a-private-name). The workflow signer asks with Sigstore's
    /// audience, and a job's sync with the cloud's origin; each ask is a
    /// token of its own.
    pub fn identity_token(&self, audience: &str) -> Result<String, Unasked> {
        self.identity_token_within(WITHIN, audience)
    }

    /// [`Job::identity_token`], asked for at most `limit`, and never for
    /// more than [`WITHIN`].
    pub fn identity_token_within(
        &self,
        limit: Duration,
        audience: &str,
    ) -> Result<String, Unasked> {
        let (url, bearer) = self.means()?;
        let audience: String = url::form_urlencoded::byte_serialize(audience.as_bytes()).collect();
        let asked = format!(
            "{url}{}audience={audience}",
            if url.contains('?') { '&' } else { '?' }
        );
        let unreadable = |words: String| Unasked::Unreadable(words);
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(limit.min(WITHIN)))
            .http_status_as_error(false)
            .build()
            .into();
        let mut response = agent
            .get(&asked)
            .header("Authorization", format!("bearer {bearer}"))
            .call()
            .map_err(|e| unreadable(e.to_string()))?;
        let status = response.status();
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|e| unreadable(e.to_string()))?;
        if !status.is_success() {
            return Err(unreadable(format!("it answered {status}")));
        }
        serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v.get("value")?.as_str().map(str::to_string))
            .ok_or_else(|| unreadable("it answered no token".into()))
    }

    /// The job's ID token for Sigstore, asked now of its token URL; absent
    /// naming `identity` where the job gives no means to ask one, and
    /// unreadable naming the token endpoint where it cannot be reached or
    /// answers no token.
    fn token(&self, identity: &SignerId) -> SeamResult<IdentityToken> {
        let source = Workflow::source();
        let unreadable =
            |words: String| SeamError::unreadable(&source, "the job's token endpoint", Some(words));
        let value = self
            .identity_token(AUDIENCE)
            .map_err(|unasked| match unasked {
                Unasked::NotSet(_) => {
                    SeamError::absent(&source, format!("identity {identity}: {unasked}"))
                }
                Unasked::Unreadable(words) => unreadable(words),
            })?;
        IdentityToken::from_jwt(&value).map_err(|e| unreadable(e.to_string()))
    }
}

/// Why the job's ID token was not had: the job gives no means to ask one,
/// since the setting named is not set; or its token endpoint cannot be
/// reached or answered no token, in these words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unasked {
    NotSet(&'static str),
    Unreadable(String),
}

impl fmt::Display for Unasked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unasked::NotSet(name) => write!(
                f,
                "the job gives no ID token, since {name} is not set, as outside GitHub Actions \
                 or in a job without the id-token: write permission"
            ),
            Unasked::Unreadable(words) => f.write_str(words),
        }
    }
}

/// A signer bound to a CI job's workflow identity, signing as the name
/// the host's `[signing]` gives it, or bound to none on a host that only
/// verifies; the instance it signs through and verifies under; and how it
/// asks the job's ID token, and the policy it tries a signature again
/// under.
#[derive(Clone, Debug)]
pub struct Workflow {
    signing: Option<SignerId>,
    instance: Instance,
    job: Job,
    retry: Retry,
}

impl Workflow {
    /// The profile signing as `signer` through `instance`, asking the ID
    /// token of the process's job. Nothing is reached until a claim is
    /// signed.
    pub fn new(signer: SignerId, instance: Instance) -> Workflow {
        Workflow {
            signing: Some(signer),
            instance,
            job: Job::process(),
            retry: Retry::default(),
        }
    }

    /// The profile on a host that signs nothing as a workflow identity: it
    /// verifies under `instance` as a profile bound to sign does, and
    /// answers every sign absent, reaching nothing.
    pub fn verifying(instance: Instance) -> Workflow {
        Workflow {
            signing: None,
            instance,
            job: Job::process(),
            retry: Retry::default(),
        }
    }

    /// The same profile, asking the job's ID token by `job`.
    pub fn asking(self, job: Job) -> Workflow {
        Workflow { job, ..self }
    }

    /// The same profile, trying a signature again under `retry` in place
    /// of the family's policy.
    pub fn retrying(self, retry: Retry) -> Workflow {
        Workflow { retry, ..self }
    }

    /// The name this profile signs as, `None` where it only verifies.
    pub fn signer(&self) -> Option<&SignerId> {
        self.signing.as_ref()
    }

    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        half::Workflow::source()
    }
}

impl Workflow {
    /// Absent where `identity` is not the one that this host signs as.
    fn at_hand(&self, identity: &SignerId) -> SeamResult<()> {
        let source = Workflow::source();
        let Some(bound) = &self.signing else {
            return Err(SeamError::absent(
                &source,
                format!(
                    "identity {identity}: no identity is at hand, since this host binds no \
                     workflow identity"
                ),
            ));
        };
        if identity != bound {
            return Err(SeamError::absent(&source, format!("identity {identity}")));
        }
        Ok(())
    }

    /// `payload`, an in-toto statement of any party's, signed as `identity` by
    /// the job this runs in. Timber signs its own claims alone, by
    /// [`Signer::sign`]; a test that stands in for a merge queue signs its
    /// statement by this.
    pub fn sign_statement(&self, payload: Vec<u8>, identity: &SignerId) -> SeamResult<Envelope> {
        self.at_hand(identity)?;
        let source = Workflow::source();
        let services = self.instance.services().map_err(|words| {
            SeamError::unreadable(
                &source,
                format!(
                    "the signing configuration of {}",
                    self.instance.root.named()
                ),
                Some(words),
            )
        })?;
        let token = self.job.token(identity)?;
        let unreadable =
            |what: String, said: String| SeamError::unreadable(&source, what, Some(said));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| unreadable("a runtime to sign on".into(), e.to_string()))?;
        let http = sigstore_sign::reqwest::Client::builder()
            .connect_timeout(WITHIN)
            .timeout(ANSWERED_WITHIN)
            .build()
            .map_err(|e| unreadable("a client to reach the instance".into(), e.to_string()))?;
        let context = SigningContext::new(services.clone()).with_http_client(http);
        let signed = || async {
            context
                .signer(token.clone())
                .sign_raw_statement(&payload)
                .await
        };
        let bundle = runtime
            .block_on(signed.retry(self.retry.0).when(tried_again))
            .map_err(|e| {
                let what = match &e {
                    sigstore_sign::Error::Fulcio(_) => {
                        format!("the certificate authority at {}", services.fulcio_url())
                    }
                    sigstore_sign::Error::Rekor(_) => format!(
                        "the log at {}",
                        services.rekor_url().unwrap_or("no address")
                    ),
                    sigstore_sign::Error::Tsa(_) => format!(
                        "the timestamp authority at {}",
                        services.tsa_url().unwrap_or("no address")
                    ),
                    _ => format!("a signature through {}", self.instance.root.named()),
                };
                unreadable(what, words(&e))
            })?;
        let SignatureContent::DsseEnvelope(signed) = &bundle.content else {
            return Err(unreadable(
                format!("a signature through {}", self.instance.root.named()),
                "the instance answered no DSSE envelope".into(),
            ));
        };
        let material =
            serde_json::to_value(Material::new(bundle.verification_material)).map_err(|e| {
                unreadable(
                    format!("a signature through {}", self.instance.root.named()),
                    e.to_string(),
                )
            })?;
        Ok(Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: identity.clone(),
                keyid: String::new(),
                sig: signed.signature.sig.as_bytes().to_vec(),
                material: Some(material),
            },
        ))
    }
}

impl Signer for Workflow {
    /// `claim` signed as the bound name in the job's run: the job's ID
    /// token asked now, a key made for this signature alone, a
    /// certificate for the token's identity from the bound instance's
    /// certificate authority, the envelope's pre-authentication encoding
    /// signed and the signature logged in the instance's log, the
    /// certificate and the log's entry carried in the signature's material
    /// (79, 11, C.9). Absent for any other identity and for every identity
    /// where none is bound, and absent naming the identity where the job
    /// gives no ID token, each reaching nothing; unreadable naming the
    /// service, with its words, where the token endpoint, the certificate
    /// authority or the log cannot be reached or fails (58, 59). A
    /// signature that [`tried_again`] takes is made again, with the one ID
    /// token, under the profile's [`Retry`], and the last try's failure is
    /// the answer.
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        self.at_hand(identity)?;
        claim.signable(&Workflow::source())?;
        self.sign_statement(claim.payload(), identity)
    }

    /// The first of `signers`, in order, listed by a workflow identity
    /// whose signature the envelope holds, told by timber-verify's half
    /// under the bound instance's trusted root, reaching nothing
    /// (a-bundle-is-verified-under-a-given-root-with-no-service).
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made> {
        half::Workflow::under(self.instance.root.clone()).verify(attestation, signers, signed_as)
    }

    /// The workflow whose good signature the envelope holds, by
    /// timber-verify's half, reaching no service.
    fn listing_of(&self, attestation: &Envelope, signed_as: SignedAs) -> Option<String> {
        half::Workflow::under(self.instance.root.clone()).listing_of(attestation, signed_as)
    }

    /// Whether `listing` is a workflow identity's, as timber-verify's half
    /// reads it, reaching no service
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
    fn reads(&self, listing: &NamedSigner) -> bool {
        means_workflow(&listing.verified_by)
    }

    /// A workflow identity signs with a key its certificate binds for one
    /// run, and no note.
    fn key_kind(&self) -> String {
        "a workflow identity's key".into()
    }
}

#[cfg(test)]
mod tests;
