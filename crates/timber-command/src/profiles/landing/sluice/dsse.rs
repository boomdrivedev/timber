//! A run record as sluice writes it, in either of its two forms, read
//! into the seams' envelope whole and written back as sluice wrote it, so
//! every byte sluice wrote is carried
//! (timber-signs-only-what-its-own-party-observed,
//! a-run-record-is-an-in-toto-statement-in-a-dsse-envelope):
//!
//! - A host's record is a bare DSSE envelope: the payload and each
//!   signature in base64, the standard alphabet with padding. It is
//!   written back in DSSE's own form.
//! - A pool's record is a Sigstore bundle of [`BUNDLE`], whose
//!   `dsseEnvelope` holds the statement and its one signature, and whose
//!   verification material holds the job's certificate and the log's
//!   entry. The envelope is read from the bundle, and its signature
//!   carries the bundle whole as its material, every byte of it, so it is
//!   written back as the bundle sluice wrote and never as the envelope
//!   alone.
//!
//! The reader verifies no signature. A check of a move tells each verdict
//! a provenance carries through the signer profiles the host binds, and
//! the workflow identity profile tells a carried bundle, every byte as
//! sluice wrote it, under the root it is given
//! (timber-signs-in-a-ci-job-by-its-workflow-identity,
//! a-bundle-is-verified-under-a-given-root-with-no-service).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use timber_seams::{Envelope, Signature, SignerId};
use timber_verify::profiles::signer::workflow::CARRIED;

/// The media type of the one form of Sigstore bundle sluice writes.
pub(super) const BUNDLE: &str = "application/vnd.dev.sigstore.bundle.v0.3+json";

/// The envelope's JSON, its fields in the order sluice writes them.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Dsse {
    payload: String,
    payload_type: String,
    signatures: Vec<DsseSignature>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DsseSignature {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    keyid: String,
    sig: String,
}

/// What this reader takes of a Sigstore bundle: its media type, which
/// tells a bundle from a bare envelope, and its DSSE envelope. The rest
/// is carried whole, unread.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Bundle {
    media_type: Option<Value>,
    dsse_envelope: Option<Value>,
}

/// The envelope `bytes` hold, each signature found under `signer`; or
/// why they hold none, naming what is not a DSSE envelope, not a bundle
/// sluice writes, or not base64.
pub(super) fn read(bytes: &[u8], signer: &SignerId) -> Result<Envelope, String> {
    if let Ok(Bundle {
        media_type: Some(media_type),
        dsse_envelope,
    }) = serde_json::from_slice(bytes)
    {
        return bundled(bytes, &media_type, dsse_envelope, signer);
    }
    let dsse: Dsse = serde_json::from_slice(bytes)
        .map_err(|e| format!("the record is not a DSSE envelope: {e}"))?;
    opened(dsse, signer)
}

/// The envelope the bundle `bytes` holds, of `media_type`, its one
/// signature carrying the bundle whole; or why it holds none.
fn bundled(
    bytes: &[u8],
    media_type: &Value,
    dsse_envelope: Option<Value>,
    signer: &SignerId,
) -> Result<Envelope, String> {
    if media_type.as_str() != Some(BUNDLE) {
        let named = media_type
            .as_str()
            .map_or_else(|| media_type.to_string(), str::to_string);
        return Err(format!("the record is a bundle of {named}, not {BUNDLE}"));
    }
    let Some(dsse) = dsse_envelope else {
        return Err("the bundle holds no DSSE envelope".into());
    };
    let dsse: Dsse = serde_json::from_value(dsse)
        .map_err(|e| format!("the bundle's envelope is not a DSSE envelope: {e}"))?;
    let written =
        std::str::from_utf8(bytes).map_err(|e| format!("the bundle is not UTF-8: {e}"))?;
    let mut envelope = opened(dsse, signer)?;
    let held = envelope.signatures.len();
    let [signature] = envelope.signatures.as_mut_slice() else {
        return Err(format!(
            "the bundle's envelope holds {held} signatures, not one"
        ));
    };
    signature.material = Some(json!({ CARRIED: written }));
    Ok(envelope)
}

/// The seams' envelope of `dsse`, each signature found under `signer`;
/// or why it is none, naming what is not base64.
fn opened(dsse: Dsse, signer: &SignerId) -> Result<Envelope, String> {
    let payload = STANDARD
        .decode(&dsse.payload)
        .map_err(|e| format!("the envelope's payload is not base64: {e}"))?;
    let signatures = dsse
        .signatures
        .into_iter()
        .enumerate()
        .map(|(n, s)| {
            Ok(Signature {
                signer: signer.clone(),
                keyid: s.keyid,
                sig: STANDARD
                    .decode(&s.sig)
                    .map_err(|e| format!("signature {} is not base64: {e}", n + 1))?,
                material: None,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(Envelope {
        payload_type: dsse.payload_type,
        payload,
        signatures,
    })
}

/// `envelope` as sluice wrote it: the bundle its one signature carries,
/// byte for byte, for a pool's record; DSSE's own form for a host's.
pub(super) fn write(envelope: &Envelope) -> Vec<u8> {
    if let Some(bundle) = carried(envelope) {
        return bundle.as_bytes().to_vec();
    }
    serde_json::to_vec(&Dsse {
        payload: STANDARD.encode(&envelope.payload),
        payload_type: envelope.payload_type.clone(),
        signatures: envelope
            .signatures
            .iter()
            .map(|s| DsseSignature {
                keyid: s.keyid.clone(),
                sig: STANDARD.encode(&s.sig),
            })
            .collect(),
    })
    .expect("an envelope is plain data")
}

/// The bundle `envelope`'s one signature carries whole, where it
/// carries one.
fn carried(envelope: &Envelope) -> Option<&str> {
    envelope.sole()?.material.as_ref()?.get(CARRIED)?.as_str()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use ssh_key::SshSig;
    use timber_seams::{ClaimKind, Digest, NamedSigner, SignedAs, Signer, IN_TOTO};
    use timber_verify::profiles::signer::host_key::RESULT_NAMESPACE;

    use super::super::fixtures::{HOST, NAMED, NAMED_KEY, NAMED_STATEMENT, POOL};
    use super::*;
    use crate::profiles::signer::host_key::HostKey;

    /// An envelope of a payload type and a payload, with up to three
    /// signatures, each with a key id or none, all found under `forge`.
    fn envelopes() -> impl Strategy<Value = Envelope> {
        let signature = (
            prop::option::of("[A-Za-z0-9:+/=]{1,16}"),
            prop::collection::vec(any::<u8>(), 0..24),
        )
            .prop_map(|(keyid, sig)| Signature {
                signer: SignerId::new("forge"),
                keyid: keyid.unwrap_or_default(),
                sig,
                material: None,
            });
        (
            "\\PC{0,24}",
            prop::collection::vec(any::<u8>(), 0..48),
            prop::collection::vec(signature, 0..4),
        )
            .prop_map(|(payload_type, payload, signatures)| Envelope {
                payload_type,
                payload,
                signatures,
            })
    }

    proptest! {
        /// Every envelope in DSSE's form reads back whole, each signature
        /// with its key id or none, and writes back byte for byte, so the
        /// record sluice wrote is the one carried
        /// (timber-reads-sluice-and-moon-and-neither-knows-timber).
        #[test]
        fn every_envelope_reads_back_whole_and_writes_back_byte_for_byte(
            envelope in envelopes()
        ) {
            let written = write(&envelope);
            let read = read(&written, &SignerId::new("forge")).unwrap();
            prop_assert_eq!(&read, &envelope);
            prop_assert_eq!(write(&read), written);
        }
    }

    #[test]
    fn a_record_reads_whole_and_writes_back_byte_for_byte() {
        let envelope = read(HOST.as_bytes(), &SignerId::new("box")).unwrap();
        assert_eq!(envelope.payload_type, IN_TOTO);
        let statement: serde_json::Value = serde_json::from_slice(&envelope.payload).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://agentplot.github.io/sluice/run/v1"
        );
        let [signature] = <[Signature; 1]>::try_from(envelope.signatures.clone()).unwrap();
        assert_eq!(signature.signer, SignerId::new("box"));
        assert_eq!(
            signature.keyid,
            "SHA256:CdVlctE2MfRT0SW66nFxbFKlCYivo5gE7QtIXVFsRxI"
        );
        assert!(signature
            .sig
            .starts_with(b"-----BEGIN SSH SIGNATURE-----\n"));
        assert_eq!(write(&envelope), HOST.as_bytes());
    }

    /// A pool's record is read from its bundle, and its signature carries
    /// the bundle whole, the newline sluice wrote after it among its bytes,
    /// so it is written back byte for byte and never as the envelope alone
    /// (timber-signs-only-what-its-own-party-observed).
    #[test]
    fn a_bundle_is_kept_whole() {
        // sluice names a record by its digest: the fixture is the file
        // `df32f393ebcd5fc4.json`, as the pool wrote it.
        assert!(Digest::of(POOL.as_bytes())
            .hex()
            .starts_with("df32f393ebcd5fc4"));
        let envelope = read(POOL.as_bytes(), &SignerId::new("forge")).unwrap();
        assert_eq!(envelope.payload_type, IN_TOTO);
        let [signature] = <[Signature; 1]>::try_from(envelope.signatures.clone()).unwrap();
        assert_eq!(signature.signer, SignerId::new("forge"));
        assert_eq!(signature.material, Some(json!({ "bundle": POOL })));
        assert_eq!(write(&envelope), POOL.as_bytes());
    }

    /// sluice's example of a run that names its files is the one that
    /// sluice fixed and signed: each file has its digest, the envelope
    /// holds the statement beside it, and the signature is its signer's
    /// over that statement.
    #[test]
    fn sluices_example_is_kept_as_sluice_signed_it() {
        assert_eq!(
            Digest::of(NAMED.as_bytes()).hex(),
            "88fc02387ac44af1c362d53f74fa74305ba55a53e2763e01afa685e2f6ca5608"
        );
        assert_eq!(
            Digest::of(NAMED_STATEMENT.as_bytes()).hex(),
            "07643801ae37afdbf6eb892db4bffeebf782a8d23231f1cd17e45ae767348351"
        );
        let envelope = read(NAMED.as_bytes(), &SignerId::new("box")).unwrap();
        assert_eq!(envelope.payload_type, IN_TOTO);
        let held: Value = serde_json::from_slice(&envelope.payload).unwrap();
        let decoded: Value = serde_json::from_str(NAMED_STATEMENT).unwrap();
        assert_eq!(held, decoded);
        let signature = SshSig::from_pem(&envelope.sole().unwrap().sig).unwrap();
        assert_eq!(signature.namespace(), RESULT_NAMESPACE);
        let signers = [NamedSigner {
            id: SignerId::new("studio"),
            verified_by: NAMED_KEY.into(),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![],
            root: None,
            installations: None,
        }];
        let made = HostKey::verifying()
            .verify(&envelope, &signers, SignedAs::Result)
            .expect("the example's signature is its signer's");
        assert_eq!(made.signer, SignerId::new("studio"));
    }

    #[test]
    fn what_is_not_an_envelope_or_not_base64_says_why() {
        let signer = SignerId::new("box");
        let not_json = read(b"a record changed by hand", &signer).unwrap_err();
        assert!(
            not_json.starts_with("the record is not a DSSE envelope"),
            "{not_json}"
        );
        let not_dsse = read(br#"{"payload":"e30="}"#, &signer).unwrap_err();
        assert!(
            not_dsse.starts_with("the record is not a DSSE envelope"),
            "{not_dsse}"
        );
        let payload = read(
            br#"{"payload":"not base64!","payloadType":"t","signatures":[]}"#,
            &signer,
        )
        .unwrap_err();
        assert!(
            payload.starts_with("the envelope's payload is not base64"),
            "{payload}"
        );
        let sig = read(
            br#"{"payload":"e30=","payloadType":"t","signatures":[{"sig":"AQI="},{"sig":"%%"}]}"#,
            &signer,
        )
        .unwrap_err();
        assert!(sig.starts_with("signature 2 is not base64"), "{sig}");
    }
}
