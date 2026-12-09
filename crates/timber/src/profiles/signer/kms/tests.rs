//! The key service signer holds its key and its reach and nothing else,
//! and bound to reach no service it answers without a request; its
//! answers through KMS are `tests/profiles/kms_signer.rs`'s, over a
//! stand-in for KMS.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::SigningKey;
use serde_json::json;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use tempfile::TempDir;
use timber_seams::{BuildId, ClaimKind, Digest, Revision};

use super::*;
use crate::profiles::signer::host_key::HostKey;

const ARN: &str = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

#[test]
fn the_profile_holds_its_key_and_its_reach_and_nothing_else() {
    let key = KeyArn::parse(ARN).unwrap();
    let Kms { signing, reach } = Kms::new(key.clone());
    assert_eq!(signing, Some(key.clone()));
    assert!(matches!(reach, Reach::Host));
    let Kms { signing, reach } = Kms::verifying();
    assert_eq!(signing, None);
    assert!(matches!(reach, Reach::Host));
    assert_eq!(Kms::new(key.clone()).key(), Some(&key));
    let Kms { signing, reach } = Kms::verifying().reaching(Reach::None);
    assert_eq!(signing, None);
    assert!(matches!(reach, Reach::None));
}

/// A report of what an environment runs, the claim status reads.
fn report() -> Claim {
    Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Report,
        revision: Revision::new("4f2a9c1"),
        build: Some(BuildId::new("b7e1")),
        body: json!({ "environment": "production" }),
    }
}

/// `claim` in an envelope signed with a P-256 key, as KMS signs one, its
/// signature naming `ARN`.
fn p256_signed(claim: &Claim) -> Envelope {
    let key = SigningKey::from_slice(&[7; 32]).unwrap();
    let payload = claim.payload();
    let sig: p256::ecdsa::Signature = key.sign(&pae(IN_TOTO, &payload));
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new(ARN),
            keyid: ARN.into(),
            sig: sig.to_der().as_bytes().to_vec(),
            material: None,
        },
    )
}

/// The signer `id`, listed by `verified_by`.
fn listed(id: &str, verified_by: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: verified_by.into(),
        kinds: Vec::new(),
        checks: Vec::new(),
        root: None,
    }
}

#[test]
fn bound_to_reach_no_service_a_p256_signature_against_a_listed_key_is_unreadable_naming_it() {
    let envelope = p256_signed(&report());
    let signers = [
        listed("laptop", "ssh-ed25519 AAAA laptop"),
        listed("fleet", ARN),
    ];
    // Reach::None holds no HTTP client, no credentials and no endpoint:
    // the answer is made with nothing to reach KMS through.
    for profile in [
        Kms::verifying().reaching(Reach::None),
        Kms::new(KeyArn::parse(ARN).unwrap()).reaching(Reach::None),
    ] {
        match profile.verify(&envelope, &signers) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, Kms::source());
                assert_eq!(
                    u.what,
                    format!("the key {ARN} the policy lists for the signer fleet")
                );
                assert_eq!(
                    u.said.as_deref(),
                    Some(
                        "status reaches no key service, and a key-service signer's public half \
                         is read from the service until the policy carries it"
                    )
                );
            }
            other => panic!("answered {other:?}, not unreadable naming the key"),
        }
    }
}

#[test]
fn bound_to_reach_no_service_a_host_keys_envelope_is_refused_unreached() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("host");
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    key.write_openssh_file(&path, LineEnding::LF).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let laptop = SignerId::new("laptop");
    let envelope = HostKey::new(laptop.clone(), &path)
        .sign(&report(), &laptop)
        .unwrap();
    let signers = [
        listed("fleet", ARN),
        listed("laptop", &key.public_key().to_openssh().unwrap()),
    ];
    match Kms::verifying()
        .reaching(Reach::None)
        .verify(&envelope, &signers)
    {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, Kms::source());
            assert_eq!(
                r.why,
                Why::NoNamedSigner {
                    checked: vec![SignerId::new("fleet"), laptop],
                }
            );
            let said = r.said.unwrap_or_default();
            assert!(said.contains("not a DER-encoded ECDSA signature"), "{said}");
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

#[test]
fn bound_to_reach_no_service_every_sign_is_absent_in_the_decisions_words() {
    let key = KeyArn::parse(ARN).unwrap();
    // The first is the profile that status and prune bind.
    for profile in [
        Kms::verifying().reaching(Reach::None),
        Kms::new(key.clone()).reaching(Reach::None),
    ] {
        for identity in [SignerId::new(ARN), SignerId::new("laptop")] {
            match profile.sign(&report(), &identity) {
                Err(SeamError::Absent(a)) => {
                    assert_eq!(a.source, Kms::source());
                    assert_eq!(
                        a.what,
                        format!(
                            "identity {identity}: no identity is at hand, since status reaches \
                             no key service"
                        )
                    );
                }
                other => panic!("signing as {identity} answered {other:?}, not absent"),
            }
        }
    }
}

// Requirement: The profile reads a listing that is a KMS key ARN

/// A stand-in for KMS that answers every request with a server error,
/// and the count of the requests it was sent.
fn counting() -> (Reach, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use aws_credential_types::Credentials;
    use aws_sdk_kms::config::SharedCredentialsProvider;
    use aws_smithy_http_client::test_util::infallible_client_fn;

    let sent = Arc::new(AtomicUsize::new(0));
    let counted = sent.clone();
    let http = infallible_client_fn(move |_: http::Request<_>| {
        counted.fetch_add(1, Ordering::SeqCst);
        http::Response::builder()
            .status(500)
            .body("{}".to_string())
            .unwrap()
    });
    let reach = Reach::Given {
        credentials: SharedCredentialsProvider::new(Credentials::for_tests()),
        http,
        endpoint: Some("https://kms.stand-in.invalid".into()),
    };
    (reach, sent)
}

/// The signing, the verify-only and the unreaching profile, the first two
/// reaching the stand-in `reach`.
fn every_kind(reach: impl Fn() -> Reach) -> [Kms; 3] {
    [
        Kms::new(KeyArn::parse(ARN).unwrap()).reaching(reach()),
        Kms::verifying().reaching(reach()),
        Kms::verifying().reaching(Reach::None),
    ]
}

fn sent(count: &std::sync::atomic::AtomicUsize) -> usize {
    count.load(std::sync::atomic::Ordering::SeqCst)
}

#[test]
fn a_key_arn_listed_is_read_and_reaches_no_service() {
    let (reach, count) = counting();
    let listing = listed(
        "fleet",
        "arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab",
    );
    for profile in every_kind(|| reach.clone()) {
        assert!(profile.reads(&listing));
    }
    assert_eq!(sent(&count), 0, "a request reached the stand-in");
}

#[test]
fn a_broken_key_arn_is_read_and_verify_names_it() {
    let (reach, count) = counting();
    let broken = listed("fleet", "arn:aws:kms:us-east-1:key");
    for profile in every_kind(|| reach.clone()) {
        assert!(profile.reads(&broken));
    }
    match Kms::verifying()
        .reaching(reach.clone())
        .verify(&p256_signed(&report()), &[broken])
    {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, Kms::source());
            assert_eq!(u.what, "the key the policy lists for the signer fleet");
        }
        other => panic!("verify answered {other:?}, not unreadable"),
    }
    assert_eq!(sent(&count), 0, "a request reached the stand-in");
}

#[test]
fn listings_that_are_no_kms_key_arn_are_not_read() {
    let (reach, count) = counting();
    for verified_by in ["hello", "ssh-ed25519 AAAA host@laptop"] {
        for profile in every_kind(|| reach.clone()) {
            assert!(!profile.reads(&listed("x", verified_by)), "{verified_by}");
        }
    }
    assert_eq!(sent(&count), 0, "a request reached the stand-in");
}
