//! The signer seam over a key in AWS KMS that the host uses through its
//! own role and can never export
//! (the-key-service-signer-takes-a-p-256-key-by-its-arn): an asymmetric
//! `ECC_NIST_P256` signing key named by its key ARN, which is the
//! signer's name. A claim is signed by KMS over the digest of the
//! envelope's DSSE pre-authentication encoding, and told apart by the
//! key's public half, read from KMS at each verify; a disabled key's
//! signatures are told as expired
//! (a-lapsed-signers-signature-is-made-and-expired). Bound for status,
//! it reaches no service, and a claim only the key's public half could
//! tell is unreadable naming the key until the policy carries that half
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). A
//! listing of a machine's key carries its half, the line the trust
//! domain's ledger holds, and its signature is found by it. A profile that
//! reaches KMS then asks where the key was made, as it does for every key,
//! so a key that was ever outside KMS counts for nothing
//! (a-key-service-signer-signs-only-with-a-key-that-never-left-it).
//!
//! What verify reads before it reaches KMS, and its answer where it
//! reaches no service, are timber-verify's half, which the page runs too.
//!
//! The profile is the key's ARN and how it reaches KMS, and nothing
//! else: the host's credentials are found as the AWS tools find them at
//! each call and dropped before it answers, so no credential is kept
//! (timber-keeps-no-credential).

use aws_sdk_kms::primitives::Blob;
use aws_sdk_kms::types::{
    KeyMetadata, KeySpec, KeyState, KeyUsageType, MessageType, OriginType, SigningAlgorithmSpec,
};
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::VerifyingKey;
use p256::pkcs8::DecodePublicKey;
use sha2::{Digest as _, Sha256};
use timber_seams::domain::KeyLine;
use timber_seams::{
    Claim, Envelope, Made, NamedSigner, SeamError, SeamResult, Signature, SignedAs, Signer,
    SignerId, Source, Why, IN_TOTO,
};
use timber_verify::profiles::signer::kms::{self as half, Listed};

use super::host_key::pae;
use reach::{Failure, Session};

mod reach;
#[cfg(test)]
pub(crate) mod tests;

pub use half::{KeyArn, NotKeyArn};
pub use reach::{https, Reach};

/// The codes KMS answers a sign with when the host may not sign with the
/// key now: the role may not use it, no key has the ARN, or the key is
/// disabled or pending deletion. A sign answers each as no identity at
/// hand.
const STANDING: [&str; 4] = [
    "AccessDeniedException",
    "NotFoundException",
    "DisabledException",
    "KMSInvalidStateException",
];

/// The code KMS answers with where no key has the ARN: a key deleted.
const GONE: &str = "NotFoundException";

/// A signer bound to a KMS key, signing as its ARN, or bound to no key on
/// a host that only verifies; and how it reaches KMS.
#[derive(Clone, Debug)]
pub struct Kms {
    signing: Option<KeyArn>,
    reach: Reach,
}

impl Kms {
    /// The signer `key`, signing as its ARN through the host's own AWS
    /// chain. Nothing is reached until a claim is signed.
    pub fn new(key: KeyArn) -> Kms {
        Kms {
            signing: Some(key),
            reach: Reach::Host,
        }
    }

    /// The profile on a host that binds no KMS key: it verifies as a
    /// profile with a key does, by the keys the policy lists, and answers
    /// every sign absent, reaching nothing.
    pub fn verifying() -> Kms {
        Kms {
            signing: None,
            reach: Reach::Host,
        }
    }

    /// The same profile, reaching KMS by `reach`.
    pub fn reaching(self, reach: Reach) -> Kms {
        Kms { reach, ..self }
    }

    /// The key this profile signs with, `None` where it only verifies.
    pub fn key(&self) -> Option<&KeyArn> {
        self.signing.as_ref()
    }

    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        half::Kms::source()
    }
}

impl Failure {
    /// The SDK's or KMS's words, whichever failed.
    fn words(self) -> String {
        match self {
            Failure::NoCredentials(words)
            | Failure::Kms { words, .. }
            | Failure::Unreached(words) => words,
            Failure::NoService => half::NO_SERVICE.into(),
        }
    }
}

/// Why the key `key` is not one this profile signs with, from what
/// DescribeKey answers of it: a usage but signing, a spec but P-256, or
/// key material that was ever outside KMS
/// (the-key-service-signer-takes-a-p-256-key-by-its-arn).
fn unfit(key: &KeyArn, metadata: &KeyMetadata) -> Option<String> {
    let named = |value: Option<&str>| value.unwrap_or("none").to_string();
    if metadata.key_usage() != Some(&KeyUsageType::SignVerify) {
        return Some(format!(
            "the key {key} has the key usage {}; a KMS key signs claims with the usage \
             SIGN_VERIFY",
            named(metadata.key_usage().map(KeyUsageType::as_str))
        ));
    }
    if metadata.key_spec() != Some(&KeySpec::EccNistP256) {
        return Some(format!(
            "the key {key} has the key spec {}; a KMS key signs claims with the spec \
             ECC_NIST_P256",
            named(metadata.key_spec().map(KeySpec::as_str))
        ));
    }
    match metadata.origin() {
        Some(OriginType::AwsKms | OriginType::AwsCloudhsm) => None,
        Some(OriginType::External) => Some(format!(
            "the key {key} has the origin EXTERNAL: its key material was imported from outside \
             KMS, and so was outside it once; a KMS key signs claims with key material KMS made, \
             the origin AWS_KMS or AWS_CLOUDHSM"
        )),
        other => Some(format!(
            "the key {key} has the origin {}: its key material is held outside KMS; a KMS key \
             signs claims with key material KMS made, the origin AWS_KMS or AWS_CLOUDHSM",
            named(other.map(OriginType::as_str))
        )),
    }
}

/// Why a read of a KMS key's public half answered none: the key is no
/// P-256 signing key, in words naming it, or KMS answered no key.
enum Unread {
    Unfit(String),
    Failed(Failure),
}

/// The public half of `key`, as GetPublicKey answers it in `session`:
/// unfit, naming the key, where its usage is not SIGN_VERIFY or its spec
/// not ECC_NIST_P256 (the-key-service-signer-takes-a-p-256-key-by-its-arn),
/// and failed where KMS answers no key or one that is no P-256 key.
fn public_half(session: &Session, key: &KeyArn) -> Result<VerifyingKey, Unread> {
    let client = session.client(key.region());
    let public = session
        .run(client.get_public_key().key_id(key.as_str()).send())
        .map_err(|e| Unread::Failed(Failure::of(e)))?;
    if public.key_usage() != Some(&KeyUsageType::SignVerify) {
        return Err(Unread::Unfit(format!(
            "the key {key} has the key usage {}; a KMS key signs with the usage SIGN_VERIFY",
            public.key_usage().map_or("none", KeyUsageType::as_str)
        )));
    }
    if public.key_spec() != Some(&KeySpec::EccNistP256) {
        return Err(Unread::Unfit(format!(
            "the key {key} has the key spec {}; a KMS key signs with the spec ECC_NIST_P256",
            public.key_spec().map_or("none", KeySpec::as_str)
        )));
    }
    let der = public
        .public_key()
        .ok_or_else(|| Unread::Failed(Failure::Unreached("KMS answered no public key".into())))?;
    VerifyingKey::from_public_key_der(der.as_ref())
        .map_err(|e| Unread::Failed(Failure::Unreached(e.to_string())))
}

/// The signer `named`, whose key `key` made a signature, as KMS describes
/// the key now: expired where the key is disabled. Unreadable, naming the
/// key and its origin, where its material was imported or is held in an
/// external key store: it was outside the service, so its signature is
/// never the signer's
/// (a-key-service-signer-signs-only-with-a-key-that-never-left-it). Origin
/// and state are read from one answer. Where the listing carries the key's
/// public half, a key pending deletion or gone is expired too, and the
/// half stands for a key that is gone, whose origin no one can read
/// (verify-reads-a-key-service-signers-public-half-from-the-policy).
fn told(session: &Session, named: &NamedSigner, key: &KeyArn) -> SeamResult<Made> {
    let unreadable = |words: String| half::unreadable(named, key, words);
    let made = |expired| Made {
        signer: named.id.clone(),
        expired,
        ran: None,
        member: None,
    };
    let carried = half::carried(named).is_some();
    let client = session.client(key.region());
    let described = match session.run(client.describe_key().key_id(key.as_str()).send()) {
        Ok(described) => described,
        Err(error) => {
            return match Failure::of(error) {
                Failure::Kms { code, .. } if carried && code == GONE => Ok(made(true)),
                failure => Err(unreadable(failure.words())),
            }
        }
    };
    let metadata = described.key_metadata();
    match metadata.and_then(KeyMetadata::origin) {
        Some(OriginType::AwsKms | OriginType::AwsCloudhsm) => {}
        origin => {
            return Err(unreadable(format!(
                "KMS gives the key the origin {}: its key material left KMS, and a KMS key's \
                 signatures are told only with key material KMS made, the origin AWS_KMS or \
                 AWS_CLOUDHSM",
                origin.map_or("none", OriginType::as_str)
            )))
        }
    }
    match metadata.and_then(KeyMetadata::key_state) {
        Some(KeyState::Enabled) => Ok(made(false)),
        Some(KeyState::Disabled) => Ok(made(true)),
        Some(KeyState::PendingDeletion) if carried => Ok(made(true)),
        Some(state) => Err(unreadable(format!(
            "KMS gives the key's state as {}, neither enabled nor disabled",
            state.as_str()
        ))),
        None => Err(unreadable("KMS described the key with no state".into())),
    }
}

impl Kms {
    /// The public half of the key `key`, which a ledger is to hold for a
    /// machine, as one OpenSSH line, `ecdsa-sha2-nistp256` and its point,
    /// read from KMS by this profile's reach, the host's credentials found
    /// at the call and dropped before it answers
    /// (timber-keeps-no-credential): refused naming the key and its spec,
    /// usage or origin where it is no ECC_NIST_P256 key for SIGN_VERIFY
    /// whose material KMS made
    /// (a-key-service-signer-signs-only-with-a-key-that-never-left-it), and
    /// unreadable naming the key, with KMS's or the SDK's words, where KMS
    /// cannot be reached or answers an error. Bound to reach no service, it
    /// is unreadable saying so, reaching nothing.
    pub fn public_key(&self, key: &KeyArn) -> SeamResult<String> {
        let source = Kms::source();
        let unreadable =
            |words: String| SeamError::unreadable(&source, format!("the key {key}"), Some(words));
        let session = self
            .reach
            .open(key.region())
            .map_err(|failure| unreadable(failure.words()))?;
        let client = session.client(key.region());
        let described = session
            .run(client.describe_key().key_id(key.as_str()).send())
            .map_err(|e| unreadable(Failure::of(e).words()))?;
        let metadata = described
            .key_metadata()
            .ok_or_else(|| unreadable("KMS described the key with no metadata".into()))?;
        if let Some(said) = unfit(key, metadata) {
            return Err(SeamError::refused(&source, Why::Said, Some(said)));
        }
        self.half_of(key)
    }

    /// The public half of `key` as one OpenSSH line, as KMS gives it now,
    /// its origin not asked: the line a revocation is looked up by.
    fn half_of(&self, key: &KeyArn) -> SeamResult<String> {
        let source = Kms::source();
        let unreadable =
            |words: String| SeamError::unreadable(&source, format!("the key {key}"), Some(words));
        let session = self
            .reach
            .open(key.region())
            .map_err(|failure| unreadable(failure.words()))?;
        let verifying = public_half(&session, key).map_err(|unread| match unread {
            Unread::Unfit(said) => SeamError::refused(&source, Why::Said, Some(said)),
            Unread::Failed(failure) => unreadable(failure.words()),
        })?;
        let point = verifying.to_encoded_point(false);
        let data =
            ssh_key::public::KeyData::Ecdsa(ssh_key::public::EcdsaPublicKey::NistP256(point));
        ssh_key::PublicKey::new(data, "")
            .to_openssh()
            .map_err(|e| unreadable(e.to_string()))
    }
}

impl Signer for Kms {
    /// `claim` signed by KMS as the bound key's ARN, through the host's
    /// role, over the SHA-256 of the envelope's pre-authentication
    /// encoding; absent for any other identity, and for every identity
    /// where no key is bound, with nothing reached
    /// (timber-signs-only-what-its-own-party-observed). A key the host
    /// may not sign with now is no identity at hand, and a key of the
    /// wrong kind is refused. Bound to reach no service, as status and
    /// prune bind it, every identity is absent in the decision's words,
    /// with nothing reached
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        let source = Kms::source();
        if matches!(self.reach, Reach::None) {
            return half::Kms.sign(claim, identity);
        }
        let Some(key) = &self.signing else {
            return Err(SeamError::absent(
                &source,
                format!(
                    "identity {identity}: no identity is at hand, since this host binds no KMS \
                     key"
                ),
            ));
        };
        if identity.as_str() != key.as_str() {
            return Err(SeamError::absent(&source, format!("identity {identity}")));
        }
        claim.signable(&source)?;
        let absent =
            |words: String| SeamError::absent(&source, format!("identity {identity}: {words}"));
        let unreadable =
            |words: String| SeamError::unreadable(&source, format!("the key {key}"), Some(words));
        let failed = |failure: Failure| match failure {
            Failure::NoCredentials(words) => absent(words),
            Failure::Kms { code, words } if STANDING.contains(&code.as_str()) => absent(words),
            other => unreadable(other.words()),
        };
        let session = self.reach.open(key.region()).map_err(failed)?;
        let client = session.client(key.region());
        let described = session
            .run(client.describe_key().key_id(key.as_str()).send())
            .map_err(|e| failed(Failure::of(e)))?;
        let metadata = described
            .key_metadata()
            .ok_or_else(|| unreadable("KMS described the key with no metadata".into()))?;
        if let Some(said) = unfit(key, metadata) {
            return Err(SeamError::refused(&source, Why::Said, Some(said)));
        }
        let payload = claim.payload();
        let digest = Sha256::digest(pae(IN_TOTO, &payload));
        let signed = session
            .run(
                client
                    .sign()
                    .key_id(key.as_str())
                    .message(Blob::new(digest.to_vec()))
                    .message_type(MessageType::Digest)
                    .signing_algorithm(SigningAlgorithmSpec::EcdsaSha256)
                    .send(),
            )
            .map_err(|e| failed(Failure::of(e)))?;
        if signed.key_id() != Some(key.as_str()) {
            return Err(unreadable(format!(
                "KMS answered the signature as made by the key {}, not by {key}",
                signed.key_id().unwrap_or("none")
            )));
        }
        let sig = signed
            .signature()
            .ok_or_else(|| unreadable("KMS answered no signature".into()))?;
        Ok(Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new(key.as_str()),
                keyid: key.to_string(),
                sig: sig.as_ref().to_vec(),
                material: None,
            },
        ))
    }

    /// The first of `signers`, in order, listed by a KMS key whose public
    /// half, read from KMS now, verifies one of the envelope's signatures
    /// over exactly its payload and payload type, whichever signature that
    /// is (timber-signs-only-what-its-own-party-observed); expired where
    /// the key is disabled now
    /// (a-lapsed-signers-signature-is-made-and-expired). The name the
    /// envelope gives a signer decides nothing
    /// (a-claim-counts-only-through-a-signer-the-policy-names). An
    /// envelope with no signature of this profile's form, or signers none
    /// of whom is listed by a KMS key, is refused reaching nothing, so the
    /// core asks the next signer bound; a key whose public half or state
    /// cannot be read is unreadable, never refused, and so is a key whose
    /// material left KMS, read from the answer that gives its state
    /// (the-key-service-signer-takes-a-p-256-key-by-its-arn). Bound to
    /// reach no service, as status binds it, the first key listed is
    /// unreadable where its public half would be read, saying status
    /// reaches no key service
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
    /// a-listed-signer-that-cannot-be-read-is-unreadable). A listing of a
    /// machine's key that carries its public half is tried by that half
    /// before any key's half is read from KMS; where it made a signature,
    /// KMS is asked for the key's origin and state alone, as for any key
    /// ([`told`]).
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made> {
        if matches!(self.reach, Reach::None) {
            return half::Kms.verify(attestation, signers, signed_as);
        }
        let listed = half::listed(attestation, signers)?;
        if let Some((named, key)) = half::by_carried(attestation, &listed)? {
            let session = self
                .reach
                .open(key.region())
                .map_err(|failure| half::unreadable(named, key, failure.words()))?;
            return told(&session, named, key);
        }
        let Listed { keys, sigs } = listed;
        let keys: Vec<_> = keys
            .into_iter()
            .filter(|(named, _)| half::carried(named).is_none())
            .collect();
        let Some((first, key)) = keys.first() else {
            return Err(half::refused(signers, half::not_made(attestation, &sigs)));
        };
        let session = self
            .reach
            .open(key.region())
            .map_err(|failure| half::unreadable(first, key, failure.words()))?;
        let signed = pae(&attestation.payload_type, &attestation.payload);
        for (named, key) in &keys {
            let unreadable = |words: String| half::unreadable(named, key, words);
            let verifying = public_half(&session, key).map_err(|unread| match unread {
                Unread::Unfit(words) => unreadable(words),
                Unread::Failed(failure) => unreadable(failure.words()),
            })?;
            if !sigs
                .iter()
                .flatten()
                .any(|sig| verifying.verify(&signed, sig).is_ok())
            {
                continue;
            }
            return told(&session, named, key);
        }
        Err(half::refused(signers, half::not_made(attestation, &sigs)))
    }

    /// Whether `listing` is a KMS key's: its verifier begins `arn:` and
    /// names `:kms:`, whether or not it parses as a key ARN, so verify
    /// answers a broken one unreadable naming its signer. The signing, the
    /// verify-only and the unreaching profile answer it alike: it reads
    /// the listing's text alone and reaches no service
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
    fn reads(&self, listing: &NamedSigner) -> bool {
        half::Kms.reads(listing)
    }

    /// As timber-verify's half answers it.
    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        half::Kms.lists_a_key(listing)
    }

    /// The half that `listing` carries, and otherwise as KMS answers it now.
    fn public_half(&self, listing: &NamedSigner) -> SeamResult<Option<KeyLine>> {
        let Ok(key) = KeyArn::parse(&listing.verified_by) else {
            return Ok(None);
        };
        match half::carried(listing) {
            Some(line) => Ok(Some(line.clone())),
            None => Ok(Some(KeyLine::new(self.half_of(&key)?))),
        }
    }

    /// A key in KMS is a P-256 key, which signs no C2SP note: a note's
    /// key and its sign are refused naming it, and no key service is
    /// reached (each-store-writes-its-signed-head-into-the-ledger).
    fn key_kind(&self) -> String {
        "ecdsa-sha2-nistp256".into()
    }
}
