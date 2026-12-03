//! The signer: claims signed in the identity of the party running
//! timber, and attestations told apart by who made them
//! (a-lapsed-signers-signature-is-made-and-expired).

use serde::{Deserialize, Serialize};

use crate::{Claim, Envelope, NamedSigner, SeamResult, SignerId};

/// Which of the signers given made an attestation, and whether its
/// identity has expired since
/// (a-lapsed-signers-signature-is-made-and-expired).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Made {
    pub signer: SignerId,
    pub expired: bool,
}

/// A signer's identity is bound to the party that holds it and expires
/// with that party's standing
/// (a-lapsed-signers-signature-is-made-and-expired).
pub trait Signer {
    /// `claim` signed as `identity`, the identity of the party running
    /// timber (timber-signs-only-what-its-own-party-observed); absent when
    /// that identity is not at hand.
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope>;

    /// Which of `signers` made `attestation`: a named signer one of
    /// whose signatures the envelope holds and verifies, whichever of an
    /// envelope's signatures that is
    /// (timber-signs-only-what-its-own-party-observed); marked expired
    /// where its identity has expired and never answered absent for it
    /// (a-lapsed-signers-signature-is-made-and-expired); refused
    /// [`Why::NoNamedSigner`](crate::Why::NoNamedSigner) naming the
    /// signers checked when none did.
    fn verify(&self, attestation: &Envelope, signers: &[NamedSigner]) -> SeamResult<Made>;

    /// Whether `listing`'s verifier is of this profile's own form, a
    /// listing of that form that does not parse included, so that `verify`
    /// answers it unreadable naming its signer. The core asks it of each
    /// listing before it tells an envelope, and a listing that no bound
    /// profile reads is unreadable
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`). It reads the
    /// listing's text alone: no file, no key and no service.
    fn reads(&self, listing: &NamedSigner) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::round_trip;

    #[test]
    fn made_round_trips_through_json() {
        round_trip(Made {
            signer: SignerId::new("gate"),
            expired: true,
        });
    }
}
