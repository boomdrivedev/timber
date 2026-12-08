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
//! bundle writes its verification material, and verify rebuilds the bundle
//! from the envelope and that material and tells it under the bound
//! trusted root, reaching no service
//! (a-bundle-is-verified-under-a-given-root-with-no-service).

mod listing;

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sigstore_sign::oidc::IdentityToken;
use sigstore_sign::{SigningContext, SigningServices};
use sigstore_trust_root::{SigningConfig, SigstoreInstance, TrustedRoot};
use sigstore_types::{
    Artifact, ArtifactDigest, Bundle, DsseEnvelope, DsseSignature, HashAlgorithm, KeyId, MediaType,
    PayloadBytes, SignatureBytes, SignatureContent, VerificationMaterial,
};
use sigstore_verify::{VerificationPolicy, VerificationResult, Verifier};
use timber_seams::{
    Branch, Claim, Envelope, Made, NamedSigner, Ran, Revision, Seam, SeamError, SeamResult,
    Signature, Signer, SignerId, Source, Why, IN_TOTO,
};

pub use listing::{listed, means_workflow, WorkflowIdentity, ISSUER};

/// The setting a GitHub Actions job gives the URL it hands its ID token
/// at, set only in a job that holds the `id-token: write` permission.
pub const TOKEN_URL: &str = "ACTIONS_ID_TOKEN_REQUEST_URL";

/// The setting a GitHub Actions job gives the bearer its token URL asks.
pub const TOKEN_BEARER: &str = "ACTIONS_ID_TOKEN_REQUEST_TOKEN";

/// The audience the job's ID token is asked for, Sigstore's.
const AUDIENCE: &str = "sigstore";

/// How long one request to a service is waited on before the service is
/// told as one that cannot be reached.
const WITHIN: Duration = Duration::from_secs(5);

/// A Sigstore instance: the trusted root a signature is told under, and
/// the signing configuration that names its certificate authority and its
/// log (C.9, 118).
#[derive(Clone)]
pub struct Instance {
    root: Arc<TrustedRoot>,
    signing: Arc<SigningConfig>,
    named: String,
}

impl fmt::Debug for Instance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.named)
    }
}

impl Instance {
    /// Sigstore's public-good instance, its trusted root and signing
    /// configuration as the pinned Sigstore crates carry them; no file is
    /// read and nothing is reached.
    pub fn public_good() -> Instance {
        let instance = SigstoreInstance::PublicGood;
        Instance {
            root: Arc::new(
                instance
                    .embedded_trusted_root()
                    .expect("the pinned crates carry the public-good trusted root"),
            ),
            signing: Arc::new(
                instance
                    .embedded_signing_config()
                    .expect("the pinned crates carry the public-good signing configuration"),
            ),
            named: "Sigstore's public-good instance".into(),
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
            root: Arc::new(trusted),
            signing: Arc::new(config),
            named: format!(
                "the Sigstore instance whose trusted root is {}",
                root.display()
            ),
        })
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

    /// The job's ID token for Sigstore, asked now of its token URL; absent
    /// naming `identity` where the job gives no means to ask one, and
    /// unreadable naming the token endpoint where it cannot be reached or
    /// answers no token.
    fn token(&self, identity: &SignerId) -> SeamResult<IdentityToken> {
        let source = Workflow::source();
        let setting = |name: &str| (self.setting)(name).filter(|v| !v.is_empty());
        let given = |name: &str| {
            setting(name).ok_or_else(|| {
                SeamError::absent(
                    &source,
                    format!(
                        "identity {identity}: the job gives no ID token, since {name} is not \
                         set, as outside GitHub Actions or in a job without the id-token: \
                         write permission"
                    ),
                )
            })
        };
        let url = given(TOKEN_URL)?;
        let bearer = given(TOKEN_BEARER)?;
        let asked = format!(
            "{url}{}audience={AUDIENCE}",
            if url.contains('?') { '&' } else { '?' }
        );
        let unreadable =
            |words: String| SeamError::unreadable(&source, "the job's token endpoint", Some(words));
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(WITHIN))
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
            return Err(unreadable(format!("it answered {status}: {body}")));
        }
        let value = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v.get("value")?.as_str().map(str::to_string))
            .ok_or_else(|| unreadable("it answered no token".into()))?;
        IdentityToken::from_jwt(&value).map_err(|e| unreadable(e.to_string()))
    }
}

/// A signer bound to a CI job's workflow identity, signing as the name
/// the host's `[signing]` gives it, or bound to none on a host that only
/// verifies; the instance it signs through and verifies under; and how it
/// asks the job's ID token.
#[derive(Clone, Debug)]
pub struct Workflow {
    signing: Option<SignerId>,
    instance: Instance,
    job: Job,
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
        }
    }

    /// The same profile, asking the job's ID token by `job`.
    pub fn asking(self, job: Job) -> Workflow {
        Workflow { job, ..self }
    }

    /// The name this profile signs as, `None` where it only verifies.
    pub fn signer(&self) -> Option<&SignerId> {
        self.signing.as_ref()
    }

    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        Source::new(Seam::Signer, "workflow identity")
    }
}

/// `error`'s words and every source's after it, so a failed connection's
/// own words are carried.
pub(crate) fn words(error: &(dyn std::error::Error + 'static)) -> String {
    let mut said = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        let more = cause.to_string();
        if !said.contains(&more) {
            said.push_str(": ");
            said.push_str(&more);
        }
        source = cause.source();
    }
    said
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
    /// authority or the log cannot be reached or fails (58, 59).
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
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
        let services = self.instance.services().map_err(|words| {
            SeamError::unreadable(
                &source,
                format!("the signing configuration of {}", self.instance.named),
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
            .timeout(WITHIN)
            .build()
            .map_err(|e| unreadable("a client to reach the instance".into(), e.to_string()))?;
        let context = SigningContext::new(services.clone()).with_http_client(http);
        let payload = claim.payload();
        let bundle = runtime
            .block_on(context.signer(token).sign_raw_statement(&payload))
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
                    _ => format!("a signature through {}", self.instance.named),
                };
                unreadable(what, words(&e))
            })?;
        let SignatureContent::DsseEnvelope(signed) = &bundle.content else {
            return Err(unreadable(
                format!("a signature through {}", self.instance.named),
                "the instance answered no DSSE envelope".into(),
            ));
        };
        let material = serde_json::to_value(&bundle.verification_material).map_err(|e| {
            unreadable(
                format!("a signature through {}", self.instance.named),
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

    /// The first of `signers`, in order, listed by a workflow identity
    /// whose signature the envelope holds: its certificate chains to a
    /// certificate authority the bound root names and names that identity,
    /// issued by GitHub Actions' token issuer; its certificate's timestamp
    /// is a certificate log's the root names; its log entry is included
    /// under a log key the root names and describes this signature; and it
    /// verifies over the envelope's payload and type (142, 143). The name
    /// the envelope gives its signer decides nothing (core.7). It is never
    /// told expired, and it names the run the certificate names: its
    /// branch, where its source ref is `refs/heads/<branch>`, and its
    /// revision (13, 81). Nothing is reached. Each listing of this form
    /// is parsed before the envelope is read, so one that does not parse
    /// is unreadable naming its signer whatever the envelope carries
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`). Then
    /// refused, reaching nothing, for an envelope with no signature
    /// carrying a certificate and a log entry, as a key's, and naming the
    /// signers checked and the identity the certificate names where none
    /// of them made it (80).
    fn verify(&self, attestation: &Envelope, signers: &[NamedSigner]) -> SeamResult<Made> {
        let source = Workflow::source();
        let refused = |said: String| {
            SeamError::refused(
                &source,
                Why::NoNamedSigner {
                    checked: signers.iter().map(|n| n.id.clone()).collect(),
                },
                Some(said),
            )
        };
        let mut identities = Vec::new();
        for named in signers {
            if let Some(identity) = listed(named)? {
                identities.push((named, identity));
            }
        }
        let carried: Vec<&Signature> = attestation
            .signatures
            .iter()
            .filter(|s| s.material.is_some())
            .collect();
        if carried.is_empty() {
            return Err(refused(
                "the envelope holds no signature carrying a certificate and a log entry".into(),
            ));
        }
        if identities.is_empty() {
            let mut said = vec!["no signer checked is listed by a workflow identity".to_string()];
            for held in &carried {
                let Some(identity) = rebuilt(attestation, held).ok().as_ref().and_then(certified)
                else {
                    continue;
                };
                let named = format!("the certificate names {identity}");
                if !said.contains(&named) {
                    said.push(named);
                }
            }
            return Err(refused(said.join("; ")));
        }
        let Some(subject) = subject(&attestation.payload) else {
            return Err(refused(
                "the envelope's payload is no in-toto statement about a SHA-256 digest".into(),
            ));
        };
        let verifier = Verifier::new(&self.instance.root).map_err(|e| {
            SeamError::unreadable(
                &source,
                format!("the trusted root of {}", self.instance.named),
                Some(e.to_string()),
            )
        })?;
        let mut said: Vec<String> = Vec::new();
        for held in &carried {
            let bundle = match rebuilt(attestation, held) {
                Ok(bundle) => bundle,
                Err(words) => {
                    said.push(words);
                    continue;
                }
            };
            if let Some(identity) = certified(&bundle) {
                let named = format!("the certificate names {identity}");
                if !said.contains(&named) {
                    said.push(named);
                }
            }
            for (named, identity) in &identities {
                let policy = VerificationPolicy::new(identity.as_str(), ISSUER);
                match verifier.verify(Artifact::Digest(subject.clone()), &bundle, &policy) {
                    Ok(result) => {
                        return Ok(Made {
                            signer: named.id.clone(),
                            expired: false,
                            ran: ran(&result),
                            member: None,
                        })
                    }
                    Err(e) => {
                        let words = format!("for {}: {}", named.id, words(&e));
                        if !said.contains(&words) {
                            said.push(words);
                        }
                    }
                }
            }
        }
        Err(refused(said.join("; ")))
    }

    /// Whether `listing` is a workflow identity's: its verifier begins
    /// `https://github.com/` and holds `/.github/workflows/`, whether or
    /// not it parses, so verify answers a broken one unreadable naming its
    /// signer. It reads the listing's text alone and reaches no service
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
    fn reads(&self, listing: &NamedSigner) -> bool {
        means_workflow(&listing.verified_by)
    }
}

/// The SHA-256 digest the in-toto statement `payload` is about, its first
/// subject's.
pub(crate) fn subject(payload: &[u8]) -> Option<ArtifactDigest> {
    let statement: serde_json::Value = serde_json::from_slice(payload).ok()?;
    let hex = statement["subject"][0]["digest"]["sha256"].as_str()?;
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    ArtifactDigest::new(HashAlgorithm::Sha2256, bytes).ok()
}

/// The v0.3 bundle `held`, one of `attestation`'s signatures, was made
/// as: the envelope's payload and type under that signature, and the
/// material it carries; or the words saying why its material is none.
pub(crate) fn rebuilt(attestation: &Envelope, held: &Signature) -> Result<Bundle, String> {
    let material: VerificationMaterial =
        serde_json::from_value(held.material.clone().unwrap_or_default()).map_err(|e| {
            format!(
                "the signature the envelope names as made by {} carries no Sigstore \
                 verification material: {e}",
                held.signer
            )
        })?;
    Ok(Bundle::new(
        MediaType::Bundle0_3,
        material,
        SignatureContent::DsseEnvelope(DsseEnvelope::new(
            attestation.payload_type.clone(),
            PayloadBytes::from(attestation.payload.clone()),
            DsseSignature::new(SignatureBytes::new(held.sig.clone()), KeyId::default()),
        )),
    ))
}

/// The identity the bundle's certificate names, where it carries one
/// that parses.
fn certified(bundle: &Bundle) -> Option<String> {
    let certificate = bundle.signing_certificate()?;
    let info = sigstore_verify::crypto::parse_certificate_info(certificate).ok()?;
    info.identity.map(|identity| identity.as_str().to_string())
}

/// The run the verified certificate names: its source ref, cut to a
/// branch where it is `refs/heads/<branch>`, and its source digest, the
/// revision; none where it names no revision (13,
/// the-core-names-no-outside-system).
fn ran(result: &VerificationResult) -> Option<Ran> {
    let claims = &result.certificate()?.ci_claims;
    let revision = claims.source_repository_digest.as_ref()?;
    Some(Ran {
        branch: claims
            .source_repository_ref
            .as_deref()
            .and_then(|r| r.strip_prefix("refs/heads/"))
            .map(Branch::new),
        revision: Revision::new(revision),
    })
}
