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

/// `id` listed by the workflow identity `identity`, for every kind.
fn listed(id: &str, identity: &str) -> timber_seams::NamedSigner {
    timber_seams::NamedSigner {
        id: SignerId::new(id),
        verified_by: identity.into(),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
        checks: vec![],
        root: None,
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

fn on_main() -> Option<timber_seams::Ran> {
    Some(timber_seams::Ran {
        branch: Some(timber_seams::Branch::new("main")),
        revision: Revision::new("4f2a9c1"),
    })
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
fn verified_with_every_service_gone_names_main_and_its_run_on_main() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in);
    let connections = stand_in.connections();
    let made = bound(&stand_in)
        .verify(&envelope, &[main_listed()])
        .unwrap();
    assert_eq!(
        made,
        timber_seams::Made {
            signer: main(),
            expired: false,
            ran: on_main(),
            member: None,
        }
    );
    assert_eq!(
        stand_in.connections(),
        connections,
        "verify opened a connection"
    );
}

#[test]
fn a_run_of_a_tag_is_a_run_on_no_branch() {
    let stand_in = StandIn::start();
    stand_in.run_on("refs/tags/v1.0.0", "4f2a9c1");
    let envelope = signed_then_stopped(&stand_in);
    let made = bound(&stand_in)
        .verify(
            &envelope,
            &[listed("release", &StandIn::identity_on("refs/tags/v1.0.0"))],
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
        Workflow::verifying(stand_in.instance_under_another_authority())
            .verify(&envelope, &[main_listed()]),
    );
    assert_eq!(checked, [main()]);
    assert!(said.contains("for main: "), "{said}");
    assert!(said.contains(&stand_in.identity()), "{said}");
    assert!(said.to_lowercase().contains("chain"), "{said}");
}

#[test]
fn an_entry_the_log_does_not_hold_is_refused() {
    let stand_in = StandIn::start();
    let mut envelope = signed_then_stopped(&stand_in);
    let material = envelope.signatures[0].material.as_mut().unwrap();
    material["tlogEntries"][0]["inclusionProof"]["rootHash"] = json!(STANDARD.encode([0u8; 32]));
    let (checked, said) = refused(bound(&stand_in).verify(&envelope, &[main_listed()]));
    assert_eq!(checked, [main()]);
    assert!(said.to_lowercase().contains("root"), "{said}");
}

#[test]
fn a_payload_changed_after_signing_is_refused() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in);
    let changed = Envelope {
        payload: provenance("published twice").payload(),
        ..envelope
    };
    let (checked, _) = refused(bound(&stand_in).verify(&changed, &[main_listed()]));
    assert_eq!(checked, [main()]);
}

// Requirement: verify tells a signature by the identity its certificate
// names

#[test]
fn the_name_the_envelope_gives_decides_nothing() {
    let stand_in = StandIn::start();
    let mut envelope = signed_then_stopped(&stand_in);
    envelope.signatures[0].signer = SignerId::new("desk");
    let desk = listed(
        "desk",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl desk",
    );
    let made = bound(&stand_in)
        .verify(&envelope, &[desk, main_listed()])
        .unwrap();
    assert_eq!(made.signer, main());
}

#[test]
fn the_same_workflow_on_another_branch_is_refused_naming_its_identity() {
    let stand_in = StandIn::start();
    stand_in.run_on("refs/heads/dev", "9e0b2d4");
    let envelope = signed_then_stopped(&stand_in);
    let (checked, said) = refused(bound(&stand_in).verify(&envelope, &[main_listed()]));
    assert_eq!(checked, [main()]);
    assert!(
        said.contains(&StandIn::identity_on("refs/heads/dev")),
        "{said}"
    );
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
    let (checked, said) = refused(bound(&stand_in).verify(&envelope, &[desk]));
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
        .verify(&envelope, &[main_listed()])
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
    let (checked, said) = refused(bound(&stand_in).verify(&envelope, &[main_listed()]));
    assert_eq!(checked, [main()]);
    assert!(
        said.contains("no signature carrying a certificate"),
        "{said}"
    );
    assert_eq!(stand_in.connections(), 0);
}

// Requirement: A workflow identity is listed by its identity

#[test]
fn a_listing_that_names_no_ref_is_unreadable_naming_main() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in);
    let answer = bound(&stand_in).verify(
        &envelope,
        &[listed(
            "main",
            "https://github.com/acme/shop/.github/workflows/ci.yml",
        )],
    );
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("a listing naming no ref answered {answer:?}")
    };
    assert!(u.what.contains("signer main"), "{}", u.what);
    assert!(u.said.unwrap_or_default().contains("names no ref"));
}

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
    let (checked, said) = refused(bound(&stand_in).verify(&envelope, &[main_listed()]));
    assert_eq!(checked, [main()]);
    assert!(
        said.contains(timber::profiles::signer::workflow::ISSUER),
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
        verifying.verify(&envelope, &[main_listed()]),
        bound(&stand_in).verify(&envelope, &[main_listed()])
    );
    assert_eq!(stand_in.connections(), connections);
}

// Requirement: The profile signs through the instance it is bound to

#[test]
fn the_given_instance_and_another_stand_in_refuse_the_stand_ins_signature() {
    let stand_in = StandIn::start();
    let envelope = signed_then_stopped(&stand_in);
    let given = Workflow::verifying(timber::profiles::signer::workflow::Instance::public_good());
    let (checked, _) = refused(given.verify(&envelope, &[main_listed()]));
    assert_eq!(checked, [main()]);
    let other = StandIn::start();
    let (checked, _) =
        refused(Workflow::verifying(other.instance()).verify(&envelope, &[main_listed()]));
    assert_eq!(checked, [main()]);
}

/// An envelope a GitHub Actions job signed under the public-good
/// instance counts under the given root, which reaches no service to tell
/// it, naming the run; and the stand-in's root, which names none of the
/// public-good instance's authority or logs, refuses it.
#[test]
fn an_envelope_a_job_signed_under_the_public_good_instance_is_refused_under_the_stand_ins_root() {
    let (envelope, identity, revision) = crate::keyless::public_good("ci");
    let ci = listed("ci", identity);
    let given = Workflow::verifying(timber::profiles::signer::workflow::Instance::public_good());
    let made = given.verify(&envelope, std::slice::from_ref(&ci)).unwrap();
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
    let (checked, said) = refused(bound(&stand_in).verify(&envelope, &[ci]));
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

/// Why the scenario of a root that rotated is not one a workflow
/// identity plays.
const NO_ROOT: &str = "a workflow identity verifies under the root of the Sigstore instance the \
                       host binds, read once when it is bound, and under no root a policy names";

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

    fn rotate(&self) {
        timber_conformance::not_applicable(NO_ROOT)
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
            ("a root that rotated", NO_ROOT),
        ],
        "{report}"
    );
}
