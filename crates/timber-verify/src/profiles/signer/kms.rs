//! The verify half of the key service signer: a key in AWS KMS named by
//! its key ARN, which is the signer's name
//! (the-key-service-signer-takes-a-p-256-key-by-its-arn), the reading of
//! a listing as a key ARN, of an envelope's signatures as ECDSA P-256,
//! and the answer of a profile that reaches no service. A listing of a
//! machine's key carries the key's public half, the line the trust
//! domain's ledger holds, and its signature is found by it on this machine,
//! before any listing whose half would be read from KMS ([`by_carried`]).
//! Where no service is reached, the key's origin and state cannot be read,
//! and the carried half stands for the key
//! (verify-reads-a-key-service-signers-public-half-from-the-policy). Any
//! other key's public half is read from KMS, so this half, which reaches
//! nothing, answers a signature that such a key could tell unreadable,
//! naming the key
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). The
//! binary's key service profile signs and reaches KMS, and calls this half
//! for what it reads before it reaches and where it reaches no service.

use p256::ecdsa::signature::Verifier;
use p256::ecdsa::VerifyingKey;
use ssh_key::public::{EcdsaPublicKey, KeyData};
use timber_seams::domain::KeyLine;
use timber_seams::{
    Claim, Envelope, Made, NamedSigner, Seam, SeamError, SeamResult, Signature, SignedAs, Signer,
    SignerId, Source, Why,
};

use super::host_key::pae;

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

/// The public half that `named`, a listing of a machine's key, carries:
/// the `ecdsa-sha2-nistp256` line the trust domain's ledger holds for a
/// KMS key; none for any other listing.
pub fn carried(named: &NamedSigner) -> Option<&KeyLine> {
    named
        .machines
        .as_ref()?
        .machine
        .as_ref()
        .map(|machine| &machine.key)
}

/// `line` read as a P-256 key, or the words why it is none.
fn p256_of(line: &KeyLine) -> Result<VerifyingKey, String> {
    let key = ssh_key::PublicKey::from_openssh(line.as_str())
        .map_err(|e| format!("the public half it carries is no OpenSSH public key: {e}"))?;
    match key.key_data() {
        KeyData::Ecdsa(EcdsaPublicKey::NistP256(point)) => {
            VerifyingKey::from_sec1_bytes(point.as_bytes())
                .map_err(|e| format!("the public half it carries is no P-256 point: {e}"))
        }
        _ => Err(format!(
            "the public half it carries is of type {}, and a KMS key's is ecdsa-sha2-nistp256, \
             a P-256 key",
            key.algorithm()
        )),
    }
}

/// The first listing of `listed` that carries its key's public half
/// ([`carried`]) whose half verifies one of the envelope's signatures
/// over its pre-authentication encoding, as a half read from KMS is
/// checked, and its key, with no service reached; none where no carried
/// half does. Whether the key's material was ever outside KMS is not asked
/// here: a profile that reaches KMS asks it before it answers the signer.
/// Unreadable naming the listing's signer and its key where the half it
/// carries is no P-256 key
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// a-listed-signer-that-cannot-be-read-is-unreadable).
pub fn by_carried<'a, 'b>(
    attestation: &Envelope,
    listed: &'b Listed<'a>,
) -> SeamResult<Option<(&'a NamedSigner, &'b KeyArn)>> {
    let signed = pae(&attestation.payload_type, &attestation.payload);
    for (named, key) in &listed.keys {
        let Some(line) = carried(named) else {
            continue;
        };
        let verifying = p256_of(line).map_err(|words| unreadable(named, key, words))?;
        if listed
            .sigs
            .iter()
            .flatten()
            .any(|sig| verifying.verify(&signed, sig).is_ok())
        {
            return Ok(Some((*named, key)));
        }
    }
    Ok(None)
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

    /// What [`listed`] reads, then the signer whose carried public half
    /// made the envelope ([`by_carried`]); and then the first key
    /// listed with no half carried unreadable, saying that this profile
    /// reaches no key service, where its public half would be read, or
    /// refused where every key listed carries its half and none made it
    /// (a-listed-signer-that-cannot-be-read-is-unreadable).
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        _signed_as: SignedAs,
    ) -> SeamResult<Made> {
        let listed = listed(attestation, signers)?;
        if let Some((named, _)) = by_carried(attestation, &listed)? {
            return Ok(Made {
                signer: named.id.clone(),
                expired: false,
                ran: None,
                member: None,
            });
        }
        match listed
            .keys
            .iter()
            .find(|(named, _)| carried(named).is_none())
        {
            Some((first, key)) => Err(unreadable(first, key, NO_SERVICE.into())),
            None => Err(refused(signers, not_made(attestation, &listed.sigs))),
        }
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

    /// The half that `listing` carries; unreadable naming the key where it
    /// carries none, since this profile reaches no key service.
    fn public_half(&self, listing: &NamedSigner) -> SeamResult<Option<KeyLine>> {
        let Ok(key) = KeyArn::parse(&listing.verified_by) else {
            return Ok(None);
        };
        match carried(listing) {
            Some(line) => Ok(Some(line.clone())),
            None => Err(unreadable(listing, &key, NO_SERVICE.into())),
        }
    }
}

/// One of an envelope's signatures, read as a DER-encoded ECDSA P-256
/// signature with its S made low, as `p256` verifies only those and KMS
/// does not promise one; or the words saying why it is none.
pub(super) fn read_sig(held: &Signature) -> Result<p256::ecdsa::Signature, String> {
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
