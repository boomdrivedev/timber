//! The profile of a person's key over the fake keys: a plain key made in
//! software, signing a move and other claims as a person signs them. A
//! security key and a passkey made in software sign here with no presence
//! flag alone, since no person touches one.

use serde_json::json;
use timber_fakes::{FakeDriveStore, FakeKeys, Fault, KeysOp, Times};
use timber_seams::{ClaimKind, Revision, Signature, IN_TOTO};
use weir_sign::soft::{Made as Soft, SoftKey, ABSENT};

use super::*;

const CHUCK: &str = "sha256:7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f";
const DANA: &str = "sha256:9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a9b0a";

/// The digest of the domain that the root `acme` pins.
fn acme() -> Digest {
    Digest::of(b"acme's first entry")
}

fn root(name: &str, domain: &Digest) -> Root {
    Root {
        name: name.into(),
        domain: domain.clone(),
    }
}

/// `id` listed as the principal `principal` under `acme`, for `kinds`.
fn person(id: &str, principal: &str, kinds: &[ClaimKind]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{principal}@acme"),
        kinds: kinds.to_vec(),
        checks: vec![],
        root: Some(root("acme", &acme())),
        machines: None,
        installations: None,
    }
}

fn chuck() -> NamedSigner {
    person("chuck", CHUCK, &[ClaimKind::Promotion])
}

fn dana() -> NamedSigner {
    person("dana", DANA, &[ClaimKind::Promotion])
}

/// A host key's signer.
fn desk(kinds: &[ClaimKind]) -> NamedSigner {
    NamedSigner {
        verified_by: line(&SoftKey::new(Soft::Plain, 40)).as_str().into(),
        root: None,
        ..person("desk", CHUCK, kinds)
    }
}

fn line(key: &SoftKey) -> KeyLine {
    KeyLine::new(weir_sign::key_line(&key.public_key()))
}

/// The claim of `kind`, saying `says`, of a repository with no address.
fn claim(kind: ClaimKind, says: &str) -> Claim {
    let claim = Claim {
        subject: Digest::of(b"an index"),
        kind,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({ "says": says }),
    };
    claim.naming(&timber_seams::Origin::NONE, None)
}

/// `claim` in an envelope that `key` signed in `namespace`, naming `signer`.
fn signed_in(namespace: &str, claim: &Claim, key: &SoftKey, signer: &str) -> Envelope {
    let payload = claim.payload();
    let sig = key.sign(namespace, &pae(IN_TOTO, &payload));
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

/// A move that `key` signed, as `chuck`.
fn a_move(key: &SoftKey) -> Envelope {
    signed_in(
        NAMESPACE,
        &claim(ClaimKind::Promotion, "a move"),
        key,
        "chuck",
    )
}

/// Fake keys whose domain `acme` holds `key` for `principal` at entry 12.
fn holding(held: &[(&str, &SoftKey)]) -> (FakeKeys, PersonKey) {
    let keys = FakeKeys::new(&FakeDriveStore::new());
    keys.domain(&acme());
    for (principal, key) in held {
        let member = Member {
            principal: Digest::parse(principal).unwrap(),
            key: line(key),
            touch: false,
        };
        keys.holds(&acme(), &member, 12);
    }
    let profile = PersonKey::new(Box::new(keys.clone()));
    (keys, profile)
}

/// `chuck`'s answer, made by `key`.
fn made(key: &SoftKey) -> SeamResult<Made> {
    Ok(Made {
        signer: SignerId::new("chuck"),
        expired: false,
        ran: None,
        member: Some(Member {
            principal: Digest::parse(CHUCK).unwrap(),
            key: line(key),
            touch: false,
        }),
    })
}

/// The words of a refusal that no signer of `checked` made the envelope.
fn refused(answer: SeamResult<Made>, checked: &[&str]) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(
                r.why,
                Why::NoNamedSigner {
                    checked: checked.iter().map(|id| SignerId::new(*id)).collect()
                }
            );
            r.said.unwrap_or_default()
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

/// Requirement: The profile reads a person listed under a pinned domain.
#[test]
fn reads_a_person_under_a_pinned_domain_and_no_other_listing() {
    let (keys, profile) = holding(&[]);
    assert!(profile.reads(&chuck()));
    let of = |verified_by: &str| NamedSigner {
        verified_by: verified_by.into(),
        ..desk(&[ClaimKind::Promotion])
    };
    for other in [
        desk(&[ClaimKind::Promotion]),
        of("arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab"),
        of("https://github.com/acme/app/.github/workflows/timber.yml@refs/heads/main"),
        NamedSigner {
            machines: Some(timber_seams::Machines {
                root: "acme".into(),
                domain: acme(),
                machine: None,
            }),
            ..of("machines@acme")
        },
    ] {
        assert!(!profile.reads(&other), "{} was read", other.verified_by);
    }
    assert_eq!(keys.calls().len(), 0);
}

/// Requirement: A person's signature is an sshsig in timber-claim: a plain
/// key's names its person, and says that no touch made it.
#[test]
fn a_plain_key_names_its_person_and_no_touch() {
    let key = SoftKey::new(Soft::Plain, 7);
    let (_, profile) = holding(&[(CHUCK, &key)]);
    assert_eq!(
        profile.verify(&a_move(&key), &[dana(), chuck()], SignedAs::Claim),
        made(&key)
    );
}

/// Scenarios: Another namespace, No touch, and The payload changed after
/// signing. None asks the keys anything.
#[test]
fn a_signature_that_is_no_persons_is_refused_asking_nothing() {
    let key = SoftKey::new(Soft::Plain, 7);
    let (keys, profile) = holding(&[(CHUCK, &key)]);
    let of_move = claim(ClaimKind::Promotion, "a move");
    let other = signed_in("boom", &of_move, &key, "chuck");
    let said = refused(
        profile.verify(&other, &[chuck()], SignedAs::Claim),
        &["chuck"],
    );
    assert!(said.contains("namespace boom"), "{said}");
    for soft in [Soft::Ed25519Sk, Soft::EcdsaSk, Soft::Passkey] {
        let absent = SoftKey::new(soft, 7).with_flags(ABSENT);
        let said = refused(
            profile.verify(&a_move(&absent), &[chuck()], SignedAs::Claim),
            &["chuck"],
        );
        assert!(said.contains("no presence flag"), "{soft:?}: {said}");
    }
    let changed = a_move(&key)
        .changed(|held| held.payload = claim(ClaimKind::Promotion, "another move").payload());
    refused(
        profile.verify(&changed, &[chuck()], SignedAs::Claim),
        &["chuck"],
    );
    let twice = a_move(&key).changed(|held| held.signatures.push(held.signatures[0].clone()));
    refused(
        profile.verify(&twice, &[chuck()], SignedAs::Claim),
        &["chuck"],
    );
    let none = a_move(&key).changed(|held| {
        held.signatures[0].sig = b"MEUCIQ, a certificate's signature".to_vec();
    });
    let said = refused(
        profile.verify(&none, &[chuck()], SignedAs::Claim),
        &["chuck"],
    );
    assert!(said.contains("not an SSH signature"), "{said}");
    assert_eq!(keys.calls().len(), 0, "the keys were asked");
}

/// Scenario: A host key's provenance; and a policy that lists no person.
#[test]
fn a_kind_that_no_listed_person_may_claim_asks_the_keys_nothing() {
    let key = SoftKey::new(Soft::Plain, 40);
    let (keys, profile) = holding(&[(CHUCK, &key)]);
    let provenance = signed_in(
        NAMESPACE,
        &claim(ClaimKind::Provenance, "built"),
        &key,
        "desk",
    );
    let desk = desk(&[ClaimKind::Provenance]);
    let said = refused(
        profile.verify(&provenance, &[chuck(), desk.clone()], SignedAs::Claim),
        &["chuck", "desk"],
    );
    assert!(said.contains("provenance"), "{said}");
    refused(
        profile.verify(&provenance, &[desk], SignedAs::Claim),
        &["desk"],
    );
    refused(profile.verify(&provenance, &[], SignedAs::Claim), &[]);
    assert_eq!(keys.calls().len(), 0);
}

/// Scenario: A domain that cannot be read.
#[test]
fn a_domain_that_cannot_be_read_names_the_signer_the_root_and_the_domain() {
    let key = SoftKey::new(Soft::Plain, 7);
    let (keys, profile) = holding(&[(CHUCK, &key)]);
    keys.fault(
        KeysOp::Holder,
        Fault::Unreadable("the head was refused".into()),
        Times::Once,
    );
    let other = Digest::of(b"another account's first entry");
    let elsewhere = NamedSigner {
        root: Some(root("acme", &other)),
        ..chuck()
    };
    for (listing, domain, words) in [
        (chuck(), acme(), "the head was refused"),
        (elsewhere, other.clone(), other.as_str()),
    ] {
        match profile.verify(&a_move(&key), &[listing], SignedAs::Claim) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, PersonKey::source());
                for part in ["chuck", "acme", domain.as_str()] {
                    assert!(u.what.contains(part), "{}", u.what);
                }
                let said = u.said.unwrap();
                assert!(said.contains(words), "{said}");
            }
            answer => panic!("answered {answer:?}"),
        }
    }
}

/// Scenarios: Another person of the same account, and A key the ledger
/// never held.
#[test]
fn a_key_of_another_person_or_of_no_one_is_refused_naming_it() {
    let (danas, strangers) = (SoftKey::new(Soft::Plain, 9), SoftKey::new(Soft::Plain, 11));
    let (keys, profile) = holding(&[(DANA, &danas)]);
    let said = refused(
        profile.verify(&a_move(&danas), &[chuck()], SignedAs::Claim),
        &["chuck"],
    );
    let print = |key: &SoftKey| weir_sign::fingerprint(&key.public_key());
    assert!(
        said.contains(DANA) && said.contains(&print(&danas)),
        "{said}"
    );
    let said = refused(
        profile.verify(&a_move(&strangers), &[chuck()], SignedAs::Claim),
        &["chuck"],
    );
    assert!(
        said.contains("never held") && said.contains(&print(&strangers)),
        "{said}"
    );
    assert_eq!(keys.calls().len(), 2);
}

/// Only the key that a domain holds for an owner or a member makes a
/// person's act.
#[test]
fn only_an_owners_or_a_members_key_makes_a_persons_act() {
    use timber_seams::keys::PrincipalKind;
    let key = SoftKey::new(Soft::Plain, 7);
    let held = Member {
        principal: Digest::parse(CHUCK).unwrap(),
        key: line(&key),
        touch: false,
    };
    let told = |kind| {
        let (keys, profile) = holding(&[]);
        keys.holds_as(&acme(), &held, kind, 12);
        profile.verify(&a_move(&key), &[chuck()], SignedAs::Claim)
    };
    for kind in [PrincipalKind::Owner, PrincipalKind::Member] {
        assert_eq!(told(kind), made(&key), "{kind}");
    }
    for kind in [PrincipalKind::Machine, PrincipalKind::Host] {
        let said = refused(told(kind), &["chuck"]);
        assert!(said.contains(&format!("for the {kind} {CHUCK}")), "{said}");
        assert!(said.contains("no person"), "{said}");
    }
}

/// What the profile tells once the check of the signature has answered, the
/// check a fake: a touch is told where one made the signature and not where
/// none did, and a signature that does not hold is refused with the check's
/// words, no ledger asked.
#[test]
fn the_answer_of_the_check_decides_the_person_and_the_touch() {
    let key = SoftKey::new(Soft::EcdsaSk, 7);
    let (keys, profile) = holding(&[(CHUCK, &key)]);
    let envelope = a_move(&key);
    let told = |answer: Checked| profile.told_by_a_fake(&envelope, &[chuck()], &|_| answer.clone());
    for (touch, told_touch) in [(Touch::Yes, true), (Touch::No, false)] {
        let member = told(Ok((key.public_key(), touch))).unwrap().member.unwrap();
        assert_eq!(
            member,
            Member {
                principal: Digest::parse(CHUCK).unwrap(),
                key: line(&key),
                touch: told_touch,
            }
        );
    }
    let asked = keys.calls().len();
    let said = refused(told(Err("it does not hold".into())), &["chuck"]);
    assert!(said.contains("it does not hold"), "{said}");
    assert_eq!(keys.calls().len(), asked);
}

/// One domain is asked once, however many of its principals are listed,
/// and the first listing in order whose domain holds the key for its
/// principal is named.
#[test]
fn the_first_listing_in_order_is_named_and_a_domain_asked_once() {
    let key = SoftKey::new(Soft::Plain, 7);
    let (keys, profile) = holding(&[(CHUCK, &key)]);
    let second = NamedSigner {
        id: SignerId::new("chuck-too"),
        ..chuck()
    };
    assert_eq!(
        profile.verify(&a_move(&key), &[dana(), chuck(), second], SignedAs::Claim),
        made(&key)
    );
    assert_eq!(keys.calls().len(), 1);
}

/// Scenario: The envelope names another signer.
#[test]
fn the_name_an_envelope_gives_decides_nothing() {
    let key = SoftKey::new(Soft::Plain, 7);
    let (_, profile) = holding(&[(CHUCK, &key)]);
    let renamed = signed_in(
        NAMESPACE,
        &claim(ClaimKind::Promotion, "a move"),
        &key,
        "desk",
    );
    assert_eq!(
        profile.verify(
            &renamed,
            &[desk(&[ClaimKind::Promotion]), chuck()],
            SignedAs::Claim
        ),
        made(&key)
    );
}

/// Scenario: A key revoked since.
#[test]
fn a_key_revoked_since_still_names_its_person_not_expired() {
    let key = SoftKey::new(Soft::Plain, 7);
    let (keys, profile) = holding(&[(CHUCK, &key)]);
    keys.revokes(&acme(), &line(&key), 35);
    assert_eq!(
        profile.verify(&a_move(&key), &[chuck()], SignedAs::Claim),
        made(&key)
    );
    assert!(keys.calls().iter().all(|call| call.op == KeysOp::Holder));
}

/// Requirement: The profile never signs.
#[test]
fn sign_is_absent_saying_that_a_person_signs_with_their_own_key() {
    let (keys, profile) = holding(&[]);
    match profile.sign(
        &claim(ClaimKind::Promotion, "a move"),
        &SignerId::new("chuck"),
    ) {
        Err(SeamError::Absent(a)) => {
            assert!(
                a.what.contains("chuck") && a.what.contains("signs with their own key"),
                "{}",
                a.what
            );
        }
        other => panic!("answered {other:?}"),
    }
    assert_eq!(keys.calls().len(), 0);
}

/// A listing under a root that names no principal's id is unreadable
/// naming its signer.
#[test]
fn a_listing_that_names_no_principal_is_unreadable_naming_its_signer() {
    let key = SoftKey::new(Soft::Plain, 7);
    let (_, profile) = holding(&[(CHUCK, &key)]);
    let broken = NamedSigner {
        verified_by: "mbr_7Q2@acme".into(),
        ..chuck()
    };
    assert!(profile.reads(&broken));
    match profile.verify(&a_move(&key), &[broken], SignedAs::Claim) {
        Err(SeamError::Unreadable(u)) => assert!(u.what.contains("chuck"), "{}", u.what),
        other => panic!("answered {other:?}"),
    }
}
