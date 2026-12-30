//! The workflow identity signer against the stand-in Sigstore instance:
//! a claim signed in a job's run with a certificate of its own for each
//! signature, only as the bound identity, absent where the job gives no
//! ID token, and unreadable where a service cannot be reached.

use crate::keyless::{without_the_log, Stamps, StandIn};
use crate::ports;

use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use p256::ecdsa::signature::Verifier as _;
use p256::ecdsa::{Signature as EcdsaSignature, VerifyingKey};
use p256::pkcs8::DecodePublicKey;
use serde_json::json;
use timber_command::profiles::signer::host_key::pae;
use timber_command::profiles::signer::workflow::{Job, Retry, Workflow};
use timber_core::{uncounted, Recorded};
use timber_fakes::form::ran;
use timber_seams::{
    catalogue, Branch, BuildId, Check, Claim, ClaimKind, Digest, Envelope, Made, NamedSigner,
    Outcome, Ran, Revision, SeamError, SeamResult, SignedAs, Signer, SignerId, Verdict, IN_TOTO,
};
use timber_verify::profiles::signer::workflow::{self as half, Root};
use x509_cert::der::{Decode, Encode};

/// A provenance claim about one digest, for revision `4f2a9c1`.
fn provenance(says: &str) -> Claim {
    Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Provenance,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({
            "buildDefinition": {
                "buildType": "https://example.com/build/v1",
                "resolvedDependencies": [catalogue::source(&Revision::new("4f2a9c1"))],
            },
            "says": says,
        }),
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

/// A test's retry policy: three tries, ten milliseconds apart.
fn three_tries() -> Retry {
    Retry::fixed(3, Duration::from_millis(10))
}

/// The one signature's certificate, as DER, from its material.
fn certificate_of(envelope: &Envelope) -> Vec<u8> {
    let material = envelope.sole().unwrap().material.clone().unwrap();
    let raw = material["verificationMaterial"]["certificate"]["rawBytes"]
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
        material["verificationMaterial"]["tlogEntries"]
            .as_array()
            .map(Vec::len),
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

// Requirement: A service that cannot be reached is unreadable at sign

#[test]
fn no_log_at_its_address_is_unreadable_naming_the_log() {
    let stand_in = StandIn::start();
    let log = format!("http://127.0.0.1:{}", ports::unanswered());
    let signer = Workflow::new(main(), stand_in.instance_with_log_at(&log))
        .asking(stand_in.job())
        .retrying(three_tries());
    let answer = signer.sign(&provenance("published"), &main());
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("a log nothing listens at answered {answer:?}")
    };
    assert_eq!(u.what, format!("the log at {log}"));
    let said = u.said.unwrap_or_default().to_lowercase();
    assert!(said.contains("connect"), "{said}");
    assert_eq!(
        stand_in.asked(),
        [
            "/token",
            "/api/v2/signingCert",
            "/api/v2/signingCert",
            "/api/v2/signingCert"
        ],
        "each try is a signature of its own, with the one ID token"
    );
}

// Requirement: A signature whose service is unreached or busy is made again

#[test]
fn a_busy_log_is_tried_again_and_the_claim_signed_at_the_try_it_takes() {
    let stand_in = StandIn::start();
    stand_in.log_answering(&[503, 504]);
    let signer = bound(&stand_in).retrying(three_tries());
    let claim = provenance("published");
    let envelope = signer.sign(&claim, &main()).unwrap();
    assert_eq!(Claim::from_envelope(&envelope), Some(claim));
    let material = envelope.sole().unwrap().material.clone().unwrap();
    assert_eq!(
        material["verificationMaterial"]["tlogEntries"]
            .as_array()
            .map(Vec::len),
        Some(1),
        "{material}"
    );
    assert_eq!(
        stand_in.asked(),
        [
            "/token",
            "/api/v2/signingCert",
            "/api/v1/log/entries",
            "/api/v2/signingCert",
            "/api/v1/log/entries",
            "/api/v2/signingCert",
            "/api/v1/log/entries",
        ]
    );
    assert_eq!(stand_in.tokens(), 1);
}

#[test]
fn a_log_that_answers_after_six_seconds_is_waited_on_and_signs_in_one_try() {
    let stand_in = StandIn::start();
    stand_in.log_taking(Duration::from_secs(6));
    let claim = provenance("published");
    let envelope = bound(&stand_in)
        .retrying(three_tries())
        .sign(&claim, &main())
        .unwrap();
    assert_eq!(Claim::from_envelope(&envelope), Some(claim));
    assert_eq!(
        stand_in.asked(),
        ["/token", "/api/v2/signingCert", "/api/v1/log/entries"]
    );
}

#[test]
fn a_log_busy_past_the_last_try_is_unreadable_naming_the_log() {
    let stand_in = StandIn::start();
    stand_in.log_answering(&[503, 503, 503]);
    let answer = bound(&stand_in)
        .retrying(three_tries())
        .sign(&provenance("published"), &main());
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("a log busy at every try answered {answer:?}")
    };
    assert_eq!(u.what, format!("the log at {}", stand_in.address));
    assert!(u.said.unwrap_or_default().contains("503"));
    let logged = stand_in
        .asked()
        .iter()
        .filter(|path| *path == "/api/v1/log/entries")
        .count();
    assert_eq!(logged, 3);
}

#[test]
fn a_log_that_refuses_the_entry_is_not_tried_again() {
    let stand_in = StandIn::start();
    stand_in.log_answering(&[409]);
    let answer = bound(&stand_in)
        .retrying(three_tries())
        .sign(&provenance("published"), &main());
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("a log that refused the entry answered {answer:?}")
    };
    assert_eq!(u.what, format!("the log at {}", stand_in.address));
    assert!(u.said.unwrap_or_default().contains("409"));
    assert_eq!(
        stand_in.asked(),
        ["/token", "/api/v2/signingCert", "/api/v1/log/entries"]
    );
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

/// `id` listed by the workflow identity `identity`, for every kind.
fn listed(id: &str, identity: &str) -> timber_seams::NamedSigner {
    timber_seams::NamedSigner {
        id: SignerId::new(id),
        verified_by: identity.into(),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// `main` listed by the identity of `ci.yml` on `refs/heads/main`.
fn main_listed() -> timber_seams::NamedSigner {
    listed("main", &StandIn::identity_on("refs/heads/main"))
}

/// The refusal `answer` is: the signers it checked and its words.
fn refused(answer: SeamResult<timber_seams::Made>) -> (Vec<SignerId>, String) {
    match answer {
        Err(SeamError::Refused(r)) => match r.why {
            timber_seams::Why::NoNamedSigner { checked } => (checked, r.said.unwrap_or_default()),
            other => panic!("refused as {other:?}, not that no named signer made it"),
        },
        other => panic!("answered {other:?}, not refused"),
    }
}

/// A claim signed as `main` in the stand-in's job, the stand-in then
/// stopped.
fn signed_then_stopped(stand_in: &StandIn) -> Envelope {
    let envelope = bound(stand_in)
        .sign(&provenance("published"), &main())
        .unwrap();
    stand_in.stop();
    envelope
}

// Requirement: verify reaches no service; verify names the run a
// signature was made in

#[test]
fn a_run_of_a_tag_is_a_run_on_no_branch() {
    let stand_in = StandIn::start();
    stand_in.run_on("refs/tags/v1.0.0", "4f2a9c1");
    let envelope = signed_then_stopped(&stand_in);
    let made = bound(&stand_in)
        .verify(
            &envelope,
            &[listed("release", &StandIn::identity_on("refs/tags/v1.0.0"))],
            SignedAs::Claim,
        )
        .unwrap();
    assert_eq!(made.signer, SignerId::new("release"));
    assert_eq!(
        made.ran,
        Some(timber_seams::Ran {
            branch: None,
            revision: Revision::new("4f2a9c1"),
        })
    );
}

// Requirement: verify checks the certificate and the log under the root

/// The root keeps the stand-in's log and certificate log, so the log's
/// entry and its time are told as the stand-in's, and names another
/// authority, so the certificate's chain alone is what refuses it.
#[test]
fn a_certificate_from_another_authority_is_refused_with_the_verifiers_words_on_the_chain() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in);
    let (checked, said) = refused(
        Workflow::verifying(stand_in.instance_under_another_authority()).verify(
            &envelope,
            &[main_listed()],
            SignedAs::Claim,
        ),
    );
    assert_eq!(checked, [main()]);
    assert!(said.contains("for main: "), "{said}");
    assert!(said.contains(&stand_in.identity()), "{said}");
    assert!(said.to_lowercase().contains("chain"), "{said}");
}

/// The material names its form, as Sigstore's own bundle does, and with the
/// envelope beside it is that bundle again. One that names no form, or
/// another, is refused, naming the form that is read.
#[test]
fn a_signatures_material_names_its_form_and_is_a_bundle_with_the_envelope() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in);
    let form = "application/vnd.dev.sigstore.bundle.v0.3+json";
    let mut bundle = envelope.sole().unwrap().material.clone().unwrap();
    assert_eq!(bundle["mediaType"], form);
    assert_eq!(bundle.as_object().unwrap().len(), 2);
    let mut dsse: serde_json::Value = serde_json::from_slice(envelope.written()).unwrap();
    let signature = dsse["signatures"][0].as_object_mut().unwrap();
    signature.retain(|member, _| member == "sig");
    bundle["dsseEnvelope"] = dsse;
    let read = sigstore_types::Bundle::from_json(&bundle.to_string()).unwrap();
    assert!(read.signing_certificate().is_some());

    let bare = envelope.changed(|held| {
        let material = held.signatures[0].material.as_mut().unwrap();
        *material = material["verificationMaterial"].take();
    });
    let another = envelope.changed(|held| {
        let material = held.signatures[0].material.as_mut().unwrap();
        material["mediaType"] = json!("application/vnd.dev.sigstore.bundle.v0.4+json");
    });
    for (changed, names) in [(bare, "mediaType"), (another, form)] {
        let (_, said) =
            refused(bound(&stand_in).verify(&changed, &[main_listed()], SignedAs::Claim));
        assert!(said.contains(names), "{said}");
    }
}

#[test]
fn an_entry_the_log_does_not_hold_is_refused() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in).changed(|held| {
        let material = held.signatures[0].material.as_mut().unwrap();
        material["verificationMaterial"]["tlogEntries"][0]["inclusionProof"]["rootHash"] =
            json!(STANDARD.encode([0u8; 32]));
    });
    let (checked, said) =
        refused(bound(&stand_in).verify(&envelope, &[main_listed()], SignedAs::Claim));
    assert_eq!(checked, [main()]);
    assert!(said.to_lowercase().contains("root"), "{said}");
}

// Requirement: A signature of an instance that keeps no log is told by its
// timestamp

/// A private repository's workflow signs by an instance that keeps no log. Its
/// signature counts under that instance's root, given alone or beside the
/// public one's, by the time that the root's authority signed, and names its
/// run; the public instance's root alone does not take it.
#[test]
fn a_signature_with_a_timestamp_and_no_log_entry_counts_where_the_instance_keeps_no_log() {
    let (public, private) = (StandIn::start(), StandIn::start());
    let stamps = Stamps::new();
    let envelope = stamps.in_place_of_the_log(&signed_then_stopped(&private), Duration::ZERO);
    let connections = private.connections();
    let alone = Root::new(private.trusted_with_no_log(&stamps), "the private one");
    let beside = Root::new(public.trusted(), "the public one")
        .beside_unlogged(private.trusted_with_no_log(&stamps));
    for root in [alone, beside] {
        let made = half::Workflow::under(root)
            .verify(&envelope, &[main_listed()], SignedAs::Claim)
            .unwrap();
        assert_eq!(made.signer, main());
        let ran = made.ran.unwrap();
        assert_eq!(ran.branch, Some(Branch::new("main")));
        assert_eq!(ran.revision, Revision::new("4f2a9c1"));
    }
    let public_alone = Root::new(public.trusted(), "the public one");
    for root in [public_alone, Root::public_good()] {
        refused(half::Workflow::under(root).verify(&envelope, &[main_listed()], SignedAs::Claim));
    }
    assert_eq!(private.connections(), connections);
    assert_eq!(public.connections(), 0);
}

/// With no log, the time is the authority's word alone: without it, with one
/// for another signature, with another authority's, and with a time outside the
/// certificate's life, the signature does not count, nor for a workflow that
/// is not listed.
#[test]
fn with_no_log_entry_a_signature_needs_its_own_timestamp_in_its_certificates_life() {
    let private = StandIn::start();
    let stamps = Stamps::new();
    let other = bound(&private).sign(&provenance("other"), &main()).unwrap();
    let envelope = signed_then_stopped(&private);
    let of_other = stamps.in_place_of_the_log(&other, Duration::ZERO);
    let material = of_other.sole().unwrap().material.clone();
    let mut stamp = material.unwrap()["verificationMaterial"]["timestampVerificationData"].take();
    let borrowed = without_the_log(&envelope).changed(|held| {
        let material = held.signatures[0].material.as_mut().unwrap();
        material["verificationMaterial"]["timestampVerificationData"] = stamp.take();
    });
    let root = || Root::new(private.trusted_with_no_log(&stamps), "the private one");
    let told = |envelope: &Envelope, listed| {
        half::Workflow::under(root()).verify(envelope, &[listed], SignedAs::Claim)
    };
    let hour = Duration::from_secs(3600);
    for (changed, words) in [
        (without_the_log(&envelope), "timestamp"),
        (borrowed, "timestamp"),
        (
            Stamps::new().in_place_of_the_log(&envelope, Duration::ZERO),
            "timestamp",
        ),
        (stamps.in_place_of_the_log(&envelope, hour), "certificate"),
    ] {
        let (checked, said) = refused(told(&changed, main_listed()));
        assert_eq!(checked, [main()]);
        let said = said.to_lowercase();
        let said = said.split_once("for main: ").unwrap().1;
        assert!(said.contains(words), "{words} is not in: {said}");
    }
    let good = stamps.in_place_of_the_log(&envelope, Duration::ZERO);
    told(&good, main_listed()).unwrap();
    let dev = listed("main", &StandIn::identity_on("refs/heads/dev"));
    refused(told(&good, dev));
}

/// An instance that keeps a log is asked for its entry: a signature of it that
/// lost the entry does not count by a timestamp in its place, and one with an
/// entry of another log does not count beside it.
#[test]
fn a_signature_of_an_instance_that_keeps_a_log_needs_the_logs_entry() {
    let (public, private) = (StandIn::start(), StandIn::start());
    let stamps = Stamps::new();
    let verifier = half::Workflow::under(
        Root::new(public.trusted(), "the public one")
            .beside_unlogged(private.trusted_with_no_log(&stamps)),
    );
    let logged = signed_then_stopped(&public);
    let told = |envelope: &Envelope| verifier.verify(envelope, &[main_listed()], SignedAs::Claim);
    told(&logged).unwrap();
    refused(told(&stamps.in_place_of_the_log(&logged, Duration::ZERO)));
    refused(told(&signed_then_stopped(&private)));
    let mut root: serde_json::Value = serde_json::from_slice(&public.root_bytes()).unwrap();
    let with_time = serde_json::to_value(public.trusted_with_no_log(&stamps)).unwrap();
    root["timestampAuthorities"] = with_time["timestampAuthorities"].clone();
    let root = sigstore_trust_root::TrustedRoot::from_json(&root.to_string()).unwrap();
    let verifier = half::Workflow::under(Root::new(root, "one with both"));
    let stamped = stamps.in_place_of_the_log(&logged, Duration::ZERO);
    refused(verifier.verify(&stamped, &[main_listed()], SignedAs::Claim));
}

// Requirement: verify tells a signature by the identity its certificate
// names

#[test]
fn the_name_the_envelope_gives_decides_nothing() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in)
        .changed(|held| held.signatures[0].signer = SignerId::new("desk"));
    let desk = listed(
        "desk",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl desk",
    );
    let made = bound(&stand_in)
        .verify(&envelope, &[desk, main_listed()], SignedAs::Claim)
        .unwrap();
    assert_eq!(made.signer, main());
}

#[test]
fn with_no_signer_listed_by_a_workflow_the_refusal_names_the_certificates_identity() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in);
    let connections = stand_in.connections();
    let desk = listed(
        "desk",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl desk",
    );
    let (checked, said) = refused(bound(&stand_in).verify(&envelope, &[desk], SignedAs::Claim));
    assert_eq!(checked, [SignerId::new("desk")]);
    assert!(
        said.contains("no signer checked is listed by a workflow identity"),
        "{said}"
    );
    assert!(
        said.contains(&StandIn::identity_on("refs/heads/main")),
        "{said}"
    );
    assert_eq!(
        stand_in.connections(),
        connections,
        "verify opened a connection"
    );
}

// Requirement: A workflow identity is never told expired

#[test]
fn verified_a_day_after_its_certificates_life_it_is_not_expired() {
    let stand_in = StandIn::start();
    stand_in.back(Duration::from_secs(86_400));
    let envelope = signed_then_stopped(&stand_in);
    let made = bound(&stand_in)
        .verify(&envelope, &[main_listed()], SignedAs::Claim)
        .unwrap();
    assert_eq!((made.signer, made.expired), (main(), false));
}

// Requirement: An envelope of another form is refused unreached

#[test]
fn a_host_keys_envelope_is_refused_reaching_nothing() {
    let stand_in = StandIn::start();
    let envelope = Envelope::signed(
        IN_TOTO,
        provenance("published").payload(),
        timber_seams::Signature {
            signer: main(),
            keyid: String::new(),
            sig: vec![1, 2, 3],
            material: None,
        },
    );
    let (checked, said) =
        refused(bound(&stand_in).verify(&envelope, &[main_listed()], SignedAs::Claim));
    assert_eq!(checked, [main()]);
    assert!(
        said.contains("no signature carrying a certificate"),
        "{said}"
    );
    assert_eq!(stand_in.connections(), 0);
}

// Requirement: A workflow identity is listed by its identity

#[test]
fn a_keys_envelope_against_a_listing_that_names_no_ref_is_unreadable_naming_main() {
    let stand_in = StandIn::start();
    let envelope = Envelope::signed(
        IN_TOTO,
        provenance("published").payload(),
        timber_seams::Signature {
            signer: main(),
            keyid: String::new(),
            sig: vec![1, 2, 3],
            material: None,
        },
    );
    let answer = bound(&stand_in).verify(
        &envelope,
        &[listed(
            "main",
            "https://github.com/acme/shop/.github/workflows/ci.yml",
        )],
        SignedAs::Claim,
    );
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("a key's envelope against a listing naming no ref answered {answer:?}")
    };
    assert!(u.what.contains("signer main"), "{}", u.what);
    let said = u.said.unwrap_or_default();
    assert!(
        said.contains("https://github.com/acme/shop/.github/workflows/ci.yml names no ref"),
        "{said}"
    );
    assert_eq!(stand_in.connections(), 0);
}

#[test]
fn a_certificate_another_issuer_issued_is_refused_naming_github_actions_issuer() {
    let stand_in = StandIn::start();
    stand_in.issuing_for("https://token.ci.example.com");
    let envelope = signed_then_stopped(&stand_in);
    let (checked, said) =
        refused(bound(&stand_in).verify(&envelope, &[main_listed()], SignedAs::Claim));
    assert_eq!(checked, [main()]);
    assert!(
        said.contains(timber_command::profiles::signer::workflow::ISSUER),
        "{said}"
    );
    assert!(said.contains("https://token.ci.example.com"), "{said}");
}

// Requirement: The profile can be bound to verify only

#[test]
fn the_verify_only_profile_signs_nothing_and_verifies_alike() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in);
    let connections = stand_in.connections();
    let verifying = Workflow::verifying(stand_in.instance()).asking(stand_in.job());
    let what = absent(verifying.sign(&provenance("published"), &main()));
    assert!(what.contains("no identity is at hand"), "{what}");
    assert_eq!(
        verifying.verify(&envelope, &[main_listed()], SignedAs::Claim),
        bound(&stand_in).verify(&envelope, &[main_listed()], SignedAs::Claim)
    );
    assert_eq!(stand_in.connections(), connections);
}

// Requirement: The profile signs through the instance it is bound to

/// An envelope a GitHub Actions job signed under the public-good
/// instance counts under the given root, which reaches no service to tell
/// it, naming the run; and the stand-in's root, which names none of the
/// public-good instance's authority or logs, refuses it.
#[test]
fn an_envelope_a_job_signed_under_the_public_good_instance_is_refused_under_the_stand_ins_root() {
    let (envelope, identity, revision) = crate::keyless::public_good("ci");
    let ci = listed("ci", identity);
    let given =
        Workflow::verifying(timber_command::profiles::signer::workflow::Instance::public_good());
    let made = given
        .verify(&envelope, std::slice::from_ref(&ci), SignedAs::Claim)
        .unwrap();
    assert_eq!(
        made,
        timber_seams::Made {
            signer: SignerId::new("ci"),
            expired: false,
            ran: Some(timber_seams::Ran {
                branch: Some(timber_seams::Branch::new("main")),
                revision: Revision::new(revision),
            }),
            member: None,
        }
    );
    let stand_in = StandIn::start();
    let (checked, said) = refused(bound(&stand_in).verify(&envelope, &[ci], SignedAs::Claim));
    assert_eq!(checked, [SignerId::new("ci")]);
    assert!(said.contains(identity), "{said}");
    assert_eq!(stand_in.connections(), 0);
}

// Requirement: The signer group passes against a stand-in instance and in
// a job

/// Why the scenario of an expired identity is not one a workflow
/// identity plays.
const EXPIRED: &str = "a workflow identity has no standing that lapses: its certificate lives \
                       minutes and is told at the time the log gives it, never expired";

/// Why the scenario of a signer that cannot be reached is not one a
/// workflow identity plays.
const UNREACHABLE: &str = "a workflow identity's verify reaches no service; a service that \
                           cannot be reached at sign is the profile's own test";

/// Why the scenarios of a pinned domain are not ones a workflow identity
/// plays.
const NO_DOMAIN: &str = "a workflow identity verifies under no domain: it is told under the root \
                         of the Sigstore instance the host binds";

/// The signer group's rig over a fresh stand-in instance, the profile
/// bound to sign as `main` in a run of `ci.yml` on `main`.
struct StandInRig {
    stand_in: StandIn,
    signer: Workflow,
}

impl StandInRig {
    fn new() -> StandInRig {
        let stand_in = StandIn::start();
        stand_in.run_on(
            "refs/heads/main",
            timber_conformance::seams::signer::REVISION,
        );
        let signer = bound(&stand_in);
        StandInRig { stand_in, signer }
    }
}

impl timber_conformance::Rig for StandInRig {
    fn profile(&self) -> String {
        Workflow::source().profile
    }
}

impl timber_conformance::seams::signer::SignerRig for StandInRig {
    fn signer(&self) -> &dyn Signer {
        &self.signer
    }

    fn identity(&self) -> SignerId {
        main()
    }

    fn named(&self, identity: &SignerId) -> timber_seams::NamedSigner {
        listed(identity.as_str(), &StandIn::identity_on("refs/heads/main"))
    }

    fn ran(&self) -> Option<timber_seams::Ran> {
        Some(timber_seams::Ran {
            branch: Some(timber_seams::Branch::new("main")),
            revision: Revision::new(timber_conformance::seams::signer::REVISION),
        })
    }

    fn stranger(&self) -> timber_seams::NamedSigner {
        listed("a stranger", &StandIn::identity_on("refs/heads/stranger"))
    }

    fn no_identity(&self) {
        self.stand_in.take_the_token_away();
    }

    fn expire(&self, _: &SignerId) {
        timber_conformance::not_applicable(EXPIRED)
    }

    fn unreachable(&self) -> String {
        timber_conformance::not_applicable(UNREACHABLE)
    }

    fn offline(&self) {
        self.stand_in.stop();
    }

    fn signed_elsewhere(&self, _: &Claim) -> Envelope {
        timber_conformance::not_applicable(NO_DOMAIN)
    }

    fn revoke(&self) {
        timber_conformance::not_applicable(NO_DOMAIN)
    }
}

#[test]
fn the_workflow_identity_keeps_the_signers_contract() {
    use timber_conformance::seams::signer;
    let report = timber_conformance::run(signer::GROUP, &signer::scenarios(), &|| {
        Box::new(StandInRig::new())
    });
    report.assert();
    assert_eq!(report.profile, "workflow identity");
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
            ("a domain the policy does not pin", NO_DOMAIN),
            ("a key revoked since it signed", NO_DOMAIN),
        ],
        "{report}"
    );
}

// Requirement: verify tells the merge queue's record as its workflow's

/// The task that the merge queue's record is of.
const TASK: &str = "cli:dist";

/// The merge queue's signer, whose workflow signs as `identity`.
fn forge(identity: String) -> NamedSigner {
    NamedSigner {
        id: SignerId::new("forge"),
        verified_by: identity,
        kinds: vec![ClaimKind::Verdict],
        checks: vec![Check::new(TASK)],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The verdict of [`TASK`] that the merge queue's workflow on main signed as
/// `forge`, its envelope read from the bytes it was written in.
fn queues_verdict(stand_in: &StandIn) -> Verdict {
    stand_in.runs("sluice.yml");
    let build = BuildId::new(Digest::of(b"the inputs").hex());
    let run = ran("4f2a9c1", build.as_str(), &[(TASK, Outcome::Pass)]);
    let signer = SignerId::new("forge");
    let envelope = Workflow::new(signer.clone(), stand_in.instance())
        .asking(stand_in.job())
        .sign_statement(run, &signer)
        .unwrap();
    Verdict {
        check: Check::new(TASK),
        build,
        outcome: Outcome::Pass,
        signer,
        envelope: Envelope::read(envelope.written()).unwrap(),
        found: "the merge queue's record".into(),
        files: vec![],
        replays: vec![],
    }
}

#[test]
fn the_merge_queues_record_is_told_as_its_workflows_run_on_main() {
    let stand_in = StandIn::start();
    let verdict = queues_verdict(&stand_in);
    let asked = stand_in.asked().len();
    let workflow = Workflow::verifying(stand_in.instance());
    assert_eq!(
        workflow.verify(
            &verdict.envelope,
            &[forge(stand_in.identity())],
            SignedAs::Result
        ),
        Ok(Made {
            signer: SignerId::new("forge"),
            expired: false,
            ran: Some(Ran {
                branch: Some(Branch::new("main")),
                revision: Revision::new("4f2a9c1"),
            }),
            member: None,
        })
    );
    assert_eq!(stand_in.asked().len(), asked, "verify reached a service");
}

/// The workflow whose signature on its own record is good is given as a policy
/// would list it, and none for a payload that it did not sign.
#[test]
fn the_merge_queues_workflow_is_given_as_a_policy_lists_it() {
    let stand_in = StandIn::start();
    let envelope = queues_verdict(&stand_in).envelope;
    let workflow = Workflow::verifying(stand_in.instance());
    let given = workflow.listing_of(&envelope, SignedAs::Result);
    assert_eq!(given, Some(stand_in.identity()));
    let changed = envelope.changed(|held| held.payload.push(b' '));
    assert_eq!(workflow.listing_of(&changed, SignedAs::Result), None);
}

/// A policy that lists nobody of the merge queue's name is given the lines
/// that would name its workflow, and one that lists another workflow under
/// that name is given none.
#[test]
fn a_refusal_gives_the_line_that_would_name_the_merge_queues_workflow() {
    let stand_in = StandIn::start();
    let verdict = queues_verdict(&stand_in);
    let bound: Vec<Box<dyn Signer>> = vec![Box::new(Workflow::verifying(stand_in.instance()))];
    let at = Revision::new("4f2a9c1");
    let why = |signers: &[NamedSigner]| {
        let own = timber_verify::names::Own::of((
            || Ok(Some(timber_fakes::address())),
            || Ok(timber_seams::Taken::default()),
        ));
        uncounted(&bound, &own, (&at, signers), None, Recorded::from(&verdict))
            .unwrap()
            .to_string()
    };
    let identity = stand_in.identity();
    let unlisted = why(&[]);
    let line = format!(
        "It was made by {identity}: read that workflow and who may change it first. To name it, \
         write under [signers.forge]: workflow = \"{identity}\", kinds = [\"verdict\"], \
         checks = [\"{TASK}\"]"
    );
    assert!(unlisted.contains(&line), "{unlisted}");
    let other = why(&[forge(identity.replace("sluice.yml", "other.yml"))]);
    assert!(
        other.contains("NOT the workflow listed for forge"),
        "{other}"
    );
    assert!(!other.contains("write under"), "{other}");
}
