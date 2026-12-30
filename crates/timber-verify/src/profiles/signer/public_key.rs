//! The verify half of a signer whose P-256 key the reader of a proof holds in
//! a file of their own: a key that a key service signs with, told with no
//! service asked (what-a-proofs-reader-says-for-itself). Nobody then sees
//! that the key was disabled, so a reader takes it off their list or gives it
//! an end.
//!
//! Such a listing is `[valid-before="<time>Z" ]p256:<key>`, the key in base64
//! of its DER, which the policy's reader writes of the file ([`listing`]).

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::VerifyingKey;
use p256::pkcs8::{DecodePublicKey, EncodePublicKey};
use timber_seams::{
    Claim, Envelope, Made, NamedSigner, Seam, SeamError, SeamResult, SignedAs, Signer, SignerId,
    Source,
};

use super::host_key::{pae, seconds};
use super::kms::{not_made, read_sig, refused};

const KEY: &str = "p256:";
const BEFORE: &str = "valid-before=\"";

/// The listing of the key whose public half `pem` is, up to `ends` where it is
/// given; or the words why either is none.
pub fn listing(pem: &[u8], ends: Option<&str>) -> Result<String, String> {
    let none = |said: String| format!("it is no P-256 public key in PEM: {said}");
    let text = std::str::from_utf8(pem).map_err(|e| none(e.to_string()))?;
    let key = VerifyingKey::from_public_key_pem(text.trim()).map_err(|e| none(e.to_string()))?;
    let der = key.to_public_key_der().map_err(|e| none(e.to_string()))?;
    let key = format!("{KEY}{}", STANDARD.encode(der));
    Ok(match ends {
        None => key,
        Some(ends) => {
            seconds(ends)?;
            format!("{BEFORE}{ends}\" {key}")
        }
    })
}

/// The key of a listing that [`listing`] wrote, and when it ends; none for any
/// other listing.
fn listed(listing: &str) -> Option<(VerifyingKey, Option<i64>)> {
    let (ends, key) = match listing.strip_prefix(BEFORE) {
        Some(rest) => {
            let (ends, key) = rest.split_once("\" ")?;
            (Some(seconds(ends).ok()?), key)
        }
        None => (None, listing),
    };
    let der = STANDARD.decode(key.strip_prefix(KEY)?).ok()?;
    Some((VerifyingKey::from_public_key_der(&der).ok()?, ends))
}

/// When the listing `named` ends; none where it has no end or is of no key in
/// a file.
pub(super) fn ends(named: &NamedSigner) -> Option<i64> {
    listed(&named.verified_by)?.1
}

/// The point of the key that `listing` lists.
pub(super) fn bytes_of(listing: &str) -> Option<Vec<u8>> {
    let (key, _) = listed(listing)?;
    Some(key.to_encoded_point(false).as_bytes().to_vec())
}

/// The profile telling a listing's end against `at`, in seconds since the
/// epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublicKey {
    pub at: i64,
}

impl Signer for PublicKey {
    /// Absent for every identity: it holds public halves alone.
    fn sign(&self, _claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        Err(SeamError::absent(
            &Source::new(Seam::Signer, "public key"),
            format!("identity {identity}: no identity is at hand"),
        ))
    }

    /// The first of `signers`, in order, whose key made a signature of the
    /// envelope over its pre-authentication encoding, expired once its listing
    /// has ended.
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        _signed_as: SignedAs,
    ) -> SeamResult<Made> {
        let signed = pae(&attestation.payload_type, &attestation.payload);
        let sigs: Vec<_> = attestation.signatures.iter().map(read_sig).collect();
        for named in signers {
            let Some((key, ends)) = listed(&named.verified_by) else {
                continue;
            };
            let mut good = sigs.iter().flatten();
            if good.any(|sig| key.verify(&signed, sig).is_ok()) {
                return Ok(Made {
                    signer: named.id.clone(),
                    expired: ends.is_some_and(|ends| self.at >= ends),
                    ran: None,
                    member: None,
                });
            }
        }
        Err(refused(signers, not_made(attestation, &sigs)))
    }

    fn reads(&self, listing: &NamedSigner) -> bool {
        listed(&listing.verified_by).is_some()
    }

    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        self.reads(listing)
    }
}
