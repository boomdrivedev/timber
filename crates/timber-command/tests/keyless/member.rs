//! A member's device beside the stand-in instance: a passkey in software,
//! made with passkey-rs's authenticator for the stand-in's relying party,
//! and a member's yes made as the account makes one
//! (a-member-signs-with-a-short-lived-key-on-their-device): a short-lived
//! P-256 key made for one signature, the passkey's assertion over the
//! SHA-256 of that key's SubjectPublicKeyInfo, a certificate the stand-in's
//! newest certificate authority issues for the key carrying timber's
//! passkey extension, the statement's DSSE envelope signed with the key,
//! and the stand-in's log holding the envelope; all of it as Sigstore's
//! bundle v0.3. Nothing of it is committed
//! (no-credential-in-the-repository).

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use coset::CborSerializable;
use p256::ecdsa::SigningKey;
use passkey_authenticator::{Authenticator, UiHint, UserCheck, UserValidationMethod};
use passkey_crypto::AvailableBackend;
use passkey_types::ctap2::{get_assertion, make_credential, Aaguid, Ctap2Error};
use passkey_types::{webauthn, Passkey};
use serde_json::{json, Value};
use sigstore_sign::bundle::BundleV03;
use sigstore_sign::rekor::LogEntry;
use sigstore_sign::types::{
    DerCertificate, DsseEnvelope, DsseSignature, KeyId, KindVersion, PayloadBytes, SignatureBytes,
};
use timber_command::profiles::signer::passkey::EXTENSION;
use timber_seams::{Envelope, SignerId};
use x509_cert::der::asn1::OctetString;
use x509_cert::der::{Decode, Encode};
use x509_cert::ext::pkix::{ExtendedKeyUsage, KeyUsage, KeyUsages};
use x509_cert::name::Name;
use x509_cert::spki::{ObjectIdentifier, SubjectPublicKeyInfoOwned};
use x509_cert::time::Validity;
use x509_cert::{TbsCertificate, Version};

use super::{
    algorithm, ca_certificate, ca_name, certificate, extension, key, log, now, serial, sha256,
    signed, spki_der, time, trusted_root, Authority, StandIn, CODE_SIGNING, EXTENDED_KEY_USAGE,
    KEY_USAGE, LIFE,
};

/// The relying party every stand-in member's passkey is made for.
pub const RP_ID: &str = "members.stand-in.test";

/// How a stand-in device's signature departs from a member's yes, for the
/// passkey profile's cases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Departure {
    /// A member's yes as the account makes one.
    #[default]
    None,
    /// The certificate carries no passkey extension.
    NoAssertion,
    /// The passkey's assertion is over another key than the one the
    /// certificate certifies.
    AssertionOverAnotherKey,
    /// The passkey's assertion was made with the user present and not
    /// verified.
    UserNotVerified,
}

/// The person at the device: present at each ask, and verified where the
/// ask asks it.
struct Person;

impl UserValidationMethod for Person {
    type PasskeyItem = Passkey;

    fn check_user<'a, 'life0, 'async_trait>(
        &'life0 self,
        _hint: UiHint<'a, Passkey>,
        presence: bool,
        verification: bool,
    ) -> Pin<Box<dyn Future<Output = Result<UserCheck, Ctap2Error>> + Send + 'async_trait>>
    where
        'a: 'async_trait,
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            Ok(UserCheck {
                presence,
                verification,
            })
        })
    }

    fn is_presence_enabled(&self) -> bool {
        true
    }

    fn is_verification_enabled(&self) -> Option<bool> {
        Some(true)
    }
}

/// A member's device: the member id the account certifies, and the
/// passkey made on it for [`RP_ID`], by its credential id and its public
/// key as a COSE_Key.
pub struct Device {
    pub member: String,
    authenticator: Authenticator<Option<Passkey>, Person, AvailableBackend>,
    credential_id: Vec<u8>,
    public_key: Vec<u8>,
}

/// `future` run to its end on a runtime of its own.
fn run<T>(future: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(future)
}

/// DSSE's pre-authentication encoding of `payload` of `payload_type`.
fn pae(payload_type: &str, payload: &[u8]) -> Vec<u8> {
    let mut bytes = format!(
        "DSSEv1 {} {payload_type} {} ",
        payload_type.len(),
        payload.len()
    )
    .into_bytes();
    bytes.extend(payload);
    bytes
}

/// The certificate of `public`, a short-lived key's SubjectPublicKeyInfo,
/// issued by `authority` at `at` for ten minutes, for code signing,
/// carrying timber's passkey extension holding `passkey` where given.
fn member_leaf(
    authority: &Authority,
    public: &[u8],
    passkey: Option<&Value>,
    at: Duration,
) -> Vec<u8> {
    let mut extensions = vec![
        extension(
            KEY_USAGE,
            true,
            KeyUsage(KeyUsages::DigitalSignature.into())
                .to_der()
                .unwrap(),
        ),
        extension(
            EXTENDED_KEY_USAGE,
            false,
            ExtendedKeyUsage(vec![CODE_SIGNING]).to_der().unwrap(),
        ),
    ];
    if let Some(passkey) = passkey {
        extensions.push(extension(
            ObjectIdentifier::new_unwrap(EXTENSION),
            false,
            OctetString::new(passkey.to_string().into_bytes())
                .unwrap()
                .to_der()
                .unwrap(),
        ));
    }
    let tbs = TbsCertificate {
        version: Version::V3,
        serial_number: serial(),
        signature: algorithm(),
        issuer: ca_name(),
        validity: Validity {
            not_before: time(at),
            not_after: time(at + LIFE),
        },
        subject: Name::default(),
        subject_public_key_info: SubjectPublicKeyInfoOwned::from_der(public).unwrap(),
        issuer_unique_id: None,
        subject_unique_id: None,
        extensions: Some(extensions),
    };
    certificate(tbs, &authority.key)
}

impl StandIn {
    /// A member's device for `member`, its passkey made now for
    /// [`RP_ID`], its user verified.
    pub fn device(&self, member: &str) -> Device {
        let mut authenticator = Authenticator::new(
            Aaguid::new_empty(),
            None::<Passkey>,
            Person,
            AvailableBackend,
        );
        let made = run(authenticator.make_credential(make_credential::Request {
            client_data_hash: sha256(b"the member's passkey is made").to_vec().into(),
            rp: make_credential::PublicKeyCredentialRpEntity {
                id: RP_ID.into(),
                name: None,
            },
            user: webauthn::PublicKeyCredentialUserEntity {
                id: member.as_bytes().to_vec().into(),
                display_name: member.into(),
                name: member.into(),
            },
            pub_key_cred_params: vec![webauthn::PublicKeyCredentialParameters {
                ty: webauthn::PublicKeyCredentialType::PublicKey,
                alg: coset::iana::Algorithm::ES256,
            }],
            exclude_list: None,
            extensions: None,
            options: make_credential::Options {
                rk: true,
                up: true,
                uv: true,
            },
            pin_auth: None,
            pin_protocol: None,
        }))
        .expect("the software passkey is made");
        let credential = made
            .auth_data
            .attested_credential_data
            .expect("a passkey made names its credential");
        Device {
            member: member.into(),
            authenticator,
            credential_id: credential.credential_id().to_vec(),
            public_key: credential.key.clone().to_vec().unwrap(),
        }
    }

    /// The v0.3 bundle of `statement`, an in-toto statement, that `device`
    /// signs now as its member's yes.
    pub fn yes(&self, device: &mut Device, statement: &[u8]) -> Value {
        self.yes_departing(device, statement, Departure::None)
    }

    /// The v0.3 bundle of `statement` that `device` signs now, departing
    /// from a member's yes as `departure` says: a short-lived key made for
    /// it, the passkey's assertion over the SHA-256 of the key's
    /// SubjectPublicKeyInfo, the key's certificate from the newest
    /// authority carrying the passkey extension, the envelope signed with
    /// the key, and the stand-in's log's entry for it with its inclusion
    /// proof, a signed checkpoint and a signed entry timestamp.
    pub fn yes_departing(
        &self,
        device: &mut Device,
        statement: &[u8],
        departure: Departure,
    ) -> Value {
        let at = now().saturating_sub(self.state.lock().unwrap().ago);
        let short_lived = key();
        let public = spki_der(&short_lived);
        let asked_over = match departure {
            Departure::AssertionOverAnotherKey => spki_der(&key()),
            _ => public.clone(),
        };
        let client_data = json!({
            "type": "webauthn.get",
            "challenge": URL_SAFE_NO_PAD.encode(sha256(&asked_over)),
            "origin": format!("https://{RP_ID}"),
            "crossOrigin": false,
        })
        .to_string()
        .into_bytes();
        let asserted = run(device.authenticator.get_assertion(get_assertion::Request {
            rp_id: RP_ID.into(),
            client_data_hash: sha256(&client_data).to_vec().into(),
            allow_list: None,
            extensions: None,
            pin_auth: None,
            pin_protocol: None,
            options: get_assertion::Options {
                up: true,
                uv: departure != Departure::UserNotVerified,
            },
        }))
        .expect("the software passkey asserts");
        let passkey = json!({
            "member": device.member,
            "rp_id": RP_ID,
            "credential": {
                "id": URL_SAFE_NO_PAD.encode(&device.credential_id),
                "public_key": URL_SAFE_NO_PAD.encode(&device.public_key),
            },
            "assertion": {
                "authenticator_data": URL_SAFE_NO_PAD.encode(asserted.auth_data.to_vec()),
                "client_data_json": URL_SAFE_NO_PAD.encode(&client_data),
                "signature": URL_SAFE_NO_PAD.encode(&*asserted.signature),
            },
        });
        let authority = self.authorities.lock().unwrap().last().unwrap().clone();
        let leaf = member_leaf(
            &authority,
            &public,
            (departure != Departure::NoAssertion).then_some(&passkey),
            at,
        );
        self.bundle(&short_lived, leaf, statement)
    }

    /// The v0.3 bundle of `statement` signed with `short_lived`, certified
    /// by `leaf`, as the stand-in's log holds it.
    fn bundle(&self, short_lived: &SigningKey, leaf: Vec<u8>, statement: &[u8]) -> Value {
        let payload_type = timber_seams::IN_TOTO;
        let sig = signed(short_lived, &pae(payload_type, statement));
        let envelope = DsseEnvelope::new(
            payload_type.to_string(),
            PayloadBytes::from(statement.to_vec()),
            DsseSignature::new(SignatureBytes::new(sig), KeyId::default()),
        );
        let certificate = DerCertificate::new(leaf);
        let request = serde_json::to_vec(
            &sigstore_sign::rekor::DsseEntry::new(&envelope, &certificate).unwrap(),
        )
        .unwrap();
        let (status, answer) = log(&request, &self.keys, &self.state, &self.address);
        assert_eq!(status, 201, "the stand-in's log took no entry: {answer}");
        let (_, entry) = answer
            .as_object()
            .and_then(|entries| entries.iter().next())
            .expect("the log answers its entry");
        let entry: LogEntry = serde_json::from_value(entry.clone()).unwrap();
        let entry = entry.to_bundle_entry(KindVersion::DsseV001).unwrap();
        serde_json::to_value(
            BundleV03::with_certificate_and_dsse(certificate, envelope)
                .with_tlog_entry(entry)
                .into_bundle(),
        )
        .unwrap()
    }

    /// The trusted root's bytes as the stand-in writes it now, as a
    /// policy's repository would hold it.
    pub fn root_bytes(&self) -> Vec<u8> {
        std::fs::read(&self.root).unwrap()
    }

    /// The stand-in's newest certificate authority ended now, and a newer
    /// one, with a key of its own made now, begun now, which issues each
    /// member's certificate from now; the trusted root rewritten naming
    /// both, the ended one with its end (143).
    pub fn rotate(&self) {
        let at = now();
        let mut authorities = self.authorities.lock().unwrap();
        authorities.last_mut().unwrap().ended = Some(at);
        let newer = key();
        authorities.push(Authority {
            der: ca_certificate(&newer),
            key: newer,
            since: Some(at),
            ended: None,
        });
        std::fs::write(
            &self.root,
            trusted_root(&self.keys, &authorities, &self.address).to_string(),
        )
        .unwrap();
    }

    /// The trusted root's bytes with its authorities replaced by another,
    /// one with a key of its own made now, and its logs kept: a root that
    /// names none of the authorities that issued the stand-in's
    /// certificates.
    pub fn root_under_another_authority(&self) -> Vec<u8> {
        let another = key();
        let authorities = [Authority {
            der: ca_certificate(&another),
            key: another,
            since: None,
            ended: None,
        }];
        trusted_root(&self.keys, &authorities, &self.address)
            .to_string()
            .into_bytes()
    }

    /// The trusted root's bytes with its log's key replaced by another
    /// made now: a root that holds no log of the stand-in's entries.
    pub fn root_under_another_log(&self) -> Vec<u8> {
        let mut root: Value = serde_json::from_slice(&self.root_bytes()).unwrap();
        let der = spki_der(&key());
        root["tlogs"][0]["publicKey"]["rawBytes"] = json!(STANDARD.encode(&der));
        root["tlogs"][0]["logId"]["keyId"] = json!(STANDARD.encode(sha256(&der)));
        root.to_string().into_bytes()
    }

    /// The trusted root's bytes naming no log.
    pub fn root_with_no_log(&self) -> Vec<u8> {
        let mut root: Value = serde_json::from_slice(&self.root_bytes()).unwrap();
        root["tlogs"] = json!([]);
        root.to_string().into_bytes()
    }
}

/// The envelope timber carries for `bundle`, a member's yes: the bundle's
/// DSSE payload and type under its one signature, carrying the bundle's
/// verification material, its signer named `signer`.
pub fn envelope(bundle: &Value, signer: &str) -> Envelope {
    let dsse = &bundle["dsseEnvelope"];
    let decode = |field: &Value| STANDARD.decode(field.as_str().unwrap()).unwrap();
    Envelope::signed(
        dsse["payloadType"].as_str().unwrap(),
        decode(&dsse["payload"]),
        timber_seams::Signature {
            signer: SignerId::new(signer),
            keyid: String::new(),
            sig: decode(&dsse["signatures"][0]["sig"]),
            material: Some(bundle["verificationMaterial"].clone()),
        },
    )
}
