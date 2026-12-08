//! The signer: claims signed in the identity of the party running
//! timber, and attestations told apart by who made them
//! (a-lapsed-signers-signature-is-made-and-expired).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Branch, Claim, Envelope, NamedSigner, Revision, SeamResult, SignerId};

/// Which of the signers given made an attestation, whether its identity
/// has expired since (a-lapsed-signers-signature-is-made-and-expired),
/// and the run of a CI job it was made in where its profile tells one
/// (13, a-channel-move-is-signed-by-whoever-makes-it): none for a
/// signature made in no run, as a key's is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Made {
    pub signer: SignerId,
    pub expired: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<Ran>,
}

/// The run of a CI job a signature was made in, as the forge signed it:
/// the branch it ran on, none where it ran on another ref, such as a tag,
/// and the revision it ran at. The core compares a branch and a revision
/// and names no forge (the-core-names-no-outside-system).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ran {
    pub branch: Option<Branch>,
    pub revision: Revision,
}

impl fmt::Display for Ran {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.branch {
            Some(branch) => write!(f, "a run on {branch} at {}", self.revision),
            None => write!(f, "a run on no branch at {}", self.revision),
        }
    }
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
            ran: None,
        });
    }

    #[test]
    fn a_run_reads_back() {
        let made = Made {
            signer: SignerId::new("main"),
            expired: false,
            ran: Some(Ran {
                branch: Some(Branch::new("main")),
                revision: Revision::new("4f2a9c1"),
            }),
        };
        round_trip(made.clone());
        let json = serde_json::to_value(&made).unwrap();
        assert_eq!(json["ran"]["branch"], "main", "{json}");
        assert_eq!(json["ran"]["revision"], "4f2a9c1", "{json}");
        round_trip(Ran {
            branch: None,
            revision: Revision::new("4f2a9c1"),
        });
    }

    #[test]
    fn a_keys_signature_writes_no_run() {
        let made = Made {
            signer: SignerId::new("desk"),
            expired: false,
            ran: None,
        };
        let json = serde_json::to_value(&made).unwrap();
        assert!(json.get("ran").is_none(), "{json}");
        let written_before: Made =
            serde_json::from_value(serde_json::json!({"signer": "desk", "expired": false}))
                .unwrap();
        assert_eq!(written_before, made);
    }
}
