//! The signer: claims signed in the identity of the party running
//! timber, and attestations told apart by who made them
//! (a-lapsed-signers-signature-is-made-and-expired).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::KeyLine;
use crate::{
    Branch, Claim, Envelope, Member, NamedSigner, Revision, Seam, SeamError, SeamResult, SignerId,
    Source, Why, BOUND,
};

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

/// What an envelope is told as, which the core says by where it holds the
/// envelope and never by what the envelope says of itself
/// (a-claim-counts-only-through-a-signer-the-policy-names).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignedAs {
    /// A claim of timber's.
    Claim,
    /// A merge queue's result: a verdict told for its check, as a landing
    /// answers it or a provenance carries it.
    Result,
}

/// A signer's identity is bound to the party that holds it and expires
/// with that party's standing
/// (a-lapsed-signers-signature-is-made-and-expired).
pub trait Signer {
    /// `claim` signed as `identity`, the identity of the party running
    /// timber (timber-signs-only-what-its-own-party-observed); absent when
    /// that identity is not at hand.
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope>;

    /// Which of `signers` made `attestation`, told as `signed_as`, so a
    /// profile whose signatures carry a signing name tells it in that one's
    /// alone: a named signer one of
    /// whose signatures the envelope holds and verifies, whichever of an
    /// envelope's signatures that is
    /// (timber-signs-only-what-its-own-party-observed); marked expired
    /// where its identity has expired and never answered absent for it
    /// (a-lapsed-signers-signature-is-made-and-expired); refused
    /// [`Why::NoNamedSigner`](crate::Why::NoNamedSigner) naming the
    /// signers checked when none did.
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made>;

    /// The text by which a policy would list the maker of a good signature
    /// on `attestation`, told as `signed_as`; none where no signature is
    /// good, and for a profile that gives no such text. It counts for
    /// nothing: a refusal gives it to a person.
    fn listing_of(&self, _attestation: &Envelope, _signed_as: SignedAs) -> Option<String> {
        None
    }

    /// The fingerprint of the key that `listing` lists, by which a person
    /// compares it with the one on a computer; none where it lists no key of
    /// this profile's.
    fn fingerprint_of(&self, _listing: &str) -> Option<String> {
        None
    }

    /// Whether `listing`'s verifier is of this profile's own form, a
    /// listing of that form that does not parse included, so that `verify`
    /// answers it unreadable naming its signer. The core asks it of each
    /// listing before it tells an envelope, and a listing that no bound
    /// profile reads is unreadable
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`). It reads the
    /// listing's text alone: no file, no key and no service.
    fn reads(&self, listing: &NamedSigner) -> bool;

    /// Whether `listing` names a key, whose signatures are made in no run:
    /// yes for a listing of a key's own form alone, and never for one under
    /// a root. A profile that does not say answers no, so a workflow's
    /// signature that names no run is never taken for a key's
    /// (`a-channels-policy-says-which-executors-it-trusts`). It reads the
    /// listing alone, as [`Signer::reads`] does.
    fn lists_a_key(&self, _listing: &NamedSigner) -> bool {
        false
    }

    /// The public half of the key that `listing` lists, as the line by which
    /// a trust domain's ledger holds it, for a profile whose signatures give
    /// no such line ([`Signer::listing_of`]): the half that the listing
    /// carries, or as its key service answers it now. None for a listing
    /// that is not of this profile's keys, and for a profile that answers by
    /// the signature.
    fn public_half(&self, _listing: &NamedSigner) -> SeamResult<Option<KeyLine>> {
        Ok(None)
    }

    /// The kind of the key this profile signs with, as a refusal of a
    /// note names it: its OpenSSH type, or the words of a key of none.
    fn key_kind(&self) -> String {
        "a key that signs no note".into()
    }

    /// The public half, in OpenSSH's form, of the key that signs a note as
    /// `identity`, read at the moment of use, reading no secret into the
    /// answer and making no key; absent naming `identity` where no such
    /// key is at hand. A profile whose key is no Ed25519 key refuses,
    /// naming its key's kind, by this default
    /// (each-store-writes-its-signed-head-into-the-ledger).
    fn note_key(&self, identity: &SignerId) -> SeamResult<KeyLine> {
        let _ = identity;
        Err(note_refused(&self.key_kind()))
    }

    /// `text` as a C2SP signed note, signed as `identity`: the text and
    /// one Ed25519 signature under the key name that is its first line. A
    /// profile whose key is no Ed25519 key refuses, naming its key's kind,
    /// and signs nothing, by this default.
    fn sign_note(&self, identity: &SignerId, text: &str) -> SeamResult<String> {
        let _ = (identity, text);
        Err(note_refused(&self.key_kind()))
    }
}

/// The refusal of a note by a signer whose key is of `kind`, no Ed25519
/// key: a C2SP note's signature is Ed25519.
pub fn note_refused(kind: &str) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Signer, BOUND),
        Why::Said,
        Some(format!(
            "its key is {kind}, and a C2SP note is signed by an Ed25519 key alone"
        )),
    )
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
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
