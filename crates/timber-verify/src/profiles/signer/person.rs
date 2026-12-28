//! The signer seam over a person's listing where no ledger is at hand: a
//! follower's check, and the page's. A policy lists a person by their
//! principal's id under the root that pins their trust domain, and the
//! ledger of that domain tells which keys are theirs
//! (who-signed-is-read-from-the-key,
//! a-policy-pins-its-trust-domain-by-its-first-entry). The records that a
//! publisher gives hold no ledger, so the profile reads such a listing,
//! which leaves the policy readable, and tells no signature as a person's.

use timber_seams::{
    Claim, Envelope, Made, NamedSigner, Seam, SeamError, SeamResult, SignedAs, Signer, SignerId,
    Source, Why,
};

/// The signer seam over persons whose ledger is not at hand: it signs
/// nothing and tells no maker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Persons;

impl Persons {
    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        Source::new(Seam::Signer, "person")
    }
}

impl Signer for Persons {
    /// Absent for every identity: a person signs with their own key.
    fn sign(&self, _claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        Err(SeamError::absent(
            &Persons::source(),
            format!("identity {identity}: a person signs with their own key"),
        ))
    }

    /// Refused naming the signers checked, for every envelope: which key is
    /// a person's is told by the ledger of their domain, and none is at
    /// hand.
    fn verify(
        &self,
        _attestation: &Envelope,
        signers: &[NamedSigner],
        _signed_as: SignedAs,
    ) -> SeamResult<Made> {
        Err(SeamError::refused(
            &Persons::source(),
            Why::NoNamedSigner {
                checked: signers.iter().map(|named| named.id.clone()).collect(),
            },
            Some("the ledger that tells a person's keys is not at hand".into()),
        ))
    }

    /// Whether `listing` is a person's: a principal's id under a root that
    /// pins a trust domain.
    fn reads(&self, listing: &NamedSigner) -> bool {
        listing.root.is_some()
    }
}
