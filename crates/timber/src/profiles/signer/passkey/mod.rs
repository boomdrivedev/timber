//! The signer seam over a member's passkey (143): a person's move signed
//! with a short-lived key on the member's own device, whose certificate
//! the account's certificate authority issued on the passkey's assertion
//! over that key, logged in the account's log, and told apart offline
//! under the trusted root the policy names for the member, by the member
//! its certificate names (a-yes-that-moves-a-channel-is-the-members-signed-ask,
//! a-member-signs-with-a-short-lived-key-on-their-device,
//! a-bundle-is-verified-under-a-given-root-with-no-service).
//!
//! A member's yes is timber's promotion statement in a DSSE envelope,
//! signed with a short-lived P-256 key and carried as a Sigstore bundle
//! v0.3: the key's certificate, issued by an authority the root names; the
//! root's log entry for the envelope, of Rekor's `dsse` kind, with its
//! inclusion proof and a checkpoint a log key the root names signed; and
//! the envelope with its one signature. The certificate carries timber's
//! passkey extension, [`EXTENSION`], an OCTET STRING holding UTF-8 JSON:
//!
//! ```json
//! {
//!   "member": "mbr_7Q2",
//!   "rp_id": "<the relying party's id>",
//!   "credential": { "id": "<base64url>", "public_key": "<base64url COSE_Key>" },
//!   "assertion": {
//!     "authenticator_data": "<base64url>",
//!     "client_data_json": "<base64url>",
//!     "signature": "<base64url>"
//!   }
//! }
//! ```
//!
//! The assertion's challenge is the SHA-256 of the certificate's own
//! SubjectPublicKeyInfo, so the passkey was asked over this key. The
//! authority signs the certificate only after it checks the assertion
//! against the member's registered passkey; this profile checks it again,
//! under the authority's signature. It takes ES256 alone, the algorithm
//! every platform passkey offers.
//!
//! The profile signs nothing: a member signs on their own device, and no
//! host holds a key that signs as one.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use coset::{iana, CborSerializable, CoseKey, KeyType, Label, RegisteredLabelWithPrivate};
use p256::ecdsa::signature::Verifier as _;
use p256::ecdsa::{Signature as EcdsaSignature, VerifyingKey};
use p256::EncodedPoint;
use passkey_types::ctap2::{AuthenticatorData, Flags};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};
use sigstore_trust_root::TrustedRoot;
use sigstore_types::{Artifact, Bundle};
use sigstore_verify::{VerificationPolicy, Verifier};
use timber_seams::{
    Claim, Envelope, Made, MemberId, NamedSigner, Root, Seam, SeamError, SeamResult, Signature,
    Signer, SignerId, Source, Why,
};
use x509_cert::der::asn1::OctetString;
use x509_cert::der::{Decode, Encode};
use x509_cert::spki::ObjectIdentifier;
use x509_cert::Certificate;

use super::workflow::{rebuilt, subject, words};

/// The OID of timber's passkey extension, the one extension of timber's
/// a member's certificate carries: its value an OCTET STRING holding UTF-8
/// JSON that names the member, the relying party, the credential and the
/// assertion over the certificate's key. It is the first arc under a
/// private enterprise number, `1.3.6.1.4.1.<number>.1`, and the one place
/// that number is written: the profile, the stand-in authority and every
/// test read it from here.
///
/// The number is 32473, the enterprise number IANA sets aside for
/// documentation and examples (RFC 5612), which is no party's own and
/// which `const-oid` parses, standing in for the number IANA assigns
/// Boomdrive. Tests, the bolt and beta releases carry it; no stable
/// release does, since production would then keep signatures under it.
/// Boomdrive's number replaces this value in one change, and no verifier
/// reads both.
pub const EXTENSION: &str = "1.3.6.1.4.1.32473.1";

/// The passkey extension's JSON, as the account's certificate authority
/// writes it.
#[derive(Deserialize)]
struct Passkey {
    member: String,
    rp_id: String,
    credential: Credential,
    assertion: Assertion,
}

/// The member's registered passkey: its credential id and its public key
/// as a COSE_Key, each in unpadded base64url.
#[derive(Deserialize)]
struct Credential {
    #[allow(dead_code)]
    id: String,
    public_key: String,
}

/// The passkey's assertion over the certificate's key, each part in
/// unpadded base64url.
#[derive(Deserialize)]
struct Assertion {
    authenticator_data: String,
    client_data_json: String,
    signature: String,
}

/// The parts of the client data an assertion signs that this profile
/// reads.
#[derive(Deserialize)]
struct ClientData {
    #[serde(rename = "type")]
    ty: String,
    challenge: String,
}

/// A listing this profile reads, with its root parsed, or the words why
/// its root cannot be read.
struct Listed<'a> {
    named: &'a NamedSigner,
    root: &'a Root,
    member: &'a str,
}

/// The signer seam over a member's passkey: it verifies under the root
/// each member's listing carries, and signs nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Passkeys;

impl Passkeys {
    /// The signer seam and this profile, which every answer names.
    pub fn source() -> Source {
        Source::new(Seam::Signer, "passkey")
    }
}

/// The member id `listing`, `<member id>@<root>`, names under `root`.
fn member_of<'a>(listing: &'a NamedSigner, root: &Root) -> &'a str {
    listing
        .verified_by
        .strip_suffix(&format!("@{}", root.name))
        .unwrap_or(&listing.verified_by)
}

/// `root`'s bytes parsed as Sigstore's trusted root naming at least one
/// certificate authority and one log, or the words why not.
fn trusted(root: &Root) -> Result<TrustedRoot, String> {
    let text = std::str::from_utf8(&root.bytes).map_err(|e| e.to_string())?;
    let trusted = TrustedRoot::from_json(text).map_err(|e| e.to_string())?;
    if trusted.certificate_authorities.is_empty() {
        return Err("it names no certificate authority".into());
    }
    if trusted.tlogs.is_empty() {
        return Err("it names no log".into());
    }
    Ok(trusted)
}

/// `text`, unpadded base64url, decoded, or the words naming `what`.
fn decoded(text: &str, what: &str) -> Result<Vec<u8>, String> {
    URL_SAFE_NO_PAD
        .decode(text)
        .map_err(|e| format!("the passkey extension's {what} is no base64url: {e}"))
}

/// The passkey extension `certificate` carries, or the words why it
/// carries none that reads.
fn extension(certificate: &Certificate) -> Result<Passkey, String> {
    let oid = ObjectIdentifier::new_unwrap(EXTENSION);
    let held = certificate
        .tbs_certificate
        .extensions
        .iter()
        .flatten()
        .find(|e| e.extn_id == oid)
        .ok_or("the certificate holds no passkey assertion")?;
    let value = OctetString::from_der(held.extn_value.as_bytes())
        .map_err(|e| format!("the passkey extension is no OCTET STRING: {e}"))?;
    serde_json::from_slice(value.as_bytes())
        .map_err(|e| format!("the passkey extension is no passkey's JSON: {e}"))
}

/// The P-256 key `cose`, a COSE_Key of ES256, or the words why it is
/// none.
fn es256(cose: &[u8]) -> Result<VerifyingKey, String> {
    let key = CoseKey::from_slice(cose)
        .map_err(|e| format!("the passkey's public key is no COSE_Key: {e}"))?;
    if key.kty != KeyType::Assigned(iana::KeyType::EC2) {
        return Err("the passkey's public key is no elliptic curve key".into());
    }
    if key
        .alg
        .as_ref()
        .is_some_and(|alg| *alg != RegisteredLabelWithPrivate::Assigned(iana::Algorithm::ES256))
    {
        return Err("the passkey's key is of an algorithm other than ES256".into());
    }
    let param = |label: iana::Ec2KeyParameter| {
        key.params
            .iter()
            .find(|(l, _)| *l == Label::Int(label as i64))
            .map(|(_, v)| v)
    };
    if param(iana::Ec2KeyParameter::Crv).and_then(|v| v.as_integer())
        != Some((iana::EllipticCurve::P_256 as i64).into())
    {
        return Err("the passkey's key is on a curve other than P-256".into());
    }
    let coordinate = |label| {
        param(label)
            .and_then(|v| v.as_bytes())
            .filter(|b| b.len() == 32)
            .ok_or("the passkey's key names no P-256 point")
    };
    let (x, y) = (
        coordinate(iana::Ec2KeyParameter::X)?,
        coordinate(iana::Ec2KeyParameter::Y)?,
    );
    let point =
        EncodedPoint::from_affine_coordinates(x.as_slice().into(), y.as_slice().into(), false);
    VerifyingKey::from_encoded_point(&point)
        .map_err(|e| format!("the passkey's key is no P-256 point: {e}"))
}

/// The member the passkey extension of `certificate` names, once its
/// assertion holds: client data of type `webauthn.get` whose challenge is
/// the SHA-256 of the certificate's own SubjectPublicKeyInfo,
/// authenticator data naming the relying party the extension names with
/// the user present and verified, and a signature that verifies with the
/// passkey's public key over the authenticator data and the client data's
/// hash; or the words why it does not.
fn asserted(certificate: &[u8]) -> Result<String, String> {
    let certificate = Certificate::from_der(certificate)
        .map_err(|e| format!("the certificate does not parse: {e}"))?;
    let passkey = extension(&certificate)?;
    let spki = certificate
        .tbs_certificate
        .subject_public_key_info
        .to_der()
        .map_err(|e| format!("the certificate's key does not encode: {e}"))?;
    let client_data = decoded(&passkey.assertion.client_data_json, "client data")?;
    let read: ClientData = serde_json::from_slice(&client_data)
        .map_err(|e| format!("the assertion's client data is no client data: {e}"))?;
    if read.ty != "webauthn.get" {
        return Err(format!(
            "the assertion's client data is of type {}, not webauthn.get",
            read.ty
        ));
    }
    if read.challenge != URL_SAFE_NO_PAD.encode(Sha256::digest(&spki)) {
        return Err("the assertion is not over the certificate's key".into());
    }
    let authenticator_data = decoded(&passkey.assertion.authenticator_data, "authenticator data")?;
    let data = AuthenticatorData::from_slice(&authenticator_data)
        .map_err(|e| format!("the assertion's authenticator data does not parse: {e}"))?;
    if data.rp_id_hash() != Sha256::digest(passkey.rp_id.as_bytes()).as_slice() {
        return Err(format!(
            "the assertion's authenticator data names another relying party than {}",
            passkey.rp_id
        ));
    }
    if !data.flags.contains(Flags::UP) {
        return Err("the assertion says the user was not present".into());
    }
    if !data.flags.contains(Flags::UV) {
        return Err("the assertion says the user was not verified".into());
    }
    let key = es256(&decoded(&passkey.credential.public_key, "public key")?)?;
    let signature = EcdsaSignature::from_der(&decoded(&passkey.assertion.signature, "signature")?)
        .map_err(|e| format!("the assertion's signature is no ES256 signature: {e}"))?;
    let mut signed = authenticator_data;
    signed.extend(Sha256::digest(&client_data));
    key.verify(&signed, &signature).map_err(|_| {
        "the assertion's signature does not verify with the passkey's key".to_string()
    })?;
    Ok(passkey.member)
}

/// The member the certificate of `bundle` names, read with no verifying,
/// where it carries a passkey extension that reads.
pub fn named_member(bundle: &Bundle) -> Option<MemberId> {
    let certificate = Certificate::from_der(bundle.signing_certificate()?.as_bytes()).ok()?;
    extension(&certificate)
        .ok()
        .map(|p| MemberId::new(p.member))
}

impl Signer for Passkeys {
    /// Absent for every identity, saying a member signs on their own
    /// device, reaching nothing: timber holds no key that signs as a
    /// member (a-member-signs-with-a-short-lived-key-on-their-device,
    /// timber-signs-only-what-its-own-party-observed).
    fn sign(&self, _claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        Err(SeamError::absent(
            &Passkeys::source(),
            format!(
                "identity {identity}: no identity is at hand, since a member signs on their own \
                 device, and no host signs as one"
            ),
        ))
    }

    /// Refused, reaching nothing, for an envelope with no signature
    /// carrying a certificate and a log entry, as a key's. Then, for each
    /// of `signers` in order whose listing carries a root: its root
    /// parsed, unreadable naming the signer and the root where it does not
    /// parse as a trusted root naming a certificate authority and a log;
    /// the bundle rebuilt from the envelope and the signature's material
    /// and verified under that root, reaching no service: the certificate
    /// chained to an authority the root names at the log's time, the
    /// entry included under a log key the root names, and the signature
    /// over the envelope (142); the certificate's passkey assertion over
    /// its own key, its user present and verified; and the member it names
    /// the listing's. The first that holds is the answer, naming its
    /// member, never expired, made in no run (81, 143). The name the
    /// envelope gives its signer decides nothing (core.7). Refused naming
    /// the signers checked, with why, and the member the certificate names
    /// where it names one, otherwise (80).
    fn verify(&self, attestation: &Envelope, signers: &[NamedSigner]) -> SeamResult<Made> {
        let source = Passkeys::source();
        let refused = |said: String| {
            SeamError::refused(
                &source,
                Why::NoNamedSigner {
                    checked: signers.iter().map(|n| n.id.clone()).collect(),
                },
                Some(said),
            )
        };
        let carried: Vec<&Signature> = attestation
            .signatures
            .iter()
            .filter(|s| s.material.is_some())
            .collect();
        if carried.is_empty() {
            return Err(refused(
                "the envelope holds no signature carrying a certificate and a log entry".into(),
            ));
        }
        let listed: Vec<Listed> = signers
            .iter()
            .filter_map(|named| {
                named.root.as_ref().map(|root| Listed {
                    named,
                    root,
                    member: member_of(named, root),
                })
            })
            .collect();
        if listed.is_empty() {
            return Err(refused("no signer checked is listed as a member".into()));
        }
        let Some(digest) = subject(&attestation.payload) else {
            return Err(refused(
                "the envelope's payload is no in-toto statement about a SHA-256 digest".into(),
            ));
        };
        let mut said: Vec<String> = Vec::new();
        let mut note = |words: String| {
            if !said.contains(&words) {
                said.push(words);
            }
        };
        for listing in &listed {
            let root = trusted(listing.root).map_err(|words| {
                SeamError::unreadable(
                    &source,
                    format!(
                        "the root {} of the signer {}",
                        listing.root.name, listing.named.id
                    ),
                    Some(words),
                )
            })?;
            let verifier = Verifier::new(&root).map_err(|e| {
                SeamError::unreadable(
                    &source,
                    format!(
                        "the root {} of the signer {}",
                        listing.root.name, listing.named.id
                    ),
                    Some(e.to_string()),
                )
            })?;
            let policy = VerificationPolicy::any_identity().skip_sct();
            for held in &carried {
                let bundle = match rebuilt(attestation, held) {
                    Ok(bundle) => bundle,
                    Err(words) => {
                        note(words);
                        continue;
                    }
                };
                if let Some(member) = named_member(&bundle) {
                    note(format!("the certificate names the member {member}"));
                }
                if let Err(e) = verifier.verify(Artifact::Digest(digest.clone()), &bundle, &policy)
                {
                    note(format!(
                        "for {} under the root {}: {}",
                        listing.named.id,
                        listing.root.name,
                        words(&e)
                    ));
                    continue;
                }
                let certificate = bundle
                    .signing_certificate()
                    .map(|c| c.as_bytes().to_vec())
                    .unwrap_or_default();
                match asserted(&certificate) {
                    Ok(member) if member == listing.member => {
                        return Ok(Made {
                            signer: listing.named.id.clone(),
                            expired: false,
                            ran: None,
                            member: Some(MemberId::new(member)),
                        })
                    }
                    Ok(member) => note(format!(
                        "for {}: the certificate names the member {member}, and {} lists {}",
                        listing.named.id, listing.named.id, listing.member
                    )),
                    Err(words) => note(format!("for {}: {words}", listing.named.id)),
                }
            }
        }
        Err(refused(said.join("; ")))
    }

    /// Whether `listing` is a member's: the policy hands it with a root,
    /// whether or not that root parses, so verify answers one that does
    /// not unreadable naming its signer. It reaches nothing
    /// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
    fn reads(&self, listing: &NamedSigner) -> bool {
        listing.root.is_some()
    }
}
