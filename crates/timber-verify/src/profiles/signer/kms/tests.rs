//! The key service's verify half, which reaches no service: a P-256
//! signature against a listed key is unreadable naming the key, another
//! profile's envelope refused, and every sign absent, each with nothing to
//! reach KMS through.

use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::SigningKey;
use serde_json::json;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};
use timber_seams::{BuildId, ClaimKind, Digest, Revision, SignedAs, IN_TOTO};

use super::*;
use crate::profiles::signer::host_key::{pae, NAMESPACE};

const ARN: &str = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

/// A report of what an installation runs, the claim status reads.
fn report() -> Claim {
    Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Report,
        revision: Revision::new("4f2a9c1"),
        build: Some(BuildId::new("b7e1")),
        body: json!({ "installation": "production" }),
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
        installations: None,
        machines: None,
    }
}

#[test]
fn reaching_no_service_a_p256_signature_against_a_listed_key_is_unreadable_naming_it() {
    let envelope = p256_signed(&report());
    let signers = [
        listed("laptop", "ssh-ed25519 AAAA laptop"),
        listed("fleet", ARN),
    ];
    // The half holds no HTTP client, no credentials and no endpoint: the
    // answer is made with nothing to reach KMS through.
    {
        match Kms.verify(&envelope, &signers, SignedAs::Claim) {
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
fn reaching_no_service_a_host_keys_envelope_is_refused_unreached() {
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let laptop = SignerId::new("laptop");
    let payload = report().payload();
    let sig = key
        .sign(NAMESPACE, HashAlg::Sha512, &pae(IN_TOTO, &payload))
        .and_then(|sig| sig.to_pem(LineEnding::LF))
        .unwrap();
    let envelope = Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: laptop.clone(),
            keyid: String::new(),
            sig: sig.into_bytes(),
            material: None,
        },
    );
    let signers = [
        listed("fleet", ARN),
        listed("laptop", &key.public_key().to_openssh().unwrap()),
    ];
    match Kms.verify(&envelope, &signers, SignedAs::Claim) {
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
fn reaching_no_service_every_sign_is_absent_in_the_decisions_words() {
    // The profile that status and prune bind, and the page.
    {
        for identity in [SignerId::new(ARN), SignerId::new("laptop")] {
            match Kms.sign(&report(), &identity) {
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

#[test]
fn a_key_arn_listed_is_read_whether_or_not_it_parses() {
    for verified_by in [ARN, "arn:aws:kms:us-east-1:key"] {
        assert!(Kms.reads(&listed("fleet", verified_by)), "{verified_by}");
    }
    match Kms.verify(
        &p256_signed(&report()),
        &[listed("fleet", "arn:aws:kms:us-east-1:key")],
        SignedAs::Claim,
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, Kms::source());
            assert_eq!(u.what, "the key the policy lists for the signer fleet");
        }
        other => panic!("verify answered {other:?}, not unreadable"),
    }
}

#[test]
fn listings_that_are_no_kms_key_arn_are_not_read() {
    for verified_by in ["hello", "ssh-ed25519 AAAA host@laptop"] {
        assert!(!Kms.reads(&listed("x", verified_by)), "{verified_by}");
    }
}

// Requirement: A listing that carries its key's public half is told by it

/// The P-256 key made from `seed`'s public half as one OpenSSH line, as
/// the trust domain's ledger holds a KMS key's.
fn p256_line(seed: u8) -> String {
    let key = SigningKey::from_slice(&[seed; 32]).unwrap();
    let point = key.verifying_key().to_encoded_point(false);
    ssh_key::PublicKey::new(
        ssh_key::public::KeyData::Ecdsa(ssh_key::public::EcdsaPublicKey::NistP256(point)),
        "",
    )
    .to_openssh()
    .unwrap()
}

/// The signer `machines`'s listing of the machine `mac-1`'s key `ARN`,
/// carrying `half` as the key's public half.
fn carrying(half: &str) -> NamedSigner {
    NamedSigner {
        machines: Some(timber_seams::Machines {
            root: "local".into(),
            domain: Digest::of(b"the local domain's first entry"),
            machine: Some(timber_seams::ListedMachine {
                name: "mac-1".into(),
                id: Digest::of(b"mac-1's first key event"),
                key: timber_seams::domain::KeyLine::new(half),
            }),
        }),
        ..listed("machines", ARN)
    }
}

#[test]
fn a_carried_public_half_tells_with_no_service() {
    let signers = [listed("fleet", ARN), carrying(&p256_line(7))];
    // The half holds no HTTP client, no credentials and no endpoint: the
    // answer is made with nothing to reach KMS through.
    assert_eq!(
        Kms.verify(&p256_signed(&report()), &signers, SignedAs::Claim),
        Ok(Made {
            signer: SignerId::new("machines"),
            expired: false,
            ran: None,
            member: None,
        })
    );
}

#[test]
fn a_carried_half_of_another_key_is_refused() {
    match Kms.verify(
        &p256_signed(&report()),
        &[carrying(&p256_line(9))],
        SignedAs::Claim,
    ) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, Kms::source());
            assert_eq!(
                r.why,
                Why::NoNamedSigner {
                    checked: vec![SignerId::new("machines")],
                }
            );
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

#[test]
fn a_carried_half_of_no_p256_key_is_unreadable() {
    let ed25519 = PrivateKey::random(&mut OsRng, Algorithm::Ed25519)
        .unwrap()
        .public_key()
        .to_openssh()
        .unwrap();
    match Kms.verify(
        &p256_signed(&report()),
        &[carrying(&ed25519)],
        SignedAs::Claim,
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, Kms::source());
            assert_eq!(
                u.what,
                format!("the key {ARN} the policy lists for the signer machines")
            );
            let said = u.said.unwrap_or_default();
            assert!(said.contains("ssh-ed25519"), "{said}");
            assert!(said.contains("a P-256 key"), "{said}");
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}
