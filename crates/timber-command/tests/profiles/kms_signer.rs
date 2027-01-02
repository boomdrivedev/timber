//! The conformance suite's signer group over a KMS key in a stand-in for
//! KMS's API reached through the SDK, a fresh stand-in for each scenario,
//! and the profile's own scenarios beside it. Nothing here opens a
//! connection but to a loopback port nothing listens on.

use crate::kms;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use kms::{dead, listed, Bound, StandIn, Switch, ACCESS_KEY, REGION, SECRET_KEY, SESSION_TOKEN};
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature as EcdsaSignature, VerifyingKey};
use p256::pkcs8::DecodePublicKey;
use serde_json::json;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use tempfile::TempDir;
use timber_command::profiles::signer::host_key::HostKey;
use timber_command::profiles::signer::kms::{KeyArn, Kms};
use timber_conformance::seams::signer::{self, SignerRig};
use timber_conformance::{run, Rig};
use timber_seams::{
    catalogue, Claim, ClaimKind, Digest, Envelope, Made, NamedSigner, Origin, Revision, SeamError,
    SeamResult, SignedAs, Signer, SignerId, Why,
};

/// A claim about one digest, of a repository with no address.
fn claim(kind: ClaimKind, says: &str) -> Claim {
    let claim = Claim {
        subject: Digest::of(b"an index"),
        kind,
        revision: Revision::new("4f2a9c1"),
        build: Some(timber_seams::BuildId::new("b7e1")),
        body: json!({
            "buildDefinition": {
                "buildType": "https://example.com/build/v1",
                "resolvedDependencies": [catalogue::source(&Revision::new("4f2a9c1"))],
            },
            "runDetails": { "metadata": { "invocationId": "b7e1" } },
            "says": says,
        }),
    };
    claim.naming(&Origin::NONE, None)
}

fn provenance() -> Claim {
    claim(ClaimKind::Provenance, "published")
}

/// The stand-in, credentials for it, and a key and a second key in it.
struct World {
    stand_in: StandIn,
    switch: Switch,
    key: String,
    second: String,
}

impl World {
    fn new() -> World {
        let stand_in = StandIn::new();
        let key = stand_in.make_key();
        let second = stand_in.make_key();
        World {
            stand_in,
            switch: Switch::new(),
            key,
            second,
        }
    }

    /// The profile bound to the key at `arn`, reaching the stand-in.
    fn bound(&self, arn: &str) -> Kms {
        Kms::new(KeyArn::parse(arn).unwrap()).reaching(self.stand_in.reach(&self.switch))
    }

    /// The profile bound to no key, reaching the stand-in.
    fn verifying(&self) -> Kms {
        Kms::verifying().reaching(self.stand_in.reach(&self.switch))
    }

    /// A claim signed with the key at `arn`.
    fn signed(&self, arn: &str, claim: &Claim) -> Envelope {
        self.bound(arn)
            .sign(claim, &SignerId::new(arn))
            .unwrap_or_else(|not| panic!("sign as {arn} answered {not:?}"))
    }
}

/// The signer group's rig over a fresh stand-in: a key it signs as, a
/// second key for the stranger.
struct StandInRig {
    world: World,
    signer: Bound,
}

impl StandInRig {
    fn new() -> StandInRig {
        let world = World::new();
        let signer = Bound::new(world.bound(&world.key));
        StandInRig { world, signer }
    }
}

impl Rig for StandInRig {
    fn profile(&self) -> String {
        Kms::source().profile
    }
}

impl SignerRig for StandInRig {
    fn signer(&self) -> &dyn Signer {
        &self.signer
    }

    fn identity(&self) -> SignerId {
        SignerId::new(&self.world.key)
    }

    fn named(&self, identity: &SignerId) -> NamedSigner {
        listed(identity.as_str(), identity.as_str())
    }

    fn ran(&self) -> Option<timber_seams::Ran> {
        None
    }

    fn stranger(&self) -> NamedSigner {
        listed("a stranger", &self.world.second)
    }

    fn no_identity(&self) {
        self.world.switch.off();
    }

    fn expire(&self, identity: &SignerId) {
        self.world.stand_in.set_state(identity.as_str(), "Disabled");
    }

    fn unreachable(&self) -> String {
        let (kms, words) = dead(&self.world.key);
        self.signer.swap(kms);
        words
    }

    fn offline(&self) {
        timber_conformance::not_applicable(kms::OFFLINE)
    }

    fn signed_elsewhere(&self, _: &Claim) -> Envelope {
        timber_conformance::not_applicable(kms::NO_DOMAIN)
    }

    fn revoke(&self) {
        timber_conformance::not_applicable(kms::NO_DOMAIN)
    }
}

#[test]
fn the_kms_key_keeps_the_signers_contract() {
    let report = run(signer::GROUP, &signer::scenarios(), &|| {
        Box::new(StandInRig::new())
    });
    report.assert();
    assert_eq!(report.profile, "KMS key");
    assert_eq!(report.ran, signer::scenarios().len());
    let not_applicable: Vec<(&str, &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect();
    assert_eq!(
        not_applicable,
        [
            ("verified with no service reached", kms::OFFLINE),
            ("a domain the policy does not pin", kms::NO_DOMAIN),
            ("a key revoked since it signed", kms::NO_DOMAIN),
        ],
        "{report}"
    );
}

/// That `answer` is absent from the signer, naming `what`, and its words.
fn absent<T: std::fmt::Debug>(answer: SeamResult<T>, what: &str) -> String {
    match answer {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, Kms::source());
            assert!(a.what.contains(what), "{a:?} names no {what}");
            a.what
        }
        other => panic!("answered {other:?}, not absent"),
    }
}

/// That `answer` is unreadable from the signer, naming `what`, and its
/// words.
fn unreadable<T: std::fmt::Debug>(answer: SeamResult<T>, what: &str) -> String {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, Kms::source());
            assert_eq!(u.what, what);
            u.said.expect("the words it was read with")
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// That `answer` is refused as made by none of `checked`, and its words.
fn no_named_signer(answer: SeamResult<Made>, checked: &[&str]) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, Kms::source());
            assert_eq!(
                r.why,
                Why::NoNamedSigner {
                    checked: checked.iter().map(|c| SignerId::new(*c)).collect()
                }
            );
            r.said.expect("the words it was refused with")
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

/// The words a policy's listing of `arn` for `id` is unreadable with in
/// a verify.
fn listing(arn: &str, id: &str) -> String {
    format!("the key {arn} the policy lists for the signer {id}")
}

#[test]
fn signed_as_the_key_the_envelope_names_its_arn_and_verifies_over_its_encoding() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    let [signature] = envelope.signatures.as_slice() else {
        panic!("{} signatures", envelope.signatures.len())
    };
    assert_eq!(signature.signer.as_str(), world.key);
    assert_eq!(signature.keyid, world.key);
    assert_eq!(Claim::from_envelope(&envelope), Some(provenance()));
    let verifying =
        VerifyingKey::from_public_key_der(&world.stand_in.public_der(&world.key)).unwrap();
    let sig = EcdsaSignature::from_der(&signature.sig).unwrap();
    let sig = sig.normalize_s().unwrap_or(sig);
    let encoding =
        timber_command::profiles::signer::host_key::pae(&envelope.payload_type, &envelope.payload);
    verifying
        .verify(&encoding, &sig)
        .expect("the signature is over the envelope's pre-authentication encoding");
}

#[test]
fn asked_to_sign_as_another_it_is_absent_and_reaches_nothing() {
    let world = World::new();
    absent(
        world
            .bound(&world.key)
            .sign(&provenance(), &SignerId::new("gate")),
        "identity gate",
    );
    assert_eq!(world.stand_in.requests(), 0);
}

#[test]
fn the_verify_only_profile_signs_as_nothing_and_reaches_nothing() {
    let world = World::new();
    for identity in ["gate", world.key.as_str()] {
        let what = absent(
            world
                .verifying()
                .sign(&provenance(), &SignerId::new(identity)),
            identity,
        );
        assert!(what.contains("no identity is at hand"), "{what}");
    }
    assert_eq!(world.stand_in.requests(), 0);
}

#[test]
fn the_envelope_holds_nothing_of_the_credentials() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    let mut bytes = envelope.written().to_vec();
    bytes.extend_from_slice(&envelope.payload);
    for signature in &envelope.signatures {
        bytes.extend_from_slice(&signature.sig);
    }
    let text = String::from_utf8_lossy(&bytes);
    for secret in [ACCESS_KEY, SECRET_KEY, SESSION_TOKEN] {
        assert!(!text.contains(secret), "the envelope holds {secret}");
    }
}

#[test]
fn a_role_the_key_does_not_let_sign_is_absent_carrying_kmss_message() {
    let world = World::new();
    let message = format!(
        "User: arn:aws:sts::111122223333:assumed-role/runner/i-0 is not authorized to perform: \
         kms:Sign on resource: {} because no identity-based policy allows the kms:Sign action",
        world.key
    );
    world
        .stand_in
        .tell("Sign", "AccessDeniedException", &message);
    let what = absent(
        world
            .bound(&world.key)
            .sign(&provenance(), &SignerId::new(&world.key)),
        &world.key,
    );
    assert!(what.contains(&message), "{what}");
}

#[test]
fn a_disabled_key_a_key_pending_deletion_and_no_key_are_absent_in_kmss_words() {
    let world = World::new();
    world.stand_in.set_state(&world.key, "Disabled");
    let what = absent(
        world
            .bound(&world.key)
            .sign(&provenance(), &SignerId::new(&world.key)),
        &world.key,
    );
    assert!(
        what.contains(&format!("DisabledException: {} is disabled.", world.key)),
        "{what}"
    );
    world.stand_in.set_state(&world.key, "PendingDeletion");
    let what = absent(
        world
            .bound(&world.key)
            .sign(&provenance(), &SignerId::new(&world.key)),
        &world.key,
    );
    assert!(what.contains("KMSInvalidStateException"), "{what}");
    let gone =
        format!("arn:aws:kms:{REGION}:111122223333:key/00000000-0000-0000-0000-000000000000");
    let what = absent(
        world
            .bound(&gone)
            .sign(&provenance(), &SignerId::new(&gone)),
        &gone,
    );
    assert!(what.contains("NotFoundException"), "{what}");
}

#[test]
fn kmss_own_failure_at_sign_is_unreadable_naming_the_key() {
    let world = World::new();
    world.stand_in.tell(
        "Sign",
        "KMSInternalException",
        "The service is unavailable.",
    );
    let said = unreadable(
        world
            .bound(&world.key)
            .sign(&provenance(), &SignerId::new(&world.key)),
        &format!("the key {}", world.key),
    );
    assert_eq!(said, "KMSInternalException: The service is unavailable.");
}

#[test]
fn a_key_of_the_wrong_kind_is_refused_naming_it() {
    let world = World::new();
    let rsa = world
        .stand_in
        .make_key_of("RSA_2048", "SIGN_VERIFY", "AWS_KMS");
    let imported = world
        .stand_in
        .make_key_of("ECC_NIST_P256", "SIGN_VERIFY", "EXTERNAL");
    let encrypting = world
        .stand_in
        .make_key_of("ECC_NIST_P256", "ENCRYPT_DECRYPT", "AWS_KMS");
    for (arn, says) in [
        (&rsa, "RSA_2048"),
        (&imported, "its key material was imported"),
        (&encrypting, "ENCRYPT_DECRYPT"),
    ] {
        let before = world.stand_in.requests();
        match world.bound(arn).sign(&provenance(), &SignerId::new(arn)) {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.source, Kms::source());
                assert_eq!(r.why, Why::Said);
                let said = r.said.unwrap();
                assert!(said.contains(arn.as_str()), "{said}");
                assert!(said.contains(says), "{said}");
            }
            other => panic!("{arn} answered {other:?}, not refused"),
        }
        assert_eq!(
            world.stand_in.requests(),
            before + 1,
            "{arn} was asked to sign"
        );
    }
}

#[test]
fn verified_on_a_host_bound_to_no_key() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    assert_eq!(
        world
            .verifying()
            .verify(&envelope, &[listed("fleet", &world.key)], SignedAs::Claim),
        Ok(Made {
            signer: SignerId::new("fleet"),
            expired: false,
            ran: None,
            member: None,
        })
    );
}

#[test]
fn the_name_the_envelope_gives_decides_nothing() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance()).changed(|held| {
        held.signatures[0].signer = SignerId::new("gate");
        held.signatures[0].keyid = "gate".into();
    });
    let signers = [listed("gate", &world.second), listed("fleet", &world.key)];
    assert_eq!(
        world
            .verifying()
            .verify(&envelope, &signers, SignedAs::Claim),
        Ok(Made {
            signer: SignerId::new("fleet"),
            expired: false,
            ran: None,
            member: None,
        })
    );
}

#[test]
fn a_host_keys_envelope_is_refused_reaching_nothing() {
    let world = World::new();
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("host");
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    key.write_openssh_file(&path, LineEnding::LF).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let envelope = HostKey::new(SignerId::new("laptop"), &path)
        .sign(&provenance(), &SignerId::new("laptop"))
        .unwrap();
    let signers = [
        listed("fleet", &world.key),
        listed("laptop", &key.public_key().to_openssh().unwrap()),
    ];
    let said = no_named_signer(
        world
            .verifying()
            .verify(&envelope, &signers, SignedAs::Claim),
        &["fleet", "laptop"],
    );
    assert!(said.contains("not a DER-encoded ECDSA signature"), "{said}");
    assert_eq!(world.stand_in.requests(), 0);
    let said = no_named_signer(
        world.verifying().verify(
            &world.signed(&world.key, &provenance()),
            &signers[1..],
            SignedAs::Claim,
        ),
        &["laptop"],
    );
    assert!(
        said.contains("no signer checked is listed by a KMS key"),
        "{said}"
    );
    assert_eq!(
        world.stand_in.requests(),
        2,
        "a verify against signers no KMS key lists reached KMS; only the sign did"
    );
}

#[test]
fn a_disabled_key_is_told_expired_and_enabled_again_not() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    let signers = [listed("fleet", &world.key)];
    world.stand_in.set_state(&world.key, "Disabled");
    assert_eq!(
        world
            .verifying()
            .verify(&envelope, &signers, SignedAs::Claim),
        Ok(Made {
            signer: SignerId::new("fleet"),
            expired: true,
            ran: None,
            member: None,
        })
    );
    world.stand_in.set_state(&world.key, "Enabled");
    assert_eq!(
        world
            .verifying()
            .verify(&envelope, &signers, SignedAs::Claim),
        Ok(Made {
            signer: SignerId::new("fleet"),
            expired: false,
            ran: None,
            member: None,
        })
    );
}

#[test]
fn a_listed_key_whose_material_left_kms_is_unreadable_naming_its_origin() {
    for origin in ["EXTERNAL", "EXTERNAL_KEY_STORE"] {
        let world = World::new();
        let envelope = world.signed(&world.key, &provenance());
        world.stand_in.set_origin(&world.key, origin);
        let said = unreadable(
            world
                .verifying()
                .verify(&envelope, &[listed("fleet", &world.key)], SignedAs::Claim),
            &listing(&world.key, "fleet"),
        );
        assert!(said.contains(&format!("origin {origin}")), "{said}");
    }
}

/// The signer `machines`'s listing of the machine `mac-1`'s key at `arn`,
/// carrying its public half, as the trust domain's ledger holds it.
fn carrying(world: &World, arn: &str) -> NamedSigner {
    let point = VerifyingKey::from_public_key_der(&world.stand_in.public_der(arn))
        .unwrap()
        .to_encoded_point(false);
    let half = ssh_key::PublicKey::new(
        ssh_key::public::KeyData::Ecdsa(ssh_key::public::EcdsaPublicKey::NistP256(point)),
        "",
    );
    NamedSigner {
        machines: Some(timber_seams::Machines {
            root: "local".into(),
            domain: Digest::of(b"the local domain's first entry"),
            machine: Some(timber_seams::ListedMachine {
                name: "mac-1".into(),
                id: Digest::of(b"mac-1's first key event"),
                key: timber_seams::domain::KeyLine::new(half.to_openssh().unwrap()),
            }),
        }),
        ..listed("machines", arn)
    }
}

#[test]
fn a_carried_half_of_a_key_whose_material_left_kms_is_unreadable_naming_its_origin() {
    for origin in ["EXTERNAL", "EXTERNAL_KEY_STORE"] {
        let world = World::new();
        let envelope = world.signed(&world.key, &provenance());
        world.stand_in.set_origin(&world.key, origin);
        let signers = [carrying(&world, &world.key)];
        for profile in [world.bound(&world.key), world.verifying()] {
            let said = unreadable(
                profile.verify(&envelope, &signers, SignedAs::Claim),
                &listing(&world.key, "machines"),
            );
            assert!(said.contains(&format!("origin {origin}")), "{said}");
        }
    }
}

#[test]
fn a_carried_half_of_a_key_that_is_off_or_gone_is_told_expired() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    let signers = [carrying(&world, &world.key)];
    let expired = Ok(Made {
        signer: SignerId::new("machines"),
        expired: true,
        ran: None,
        member: None,
    });
    let verify = || {
        world
            .verifying()
            .verify(&envelope, &signers, SignedAs::Claim)
    };
    for state in ["Disabled", "PendingDeletion"] {
        world.stand_in.set_state(&world.key, state);
        assert_eq!(verify(), expired, "{state}");
    }
    world
        .stand_in
        .tell("DescribeKey", "NotFoundException", "the key does not exist");
    assert_eq!(verify(), expired, "a deleted key");
}

#[test]
fn a_carried_half_whose_key_the_host_may_not_describe_is_unreadable() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    let message = "not authorized to perform: kms:DescribeKey";
    world
        .stand_in
        .tell("DescribeKey", "AccessDeniedException", message);
    let said = unreadable(
        world
            .verifying()
            .verify(&envelope, &[carrying(&world, &world.key)], SignedAs::Claim),
        &listing(&world.key, "machines"),
    );
    assert_eq!(said, format!("AccessDeniedException: {message}"));
}

#[test]
fn a_key_pending_deletion_is_unreadable_carrying_kmss_words() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    world.stand_in.set_state(&world.key, "PendingDeletion");
    let said = unreadable(
        world
            .verifying()
            .verify(&envelope, &[listed("fleet", &world.key)], SignedAs::Claim),
        &listing(&world.key, "fleet"),
    );
    assert_eq!(
        said,
        format!(
            "KMSInvalidStateException: {} is pending deletion.",
            world.key
        )
    );
}

#[test]
fn a_key_the_host_may_not_read_is_unreadable_carrying_kmss_message() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    let message = "User: arn:aws:sts::444455556666:assumed-role/reader/laptop is not authorized \
                   to perform: kms:GetPublicKey";
    world
        .stand_in
        .tell("GetPublicKey", "AccessDeniedException", message);
    let said = unreadable(
        world
            .verifying()
            .verify(&envelope, &[listed("fleet", &world.key)], SignedAs::Claim),
        &listing(&world.key, "fleet"),
    );
    assert_eq!(said, format!("AccessDeniedException: {message}"));
}

#[test]
fn a_listed_key_of_another_spec_is_unreadable_naming_it() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    let rsa = world
        .stand_in
        .make_key_of("RSA_2048", "SIGN_VERIFY", "AWS_KMS");
    let said = unreadable(
        world
            .verifying()
            .verify(&envelope, &[listed("fleet", &rsa)], SignedAs::Claim),
        &listing(&rsa, "fleet"),
    );
    assert!(said.contains("RSA_2048"), "{said}");
}

#[test]
fn a_listing_naming_an_alias_is_unreadable_naming_the_signer() {
    let world = World::new();
    let envelope = world.signed(&world.key, &provenance());
    let alias = format!("arn:aws:kms:{REGION}:111122223333:alias/fleet");
    let said = unreadable(
        world
            .verifying()
            .verify(&envelope, &[listed("fleet", &alias)], SignedAs::Claim),
        "the key the policy lists for the signer fleet",
    );
    assert!(said.contains("names the alias fleet"), "{said}");
}

#[test]
fn bound_by_an_alias_the_binding_is_unreadable_naming_the_value() {
    let alias = "arn:aws:kms:us-west-2:111122223333:alias/fleet";
    let file = std::path::Path::new("/config/timber/config.toml");
    let table: toml::Table = toml::from_str(&format!("kms = \"{alias}\"")).unwrap();
    match timber_command::profiles::signer::read(file, None, &table) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.what, format!("{}, [signing] kms", file.display()));
            let said = u.said.unwrap();
            assert!(said.starts_with(alias), "{said}");
            assert!(said.contains("a key is named by its key ARN"), "{said}");
        }
        other => panic!("{alias} bound as {other:?}, not unreadable"),
    }
}
