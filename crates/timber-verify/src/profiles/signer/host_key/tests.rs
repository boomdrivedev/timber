//! The host key's verify half over envelopes signed here as the binary's
//! host key profile signs them, with keys made fresh in memory, and its
//! moment fixed, so it reads no clock and no file.

use proptest::prelude::*;
use serde_json::json;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, PrivateKey};
use timber_fakes::form::ran;
use timber_fakes::FakeSigner;
use timber_seams::{
    Claim, ClaimKind, Digest, Envelope, Made, NamedSigner, Outcome, Revision, SeamError,
    SeamResult, Signature, SignedAs, Signer, SignerId, Why, IN_TOTO,
};

use super::*;

fn new_key() -> PrivateKey {
    PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key")
}

fn claim() -> Claim {
    Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Provenance,
        revision: Revision::new("4f2a9c1"),
        build: Some(timber_seams::BuildId::new("b7e1")),
        body: json!({ "outputs": ["site"] }),
    }
}

/// `claim` signed with `key` as the binary's host key profile signs it,
/// the signature naming `signer`.
fn signed(claim: &Claim, key: &PrivateKey, signer: &str) -> Envelope {
    signed_in(NAMESPACE, claim, key, signer)
}

/// `claim` signed with `key` in the signing name `namespace`.
fn signed_in(namespace: &str, claim: &Claim, key: &PrivateKey, signer: &str) -> Envelope {
    sealed(namespace, claim.payload(), key, signer)
}

/// The merge queue's statement that `test` passed on one build, signed with
/// `key` in the signing name `namespace`.
fn result_in(namespace: &str, key: &PrivateKey, signer: &str) -> Envelope {
    let payload = ran("4f2a9c1", "b7e1", &[("test", Outcome::Pass)]);
    sealed(namespace, payload, key, signer)
}

/// The statement `payload` signed with `key` in the signing name `namespace`.
fn sealed(namespace: &str, payload: Vec<u8>, key: &PrivateKey, signer: &str) -> Envelope {
    let sig = key
        .sign(namespace, HashAlg::Sha512, &pae(IN_TOTO, &payload))
        .and_then(|sig| sig.to_pem(LineEnding::LF))
        .unwrap();
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new(signer),
            keyid: String::new(),
            sig: sig.into_bytes(),
            material: None,
        },
    )
}

/// A host's envelope, signed with `key`.
fn signed_by(key: &PrivateKey) -> Envelope {
    signed(&claim(), key, "host")
}

/// `id` as a policy lists it, verified by `key`'s public half and, where
/// given, valid before `before`, for every kind of claim.
fn listing(id: &str, key: &PrivateKey, before: Option<&str>) -> NamedSigner {
    let public = key.public_key().to_openssh().unwrap();
    NamedSigner {
        id: SignerId::new(id),
        verified_by: match before {
            Some(time) => format!("valid-before=\"{time}\" {public} {id}@a-host"),
            None => format!("{public} {id}@a-host"),
        },
        kinds: vec![ClaimKind::Provenance, ClaimKind::Verdict],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// `verified_by` listed as the signer `x`.
fn listed_x(verified_by: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new("x"),
        verified_by: verified_by.into(),
        kinds: vec![ClaimKind::Provenance],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The moment the half tells a listing's `valid-before` against:
/// 2026-11-17 00:00:00 UTC.
const AT: i64 = 1_794_873_600;

fn made(id: &str, expired: bool) -> SeamResult<Made> {
    Ok(Made {
        signer: SignerId::new(id),
        expired,
        ran: None,
        member: None,
    })
}

#[test]
fn the_half_signs_nothing() {
    for identity in ["laptop", "host"] {
        match verifier().sign(&claim(), &SignerId::new(identity)) {
            Err(SeamError::Absent(a)) => {
                assert_eq!(a.source, HostKey::source());
                assert_eq!(
                    a.what,
                    format!(
                        "identity {identity}: no identity is at hand, since this host binds no key"
                    )
                );
            }
            other => panic!("answered {other:?}, not absent"),
        }
    }
}

#[test]
fn the_encoding_is_the_dsse_specifications() {
    assert_eq!(
        pae("http://example.com/HelloWorld", b"hello world"),
        b"DSSEv1 29 http://example.com/HelloWorld 11 hello world"
    );
    assert_eq!(pae("", b""), b"DSSEv1 0  0 ");
}

/// A claim of a kind, about a digest, at a revision, of a build or none,
/// saying a text, each generated.
fn claims() -> impl Strategy<Value = Claim> {
    (
        prop::collection::vec(any::<u8>(), 0..16),
        prop::sample::select(vec![
            ClaimKind::Promotion,
            ClaimKind::Report,
            ClaimKind::LayoutPolicy,
            ClaimKind::PolicyChange,
            ClaimKind::Fetch,
        ]),
        "[0-9a-f]{7,40}",
        prop::option::of("[a-z0-9]{1,8}"),
        "\\PC{0,24}",
    )
        .prop_map(|(subject, kind, revision, build, says)| Claim {
            subject: Digest::of(&subject),
            kind,
            revision: Revision::new(revision),
            build: build.map(timber_seams::BuildId::new),
            body: json!({ "repository": null, "says": says }),
        })
}

proptest! {
    /// Every payload is encoded as the DSSE specification writes it: its
    /// type's length and its type, then its own length and the payload
    /// byte for byte, so any DSSE verifier reads the bytes a signature is
    /// over.
    #[test]
    fn every_payload_is_encoded_as_dsse_specifies(
        payload_type in "\\PC{0,16}",
        payload in prop::collection::vec(any::<u8>(), 0..64),
    ) {
        let mut expected =
            format!("DSSEv1 {} {payload_type} {} ", payload_type.len(), payload.len()).into_bytes();
        expected.extend_from_slice(&payload);
        prop_assert_eq!(pae(&payload_type, &payload), expected);
    }
}

proptest! {
    // Each case makes a key, signs with it and verifies three envelopes.
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Every claim signed as the host key signs it verifies as the signer
    /// the policy lists by the key's public half, and an envelope holding
    /// any other claim, or the claim under another payload type, with
    /// that signature is refused naming the key that made it
    /// (a-claim-counts-only-through-a-signer-the-policy-names).
    #[test]
    fn every_claim_signed_verifies_and_no_other_claim_does(
        claim in claims(),
        other in claims(),
    ) {
        let key = new_key();
        let envelope = signed(&claim, &key, "host");
        let signers = [listing("host", &key, None)];
        prop_assert_eq!(verifier().verify(&envelope, &signers, SignedAs::Claim), made("host", false));
        let fingerprint = key.public_key().fingerprint(HashAlg::Sha256).to_string();
        let retyped = envelope.changed(|held| held.payload_type = "application/json".into());
        let mut changed = vec![retyped];
        if other != claim {
            changed.push(envelope.changed(|held| held.payload = other.payload()));
        }
        for changed in changed {
            let said = none_of(verifier().verify(&changed, &signers, SignedAs::Claim), &["host"]);
            prop_assert!(said.contains(&fingerprint), "{}", said);
        }
    }
}

#[test]
fn the_name_the_envelope_gives_itself_decides_nothing() {
    let (key, other) = (new_key(), new_key());
    let envelope =
        signed_by(&key).changed(|held| held.signatures[0].signer = SignerId::new("gate"));
    let signers = [listing("gate", &other, None), listing("host", &key, None)];
    assert_eq!(
        verifier().verify(&envelope, &signers, SignedAs::Claim),
        made("host", false)
    );
}

#[test]
fn another_profiles_envelope_is_refused_never_unreadable() {
    let fake = FakeSigner::new();
    fake.hold(&SignerId::new("host"));
    let envelope = fake.sign(&claim(), &SignerId::new("host")).unwrap();
    let signers = [listing("host", &new_key(), None)];
    let said = none_of(
        verifier().verify(&envelope, &signers, SignedAs::Claim),
        &["host"],
    );
    assert_eq!(said, "the signature is not an SSH signature");
    let binary = envelope.changed(|held| {
        held.signatures = vec![Signature {
            signer: SignerId::new("host"),
            keyid: String::new(),
            sig: vec![0xff, 0xfe, 0x00],
            material: None,
        }]
    });
    let said = none_of(
        verifier().verify(&binary, &signers, SignedAs::Claim),
        &["host"],
    );
    assert_eq!(said, "the signature is not an SSH signature");
}

/// A signature counts in one form alone, the file that `ssh-keygen` writes:
/// with Windows line ends the key is not told either.
#[test]
fn a_signature_with_other_line_ends_is_refused() {
    let key = new_key();
    let as_written = signed_by(&key);
    let signers = [listing("host", &key, None)];
    assert_eq!(
        verifier().verify(&as_written, &signers, SignedAs::Claim),
        made("host", false)
    );
    let held = as_written.sole().unwrap();
    let text = String::from_utf8(held.sig.clone()).unwrap();
    let crlf = text.replace('\n', "\r\n");
    assert!(SshSig::from_pem(&crlf).is_ok());
    let changed = Envelope::signed(
        IN_TOTO,
        as_written.payload.clone(),
        Signature {
            sig: crlf.into_bytes(),
            ..held.clone()
        },
    );
    let said = none_of(
        verifier().verify(&changed, &signers, SignedAs::Claim),
        &["host"],
    );
    let words = "the signature is not the text of a .sig file as ssh-keygen writes it";
    assert_eq!(said, words);
    assert_eq!(verifier().listing_of(&changed, SignedAs::Claim), None);
}

#[test]
fn a_signature_in_another_namespace_is_refused_naming_it() {
    let key = new_key();
    let payload = claim().payload();
    let sig = key
        .sign("git", HashAlg::Sha512, &pae(IN_TOTO, &payload))
        .unwrap()
        .to_pem(LineEnding::LF)
        .unwrap();
    let envelope = Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new("host"),
            keyid: String::new(),
            sig: sig.into_bytes(),
            material: None,
        },
    );
    let said = none_of(
        verifier().verify(&envelope, &[listing("host", &key, None)], SignedAs::Claim),
        &["host"],
    );
    assert_eq!(
        said,
        "the signature was made in the signing name git, not timber-claim"
    );
}

/// `kind` said of a build, as the claim of that kind.
fn of_kind(kind: ClaimKind) -> Claim {
    Claim { kind, ..claim() }
}

#[test]
fn signing_name_of_a_result_is_the_merge_queues() {
    let key = new_key();
    let envelope = result_in(RESULT_NAMESPACE, &key, "box");
    assert_eq!(
        verifier().verify(
            &envelope,
            &[listing("studio", &key, None)],
            SignedAs::Result
        ),
        made("studio", false)
    );
}

#[test]
fn signing_name_of_timbers_makes_no_result() {
    let key = new_key();
    let envelope = result_in(NAMESPACE, &key, "studio");
    let said = none_of(
        verifier().verify(
            &envelope,
            &[listing("studio", &key, None)],
            SignedAs::Result,
        ),
        &["studio"],
    );
    assert_eq!(
        said,
        "the signature was made in the signing name timber-claim, not sluice-run"
    );
}

#[test]
fn signing_name_of_the_merge_queues_makes_no_claim() {
    let key = new_key();
    let promotion = of_kind(ClaimKind::Promotion);
    let envelope = signed_in(RESULT_NAMESPACE, &promotion, &key, "studio");
    let said = none_of(
        verifier().verify(&envelope, &[listing("studio", &key, None)], SignedAs::Claim),
        &["studio"],
    );
    assert_eq!(
        said,
        "the signature was made in the signing name sluice-run, not timber-claim"
    );
}

#[test]
fn listing_of_a_result_names_its_maker_once_listed() {
    let key = new_key();
    let envelope = result_in(RESULT_NAMESPACE, &key, "box");
    let line = verifier().listing_of(&envelope, SignedAs::Result).unwrap();
    let words: Vec<&str> = line.split(' ').collect();
    assert_eq!((words.len(), words[0]), (2, "ssh-ed25519"), "{line}");
    let studio = NamedSigner {
        id: SignerId::new("studio"),
        ..listed_x(&line)
    };
    assert_eq!(
        verifier().verify(&envelope, &[studio], SignedAs::Result),
        made("studio", false)
    );
}

#[test]
fn listing_of_a_changed_result_is_none() {
    let key = new_key();
    let envelope = result_in(RESULT_NAMESPACE, &key, "box");
    let changed = envelope.changed(|held| held.payload = of_kind(ClaimKind::Test).payload());
    assert_eq!(verifier().listing_of(&changed, SignedAs::Result), None);
}

#[test]
fn listing_of_the_other_signing_name_is_none() {
    let envelope = result_in(NAMESPACE, &new_key(), "box");
    assert_eq!(verifier().listing_of(&envelope, SignedAs::Result), None);
    assert!(verifier().listing_of(&envelope, SignedAs::Claim).is_some());
}

#[test]
fn fingerprint_of_a_listing_is_its_keys_whatever_its_comment() {
    // The key and the fingerprint are what `ssh-keygen -l` printed of it.
    let bare = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBUqR8PqSKYD6eYVtKRssDrZ1EmCgq9AmciW0wDpJp0D";
    let printed = Some("SHA256:icMcuWiJov1EG0uETruR4DFC/85Y6mDAld8qY/6rP2A".to_string());
    assert_eq!(verifier().fingerprint_of(bare), printed);
    let commented = format!("{bare} studio@acme");
    assert_eq!(verifier().fingerprint_of(&commented), printed);
    assert_eq!(verifier().fingerprint_of("hello"), None);
}

#[test]
fn whichever_of_an_envelopes_signatures_the_listed_key_made_verifies() {
    let (key, other) = (new_key(), new_key());
    let host = signed_by(&key);
    let fake = FakeSigner::new();
    fake.hold(&SignerId::new("gate"));
    let theirs = fake.sign(&claim(), &SignerId::new("gate")).unwrap();
    let both = host.changed(|held| held.signatures.insert(0, theirs.signatures[0].clone()));
    let signers = [listing("host", &key, None)];
    assert_eq!(
        verifier().verify(&both, &signers, SignedAs::Claim),
        made("host", false)
    );

    let elsewhere =
        both.changed(|held| held.signatures.extend(signed_by(&other).signatures.clone()));
    let said = none_of(
        verifier().verify(
            &elsewhere,
            &[listing("gate", &new_key(), None)],
            SignedAs::Claim,
        ),
        &["gate"],
    );
    let fingerprint = |k: &PrivateKey| k.public_key().fingerprint(HashAlg::Sha256).to_string();
    assert!(
        said.starts_with("the signature is not an SSH signature; signed by the key "),
        "{said}"
    );
    assert!(said.contains(&fingerprint(&key)), "{said}");
    assert!(said.contains(&fingerprint(&other)), "{said}");

    let none = host.changed(|held| held.signatures.clear());
    let said = none_of(
        verifier().verify(&none, &signers, SignedAs::Claim),
        &["host"],
    );
    assert_eq!(said, "the envelope holds no signature");
}

#[test]
fn a_signer_verified_by_a_keys_name_is_passed_over_and_checked() {
    let key = new_key();
    let by_name = NamedSigner {
        id: SignerId::new("landing"),
        verified_by: "a key's name".into(),
        kinds: vec![ClaimKind::Verdict],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let signers = [by_name.clone(), listing("host", &key, None)];
    assert_eq!(
        verifier().verify(&signed_by(&key), &signers, SignedAs::Claim),
        made("host", false)
    );
    none_of(
        verifier().verify(&signed_by(&new_key()), &signers, SignedAs::Claim),
        &["landing", "host"],
    );
}

/// The date `days` after 1970-01-01, as `YYYYMMDD`.
fn date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z - era * 146_097;
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}{month:02}{day:02}")
}

#[test]
fn a_listing_still_standing_is_not_expired() {
    assert_eq!(date(0), "19700101");
    assert_eq!(date(10_957), "20000101");
    assert_eq!(date(19_782), "20240229");
    let ahead = format!("{}Z", date(AT / 86_400 + 365));
    let key = new_key();
    let signers = [listing("host", &key, Some(&ahead))];
    assert_eq!(
        verifier().verify(&signed_by(&key), &signers, SignedAs::Claim),
        made("host", false)
    );
}

#[test]
fn a_listing_that_cannot_be_read_makes_verify_unreadable_naming_its_signer() {
    let key = new_key();
    let envelope = signed_by(&key);
    for (verified_by, words) in [
        (
            "ssh-ed25519 notakey".to_string(),
            ssh_key::PublicKey::from_openssh("ssh-ed25519 notakey")
                .unwrap_err()
                .to_string(),
        ),
        (
            format!(
                "valid-before=\"20991231\" {}",
                key.public_key().to_openssh().unwrap()
            ),
            "the valid-before time 20991231 must end in Z, so every host reads it in UTC".into(),
        ),
    ] {
        let signers = [
            listing("host", &key, None),
            NamedSigner {
                id: SignerId::new("gate"),
                verified_by,
                kinds: vec![ClaimKind::Promotion],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            },
        ];
        match verifier().verify(&envelope, &signers, SignedAs::Claim) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, HostKey::source());
                assert_eq!(u.what, "the key the policy lists for the signer gate");
                assert_eq!(u.said.as_deref(), Some(words.as_str()));
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
    }
}

#[test]
fn s5_a_verdict_from_another_host_is_refused_naming_its_key() {
    let (first, second) = (new_key(), new_key());
    let envelope = result_in(RESULT_NAMESPACE, &second, "another host");
    let host = listing("host", &first, None);
    let said = none_of(
        verifier().verify(&envelope, &[host], SignedAs::Result),
        &["host"],
    );
    let fingerprint = second.public_key().fingerprint(HashAlg::Sha256).to_string();
    assert!(fingerprint.starts_with("SHA256:"), "{fingerprint}");
    assert_eq!(
        said,
        format!(
            "signed by the key {fingerprint}, which the envelope names another host; \
             no signer checked lists that key with a signature over this envelope"
        )
    );
}

#[test]
fn a_host_key_listed_is_read() {
    let public = new_key().public_key().to_openssh().unwrap();
    for verified_by in [
        format!("{public} host@laptop"),
        format!("valid-before=\"20300101000000Z\" {public}"),
        "ssh-ed25519 notakey".to_string(),
    ] {
        assert!(verifier().reads(&listed_x(&verified_by)), "{verified_by}");
    }
}

#[test]
fn listings_of_no_ssh_key_type_are_not_read() {
    for verified_by in [
        "hello",
        "arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab",
    ] {
        assert!(!verifier().reads(&listed_x(verified_by)), "{verified_by}");
    }
}

/// The half, its moment fixed at [`AT`].
fn verifier() -> HostKey {
    HostKey::at(AT)
}

/// The words of a refusal that none of `checked` made the envelope.
fn none_of(answer: SeamResult<Made>, checked: &[&str]) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, HostKey::source());
            assert_eq!(
                r.why,
                Why::NoNamedSigner {
                    checked: checked.iter().map(|id| SignerId::new(*id)).collect()
                }
            );
            r.said.expect("the refusal says why")
        }
        other => panic!("answered {other:?}, not refused naming the signers checked"),
    }
}
