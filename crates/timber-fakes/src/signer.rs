//! The fake signer: the identity at hand, the identities that have
//! expired, the listings it does not read, the identities a test
//! scripts as a CI job's, signing in a run, and those it scripts as a
//! member under a root. A signature is the digest of
//! the signer's id, the payload's type and the payload, so a changed
//! claim fails verify and no key is used; the run a signature was made in
//! is carried in its material, which the signature does not cover, so a
//! test can forge it. A note is signed by a plain key made in software
//! that a test sets, as a C2SP signed note that verifies under the key's
//! public half; where it sets none, a note is refused naming the
//! identity.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;
use timber_seams::{
    canonical, Branch, Claim, Digest, Envelope, Made, MemberId, NamedSigner, Ran, Root, Seam,
    SeamError, SeamResult, Signature, Signer, SignerId, Why, IN_TOTO,
};

use crate::{Fake, SoftKey};
use timber_seams::domain::KeyLine;

/// The fake signer's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignerOp {
    Sign,
    Verify,
    Reads,
    NoteKey,
    SignNote,
}

/// The identity at hand, the identities that have expired, the
/// verifiers of the listings it does not read, the identities that sign
/// in a CI job's run, by the branch it runs on, none for a run on no
/// branch, and the identities that are members, by their member id and
/// the root they are certified under.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignerState {
    identity: Option<SignerId>,
    expired: BTreeSet<SignerId>,
    unread: BTreeSet<String>,
    runs: BTreeMap<SignerId, Option<Branch>>,
    stray: BTreeSet<SignerId>,
    members: BTreeMap<SignerId, (MemberId, Root)>,
    note: Option<SoftKey>,
}

/// A signer in memory, with no cryptography.
pub type FakeSigner = Fake<SignerState, SignerOp>;

impl Default for FakeSigner {
    fn default() -> Self {
        Self::new()
    }
}

fn signature(signer: &SignerId, payload_type: &str, payload: &[u8]) -> Vec<u8> {
    Digest::of(&canonical(&(signer, payload_type, payload)))
        .as_str()
        .as_bytes()
        .to_vec()
}

impl FakeSigner {
    /// A signer with no identity at hand.
    pub fn new() -> Self {
        Fake::with(Seam::Signer, SignerState::default())
    }

    /// `identity` at hand, to sign as.
    pub fn hold(&self, identity: &SignerId) {
        self.state().identity = Some(identity.clone());
    }

    /// `identity` has expired, and verify says so of what it signed
    /// (a-lapsed-signers-signature-is-made-and-expired).
    pub fn expire(&self, identity: &SignerId) {
        self.state().expired.insert(identity.clone());
    }

    /// A listing whose verifier is `verifier` is of no form this signer
    /// reads; it reads every other listing
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
    pub fn not_read(&self, verifier: &str) {
        self.state().unread.insert(verifier.to_string());
    }

    /// `identity` is a CI job's from now, signing each claim in a run on
    /// `branch`, or on no branch where none, at the claim's revision, and
    /// verify tells that run back.
    pub fn in_run(&self, identity: &SignerId, branch: Option<&Branch>) {
        self.state().runs.insert(identity.clone(), branch.cloned());
    }

    /// `identity` is `member` from now, certified under `root`: verify
    /// tells each signature it made, through a listing that carries
    /// `root` as the policy holds it, as made by `member`, and through a
    /// listing that carries no root or another as no listing's
    /// (a-yes-that-moves-a-channel-is-the-members-signed-ask). Every other
    /// identity's signature is told with no member.
    pub fn member(&self, identity: &SignerId, member: &MemberId, root: &Root) {
        self.state()
            .members
            .insert(identity.clone(), (member.clone(), root.clone()));
    }

    /// The identity at hand signs each note with `key`, a plain key made
    /// in software, from now.
    pub fn note_with(&self, key: SoftKey) {
        self.state().note = Some(key);
    }

    /// `identity` signs in no run from now, as a key does.
    pub fn in_no_run(&self, identity: &SignerId) {
        self.state().runs.remove(identity);
    }

    /// `identity` signs from now with a key that no listing of it names,
    /// as a host whose `[signing]` names a signer whose key or identity it
    /// does not hold: what it signs names `identity` and verifies as no
    /// named signer's.
    pub fn stray(&self, identity: &SignerId) {
        self.state().stray.insert(identity.clone());
    }

    /// `envelope` with each of its signatures forged as made in `ran`, or
    /// in no run where none: the signatures still verify, since the run
    /// is carried beside them.
    pub fn forge_run(envelope: &Envelope, ran: Option<&Ran>) -> Envelope {
        Envelope {
            signatures: envelope
                .signatures
                .iter()
                .map(|s| Signature {
                    material: ran.map(material),
                    ..s.clone()
                })
                .collect(),
            ..envelope.clone()
        }
    }
}

/// The material a signature made in `ran` carries.
fn material(ran: &Ran) -> serde_json::Value {
    json!({ "ran": ran })
}

/// The run `held` carries in its material, none where it carries none.
fn ran_of(held: &Signature) -> Option<Ran> {
    let ran = held.material.as_ref()?.get("ran")?;
    serde_json::from_value(ran.clone()).ok()
}

impl Signer for FakeSigner {
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        let given = json!({ "claim": claim, "identity": identity });
        self.ask(
            SignerOp::Sign,
            given,
            format!("the identity {identity}"),
            |s, source| {
                if s.identity.as_ref() != Some(identity) {
                    return Err(SeamError::absent(source, format!("identity {identity}")));
                }
                let payload = claim.payload();
                let key = if s.stray.contains(identity) {
                    SignerId::new(format!("{identity}'s stray key"))
                } else {
                    identity.clone()
                };
                let sig = signature(&key, IN_TOTO, &payload);
                let ran = s.runs.get(identity).map(|branch| Ran {
                    branch: branch.clone(),
                    revision: claim.revision.clone(),
                });
                Ok(Envelope::signed(
                    IN_TOTO,
                    payload,
                    Signature {
                        signer: identity.clone(),
                        keyid: String::new(),
                        sig,
                        material: ran.as_ref().map(material),
                    },
                ))
            },
        )
    }

    fn verify(&self, attestation: &Envelope, signers: &[NamedSigner]) -> SeamResult<Made> {
        let given = json!({ "attestation": attestation, "signers": signers });
        let what = format!("the signature of {}", attestation.digest());
        self.ask(SignerOp::Verify, given, what, |s, source| {
            let made = signers.iter().find_map(|named| {
                attestation
                    .signatures
                    .iter()
                    .find(|held| {
                        named.id == held.signer
                            && s.members
                                .get(&named.id)
                                .is_none_or(|(_, root)| named.root.as_ref() == Some(root))
                            && held.sig
                                == signature(
                                    &named.id,
                                    &attestation.payload_type,
                                    &attestation.payload,
                                )
                    })
                    .map(|held| (named, held))
            });
            match made {
                Some((named, held)) => Ok(Made {
                    signer: named.id.clone(),
                    expired: s.expired.contains(&named.id),
                    ran: ran_of(held),
                    member: s.members.get(&named.id).map(|(member, _)| member.clone()),
                }),
                None => Err(SeamError::refused(
                    source,
                    Why::NoNamedSigner {
                        checked: signers.iter().map(|n| n.id.clone()).collect(),
                    },
                    None,
                )),
            }
        })
    }

    /// Every listing but those a test named with [`FakeSigner::not_read`],
    /// recorded; a fault set on it answers not read.
    fn reads(&self, listing: &NamedSigner) -> bool {
        let given = json!({ "listing": listing });
        let what = format!("the listing {}", listing.verified_by);
        self.ask(SignerOp::Reads, given, what, |s, _| {
            Ok(!s.unread.contains(&listing.verified_by))
        })
        .unwrap_or(false)
    }

    /// The fake signs a note with a plain Ed25519 key, as a host key does.
    fn key_kind(&self) -> String {
        "ssh-ed25519".into()
    }

    /// The plain key's line a test set, as the identity at hand alone:
    /// absent naming another identity, and refused naming the identity
    /// where the test set none.
    fn note_key(&self, identity: &SignerId) -> SeamResult<KeyLine> {
        let given = json!({ "identity": identity });
        let what = format!("the note key of {identity}");
        self.ask(SignerOp::NoteKey, given, what, |s, source| {
            Ok(note_signer(s, identity, source)?.line())
        })
    }

    /// `text` signed as a C2SP note by the plain key a test set, as the
    /// identity at hand alone, refused as [`FakeSigner::note_key`] is.
    fn sign_note(&self, identity: &SignerId, text: &str) -> SeamResult<String> {
        let given = json!({ "identity": identity, "text": text });
        let what = format!("the note of {identity}");
        self.ask(SignerOp::SignNote, given, what, |s, source| {
            let key = note_signer(s, identity, source)?;
            key.sign_note(text).ok_or_else(|| {
                SeamError::refused(
                    source,
                    Why::Said,
                    Some(format!(
                        "the identity {identity}'s key is a security key, which signs no note"
                    )),
                )
            })
        })
    }
}

/// The key that signs a note as `identity`: the one a test set, where
/// `identity` is at hand; absent naming another identity, refused naming
/// the identity where the test set none.
fn note_signer(
    s: &SignerState,
    identity: &SignerId,
    source: &timber_seams::Source,
) -> SeamResult<SoftKey> {
    if s.identity.as_ref() != Some(identity) {
        return Err(SeamError::absent(source, format!("identity {identity}")));
    }
    s.note.clone().ok_or_else(|| {
        SeamError::refused(
            source,
            Why::Said,
            Some(format!(
                "the identity {identity} holds no key that signs a note"
            )),
        )
    })
}
