//! The signer: claims signed in the identity of the party running
//! timber, and attestations told apart by who made them
//! (a-lapsed-signers-signature-is-made-and-expired).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Branch, Claim, Envelope, Member, NamedSigner, Revision, SeamResult, SignerId};

/// Which of the signers given made an attestation, whether its identity
/// has expired since (a-lapsed-signers-signature-is-made-and-expired),
/// the run of a CI job it was made in where its profile tells one (13,
/// a-channel-move-is-signed-by-whoever-makes-it): none for a signature
/// made in no run, as a key's is; and the member it was made by where its
/// profile tells one, the principal who holds the key: none for a host's
/// key's, a key service's or a workflow identity's
/// (a-yes-that-moves-a-channel-is-the-members-signed-ask).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Made {
    pub signer: SignerId,
    pub expired: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<Ran>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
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
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::domain::KeyLine;
    use crate::{arbitrary, round_trip, Digest};

    proptest! {
        /// Each answer of verify reads back from its JSON as written, its
        /// member and its run among it where it has one.
        #[test]
        fn each_answer_of_verify_reads_back_as_written(made in arbitrary::made()) {
            round_trip(made);
        }
    }

    /// A member's answer names the principal's id, the key and the touch,
    /// and a host key's names the signer and no member (seam-contracts:
    /// verify names the member a signature was made by).
    #[test]
    fn a_members_answer_names_its_principal_its_key_and_its_touch() {
        let made = Made {
            signer: SignerId::new("chuck"),
            expired: false,
            ran: None,
            member: Some(Member {
                principal: Digest::of(b"chuck's first key event"),
                key: KeyLine::new("sk-ssh-ed25519@openssh.com AAAA"),
                touch: true,
            }),
        };
        assert_eq!(
            serde_json::to_value(&made).unwrap(),
            json!({
                "signer": "chuck",
                "expired": false,
                "member": {
                    "principal": Digest::of(b"chuck's first key event"),
                    "key": "sk-ssh-ed25519@openssh.com AAAA",
                    "touch": true,
                },
            })
        );
        round_trip(made.clone());
        let host = Made {
            member: None,
            ..made
        };
        assert_eq!(
            serde_json::to_value(&host).unwrap(),
            json!({ "signer": "chuck", "expired": false })
        );
        round_trip(host);
    }
}
