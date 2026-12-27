//! The passkey signer over the stand-in instance's member's device: a
//! member's yes told under the root the listing carries, reaching no
//! service, and each way a signature departs from one refused (142, 143).

use std::time::Duration;

use serde_json::json;
use timber_command::profiles::signer::passkey::Passkeys;
use timber_seams::{
    Claim, ClaimKind, Digest, Envelope, Made, MemberId, NamedSigner, Revision, Root, SeamError,
    Signature, SignedAs, Signer, SignerId, Why,
};

use crate::keyless::member::{envelope, Departure};
use crate::keyless::StandIn;

/// A promotion's claim, as a member signs one.
fn promotion() -> Claim {
    Claim {
        subject: Digest::of(b"0.2.0's index"),
        kind: ClaimKind::Promotion,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({ "channel": "stable" }),
    }
}

/// `id`, the member `member` under `acme`, whose root's bytes are `root`.
fn member(id: &str, member: &str, root: Vec<u8>) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{member}@acme"),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(Root {
            name: "acme".into(),
            bytes: root,
        }),
        installations: None,
    }
}

/// `chuck`, the member `mbr_7Q2` under `acme`, whose root's bytes are
/// `root`.
fn chuck(root: Vec<u8>) -> NamedSigner {
    member("chuck", "mbr_7Q2", root)
}

/// `desk`, listed by a host key.
fn desk() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("desk"),
        verified_by: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv host@laptop".into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
    }
}

/// The envelope of a promotion that a device for `member` signed now
/// under `stand_in`, departing as `departure` says, its signer named
/// `chuck`.
fn yes(stand_in: &StandIn, member: &str, departure: Departure) -> Envelope {
    let mut device = stand_in.device(member);
    let bundle = stand_in.yes_departing(&mut device, &promotion().payload(), departure);
    envelope(&bundle, "chuck")
}

/// chuck's yes, made now under `stand_in`.
fn chucks_yes(stand_in: &StandIn) -> Envelope {
    yes(stand_in, "mbr_7Q2", Departure::None)
}

/// That `answer` is refused as made by none of the signers checked,
/// naming `checked`, and the words it was refused with.
fn refused(answer: Result<Made, SeamError>, checked: &[&str]) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(
                r.why,
                Why::NoNamedSigner {
                    checked: checked.iter().map(|c| SignerId::new(*c)).collect()
                }
            );
            r.said.unwrap_or_default()
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

fn chucks(made: Made) {
    assert_eq!(
        made,
        Made {
            signer: SignerId::new("chuck"),
            expired: false,
            ran: None,
            member: Some(MemberId::new("mbr_7Q2")),
        }
    );
}

// Requirement: The profile reads a member listed under a root

#[test]
fn a_member_listed_under_a_root_is_read_and_nothing_else() {
    let stand_in = StandIn::start();
    assert!(Passkeys.reads(&chuck(stand_in.root_bytes())));
    assert!(Passkeys.reads(&chuck(b"no trusted root".to_vec())));
    for verified_by in [
        "hello",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv host@laptop",
        "arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab",
        "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main",
    ] {
        let listing = NamedSigner {
            verified_by: verified_by.into(),
            ..desk()
        };
        assert!(!Passkeys.reads(&listing), "{verified_by} was read");
    }
    assert_eq!(stand_in.connections(), 0);
}

// Requirement: A member's signature carries its certificate and the log's entry

#[test]
fn a_host_keys_envelope_is_refused_unreached() {
    let stand_in = StandIn::start();
    let held = Envelope::signed(
        timber_seams::IN_TOTO,
        promotion().payload(),
        Signature {
            signer: SignerId::new("chuck"),
            keyid: String::new(),
            sig: vec![1, 2, 3],
            material: None,
        },
    );
    let said = refused(
        Passkeys.verify(&held, &[chuck(stand_in.root_bytes())], SignedAs::Claim),
        &["chuck"],
    );
    assert!(
        said.contains("no signature carrying a certificate"),
        "{said}"
    );
    assert_eq!(stand_in.connections(), 0);
}

// Requirement: verify reaches no service

#[test]
fn a_members_yes_is_told_with_every_service_gone() {
    let stand_in = StandIn::start();
    let held = chucks_yes(&stand_in);
    stand_in.stop();
    let opened = stand_in.connections();
    chucks(
        Passkeys
            .verify(&held, &[chuck(stand_in.root_bytes())], SignedAs::Claim)
            .unwrap(),
    );
    assert_eq!(stand_in.connections(), opened, "verify opened a connection");
}

// Requirement: verify checks the certificate and the log under the root

#[test]
fn a_certificate_from_another_authority_is_refused() {
    let stand_in = StandIn::start();
    let held = chucks_yes(&stand_in);
    let said = refused(
        Passkeys.verify(
            &held,
            &[chuck(stand_in.root_under_another_authority())],
            SignedAs::Claim,
        ),
        &["chuck"],
    );
    assert!(said.contains("under the root acme"), "{said}");
}

#[test]
fn an_entry_no_log_of_the_root_holds_is_refused() {
    let stand_in = StandIn::start();
    let held = chucks_yes(&stand_in);
    let said = refused(
        Passkeys.verify(
            &held,
            &[chuck(stand_in.root_under_another_log())],
            SignedAs::Claim,
        ),
        &["chuck"],
    );
    assert!(said.contains("under the root acme"), "{said}");
}

#[test]
fn a_payload_changed_after_signing_is_refused() {
    let stand_in = StandIn::start();
    let mut held = chucks_yes(&stand_in);
    let mut statement: serde_json::Value = serde_json::from_slice(&held.payload).unwrap();
    statement["predicate"]["channel"] = json!("beta");
    held.payload = serde_json::to_vec(&statement).unwrap();
    refused(
        Passkeys.verify(&held, &[chuck(stand_in.root_bytes())], SignedAs::Claim),
        &["chuck"],
    );
}

// Requirement: verify checks the passkey assertion over the certificate's key

#[test]
fn a_certificate_with_no_assertion_is_refused() {
    let stand_in = StandIn::start();
    let held = yes(&stand_in, "mbr_7Q2", Departure::NoAssertion);
    let said = refused(
        Passkeys.verify(&held, &[chuck(stand_in.root_bytes())], SignedAs::Claim),
        &["chuck"],
    );
    assert!(
        said.contains("the certificate holds no passkey assertion"),
        "{said}"
    );
}

#[test]
fn an_assertion_over_another_key_is_refused() {
    let stand_in = StandIn::start();
    let held = yes(&stand_in, "mbr_7Q2", Departure::AssertionOverAnotherKey);
    let said = refused(
        Passkeys.verify(&held, &[chuck(stand_in.root_bytes())], SignedAs::Claim),
        &["chuck"],
    );
    assert!(
        said.contains("the assertion is not over the certificate's key"),
        "{said}"
    );
}

#[test]
fn an_assertion_with_the_user_not_verified_is_refused() {
    let stand_in = StandIn::start();
    let held = yes(&stand_in, "mbr_7Q2", Departure::UserNotVerified);
    let said = refused(
        Passkeys.verify(&held, &[chuck(stand_in.root_bytes())], SignedAs::Claim),
        &["chuck"],
    );
    assert!(said.contains("the user was not verified"), "{said}");
}

// Requirement: verify tells a signature by the member its certificate names

#[test]
fn another_member_of_the_same_account_is_refused_naming_the_member() {
    let stand_in = StandIn::start();
    let held = yes(&stand_in, "mbr_9K4", Departure::None);
    let said = refused(
        Passkeys.verify(&held, &[chuck(stand_in.root_bytes())], SignedAs::Claim),
        &["chuck"],
    );
    assert!(said.contains("mbr_9K4"), "{said}");
}

#[test]
fn the_same_member_under_another_root_is_refused() {
    let (acme, other) = (StandIn::start(), StandIn::start());
    let held = chucks_yes(&other);
    let said = refused(
        Passkeys.verify(&held, &[chuck(acme.root_bytes())], SignedAs::Claim),
        &["chuck"],
    );
    assert!(said.contains("under the root acme"), "{said}");
}

#[test]
fn the_name_the_envelope_gives_its_signer_decides_nothing() {
    let stand_in = StandIn::start();
    let mut device = stand_in.device("mbr_7Q2");
    let bundle = stand_in.yes(&mut device, &promotion().payload());
    let held = envelope(&bundle, "desk");
    chucks(
        Passkeys
            .verify(
                &held,
                &[desk(), chuck(stand_in.root_bytes())],
                SignedAs::Claim,
            )
            .unwrap(),
    );
}

#[test]
fn the_first_listing_naming_the_member_answers() {
    let stand_in = StandIn::start();
    let held = chucks_yes(&stand_in);
    let made = Passkeys
        .verify(
            &held,
            &[
                member("dana", "mbr_9K4", stand_in.root_bytes()),
                chuck(stand_in.root_bytes()),
                member("again", "mbr_7Q2", stand_in.root_bytes()),
            ],
            SignedAs::Claim,
        )
        .unwrap();
    assert_eq!(made.signer, SignerId::new("chuck"));
}

// Requirement: A member's signature is never told expired

#[test]
fn a_yes_verified_a_day_after_its_certificates_life_is_not_expired() {
    let stand_in = StandIn::start();
    stand_in.back(Duration::from_secs(24 * 60 * 60));
    let held = chucks_yes(&stand_in);
    chucks(
        Passkeys
            .verify(&held, &[chuck(stand_in.root_bytes())], SignedAs::Claim)
            .unwrap(),
    );
}

#[test]
fn a_yes_under_a_root_that_rotated_its_authority_counts() {
    let stand_in = StandIn::start();
    stand_in.back(Duration::from_secs(60 * 60));
    let held = chucks_yes(&stand_in);
    stand_in.rotate();
    let rotated = stand_in.root_bytes();
    let root: serde_json::Value = serde_json::from_slice(&rotated).unwrap();
    assert_eq!(
        root["certificateAuthorities"].as_array().map(Vec::len),
        Some(2),
        "{root}"
    );
    assert!(
        root["certificateAuthorities"][0]["validFor"]["end"].is_string(),
        "{root}"
    );
    chucks(
        Passkeys
            .verify(&held, &[chuck(rotated)], SignedAs::Claim)
            .unwrap(),
    );
}

// Requirement: A listing whose root cannot be read is unreadable

#[test]
fn a_listing_whose_root_names_no_log_is_unreadable() {
    let stand_in = StandIn::start();
    let held = chucks_yes(&stand_in);
    match Passkeys.verify(
        &held,
        &[chuck(stand_in.root_with_no_log())],
        SignedAs::Claim,
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains("chuck") && u.what.contains("acme"), "{u:?}");
            assert!(
                u.said
                    .as_deref()
                    .unwrap_or_default()
                    .contains("names no log"),
                "{u:?}"
            );
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

#[test]
fn a_listing_whose_root_does_not_parse_is_unreadable() {
    let stand_in = StandIn::start();
    let held = chucks_yes(&stand_in);
    assert!(matches!(
        Passkeys.verify(
            &held,
            &[chuck(b"{ \"hello\": \"world\" }".to_vec())],
            SignedAs::Claim
        ),
        Err(SeamError::Unreadable(_))
    ));
}

// Requirement: The profile never signs

#[test]
fn the_profile_never_signs() {
    match Passkeys.sign(&promotion(), &SignerId::new("chuck")) {
        Err(SeamError::Absent(a)) => {
            assert!(a.what.contains("chuck"), "{a:?}");
            assert!(a.what.contains("on their own device"), "{a:?}");
        }
        other => panic!("answered {other:?}, not absent"),
    }
}

// Requirement: The signer group passes over a stand-in root

/// Why the scenario of an expired identity is not one a member plays.
const EXPIRED: &str = "a member has no standing that lapses at verify: their certificate lives \
                       minutes and is told at the time the root's log gives it, never expired";

/// Why the scenario of a signer that cannot be reached is not one a
/// member plays.
const UNREACHABLE: &str = "a member's verify reaches no service, and the profile signs nothing: \
                           a member signs on their own device";

/// The member the rig's identity is, under the stand-in's root.
const MEMBER: &str = "mbr_7Q2";

/// The signer the group signs and verifies through: the stand-in member's
/// device signs, as the member does on their own device, while it is at
/// hand; the profile verifies and reads.
struct DeviceAndProfile {
    stand_in: StandIn,
    device: std::sync::Mutex<Option<crate::keyless::member::Device>>,
}

impl Signer for DeviceAndProfile {
    fn sign(&self, claim: &Claim, identity: &SignerId) -> timber_seams::SeamResult<Envelope> {
        let mut device = self.device.lock().unwrap();
        match device.as_mut() {
            Some(device) if identity.as_str() == "chuck" => {
                let bundle = self.stand_in.yes(device, &claim.payload());
                Ok(envelope(&bundle, identity.as_str()))
            }
            _ => Err(SeamError::absent(
                &Passkeys::source(),
                format!("identity {identity}: no member's device at hand"),
            )),
        }
    }

    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> timber_seams::SeamResult<Made> {
        Passkeys.verify(attestation, signers, signed_as)
    }

    fn reads(&self, listing: &NamedSigner) -> bool {
        Passkeys.reads(listing)
    }
}

/// The signer group's rig over a fresh stand-in: `chuck`, the member
/// `mbr_7Q2` under `acme`, signing on the stand-in's device, what it
/// signs dated a minute back so that a rotation ends the authority after
/// each signature it issued.
struct StandInRig {
    signer: DeviceAndProfile,
}

impl StandInRig {
    fn new() -> StandInRig {
        let stand_in = StandIn::start();
        stand_in.back(Duration::from_secs(60));
        let device = stand_in.device(MEMBER);
        StandInRig {
            signer: DeviceAndProfile {
                stand_in,
                device: std::sync::Mutex::new(Some(device)),
            },
        }
    }
}

impl timber_conformance::Rig for StandInRig {
    fn profile(&self) -> String {
        Passkeys::source().profile
    }
}

impl timber_conformance::seams::signer::SignerRig for StandInRig {
    fn signer(&self) -> &dyn Signer {
        &self.signer
    }

    fn identity(&self) -> SignerId {
        SignerId::new("chuck")
    }

    fn named(&self, identity: &SignerId) -> NamedSigner {
        NamedSigner {
            kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
            ..member(identity.as_str(), MEMBER, self.signer.stand_in.root_bytes())
        }
    }

    fn ran(&self) -> Option<timber_seams::Ran> {
        None
    }

    fn member(&self) -> Option<MemberId> {
        Some(MemberId::new(MEMBER))
    }

    fn stranger(&self) -> NamedSigner {
        member("a stranger", "mbr_9K4", self.signer.stand_in.root_bytes())
    }

    fn no_identity(&self) {
        self.signer.device.lock().unwrap().take();
    }

    fn expire(&self, _: &SignerId) {
        timber_conformance::not_applicable(EXPIRED)
    }

    fn unreachable(&self) -> String {
        timber_conformance::not_applicable(UNREACHABLE)
    }

    fn offline(&self) {
        self.signer.stand_in.stop();
    }

    fn rotate(&self) {
        self.signer.stand_in.rotate();
    }
}

#[test]
fn a_members_passkey_keeps_the_signers_contract() {
    use timber_conformance::seams::signer;
    let report = timber_conformance::run(signer::GROUP, &signer::scenarios(), &|| {
        Box::new(StandInRig::new())
    });
    report.assert();
    assert_eq!(report.profile, "passkey");
    assert_eq!(report.ran, signer::scenarios().len());
    let not_applicable: Vec<(&str, &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect();
    assert_eq!(
        not_applicable,
        [
            ("an expired identity", EXPIRED),
            ("a signer that cannot be reached", UNREACHABLE),
        ],
        "{report}"
    );
}
