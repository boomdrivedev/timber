//! The fake signer: the identity at hand, the identities that have
//! expired, the listings it does not read, the identities a test
//! scripts as a CI job's, signing in a run, those it scripts as listed by
//! a key, those it scripts as a member under a root, and the listing it scripts for an identity. A signature is the digest of
//! the signer's id, the payload's type and the payload, so a changed
//! claim fails verify and no key is used. It signs a claim in the form that
//! timber signs in, or in the other within [`form::signed_in`], and names
//! one that its asker left unnamed with the fakes' own address, unless a
//! test asks for it as made. The run a signature was made in
//! is carried in its material, which the signature does not cover, so a
//! test can forge it. A note is signed by a plain key made in software
//! that a test sets, as a C2SP signed note that verifies under the key's
//! public half; where it sets none, a note is refused naming the
//! identity.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;
use timber_seams::{
    canonical, Branch, Claim, Digest, Envelope, Made, Member, NamedSigner, Ran, Root, Seam,
    SeamError, SeamResult, Signature, SignedAs, Signer, SignerId, Why, IN_TOTO,
};

use timber_seams::domain::KeyLine;
use timber_seams::{Address, ClaimKind, ComponentName, Origin};

use crate::form::{self, Form};
use crate::script::InText;
use crate::{Fake, SoftKey, SoftType};

/// The fake signer's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignerOp {
    Sign,
    Verify,
    Reads,
    ListingOf,
    NoteKey,
    SignNote,
}

/// The identity at hand, the identities that have expired, the
/// verifiers of the listings it does not read, the identities that sign
/// in a CI job's run, by the branch it runs on, none for a run on no
/// branch, the identities that a key lists, and the identities that are
/// members, by their principal and key and the root they are listed under.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignerState {
    identity: Option<SignerId>,
    expired: BTreeSet<SignerId>,
    unread: BTreeSet<String>,
    runs: BTreeMap<SignerId, Option<Branch>>,
    keys: BTreeSet<SignerId>,
    stray: BTreeSet<SignerId>,
    members: BTreeMap<SignerId, (Member, Root)>,
    /// The listing that `listing_of` answers of each identity's signatures.
    listings: BTreeMap<SignerId, String>,
    note: Option<SoftKey>,
    names: Names,
}

/// What the fake signer names a claim with that its asker left unnamed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Names {
    /// None for a claim signed as its asker made it.
    origin: Option<Origin>,
    component: Option<ComponentName>,
    /// What becomes of a name that the asker gave.
    given: Naming,
}

/// What the fake signer makes of the names that a claim's asker gave it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Naming {
    /// They stay as they are.
    #[default]
    Kept,
    /// They are left out, as a timber of before the names signs the claim.
    Before,
    /// The claim is about this component in place of its own.
    Of(ComponentName),
}

impl Default for Names {
    fn default() -> Self {
        Names {
            origin: Some(Origin {
                address: Some(crate::address()),
                branch: Some(Branch::new("main")),
            }),
            component: None,
            given: Naming::Kept,
        }
    }
}

impl Names {
    /// `claim` named, where it is of a kind that a check holds to its names
    /// and names nothing yet.
    fn name(&self, claim: &Claim) -> Claim {
        match &self.given {
            Naming::Kept => self.name_unnamed(claim),
            Naming::Before => unnamed(claim),
            Naming::Of(component) => match &self.origin {
                Some(origin) => claim.clone().naming(origin, Some(component)),
                None => claim.clone(),
            },
        }
    }

    /// `claim` named, where its asker did not.
    fn name_unnamed(&self, claim: &Claim) -> Claim {
        let held = matches!(
            claim.kind,
            ClaimKind::Provenance
                | ClaimKind::Link
                | ClaimKind::LayoutPolicy
                | ClaimKind::Promotion
                | ClaimKind::Report
                | ClaimKind::PolicyChange
                | ClaimKind::PolicyLanding
        );
        match &self.origin {
            Some(origin) if held && !claim.names().said() => {
                claim.clone().naming(origin, self.component.as_ref())
            }
            _ => claim.clone(),
        }
    }
}

/// `claim` with no name of a repository, and none of a component where its kind
/// had no place for one before.
fn unnamed(claim: &Claim) -> Claim {
    let mut claim = claim.clone();
    let without = |entries: &mut serde_json::Value| {
        for source in entries.as_array_mut().into_iter().flatten() {
            if source["name"] == timber_seams::catalogue::SOURCE {
                let source = source.as_object_mut().expect("an entry");
                source.remove("uri");
                source.remove("annotations");
            }
        }
    };
    match claim.kind {
        ClaimKind::Provenance => {
            let definition = &mut claim.body["buildDefinition"];
            // The notes' record said its component before the names did.
            let notes = definition["buildType"] == timber_seams::catalogue::NOTES_BUILD;
            if let Some(external) = definition["externalParameters"].as_object_mut() {
                if !notes {
                    external.remove("component");
                }
            }
            without(&mut definition["resolvedDependencies"]);
        }
        ClaimKind::Link => without(&mut claim.body["materials"]),
        kind => {
            if let Some(body) = claim.body.as_object_mut() {
                body.remove("repository");
                if kind == ClaimKind::LayoutPolicy {
                    body.remove("component");
                }
            }
        }
    }
    claim
}

/// The member whose principal's id is `principal`, `sha256:` and 64
/// hexadecimal digits, holding one plain key made in software from the id's
/// first byte: a key in software marks no touch, since no person made one.
pub fn person(principal: &str) -> Member {
    let principal = Digest::parse(principal).expect("a principal's id is a digest");
    let seed = u8::from_str_radix(&principal.hex()[..2], 16).expect("a digest is hexadecimal");
    Member {
        key: SoftKey::new(SoftType::Plain, seed.clamp(1, 254)).line(),
        touch: false,
        principal,
    }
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

    /// `identity` is `member` from now, listed under `root`: verify
    /// tells each signature it made, through a listing that carries
    /// `root` as the policy holds it, as made by `member`, and through a
    /// listing that carries no root or another as no listing's
    /// (a-yes-that-moves-a-channel-is-the-members-signed-ask). Every other
    /// identity's signature is told with no member.
    pub fn member(&self, identity: &SignerId, member: &Member, root: &Root) {
        self.state()
            .members
            .insert(identity.clone(), (member.clone(), root.clone()));
    }

    /// Each claim that its asker leaves unnamed names the repository at
    /// `address` from now, or says that it has none.
    pub fn at(&self, address: Option<Address>) {
        self.state().names.origin = Some(Origin {
            address,
            branch: Some(Branch::new("main")),
        });
    }

    /// Each claim that its asker leaves unnamed names `component` from now,
    /// where its kind has a place for one.
    pub fn component(&self, component: &str) {
        self.state().names.component = Some(ComponentName::new(component));
    }

    /// Each claim is signed as its asker made it from now, so one with no
    /// names is as a timber of before them signed it.
    pub fn unnamed(&self) {
        self.state().names.origin = None;
    }

    /// What becomes of the names that a claim's asker gave it, from now.
    pub fn naming(&self, given: Naming) {
        self.state().names.given = given;
    }

    /// The identity at hand signs each note with `key`, a plain key made
    /// in software, from now.
    pub fn note_with(&self, key: SoftKey) {
        self.state().note = Some(key);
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
        envelope.changed(|held| {
            for signature in &mut held.signatures {
                signature.material = ran.map(material);
            }
        })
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
                let named = s.names.name(claim);
                // A timber of before the names signed the form of before.
                let before = (s.names.given == Naming::Before).then_some(Form::Before);
                let form = form::in_force().or(before);
                let payload = match form {
                    Some(form) => form::payload(&named, form),
                    None => named.payload(),
                };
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
                let signature = Signature {
                    signer: identity.clone(),
                    keyid: String::new(),
                    sig,
                    material: ran.as_ref().map(material),
                };
                Ok(InText(form::enveloped(payload, signature, form)))
            },
        )
        .map(|InText(envelope)| envelope)
    }

    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<Made> {
        let given = json!({
            "attestation": attestation.to_string(),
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
        let given = json!({ "attestation": attestation.to_string(), "signed_as": signed_as });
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

    /// For an identity listed by a key, the listing a test scripted for it,
    /// or a line made of its name, which no ledger holds. It is no
    /// operation of its own, so no call is recorded.
    fn public_half(&self, listing: &NamedSigner) -> SeamResult<Option<KeyLine>> {
        if !self.lists_a_key(listing) {
            return Ok(None);
        }
        let scripted = self.state().listings.get(&listing.id).cloned();
        let line = scripted.unwrap_or_else(|| format!("the key of {}", listing.id));
        Ok(Some(KeyLine::new(line)))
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

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{NamedRepository, Revision};

    use super::*;

    fn named(id: &str) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("{id}'s key"),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }

    /// The claim that `signer` signs for one of `kind` that names nothing.
    fn signed_for(signer: &FakeSigner, kind: ClaimKind) -> Claim {
        let id = SignerId::new("host");
        signer.hold(&id);
        let claim = Claim {
            subject: Digest::of(b"an index"),
            kind,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: json!({}),
        };
        Claim::from_envelope(&signer.sign(&claim, &id).unwrap()).expect("a claim of timber's")
    }

    #[test]
    fn names_a_claim_that_its_asker_left_unnamed() {
        let signer = FakeSigner::new();
        signer.component("web");
        let record = signed_for(&signer, ClaimKind::Provenance);
        assert_eq!(record.names(), NamedRepository::At(crate::address()));
        assert_eq!(record.names_component(), Some(ComponentName::new("web")));
        let shop = Address::parse("https://github.com/acme/shop").unwrap();
        signer.at(Some(shop.clone()));
        let report = signed_for(&signer, ClaimKind::Report);
        assert_eq!(report.names(), NamedRepository::At(shop));
        signer.at(None);
        let report = signed_for(&signer, ClaimKind::Report);
        assert_eq!(report.names(), NamedRepository::NoAddress);
        let verdict = signed_for(&signer, ClaimKind::Verdict);
        assert_eq!(verdict.names(), NamedRepository::NotSaid);
    }

    #[test]
    fn names_nothing_where_a_test_asks_for_a_claim_without_the_names() {
        let signer = FakeSigner::new();
        signer.unnamed();
        for kind in [ClaimKind::Provenance, ClaimKind::Report] {
            assert_eq!(signed_for(&signer, kind).names(), NamedRepository::NotSaid);
        }
    }

    #[test]
    fn names_that_the_asker_gave_are_kept_left_out_or_of_another_component() {
        let signer = FakeSigner::new();
        let host = SignerId::new("host");
        signer.hold(&host);
        let shop = Origin {
            address: Address::parse("https://github.com/acme/shop"),
            branch: None,
        };
        let web = ComponentName::new("web");
        for kind in [
            ClaimKind::Provenance,
            ClaimKind::LayoutPolicy,
            ClaimKind::Promotion,
        ] {
            let claim = Claim {
                subject: Digest::of(b"an index"),
                kind,
                revision: Revision::new("4f2a9c1"),
                build: None,
                body: json!({}),
            }
            .naming(&shop, Some(&web));
            let read = |given| {
                signer.naming(given);
                let envelope = signer.sign(&claim, &host).unwrap();
                Claim::from_envelope(&envelope).unwrap()
            };
            let kept = read(Naming::Kept);
            assert_eq!((kept.names(), &kept), (claim.names(), &claim));
            assert_eq!(read(Naming::Before).names(), NamedRepository::NotSaid);
            if kind != ClaimKind::Promotion {
                let lib = ComponentName::new("lib");
                let of = read(Naming::Of(lib.clone()));
                assert_eq!(of.names_component(), Some(lib));
            }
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
        let changed = by_studio.changed(|held| held.payload = b"changed".to_vec());
        assert_eq!(signer.listing_of(&changed, SignedAs::Result), None);
    }

    const CHUCK: &str = "sha256:7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f";

    /// The root `acme`, pinning a domain.
    fn acme() -> Root {
        Root {
            name: "acme".into(),
            domain: Digest::of(b"acme's first entry"),
        }
    }

    /// `id` listed for promotions, under `root` where one is given.
    fn listed(id: &str, root: Option<Root>) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("{id}'s key"),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
            root,
            installations: None,
            machines: None,
        }
    }

    /// A promotion that `id` signed through `signer`.
    fn promoted(signer: &FakeSigner, id: &str) -> Envelope {
        let id = SignerId::new(id);
        signer.hold(&id);
        let claim = Claim {
            subject: Digest::of(b"0.2.0's index"),
            kind: ClaimKind::Promotion,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: serde_json::Map::new().into(),
        };
        signer.sign(&claim, &id).unwrap()
    }

    /// seam-fakes: A member scripted.
    #[test]
    fn a_scripted_member_is_told_by_their_principal_and_their_key() {
        let (signer, chuck) = (FakeSigner::new(), person(CHUCK));
        signer.member(&SignerId::new("chuck"), &chuck, &acme());
        let envelope = promoted(&signer, "chuck");
        assert_eq!(
            signer.verify(&envelope, &[listed("chuck", Some(acme()))], SignedAs::Claim),
            Ok(Made {
                signer: SignerId::new("chuck"),
                expired: false,
                ran: None,
                member: Some(chuck.clone()),
            })
        );
        assert_eq!(chuck.principal.as_str(), CHUCK);
        assert!(
            signer
                .verify(&envelope, &[listed("chuck", None)], SignedAs::Claim)
                .is_err(),
            "a listing under no root told a member's signature"
        );
    }

    /// seam-fakes: A key's identity.
    #[test]
    fn a_keys_identity_is_told_with_no_member() {
        let signer = FakeSigner::new();
        let envelope = promoted(&signer, "desk");
        let made = signer
            .verify(&envelope, &[listed("desk", None)], SignedAs::Claim)
            .unwrap();
        assert_eq!(made.signer, SignerId::new("desk"));
        assert_eq!(made.member, None);
    }
}
