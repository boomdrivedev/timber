//! The fake signer: the identity at hand, the identities that have
//! expired, the listings it does not read, the identities a test
//! scripts as a CI job's, signing in a run, those it scripts as listed by
//! a key, those it scripts as a member under a root, and the listing it scripts for an identity. A signature is the digest of
//! the signer's id, the payload's type and the payload, so a changed
//! claim fails verify and no key is used. It signs a claim in the form that
//! timber signs in, or in the other within [`form::signed_in`]. The run a signature was made in
//! is carried in its material, which the signature does not cover, so a
//! test can forge it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;
use timber_seams::{
    canonical, Branch, Claim, Digest, Envelope, Made, MemberId, NamedSigner, Ran, Root, Seam,
    SeamError, SeamResult, Signature, SignedAs, Signer, SignerId, Why, IN_TOTO,
};

use crate::form;
use crate::Fake;

/// The fake signer's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignerOp {
    Sign,
    Verify,
    Reads,
    ListingOf,
}

/// The identity at hand, the identities that have expired, the
/// verifiers of the listings it does not read, the identities that sign
/// in a CI job's run, by the branch it runs on, none for a run on no
/// branch, the identities that a key lists, and the identities that are members, by their member id and
/// the root they are certified under.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignerState {
    identity: Option<SignerId>,
    expired: BTreeSet<SignerId>,
    unread: BTreeSet<String>,
    runs: BTreeMap<SignerId, Option<Branch>>,
    keys: BTreeSet<SignerId>,
    stray: BTreeSet<SignerId>,
    members: BTreeMap<SignerId, (MemberId, Root)>,
    /// The listing that `listing_of` answers of each identity's signatures.
    listings: BTreeMap<SignerId, String>,
}

/// A signer in memory, with no cryptography.
pub type FakeSigner = Fake<SignerState, SignerOp>;

impl Default for FakeSigner {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) fn signature(signer: &SignerId, payload_type: &str, payload: &[u8]) -> Vec<u8> {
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

    /// `listing` would list `identity` from now: `listing_of` answers it of
    /// an envelope that `identity` signed, and none of any other's.
    pub fn lists(&self, identity: &SignerId, listing: &str) {
        self.state()
            .listings
            .insert(identity.clone(), listing.to_string());
    }

    /// `identity` signs in no run from now. Its listing names no key, so a
    /// policy's move that it signs is one made in no run; [`FakeSigner::by_key`]
    /// scripts a key's.
    pub fn in_no_run(&self, identity: &SignerId) {
        self.state().runs.remove(identity);
    }

    /// `identity` is listed by a key from now, as a computer's is: it signs
    /// in no run, and `lists_a_key` says yes of its listing. An identity not
    /// so scripted is told as none
    /// (`a-channels-policy-says-which-executors-it-trusts`).
    pub fn by_key(&self, identity: &SignerId) {
        let mut state = self.state();
        state.runs.remove(identity);
        state.keys.insert(identity.clone());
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
                claim.signable(source)?;
                let payload = form::payload(claim, form::in_force());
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

    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made> {
        let given = json!({
            "attestation": attestation,
            "signers": signers,
            "signed_as": signed_as,
        });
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

    /// The listing scripted for the maker of the first of the envelope's
    /// signatures that is good and has one, recorded, whatever it is told
    /// as; a fault set on it answers none.
    fn listing_of(&self, attestation: &Envelope, signed_as: SignedAs) -> Option<String> {
        let given = json!({ "attestation": attestation, "signed_as": signed_as });
        let what = format!("the listing of {}", attestation.digest());
        self.ask(SignerOp::ListingOf, given, what, |s, _| {
            Ok(attestation
                .signatures
                .iter()
                .filter(|held| {
                    held.sig
                        == signature(
                            &held.signer,
                            &attestation.payload_type,
                            &attestation.payload,
                        )
                })
                .find_map(|held| s.listings.get(&held.signer).cloned()))
        })
        .unwrap_or(None)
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

    /// The listing of an identity scripted with [`FakeSigner::by_key`], and
    /// never one under a root. It is no operation of its own, so no call is
    /// recorded.
    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        listing.root.is_none() && self.state().keys.contains(&listing.id)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{ClaimKind, Revision};

    use super::*;

    fn named(id: &str) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("{id}'s key"),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![],
            root: None,
            installations: None,
        }
    }

    /// A verdict that `id` signed on `signer`.
    fn signed(signer: &FakeSigner, id: &str) -> Envelope {
        let id = SignerId::new(id);
        signer.hold(&id);
        let claim = Claim {
            subject: Digest::of(b"an index"),
            kind: ClaimKind::Verdict,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: json!({}),
        };
        signer.sign(&claim, &id).unwrap()
    }

    #[test]
    fn signed_as_is_recorded_and_changes_no_answer() {
        let signer = FakeSigner::new();
        let envelope = signed(&signer, "studio");
        let signers = [named("studio")];
        let as_claim = signer.verify(&envelope, &signers, SignedAs::Claim);
        let as_result = signer.verify(&envelope, &signers, SignedAs::Result);
        assert_eq!(as_claim.as_ref().unwrap().signer, SignerId::new("studio"));
        assert_eq!(as_claim, as_result);
        let told: Vec<_> = signer
            .calls()
            .into_iter()
            .filter(|call| call.op == SignerOp::Verify)
            .map(|call| call.given["signed_as"].clone())
            .collect();
        assert_eq!(told, [json!("claim"), json!("result")]);
    }

    #[test]
    fn signed_as_a_result_or_a_claim_the_listing_is_the_one_scripted() {
        let signer = FakeSigner::new();
        signer.lists(&SignerId::new("studio"), "studio's own key");
        let (by_studio, by_box) = (signed(&signer, "studio"), signed(&signer, "box"));
        for signed_as in [SignedAs::Claim, SignedAs::Result] {
            assert_eq!(
                signer.listing_of(&by_studio, signed_as).as_deref(),
                Some("studio's own key")
            );
            assert_eq!(signer.listing_of(&by_box, signed_as), None);
        }
        let changed = Envelope {
            payload: b"changed".to_vec(),
            ..by_studio
        };
        assert_eq!(signer.listing_of(&changed, SignedAs::Result), None);
    }
}
