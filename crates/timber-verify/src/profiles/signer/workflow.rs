//! The verify half of the workflow identity signer (C.9): a claim signed
//! with a short-lived certificate that a Sigstore instance's certificate
//! authority issued for a CI job's ID token, logged in the instance's
//! transparency log, told apart offline under a trusted root timber is
//! given by the identity its certificate names, naming the run it was made
//! in. A workflow of a private repository signs by GitHub's own instance,
//! which keeps no log: a timestamp stands in the entry's place. The signature
//! carries its certificate and the log's entry or the timestamp in its
//! material, with the media type that names their form, as Sigstore's bundle
//! writes both ([`Material`]), and verify rebuilds the bundle from the
//! envelope and that material and tells it under the root, reaching no
//! service
//! (a-bundle-is-verified-under-a-given-root-with-no-service). A verdict
//! from a pool, a sluice run record that the pool's workflow signed, is in
//! the same form and is told in the same way
//! (timber-signs-in-a-ci-job-by-its-workflow-identity,
//! a-carried-act-counts-only-by-its-makers-own-signature). The binary's
//! workflow identity profile signs, with the signing configuration that
//! stays beside it, and calls this half for `verify` and `reads`.

use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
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

/// A Sigstore instance's trusted root, which a signature is told under,
/// and the words that name the instance in an answer (C.9, 118).
#[derive(Clone)]
pub struct Root {
    trusted: Arc<TrustedRoot>,
    named: String,
    /// The root of an instance that keeps no log, which tells a signature
    /// with no log entry.
    unlogged: Option<Arc<TrustedRoot>>,
}

impl fmt::Debug for Root {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.named)
    }
}

impl Root {
    /// Sigstore's public-good instance's trusted root, and beside it that of
    /// GitHub's own instance, by which a workflow of a private repository
    /// signs, as the pinned Sigstore crates carry both; no file is read and
    /// nothing is reached.
    pub fn public_good() -> Root {
        let carried = |instance: SigstoreInstance| {
            instance
                .embedded_trusted_root()
                .expect("the pinned crates carry the trusted root")
        };
        Root::new(
            carried(SigstoreInstance::PublicGood),
            "Sigstore's public-good instance",
        )
        .beside_unlogged(carried(SigstoreInstance::GitHub))
    }

    /// The trusted root `trusted` of the instance that `named` names.
    pub fn new(trusted: TrustedRoot, named: impl Into<String>) -> Root {
        Root {
            trusted: Arc::new(trusted),
            named: named.into(),
            unlogged: None,
        }
    }

    /// The same root, with `unlogged`, an instance's that keeps no log, for a
    /// signature with no log entry.
    pub fn beside_unlogged(self, unlogged: TrustedRoot) -> Root {
        Root {
            unlogged: Some(Arc::new(unlogged)),
            ..self
        }
    }

    /// The root that tells `bundle`, and what it asks of it beside
    /// `identity`. An entry in a log that the root names is asked for, and a
    /// certificate log's timestamp, but where the root names no log of either
    /// kind: its instance keeps none, and the verifier then takes the time
    /// from a timestamp authority that the root names, and no signature
    /// without one (Sigstore's client specification).
    fn telling(&self, bundle: &Bundle, identity: &str) -> (&TrustedRoot, VerificationPolicy) {
        let logged = !bundle.verification_material.tlog_entries.is_empty();
        let root = match &self.unlogged {
            Some(unlogged) if !logged => unlogged,
            _ => &self.trusted,
        };
        let policy = VerificationPolicy::new(identity, ISSUER);
        let keeps_none = root.tlogs.is_empty() && root.ctlogs.is_empty();
        match keeps_none && !logged {
            true => (root, policy.skip_tlog_unsafe().skip_sct()),
            false => (root, policy),
        }
    }

    /// The words that name the instance in an answer.
    pub fn named(&self) -> &str {
        &self.named
    }
}

/// What a workflow's signature carries under `material`: the two members of a
/// Sigstore bundle beside the envelope, as the bundle writes them. With the
/// envelope as `dsseEnvelope` beside them they are that bundle again.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Material {
    media_type: String,
    verification_material: VerificationMaterial,
}

impl Material {
    /// `held` in the one form that timber writes and reads, v0.3.
    pub fn new(held: VerificationMaterial) -> Material {
        Material {
            media_type: MediaType::Bundle0_3.as_str().into(),
            verification_material: held,
        }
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
    /// under a log key the root names and describes this signature, or, for
    /// an instance that keeps no log, a timestamp authority the root names
    /// signed the time ([`Root::telling`]); and it
    /// verifies over the envelope's payload and type (142, 143). The name
    /// the envelope gives its signer decides nothing (core.7). It is never
    /// told expired, and it names the run the certificate names: its
    /// branch, where its source ref is `refs/heads/<branch>`, and its
    /// revision (13, 81). Nothing is reached. Each listing of this form
    /// is parsed before the envelope is read, so one that does not parse
    /// is unreadable naming its signer whatever the envelope carries
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`). Then
    /// refused, reaching nothing, for an envelope with no signature
    /// carrying a certificate, as a key's, and naming the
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
                "the envelope holds no signature carrying a certificate".into(),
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
                let (root, policy) = self.root.telling(&bundle, identity.as_str());
                let verifier = Verifier::new(root).map_err(|e| {
                    SeamError::unreadable(
                        &source,
                        format!("the trusted root of {}", self.root.named),
                        Some(e.to_string()),
                    )
                })?;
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
            machines: None,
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
/// subject's.
fn subject(payload: &[u8]) -> Option<ArtifactDigest> {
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
fn rebuilt(attestation: &Envelope, held: &Signature) -> Result<Bundle, String> {
    let none = |said: String| {
        format!(
            "the signature the envelope names as made by {} carries no Sigstore verification \
             material: {said}",
            held.signer
        )
    };
    let material: Material = serde_json::from_value(held.material.clone().unwrap_or_default())
        .map_err(|e| none(e.to_string()))?;
    let form = MediaType::Bundle0_3.as_str();
    if material.media_type != form {
        return Err(none(format!(
            "its form is {}, and this timber reads {form}",
            material.media_type
        )));
    }
    Ok(Bundle::new(
        MediaType::Bundle0_3,
        material.verification_material,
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

/// The identity that the certificate of `attestation`'s one signature
/// names, none where it carries none: what the envelope says of its
/// maker, which nothing has verified, and so a name to tell it by and
/// never an answer.
pub fn named_identity(attestation: &Envelope) -> Option<String> {
    certified(&rebuilt(attestation, attestation.sole()?).ok()?)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The root that a host is given holds GitHub's own instance beside the
    /// public one, and only a signature with no log entry is told by it.
    #[test]
    fn the_public_root_holds_githubs_own_instance_beside_it() {
        let root = Root::public_good();
        let github = root.unlogged.unwrap();
        assert!(github.tlogs.is_empty() && github.ctlogs.is_empty());
        assert!(!github.timestamp_authorities.is_empty());
        for authority in &github.certificate_authorities {
            assert_eq!(authority.uri, "fulcio.githubapp.com");
        }
        assert!(!root.trusted.tlogs.is_empty());
    }
}
