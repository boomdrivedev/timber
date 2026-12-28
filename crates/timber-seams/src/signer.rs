//! The signer: claims signed in the identity of the party running
//! timber, and attestations told apart by who made them
//! (a-lapsed-signers-signature-is-made-and-expired).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Branch, Claim, Envelope, MemberId, NamedSigner, Revision, SeamResult, SignerId};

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
}
