//! The verify half of the key service signer: a key in AWS KMS named by
//! its key ARN, which is the signer's name
//! (the-key-service-signer-takes-a-p-256-key-by-its-arn), the reading of
//! a listing as a key ARN, of an envelope's signatures as ECDSA P-256,
//! and the answer of a profile that reaches no service. A key's public
//! half is read from KMS until the policy carries it, so this half, which
//! reaches nothing, answers a signature that a listed key could tell
//! unreadable, naming the key
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). The
//! binary's key service profile signs and reaches KMS, and calls this half
//! for what it reads before it reaches and where it reaches no service.

use timber_seams::{
    Claim, Envelope, Made, NamedSigner, Seam, SeamError, SeamResult, Signature, SignedAs, Signer,
    SignerId, Source, Why,
};

mod arn;
#[cfg(test)]
mod tests;

pub use arn::{means_kms, KeyArn, NotKeyArn};

/// Why a profile that reaches no service tells no key service signer's
/// signature, in the words every such answer gives.
pub const NO_SERVICE: &str = "status reaches no key service, and a key-service signer's public \
                              half is read from the service until the policy carries it";

/// The key service profile bound to reach no service: it reads a listing
/// and an envelope, and tells no signature, since a key's public half is
/// read from the service.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kms;

impl Kms {
    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        Source::new(Seam::Signer, "KMS key")
    }
}

/// What verify reads of an envelope and the signers checked before it
/// reaches the key service: each signer listed by a KMS key, in order, and
/// each of the envelope's signatures read as ECDSA P-256, or the words why
/// it is none.
pub struct Listed<'a> {
    pub keys: Vec<(&'a NamedSigner, KeyArn)>,
    pub sigs: Vec<Result<p256::ecdsa::Signature, String>>,
}

/// What verify reads before it reaches the key service: unreadable naming
/// the signer whose listing means a KMS key and is no key ARN; refused,
/// naming the signers checked, where none of them is listed by a KMS key
/// or no signature is of this profile's form, so the core asks the next
/// signer bound (a-listed-signer-that-cannot-be-read-is-unreadable).
pub fn listed<'a>(attestation: &Envelope, signers: &'a [NamedSigner]) -> SeamResult<Listed<'a>> {
    let mut keys = Vec::new();
    for named in signers {
        match KeyArn::parse(&named.verified_by) {
            Ok(key) => keys.push((named, key)),
            Err(NotKeyArn::Broken(words)) => {
                return Err(SeamError::unreadable(
                    &Kms::source(),
                    format!("the key the policy lists for the signer {}", named.id),
                    Some(words),
                ))
            }
            Err(NotKeyArn::Other(_)) => {}
        }
    }
    let sigs: Vec<_> = attestation.signatures.iter().map(read_sig).collect();
    if keys.is_empty() {
        return Err(refused(
            signers,
            "no signer checked is listed by a KMS key".into(),
        ));
    }
    if !sigs.iter().any(Result::is_ok) {
        return Err(refused(signers, not_made(attestation, &sigs)));
    }
    Ok(Listed { keys, sigs })
}

/// The key `key` that the policy lists for `named`, unreadable in `words`.
pub fn unreadable(named: &NamedSigner, key: &KeyArn, words: String) -> SeamError {
    SeamError::unreadable(
        &Kms::source(),
        format!("the key {key} the policy lists for the signer {}", named.id),
        Some(words),
    )
}

/// Refused naming the signers checked, in `said`.
pub fn refused(signers: &[NamedSigner], said: String) -> SeamError {
    SeamError::refused(
        &Kms::source(),
        Why::NoNamedSigner {
            checked: signers.iter().map(|n| n.id.clone()).collect(),
        },
        Some(said),
    )
}

impl Signer for Kms {
    /// Absent for every identity in the decision's words, with nothing
    /// reached (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    fn sign(&self, _claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        Err(SeamError::absent(
            &Kms::source(),
            format!(
                "identity {identity}: no identity is at hand, since status reaches no key service"
            ),
        ))
    }

    /// What [`listed`] reads, and then the first key listed unreadable,
    /// saying that this profile reaches no key service, where its public
    /// half would be read (a-listed-signer-that-cannot-be-read-is-unreadable).
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        _signed_as: SignedAs,
    ) -> SeamResult<Made> {
        let Listed { keys, .. } = listed(attestation, signers)?;
        let (first, key) = &keys[0];
        Err(unreadable(first, key, NO_SERVICE.into()))
    }

    /// Whether `listing` is a KMS key's: its verifier begins `arn:` and
    /// names `:kms:`, whether or not it parses as a key ARN, so verify
    /// answers a broken one unreadable naming its signer. It reads the
    /// listing's text alone and reaches no service
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
    fn reads(&self, listing: &NamedSigner) -> bool {
        means_kms(&listing.verified_by)
    }

    /// Each listing of this form names a key, but one under a root, which
    /// is a member's (`a-channels-policy-says-which-executors-it-trusts`).
    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        listing.root.is_none() && self.reads(listing)
    }
}

/// One of an envelope's signatures, read as a DER-encoded ECDSA P-256
/// signature with its S made low, as `p256` verifies only those and KMS
/// does not promise one; or the words saying why it is none.
fn read_sig(held: &Signature) -> Result<p256::ecdsa::Signature, String> {
    let sig = p256::ecdsa::Signature::from_der(&held.sig).map_err(|_| {
        format!(
            "the signature the envelope names as made by {} is not a DER-encoded ECDSA \
             signature",
            held.signer
        )
    })?;
    Ok(sig.normalize_s().unwrap_or(sig))
}

/// The words of a refusal no listed key made: each signature's key id
/// and signer as the envelope gives them, so whoever reads the refusal
/// can tell whose claim it says it was
/// (a-claim-counts-only-through-a-signer-the-policy-names).
pub fn not_made(attestation: &Envelope, sigs: &[Result<p256::ecdsa::Signature, String>]) -> String {
    let said: Vec<String> = attestation
        .signatures
        .iter()
        .zip(sigs)
        .map(|(held, sig)| match sig {
            Ok(_) => format!(
                "the envelope names the signature as made by {} with the key {}; no key \
                 listed for a signer checked made it",
                held.signer,
                if held.keyid.is_empty() {
                    "it does not name"
                } else {
                    held.keyid.as_str()
                }
            ),
            Err(said) => said.clone(),
        })
        .collect();
    if said.is_empty() {
        "the envelope holds no signature".into()
    } else {
        said.join("; ")
    }
}
