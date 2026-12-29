//! A security key's and a passkey's signature read from OpenSSH's own
//! published examples, in `openssh/`, whose README names their origin and
//! their license. Each marks a touch. They are signed in OpenSSH's namespace
//! `unittest`, so they show how a signature is read, and that timber's own
//! namespaces take none of them. No test signs with such a key
//! (no-gate-task-signs-with-a-persons-key).

use timber_core::domain::NAMESPACE;
use weir_sign::{Refusal, Touch};

/// What OpenSSH signed in each example.
const SIGNED: &[u8] = include_bytes!("openssh/signed-data");

/// The namespace that OpenSSH signed each example in.
const UNITTEST: &str = include_str!("openssh/namespace");

/// Each example: its name, its public key's line and its signature.
const EXAMPLES: [(&str, &str, &str); 3] = [
    (
        "ed25519_sk",
        include_str!("openssh/ed25519_sk.pub"),
        include_str!("openssh/ed25519_sk.sig"),
    ),
    (
        "ecdsa_sk",
        include_str!("openssh/ecdsa_sk.pub"),
        include_str!("openssh/ecdsa_sk.sig"),
    ),
    (
        "ecdsa_sk_webauthn",
        include_str!("openssh/ecdsa_sk_webauthn.pub"),
        include_str!("openssh/ecdsa_sk_webauthn.sig"),
    ),
];

fn public(line: &str) -> weir_sign::PublicKey {
    weir_sign::PublicKey::from_openssh(line).unwrap()
}

#[test]
fn each_published_signature_holds_with_its_touch_and_names_its_key() {
    for (name, line, signature) in EXAMPLES {
        let key = public(line);
        assert_eq!(
            weir_sign::verify(UNITTEST, &key, SIGNED, signature),
            Ok(Touch::Yes),
            "{name}"
        );
        let signer = weir_sign::signing_key(signature).expect("it names its key");
        assert_eq!(signer.key_data(), key.key_data(), "{name}");
    }
}

#[test]
fn a_published_signature_over_other_bytes_or_by_another_key_does_not_hold() {
    for (at, (name, line, signature)) in EXAMPLES.into_iter().enumerate() {
        let changed = [SIGNED, b"."].concat();
        let answer = weir_sign::verify(UNITTEST, &public(line), &changed, signature);
        assert!(answer.is_err(), "{name}: {answer:?}");
        let (_, another, _) = EXAMPLES[(at + 1) % EXAMPLES.len()];
        assert_eq!(
            weir_sign::verify(UNITTEST, &public(another), SIGNED, signature),
            Err(Refusal::AnotherKey),
            "{name}"
        );
    }
}

#[test]
fn timbers_namespace_takes_no_signature_of_another() {
    for (name, line, signature) in EXAMPLES {
        assert_eq!(
            weir_sign::verify(NAMESPACE, &public(line), SIGNED, signature),
            Err(Refusal::Namespace {
                found: UNITTEST.into(),
                asked: NAMESPACE.into(),
            }),
            "{name}"
        );
    }
}
