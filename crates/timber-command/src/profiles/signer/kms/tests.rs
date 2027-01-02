//! The key service signer holds its key and its reach and nothing else,
//! and every kind of it reads a listing with no request; bound to reach no
//! service it answers as timber-verify's half, whose tests those answers
//! are; its answers through KMS are `tests/profiles/kms_signer.rs`'s, over
//! a stand-in for KMS.

use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::SigningKey;
use serde_json::json;
use timber_seams::{BuildId, ClaimKind, Digest, Revision, SignedAs};

use super::*;

const ARN: &str = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

/// A report of what an installation runs, the claim status reads.
fn report() -> Claim {
    let report = Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Report,
        revision: Revision::new("4f2a9c1"),
        build: Some(BuildId::new("b7e1")),
        body: json!({ "installation": "production" }),
    };
    report.naming(&timber_seams::Origin::NONE, None)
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
        installations: None,
        machines: None,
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
    match Kms::verifying().reaching(reach.clone()).verify(
        &p256_signed(&report()),
        &[broken],
        SignedAs::Claim,
    ) {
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

// Requirement (principal-keys): An owner adds a machine's key in a cloud
// key service

/// [`public_keys_from`] of a key whose material KMS made.
pub(crate) fn public_keys(
    seed: u8,
    spec: &'static str,
    usage: &'static str,
) -> (Reach, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    public_keys_from(seed, spec, usage, "AWS_KMS")
}

/// A stand-in for KMS that answers GetPublicKey for every key with the
/// P-256 key made from `seed`, and DescribeKey with that key enabled, of
/// `spec`, `usage` and `origin`, and the count of the requests it was sent.
pub(crate) fn public_keys_from(
    seed: u8,
    spec: &'static str,
    usage: &'static str,
    origin: &'static str,
) -> (Reach, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use aws_credential_types::Credentials;
    use aws_sdk_kms::config::SharedCredentialsProvider;
    use aws_smithy_http_client::test_util::infallible_client_fn;
    use base64::Engine as _;
    use p256::pkcs8::EncodePublicKey;

    let der = SigningKey::from_slice(&[seed; 32])
        .unwrap()
        .verifying_key()
        .to_public_key_der()
        .unwrap();
    let public = base64::engine::general_purpose::STANDARD.encode(der.as_bytes());
    let sent = Arc::new(AtomicUsize::new(0));
    let counted = sent.clone();
    let http = infallible_client_fn(move |request: http::Request<_>| {
        counted.fetch_add(1, Ordering::SeqCst);
        let asked = request
            .headers()
            .get("x-amz-target")
            .and_then(|t| t.to_str().ok())
            .unwrap_or_default()
            .to_string();
        let body = if asked == "TrentService.GetPublicKey" {
            json!({
                "KeyId": ARN,
                "PublicKey": public,
                "KeySpec": spec,
                "CustomerMasterKeySpec": spec,
                "KeyUsage": usage,
            })
        } else if asked == "TrentService.DescribeKey" {
            json!({"KeyMetadata": {
                "KeyId": ARN,
                "Arn": ARN,
                "KeySpec": spec,
                "CustomerMasterKeySpec": spec,
                "KeyUsage": usage,
                "KeyState": "Enabled",
                "Origin": origin,
            }})
        } else {
            json!({})
        };
        http::Response::builder()
            .status(200)
            .header("content-type", "application/x-amz-json-1.1")
            .body(body.to_string())
            .unwrap()
    });
    let reach = Reach::Given {
        credentials: SharedCredentialsProvider::new(Credentials::for_tests()),
        http,
        endpoint: Some("https://kms.stand-in.invalid".into()),
    };
    (reach, sent)
}

#[test]
fn a_p256_keys_public_half_is_read_as_an_openssh_ecdsa_key() {
    let (reach, count) = public_keys(7, "ECC_NIST_P256", "SIGN_VERIFY");
    let line = Kms::verifying()
        .reaching(reach)
        .public_key(&KeyArn::parse(ARN).unwrap())
        .unwrap();
    let point = SigningKey::from_slice(&[7; 32])
        .unwrap()
        .verifying_key()
        .to_encoded_point(false);
    let expected = ssh_key::PublicKey::new(
        ssh_key::public::KeyData::Ecdsa(ssh_key::public::EcdsaPublicKey::NistP256(point)),
        "",
    );
    assert_eq!(line, expected.to_openssh().unwrap());
    assert!(
        line.starts_with("ecdsa-sha2-nistp256 AAAAE2VjZHNh"),
        "{line}"
    );
    assert_eq!(
        sent(&count),
        2,
        "the read asked KMS for more than the key's metadata and its half"
    );
}

#[test]
fn a_key_of_another_spec_or_usage_is_refused_naming_the_key_and_its_spec() {
    for (spec, usage, named) in [
        ("RSA_2048", "SIGN_VERIFY", "the key spec RSA_2048"),
        (
            "ECC_NIST_P256",
            "ENCRYPT_DECRYPT",
            "the key usage ENCRYPT_DECRYPT",
        ),
    ] {
        let (reach, _) = public_keys(7, spec, usage);
        let answer = Kms::verifying()
            .reaching(reach)
            .public_key(&KeyArn::parse(ARN).unwrap());
        let Err(SeamError::Refused(refused)) = &answer else {
            panic!("a key of {spec} for {usage} answered {answer:?}");
        };
        let said = refused.said.as_deref().unwrap_or_default();
        assert!(said.contains(ARN), "{said}");
        assert!(said.contains(named), "{said}");
    }
}

/// A reach to KMS out of reach: its address closes each connection
/// before a byte of an answer, as many as the SDK's attempts.
pub(crate) fn out_of_reach() -> Reach {
    use aws_credential_types::Credentials;
    use aws_sdk_kms::config::SharedCredentialsProvider;

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || listener.incoming().take(3).for_each(drop));
    Reach::Given {
        credentials: SharedCredentialsProvider::new(Credentials::for_tests()),
        http: https(),
        endpoint: Some(format!("http://127.0.0.1:{port}")),
    }
}

#[test]
fn kms_out_of_reach_is_unreadable_with_the_sdks_words() {
    let answer = Kms::verifying()
        .reaching(out_of_reach())
        .public_key(&KeyArn::parse(ARN).unwrap());
    let Err(SeamError::Unreadable(unreadable)) = &answer else {
        panic!("KMS out of reach answered {answer:?}");
    };
    assert_eq!(unreadable.source, Kms::source());
    assert!(unreadable.what.contains(ARN), "{unreadable:?}");
    assert!(
        unreadable
            .said
            .as_deref()
            .is_some_and(|said| !said.is_empty()),
        "{unreadable:?}"
    );
    let answer = Kms::verifying()
        .reaching(Reach::None)
        .public_key(&KeyArn::parse(ARN).unwrap());
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
}

// Requirement (key-service-signer): A listing that carries its key's
// public half is told by it

/// The signer `machines`'s listing of the machine `mac-1`'s key `ARN`,
/// carrying the public half of the P-256 key made from `seed`, as the
/// trust domain's ledger holds it.
fn carrying(seed: u8) -> NamedSigner {
    let point = SigningKey::from_slice(&[seed; 32])
        .unwrap()
        .verifying_key()
        .to_encoded_point(false);
    let line = ssh_key::PublicKey::new(
        ssh_key::public::KeyData::Ecdsa(ssh_key::public::EcdsaPublicKey::NistP256(point)),
        "",
    )
    .to_openssh()
    .unwrap();
    NamedSigner {
        machines: Some(timber_seams::Machines {
            root: "local".into(),
            domain: Digest::of(b"the local domain's first entry"),
            machine: Some(timber_seams::ListedMachine {
                name: "mac-1".into(),
                id: Digest::of(b"mac-1's first key event"),
                key: timber_seams::domain::KeyLine::new(line),
            }),
        }),
        ..listed("machines", ARN)
    }
}

/// The signing, the verify-only and the unreaching profile each tell an
/// envelope by the public half a listing carries, before the key listed
/// ahead of it whose half KMS would give. The two that reach KMS ask it
/// once, where the key was made, and the unreaching one asks nothing.
#[test]
fn a_carried_public_half_is_told_asking_kms_only_where_the_key_was_made() {
    let (reach, count) = public_keys(7, "ECC_NIST_P256", "SIGN_VERIFY");
    let signers = [listed("fleet", ARN), carrying(7)];
    for (profile, asked) in every_kind(|| reach.clone()).into_iter().zip([1, 2, 2]) {
        assert_eq!(
            profile.verify(&p256_signed(&report()), &signers, SignedAs::Claim),
            Ok(Made {
                signer: SignerId::new("machines"),
                expired: false,
                ran: None,
                member: None,
            })
        );
        assert_eq!(sent(&count), asked, "{profile:?}");
    }
}

/// A listing's public half, which a ledger holds a revocation by: the one
/// that the listing carries, with nothing reached, or KMS's own; unreadable
/// naming the key where KMS is out of reach, and none for a listing of
/// another form.
#[test]
fn a_listings_public_half_is_the_one_it_carries_or_kmss_own() {
    let (reach, count) = public_keys(7, "ECC_NIST_P256", "SIGN_VERIFY");
    let kms = Kms::verifying().reaching(reach);
    let carried = kms.public_half(&carrying(9)).unwrap().unwrap();
    assert_eq!(sent(&count), 0, "a carried half reached KMS");
    let own = kms.public_half(&listed("fleet", ARN)).unwrap().unwrap();
    assert_eq!(sent(&count), 1);
    let line = |seed| {
        let listing = carrying(seed);
        listing.machines.unwrap().machine.unwrap().key
    };
    assert_eq!((carried, own), (line(9), line(7)));
    assert_eq!(
        kms.public_half(&listed("desk", "ssh-ed25519 AAAA")),
        Ok(None)
    );
    let answer = Kms::verifying()
        .reaching(Reach::None)
        .public_half(&listed("fleet", ARN));
    match answer {
        Err(SeamError::Unreadable(u)) => assert!(u.what.contains(ARN), "{u:?}"),
        other => panic!("a half out of reach answered {other:?}"),
    }
}

// Requirement: The signer signs a note

/// A key in KMS is a P-256 key: each kind of the profile refuses a note's
/// key and its sign naming `ecdsa-sha2-nistp256`, and none reaches the
/// stand-in.
#[test]
fn a_note_is_refused_naming_the_key_as_ecdsa_and_reaches_no_service() {
    let (reach, count) = counting();
    let fleet = timber_seams::SignerId::new("fleet");
    let text = "boomdrive.dev/timber/d1\n3\nbQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=\n";
    for profile in every_kind(|| reach.clone()) {
        let answers = [
            profile.note_key(&fleet).map(|_| ()),
            profile.sign_note(&fleet, text).map(|_| ()),
        ];
        for answer in answers {
            match answer {
                Err(timber_seams::SeamError::Refused(r)) => {
                    let said = r.said.unwrap_or_default();
                    assert!(said.contains("ecdsa-sha2-nistp256"), "{said}");
                }
                other => panic!("a note of a key in KMS answered {other:?}"),
            }
        }
    }
    assert_eq!(sent(&count), 0, "a request reached the stand-in");
}
