//! The signer: claims signed in the identity of the party running
//! timber, and attestations told apart by who made them
//! (a-lapsed-signers-signature-is-made-and-expired).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::KeyLine;
use crate::{
    Branch, Claim, Envelope, MemberId, NamedSigner, Revision, Seam, SeamError, SeamResult,
    SignerId, Source, Why, BOUND,
};

/// Which of the signers given made an attestation, whether its identity
/// has expired since (a-lapsed-signers-signature-is-made-and-expired),
/// the run of a CI job it was made in where its profile tells one (13,
/// a-channel-move-is-signed-by-whoever-makes-it): none for a signature
/// made in no run, as a key's is; and the member it was made by where its
/// profile tells one, the member id its certificate names: none for a
/// key's or a workflow identity's
/// (a-yes-that-moves-a-channel-is-the-members-signed-ask).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Made {
    pub signer: SignerId,
    pub expired: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<Ran>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<MemberId>,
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
