//! The signer's group: a claim signed and verified, a lapsed identity's
//! signature answered made and expired
//! (a-lapsed-signers-signature-is-made-and-expired), and a claim about one
//! digest by one signer, never altered, as a signer keeps it; and a note
//! signed as the identity at hand by an Ed25519 key, which the check of a
//! drive's export reads as signed by its key, or refused naming the key's
//! kind (each-store-writes-its-signed-head-into-the-ledger).

use serde_json::json;
use timber_seams::{
    catalogue, Claim, ClaimKind, Digest, Envelope, Made, Member, NamedSigner, Origin, Ran,
    Revision, Seam, SeamError, SignedAs, Signer, SignerId, Why,
};

use crate::seams::{absent, unreadable};
use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "signer";

/// A listing's verifier of no signer profile's form.
pub const OF_NO_FORM: &str = "hello";

/// The revision of every claim a scenario signs.
pub const REVISION: &str = "4f2a9c1";

/// A signer, made new for each scenario.
pub trait SignerRig: Rig {
    fn signer(&self) -> &dyn Signer;

    /// The identity at hand, of the party running timber.
    fn identity(&self) -> SignerId;

    /// `identity` as a policy names it, for every kind of claim.
    fn named(&self, identity: &SignerId) -> NamedSigner;

    /// The run of a CI job the identity at hand signs a claim about
    /// [`REVISION`] in, none where it signs in no run, as a key does.
    fn ran(&self) -> Option<Ran>;

    /// The member the identity at hand signs as, which verify names, none
    /// where it is no member, as a key or a workflow identity is
    /// (a-yes-that-moves-a-channel-is-the-members-signed-ask).
    fn member(&self) -> Option<Member> {
        None
    }

    /// A signer a policy names that is not the identity at hand.
    fn stranger(&self) -> NamedSigner;

    /// Whether the identity at hand's key is an Ed25519 key, which signs a
    /// C2SP note; where it is not, a note is refused naming the key's
    /// kind.
    fn signs_notes(&self) -> bool {
        false
    }

    /// No identity at hand from now.
    fn no_identity(&self);

    /// `identity` expired from now.
    fn expire(&self, identity: &SignerId);

    /// The signer made unreachable, every operation answering unreadable,
    /// and the words it answers with.
    fn unreachable(&self) -> String;

    /// Every service the signer reaches taken away from now, or the
    /// scenario named not applicable, saying which service, where its
    /// profile reaches one to verify.
    fn offline(&self);

    /// `claim` signed as the identity at hand by a key that only another
    /// domain than its listing pins holds, for the same principal (143).
    /// Where the rig's profile verifies under no domain a policy pins, the
    /// scenario named not applicable, saying why.
    fn signed_elsewhere(&self, claim: &Claim) -> Envelope;

    /// The key of the identity at hand revoked from now in the domain its
    /// listing pins (9). Where the rig's profile verifies under no domain a
    /// policy pins, the scenario named not applicable, saying why.
    fn revoke(&self);
}

pub fn scenarios() -> Vec<Scenario<dyn SignerRig>> {
    vec![
        Scenario {
            name: "signed and verified",
            plays: None,
            cites: &[7, 79, 80],
            run: signed_and_verified,
        },
        Scenario {
            name: "no identity at hand",
            plays: None,
            cites: &[79],
            run: no_identity_at_hand,
        },
        Scenario {
            name: "an envelope changed after signing",
            plays: None,
            cites: &[10, 80],
            run: an_envelope_changed_after_signing,
        },
        Scenario {
            name: "a signer the policy does not name",
            plays: None,
            cites: &[80],
            run: a_signer_the_policy_does_not_name,
        },
        Scenario {
            name: "an expired identity",
            plays: None,
            cites: &[81],
            run: an_expired_identity,
        },
        Scenario {
            name: "a signer that cannot be reached",
            plays: None,
            cites: &[58, 59],
            run: a_signer_that_cannot_be_reached,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "the credential taken away after a signature",
            plays: None,
            cites: &[64],
            run: the_credential_taken_away_after_a_signature,
        },
        Scenario {
            name: "a listing of the profile's form",
            plays: None,
            cites: &[82],
            run: a_listing_of_the_profiles_form,
        },
        Scenario {
            name: "a listing of no profile's form",
            plays: None,
            cites: &[58, 82],
            run: a_listing_of_no_profiles_form,
        },
        Scenario {
            name: "verified with no service reached",
            plays: None,
            cites: &[80, 142],
            run: verified_with_no_service_reached,
        },
        Scenario {
            name: "a domain the policy does not pin",
            plays: None,
            cites: &[143],
            run: a_domain_the_policy_does_not_pin,
        },
        Scenario {
            name: "a key revoked since it signed",
            plays: None,
            cites: &[9],
            run: a_key_revoked_since_it_signed,
        },
        Scenario {
            name: "a note signed, or refused by its key's kind",
            plays: None,
            cites: &[79],
            run: a_note_signed_or_refused_by_its_keys_kind,
        },
    ]
}

/// A claim about one digest.
fn claim(says: &str) -> Claim {
    Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Provenance,
        revision: Revision::new(REVISION),
        build: None,
        body: json!({
            "buildDefinition": {
                "buildType": "https://example.com/build/v1",
                "resolvedDependencies": [catalogue::source(&Revision::new(REVISION))],
            },
            "says": says,
        }),
    }
    .naming(&Origin::NONE, None)
}

fn signed(rig: &dyn SignerRig) -> Envelope {
    ok(
        rig.signer().sign(&claim("published"), &rig.identity()),
        "sign in the identity at hand",
    )
}

fn no_named_signer(answer: timber_seams::SeamResult<Made>, checked: &[SignerId], asked: &str) {
    match answer {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NoNamedSigner {
                checked: checked.to_vec()
            },
            "{asked} was refused for another reason"
        ),
        other => panic!("{asked} answered {other:?}, not that no named signer made it"),
    }
}

fn signed_and_verified(rig: &dyn SignerRig) {
    let identity = rig.identity();
    let envelope = signed(rig);
    assert_eq!(
        envelope.sole().map(|s| &s.signer),
        Some(&identity),
        "the envelope is signed by another"
    );
    let held = Claim::from_envelope(&envelope)
        .unwrap_or_else(|| panic!("the envelope holds no claim: {envelope:?}"));
    assert_eq!(
        held.subject,
        Digest::of(b"an index"),
        "the envelope is about another digest"
    );
    assert_eq!(held, claim("published"), "the envelope holds another claim");
    let made = ok(
        rig.signer()
            .verify(&envelope, &[rig.named(&identity)], SignedAs::Claim),
        "verify",
    );
    assert_eq!(
        made,
        Made {
            signer: identity,
            expired: false,
            ran: rig.ran(),
            member: rig.member(),
        },
        "verify named another signer, or another run"
    );
}

fn no_identity_at_hand(rig: &dyn SignerRig) {
    let identity = rig.identity();
    rig.no_identity();
    absent(
        rig.signer().sign(&claim("published"), &identity),
        Seam::Signer,
        identity.as_str(),
        "sign with no identity at hand",
    );
}

fn an_envelope_changed_after_signing(rig: &dyn SignerRig) {
    let identity = rig.identity();
    let envelope = signed(rig);
    let changed = envelope.changed(|held| held.payload = claim("published twice").payload());
    let named = [rig.named(&identity)];
    no_named_signer(
        rig.signer().verify(&changed, &named, SignedAs::Claim),
        std::slice::from_ref(&identity),
        "verify of a changed envelope",
    );
    assert_eq!(
        ok(
            rig.signer().verify(&envelope, &named, SignedAs::Claim),
            "verify of the first"
        )
        .signer,
        identity,
        "the envelope as signed no longer verifies"
    );
}

fn a_signer_the_policy_does_not_name(rig: &dyn SignerRig) {
    let envelope = signed(rig);
    let stranger = rig.stranger();
    assert_ne!(
        stranger.id,
        rig.identity(),
        "the stranger is the identity at hand"
    );
    no_named_signer(
        rig.signer()
            .verify(&envelope, std::slice::from_ref(&stranger), SignedAs::Claim),
        std::slice::from_ref(&stranger.id),
        "verify against a signer that did not sign",
    );
}

fn an_expired_identity(rig: &dyn SignerRig) {
    let identity = rig.identity();
    let envelope = signed(rig);
    rig.expire(&identity);
    let made = ok(
        rig.signer()
            .verify(&envelope, &[rig.named(&identity)], SignedAs::Claim),
        "verify after the identity expired",
    );
    assert_eq!(
        made,
        Made {
            signer: identity,
            expired: true,
            ran: rig.ran(),
            member: rig.member(),
        },
        "an expired identity was not told as expired"
    );
}

fn a_signer_that_cannot_be_reached(rig: &dyn SignerRig) {
    let identity = rig.identity();
    let envelope = signed(rig);
    let words = rig.unreachable();
    let signer = rig.signer();
    unreadable(
        signer.verify(&envelope, &[rig.named(&identity)], SignedAs::Claim),
        Seam::Signer,
        &words,
        "verify",
    );
    unreadable(
        signer.sign(&claim("published"), &identity),
        Seam::Signer,
        &words,
        "sign",
    );
}

fn the_credential_taken_away_after_a_signature(rig: &dyn SignerRig) {
    let identity = rig.identity();
    signed(rig);
    rig.no_identity();
    absent(
        rig.signer().sign(&claim("published"), &identity),
        Seam::Signer,
        identity.as_str(),
        "sign once the identity's credential was taken away after a signature",
    );
}

fn a_listing_of_the_profiles_form(rig: &dyn SignerRig) {
    let listing = rig.named(&rig.identity());
    assert!(
        rig.signer().reads(&listing),
        "the profile does not read the listing {} its rig names its identity by",
        listing.verified_by
    );
}

fn a_listing_of_no_profiles_form(rig: &dyn SignerRig) {
    let listing = NamedSigner {
        id: SignerId::new("x"),
        verified_by: OF_NO_FORM.into(),
        root: None,
        ..rig.named(&rig.identity())
    };
    assert!(
        !rig.signer().reads(&listing),
        "the profile reads the listing {OF_NO_FORM}"
    );
}

fn verified_with_no_service_reached(rig: &dyn SignerRig) {
    let identity = rig.identity();
    let envelope = signed(rig);
    rig.offline();
    let made = ok(
        rig.signer()
            .verify(&envelope, &[rig.named(&identity)], SignedAs::Claim),
        "verify with every service the signer reaches taken away",
    );
    assert_eq!(
        made,
        Made {
            signer: identity,
            expired: false,
            ran: rig.ran(),
            member: rig.member(),
        },
        "verify with no service reached named another signer, or another run"
    );
}

fn a_domain_the_policy_does_not_pin(rig: &dyn SignerRig) {
    let identity = rig.identity();
    let envelope = rig.signed_elsewhere(&claim("published"));
    no_named_signer(
        rig.signer()
            .verify(&envelope, &[rig.named(&identity)], SignedAs::Claim),
        std::slice::from_ref(&identity),
        "verify of a signature by a key that only a domain the listing does not pin holds",
    );
}

fn a_key_revoked_since_it_signed(rig: &dyn SignerRig) {
    let identity = rig.identity();
    let envelope = signed(rig);
    rig.revoke();
    let made = ok(
        rig.signer()
            .verify(&envelope, &[rig.named(&identity)], SignedAs::Claim),
        "verify once the key that signed was revoked",
    );
    assert_eq!(
        made,
        Made {
            signer: identity,
            expired: false,
            ran: rig.ran(),
            member: rig.member(),
        },
        "a signature by a key revoked since was not told as made, or was told expired"
    );
}

/// A checkpoint's text signed as the identity at hand: where its key is
/// an Ed25519 key, note key answers its `ssh-ed25519` public half and the
/// signed note is the text and a signature under its first line that the
/// check of a drive's export reads as signed by that key, and a note asked
/// as another identity is absent; where it is not, each is refused naming
/// the key's kind (seam-contracts: The signer answers the key it signs a
/// note with; The signer signs a note).
fn a_note_signed_or_refused_by_its_keys_kind(rig: &dyn SignerRig) {
    use timber_verify::export::{checkpoint_text, head_key, read_head, TreeHash};

    let signer = rig.signer();
    let identity = rig.identity();
    let origin = "boomdrive.dev/timber/d1";
    let text = checkpoint_text(origin, 3, TreeHash([3; 32]));
    if !rig.signs_notes() {
        let kind = signer.key_kind();
        let answers = [
            ("the note key", signer.note_key(&identity).map(|_| ())),
            ("the note", signer.sign_note(&identity, &text).map(|_| ())),
        ];
        for (asked, answer) in answers {
            match answer {
                Err(SeamError::Refused(refusal)) => {
                    let said = refusal.said.unwrap_or_default();
                    assert!(
                        said.contains(&kind),
                        "{asked} was refused naming {said:?}, not {kind}"
                    );
                }
                other => panic!("{asked} of a key that signs no note answered {other:?}"),
            }
        }
        return;
    }
    let key = ok(signer.note_key(&identity), "the note key");
    assert!(
        key.as_str().starts_with("ssh-ed25519 "),
        "the note key is {key}, no ssh-ed25519 key"
    );
    let note = ok(signer.sign_note(&identity, &text), "the note");
    assert!(
        note.starts_with(&format!("{text}\n")),
        "the note does not begin with its text: {note}"
    );
    assert_eq!(
        note.lines()
            .filter(|line| line.starts_with('\u{2014}'))
            .count(),
        1,
        "the note holds other than one signature: {note}"
    );
    let head = head_key(key.as_str()).unwrap_or_else(|why| panic!("{why}"));
    let read = read_head(&note, origin, &[head]);
    assert_eq!(
        read.signed,
        Ok(()),
        "the note does not read as signed by its key: {note}"
    );
    assert_eq!(read.size, Some(3));
    let stranger = rig.stranger().id;
    match signer.sign_note(&stranger, &text) {
        Err(SeamError::Absent(absent)) => assert!(
            absent.what.contains(stranger.as_str()),
            "a note asked as {stranger} was absent naming {}",
            absent.what
        ),
        other => panic!("a note asked as {stranger} answered {other:?}"),
    }
}
