//! The workflow identity signer against the stand-in Sigstore instance:
//! a claim signed in a job's run with a certificate of its own for each
//! signature, only as the bound identity, absent where the job gives no
//! ID token, and unreadable where a service cannot be reached.

use crate::keyless::StandIn;
use crate::ports;

use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use p256::ecdsa::signature::Verifier as _;
use p256::ecdsa::{Signature as EcdsaSignature, VerifyingKey};
use p256::pkcs8::DecodePublicKey;
use serde_json::json;
use timber::profiles::signer::host_key::pae;
use timber::profiles::signer::workflow::{Job, Workflow};
use timber_seams::{
    Claim, ClaimKind, Digest, Envelope, Revision, SeamError, SeamResult, Signer, SignerId, IN_TOTO,
};
use x509_cert::der::{Decode, Encode};

/// A provenance claim about one digest, for revision `4f2a9c1`.
fn provenance(says: &str) -> Claim {
    Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Provenance,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({ "says": says }),
    }
}

fn main() -> SignerId {
    SignerId::new("main")
}

/// The profile bound to sign as `main` through `stand_in`, asking its
/// job's ID token.
fn bound(stand_in: &StandIn) -> Workflow {
    Workflow::new(main(), stand_in.instance()).asking(stand_in.job())
}

/// The one signature's certificate, as DER, from its material.
fn certificate_of(envelope: &Envelope) -> Vec<u8> {
    let material = envelope.sole().unwrap().material.clone().unwrap();
    let raw = material["certificate"]["rawBytes"]
        .as_str()
        .unwrap_or_else(|| panic!("no certificate in {material}"));
    STANDARD.decode(raw).unwrap()
}

fn absent(answer: SeamResult<Envelope>) -> String {
    match answer {
        Err(SeamError::Absent(a)) => a.what,
        other => panic!("answered {other:?}, not absent"),
    }
}

// Requirement: sign signs in the job's run with a certificate of its own

#[test]
fn a_claim_signed_in_a_job_carries_its_certificate_and_the_logs_entry() {
    let stand_in = StandIn::start();
    let claim = provenance("published");
    let envelope = bound(&stand_in).sign(&claim, &main()).unwrap();
    assert_eq!(Claim::from_envelope(&envelope), Some(claim.clone()));
    assert_eq!(envelope.payload_type, IN_TOTO);
    let signature = envelope.sole().expect("one signature");
    assert_eq!(signature.signer, main());
    let material = signature.material.clone().expect("material");
    assert_eq!(
        material["tlogEntries"].as_array().map(Vec::len),
        Some(1),
        "{material}"
    );
    let certificate = x509_cert::Certificate::from_der(&certificate_of(&envelope)).unwrap();
    let names = certificate
        .tbs_certificate
        .get::<x509_cert::ext::pkix::SubjectAltName>()
        .unwrap()
        .unwrap()
        .1;
    assert_eq!(
        format!("{:?}", names.0),
        format!(
            "[UniformResourceIdentifier(Ia5String({:?}))]",
            stand_in.identity()
        )
    );
    let spki = certificate
        .tbs_certificate
        .subject_public_key_info
        .to_der()
        .unwrap();
    let key = VerifyingKey::from_public_key_der(&spki).unwrap();
    let sig = EcdsaSignature::from_der(&signature.sig).unwrap();
    key.verify(&pae(IN_TOTO, &envelope.payload), &sig)
        .expect("the signature verifies over the envelope's pre-authentication encoding");
    assert_eq!(
        stand_in.asked(),
        ["/token", "/api/v2/signingCert", "/api/v1/log/entries"]
    );
}

#[test]
fn two_signatures_in_one_job_each_ask_a_token_and_a_certificate_of_their_own() {
    let stand_in = StandIn::start();
    let signer = bound(&stand_in);
    let first = signer.sign(&provenance("first"), &main()).unwrap();
    let second = signer.sign(&provenance("second"), &main()).unwrap();
    assert_ne!(certificate_of(&first), certificate_of(&second));
    let key = |envelope: &Envelope| {
        x509_cert::Certificate::from_der(&certificate_of(envelope))
            .unwrap()
            .tbs_certificate
            .subject_public_key_info
    };
    assert_ne!(key(&first), key(&second), "two signatures share one key");
    assert_eq!(stand_in.tokens(), 2);
}

// Requirement: sign signs as the bound identity alone

#[test]
fn asked_to_sign_as_another_it_is_absent_and_reaches_nothing() {
    let stand_in = StandIn::start();
    let what = absent(bound(&stand_in).sign(&provenance("published"), &SignerId::new("desk")));
    assert_eq!(what, "identity desk");
    assert_eq!(stand_in.connections(), 0);
}

// Requirement: A job that gives no ID token is no identity at hand

#[test]
fn a_job_with_no_id_token_permission_is_absent_naming_the_identity() {
    let stand_in = StandIn::start();
    let signer = Workflow::new(main(), stand_in.instance()).asking(Job::reading(|_| None));
    let what = absent(signer.sign(&provenance("published"), &main()));
    assert!(what.starts_with("identity main: "), "{what}");
    assert!(what.contains("the job gives no ID token"), "{what}");
    assert!(what.contains("ACTIONS_ID_TOKEN_REQUEST_URL"), "{what}");
    assert_eq!(stand_in.connections(), 0);
}

#[test]
fn the_token_taken_away_after_a_signature_leaves_no_identity_at_hand() {
    let stand_in = StandIn::start();
    let signer = bound(&stand_in);
    signer.sign(&provenance("first"), &main()).unwrap();
    stand_in.take_the_token_away();
    let what = absent(signer.sign(&provenance("second"), &main()));
    assert!(what.contains("the job gives no ID token"), "{what}");
}

// Requirement: A service that cannot be reached is unreadable at sign

#[test]
fn no_log_at_its_address_is_unreadable_naming_the_log_within_seconds() {
    let stand_in = StandIn::start();
    let log = format!("http://127.0.0.1:{}", ports::unanswered());
    let signer = Workflow::new(main(), stand_in.instance_with_log_at(&log)).asking(stand_in.job());
    let started = Instant::now();
    let answer = signer.sign(&provenance("published"), &main());
    assert!(started.elapsed() < Duration::from_secs(10));
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("a log nothing listens at answered {answer:?}")
    };
    assert_eq!(u.what, format!("the log at {log}"));
    let said = u.said.unwrap_or_default().to_lowercase();
    assert!(said.contains("connect"), "{said}");
}

#[test]
fn a_token_endpoint_nothing_listens_at_is_unreadable_naming_it() {
    let stand_in = StandIn::start();
    let port = ports::unanswered();
    let signer =
        Workflow::new(main(), stand_in.instance()).asking(Job::reading(move |name| match name {
            "ACTIONS_ID_TOKEN_REQUEST_URL" => Some(format!("http://127.0.0.1:{port}/token?x=1")),
            "ACTIONS_ID_TOKEN_REQUEST_TOKEN" => Some("bearer".into()),
            _ => None,
        }));
    let answer = signer.sign(&provenance("published"), &main());
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("a token endpoint nothing listens at answered {answer:?}")
    };
    assert_eq!(u.what, "the job's token endpoint");
}

// Requirement: The profile signs through the instance it is bound to

#[test]
fn the_profile_signs_through_the_stand_ins_authority_and_log() {
    let stand_in = StandIn::start();
    bound(&stand_in)
        .sign(&provenance("published"), &main())
        .unwrap();
    let asked: Vec<String> = stand_in.asked();
    assert!(
        asked.contains(&"/api/v2/signingCert".to_string()),
        "{asked:?}"
    );
    assert!(
        asked.contains(&"/api/v1/log/entries".to_string()),
        "{asked:?}"
    );
}
