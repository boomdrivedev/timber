//! The verify half of the workflow identity signer (C.9): a claim signed
//! with a short-lived certificate that a Sigstore instance's certificate
//! authority issued for a CI job's ID token, logged in the instance's
//! transparency log, told apart offline under a trusted root timber is
//! given by the identity its certificate names, naming the run it was made
//! in. The signature carries its certificate and the log's entry in its
//! material, as Sigstore's bundle writes its verification material, and
//! verify rebuilds the bundle from the envelope and that material and
//! tells it under the root, reaching no service
//! (a-bundle-is-verified-under-a-given-root-with-no-service). A verdict
//! from a pool, a sluice run record that the pool's workflow signed,
//! carries instead the bundle it was found in whole under [`CARRIED`], as
//! sluice wrote it, and verify tells that bundle, every byte of it, under
//! the same root and by the same listing, where its envelope is the one
//! the signature signs (timber-signs-in-a-ci-job-by-its-workflow-identity,
//! a-carried-act-counts-only-by-its-makers-own-signature). The binary's
//! workflow identity profile signs, with the signing configuration that
//! stays beside it, and calls this half for `verify` and `reads`.

use std::fmt;
use std::sync::Arc;

use sigstore_trust_root::{SigstoreInstance, TrustedRoot};
use sigstore_types::{
    Artifact, ArtifactDigest, Bundle, DsseEnvelope, DsseSignature, HashAlgorithm, KeyId, MediaType,
    PayloadBytes, SignatureBytes, SignatureContent, VerificationMaterial,
};
use sigstore_verify::{VerificationPolicy, VerificationResult, Verifier};
use timber_seams::{
    Branch, Claim, Envelope, Made, NamedSigner, Ran, Revision, Seam, SeamError, SeamResult,
    Signature, SignedAs, Signer, SignerId, Source, Why,
};

mod listing;

pub use listing::{listed, means_workflow, WorkflowIdentity, ISSUER};

/// The key under which a signature's material carries, as text, the
/// Sigstore bundle the signature was found in, whole and as its maker
/// wrote it: a pool's run record, as timber's sluice landing reads it
/// (timber-signs-only-what-its-own-party-observed).
pub const CARRIED: &str = "bundle";

/// A Sigstore instance's trusted root, which a signature is told under,
/// and the words that name the instance in an answer (C.9, 118).
#[derive(Clone)]
pub struct Root {
    trusted: Arc<TrustedRoot>,
    named: String,
}

impl fmt::Debug for Root {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.named)
    }
}

impl Root {
    /// Sigstore's public-good instance's trusted root, as the pinned
    /// Sigstore crates carry it; no file is read and nothing is reached.
    pub fn public_good() -> Root {
        Root {
            trusted: Arc::new(
                SigstoreInstance::PublicGood
                    .embedded_trusted_root()
                    .expect("the pinned crates carry the public-good trusted root"),
            ),
            named: "Sigstore's public-good instance".into(),
        }
    }

    /// The trusted root `trusted` of the instance that `named` names.
    pub fn new(trusted: TrustedRoot, named: impl Into<String>) -> Root {
        Root {
            trusted: Arc::new(trusted),
            named: named.into(),
        }
    }

    /// The words that name the instance in an answer.
    pub fn named(&self) -> &str {
        &self.named
    }
}

/// The workflow identity profile bound to verify only, under one
/// instance's trusted root.
#[derive(Clone, Debug)]
pub struct Workflow {
    root: Root,
}

impl Workflow {
    /// The profile verifying under `root`.
    pub fn under(root: Root) -> Workflow {
        Workflow { root }
    }

    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        Source::new(Seam::Signer, "workflow identity")
    }
}

/// `error`'s words and every source's after it, so a failed connection's
/// own words are carried.
pub fn words(error: &(dyn std::error::Error + 'static)) -> String {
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
    /// Absent for every identity, reaching nothing: this half binds no
    /// workflow identity.
    fn sign(&self, _claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        Err(SeamError::absent(
            &Workflow::source(),
            format!(
                "identity {identity}: no identity is at hand, since this host binds no workflow \
                 identity"
            ),
        ))
    }

    /// The first of `signers`, in order, listed by a workflow identity
    /// whose signature the envelope holds: its certificate chains to a
    /// certificate authority the root names and names that identity,
    /// issued by GitHub Actions' token issuer; its certificate's timestamp
    /// is a certificate log's the root names; its log entry is included
    /// under a log key the root names and describes this signature; and it
    /// verifies over the envelope's payload and type (142, 143). The name
    /// the envelope gives its signer decides nothing (core.7). It is never
    /// told expired, and it names the run the certificate names: its
    /// branch, where its source ref is `refs/heads/<branch>`, and its
    /// revision (13, 81). A signature that carries its bundle whole is
    /// told by that bundle, as its maker wrote it, and refused where the
    /// bundle's envelope is not the one the signature signs ([`told`]).
    /// Nothing is reached. Each listing of this form
    /// is parsed before the envelope is read, so one that does not parse
    /// is unreadable naming its signer whatever the envelope carries
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`). Then
    /// refused, reaching nothing, for an envelope with no signature
    /// carrying a certificate and a log entry, as a key's, and naming the
    /// signers checked and the identity the certificate names where none
    /// of them made it (80).
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        _signed_as: SignedAs,
    ) -> SeamResult<Made> {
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
                let Some(identity) = told(attestation, held).ok().as_ref().and_then(certified)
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
        let verifier = Verifier::new(&self.root.trusted).map_err(|e| {
            SeamError::unreadable(
                &source,
                format!("the trusted root of {}", self.root.named),
                Some(e.to_string()),
            )
        })?;
        let mut said: Vec<String> = Vec::new();
        for held in &carried {
            let bundle = match told(attestation, held) {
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

    /// The identity of the workflow whose good signature the envelope holds,
    /// as a policy's `workflow` line lists it; none where the signature is
    /// not good, and for a run on no branch, such as a pull request's, whose
    /// workflow no policy should name.
    fn listing_of(&self, attestation: &Envelope, signed_as: SignedAs) -> Option<String> {
        let identity = named_identity(attestation)?;
        let (_, reference) = identity.split_once('@')?;
        if !means_workflow(&identity) || !reference.starts_with("refs/heads/") {
            return None;
        }
        let listed = [NamedSigner {
            id: SignerId::new("its maker"),
            verified_by: identity.clone(),
            kinds: Vec::new(),
            checks: Vec::new(),
            root: None,
            installations: None,
        }];
        let good = self.verify(attestation, &listed, signed_as).is_ok();
        good.then_some(identity)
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
/// subject's. The passkey profile reads a member's yes by it too.
pub fn subject(payload: &[u8]) -> Option<ArtifactDigest> {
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
/// The passkey profile rebuilds a member's bundle by it too.
pub fn rebuilt(attestation: &Envelope, held: &Signature) -> Result<Bundle, String> {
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

/// The bundle `held`, one of `attestation`'s signatures, is told by: the
/// bundle its material carries whole under [`CARRIED`], as its maker wrote
/// it, where that bundle's envelope is `attestation`'s payload and type
/// under `held`'s signature; else the bundle [`rebuilt`] from the envelope
/// and its verification material. Or the words saying why it is none: a
/// carried text that is no Sigstore bundle, or a bundle of another
/// envelope, which would tell a signature over other bytes than the ones
/// the verdict carries (a-carried-act-counts-only-by-its-makers-own-signature).
fn told(attestation: &Envelope, held: &Signature) -> Result<Bundle, String> {
    let Some(text) = held
        .material
        .as_ref()
        .and_then(|m| m.get(CARRIED))
        .and_then(|b| b.as_str())
    else {
        return rebuilt(attestation, held);
    };
    let whose = || format!("the bundle the signature made by {} carries", held.signer);
    let bundle =
        Bundle::from_json(text).map_err(|e| format!("{} is no Sigstore bundle: {e}", whose()))?;
    let SignatureContent::DsseEnvelope(dsse) = &bundle.content else {
        return Err(format!("{} holds no DSSE envelope", whose()));
    };
    let same = dsse.payload_type == attestation.payload_type
        && dsse.payload.as_bytes() == attestation.payload.as_slice()
        && dsse.signature.sig.as_bytes() == held.sig.as_slice();
    if !same {
        return Err(format!(
            "{} holds another envelope than the one it signs",
            whose()
        ));
    }
    Ok(bundle)
}

/// The identity the bundle's certificate names, where it carries one
/// that parses.
fn certified(bundle: &Bundle) -> Option<String> {
    let certificate = bundle.signing_certificate()?;
    let info = sigstore_verify::crypto::parse_certificate_info(certificate).ok()?;
    info.identity.map(|identity| identity.as_str().to_string())
}

/// The identity that the certificate of `attestation`'s one signature
/// names, none where it carries none: what the envelope says of its
/// maker, which nothing has verified, and so a name to tell it by and
/// never an answer.
pub fn named_identity(attestation: &Envelope) -> Option<String> {
    certified(&told(attestation, attestation.sole()?).ok()?)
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
