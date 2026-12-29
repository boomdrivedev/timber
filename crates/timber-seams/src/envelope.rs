//! The envelope that carries a claim signed
//! (an-attestation-is-kept-only-beside-its-digest), in the bytes that it was
//! written in: DSSE's own JSON, whoever wrote it.
//!
//! An envelope's digest is of its own bytes. The bytes are kept beside what
//! they hold, a place that keeps or sends an envelope takes [`Envelope::written`],
//! and one inside another record's JSON is those bytes in base64 ([`text`]).
//! [`Envelope`] has no serializer, so nothing writes one again.

use std::fmt;
use std::ops::Deref;
use std::str::FromStr;

use base64::alphabet;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig, STANDARD};
use base64::engine::DecodePaddingMode;
use base64::Engine;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::once::Once;
use crate::{canonical, Digest, SignerId};

/// A payload signed: what it holds, and the bytes that it was written in.
/// What it holds is read through it and never changed in it, since a change
/// is another envelope ([`Envelope::changed`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    held: Sealed,
    written: Vec<u8>,
}

/// What an envelope holds: the payload's type, the payload,
/// and the signatures over them
/// (timber-signs-only-what-its-own-party-observed). A claim of timber's
/// form holds exactly one signature, its one signer's; an envelope
/// carried from another party holds every signature it was made with, in
/// the order made, each with its key id as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sealed {
    pub payload_type: String,
    pub payload: Vec<u8>,
    pub signatures: Vec<Signature>,
}

/// One signer's signature, as its signer profile makes and reads it: the
/// identity it was found under, the key id as its maker wrote it, empty
/// when the maker named none, the signature's bytes, and the material its
/// profile verifies it by where the policy's listing alone does not hold
/// it (10, 142).
///
/// A workflow identity's signature carries its certificate and the log's
/// entry in `material`, with the media type of their form, as Sigstore's
/// bundle writes both. The core reads none of it: only the profile that made it
/// does. The name and the key id are hints, and decide nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub signer: SignerId,
    pub keyid: String,
    pub sig: Vec<u8>,
    pub material: Option<Value>,
}

/// DSSE's JSON envelope (secure-systems-lab/dsse, `envelope.md`), its fields
/// in that document's order. A reader passes over a member that it doesn't
/// know, as DSSE asks.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Dsse {
    payload: String,
    payload_type: String,
    signatures: Vec<DsseSignature>,
}

/// A signature of [`Dsse`]: DSSE's two members, then timber's own two, which
/// DSSE lets a producer add.
#[derive(Serialize, Deserialize)]
struct DsseSignature {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    keyid: String,
    sig: String,
    #[serde(default = "unnamed", skip_serializing_if = "nameless")]
    signer: SignerId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    material: Option<Value>,
}

/// The signer of a signature whose maker wrote no name.
fn unnamed() -> SignerId {
    SignerId::new("")
}

fn nameless(signer: &SignerId) -> bool {
    signer.as_str().is_empty()
}

/// `text` out of base64, in the standard alphabet or the one for URLs, padded
/// or not: DSSE allows either.
fn decoded(text: &str) -> Result<Vec<u8>, base64::DecodeError> {
    const ANY: GeneralPurposeConfig =
        GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent);
    let alphabet = match text.contains(['-', '_']) {
        true => &alphabet::URL_SAFE,
        false => &alphabet::STANDARD,
    };
    GeneralPurpose::new(alphabet, ANY).decode(text)
}

impl Deref for Envelope {
    type Target = Sealed;

    fn deref(&self) -> &Sealed {
        &self.held
    }
}

/// Its bytes in standard base64, as an event and an export hold it.
impl fmt::Display for Envelope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&STANDARD.encode(&self.written))
    }
}

/// The envelope whose bytes a text in standard base64 is, or why it is none.
impl FromStr for Envelope {
    type Err = String;

    fn from_str(text: &str) -> Result<Envelope, String> {
        let bytes = STANDARD
            .decode(text)
            .map_err(|e| format!("bytes that are no base64: {e}"))?;
        Envelope::read(&bytes).map_err(|e| format!("an envelope that does not read: {e}"))
    }
}

/// An envelope, or a list of them, or one that may be absent, as a member of
/// another record's JSON: its bytes in base64. [`Envelope`] has no serializer
/// of its own, so each member that holds one names this module.
pub mod text {
    use serde::de::{DeserializeOwned, Error as _};

    use super::{Deserializer, Envelope, Serialize, Serializer};

    /// What holds envelopes, and the texts that stand for them.
    pub trait Texts: Sized {
        type Written: Serialize + DeserializeOwned;
        fn written(&self) -> Self::Written;
        fn read(written: Self::Written) -> Result<Self, String>;
    }

    impl Texts for Envelope {
        type Written = String;

        fn written(&self) -> String {
            self.to_string()
        }

        fn read(written: String) -> Result<Envelope, String> {
            written.parse()
        }
    }

    impl Texts for Vec<Envelope> {
        type Written = Vec<String>;

        fn written(&self) -> Vec<String> {
            self.iter().map(Texts::written).collect()
        }

        fn read(written: Vec<String>) -> Result<Vec<Envelope>, String> {
            written.into_iter().map(Texts::read).collect()
        }
    }

    impl Texts for Option<Envelope> {
        type Written = Option<String>;

        fn written(&self) -> Option<String> {
            self.as_ref().map(Texts::written)
        }

        fn read(written: Option<String>) -> Result<Option<Envelope>, String> {
            written.map(Texts::read).transpose()
        }
    }

    pub fn serialize<T: Texts, S: Serializer>(held: &T, serializer: S) -> Result<S::Ok, S::Error> {
        held.written().serialize(serializer)
    }

    pub fn deserialize<'de, T: Texts, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<T, D::Error> {
        let written = <T::Written as serde::Deserialize>::deserialize(deserializer)?;
        T::read(written).map_err(D::Error::custom)
    }
}

impl Envelope {
    /// `payload` of `payload_type` under `signature` alone: every claim that timber signs.
    pub fn signed(
        payload_type: impl Into<String>,
        payload: Vec<u8>,
        signature: Signature,
    ) -> Envelope {
        Envelope::of(Sealed {
            payload_type: payload_type.into(),
            payload,
            signatures: vec![signature],
        })
    }

    /// `held` in DSSE's JSON.
    pub fn of(held: Sealed) -> Envelope {
        let written = canonical(&Dsse {
            payload: STANDARD.encode(&held.payload),
            payload_type: held.payload_type.clone(),
            signatures: held
                .signatures
                .iter()
                .map(|s| DsseSignature {
                    keyid: s.keyid.clone(),
                    sig: STANDARD.encode(&s.sig),
                    signer: s.signer.clone(),
                    material: s.material.clone(),
                })
                .collect(),
        });
        Envelope { held, written }
    }

    /// The envelope that `bytes` are, which it keeps as they are. Bytes that
    /// give a member twice are none, since two readers would read two.
    pub fn read(bytes: &[u8]) -> Result<Envelope, serde_json::Error> {
        let Once(read) = serde_json::from_slice(bytes)?;
        Ok(Envelope {
            held: serde_json::from_value::<Dsse>(read)?.held()?,
            written: bytes.to_vec(),
        })
    }

    /// Its bytes as they were written: what every store, event and export
    /// holds of it.
    pub fn written(&self) -> &[u8] {
        &self.written
    }

    /// The envelope that holds what this one does but for `change`.
    pub fn changed(&self, change: impl FnOnce(&mut Sealed)) -> Envelope {
        let mut held = self.held.clone();
        change(&mut held);
        Envelope::of(held)
    }

    /// The one signature of an envelope that holds exactly one.
    pub fn sole(&self) -> Option<&Signature> {
        match self.signatures.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// The envelope's own digest, by which a promotion names the one it
    /// follows
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head):
    /// the digest of the bytes that it was written in.
    pub fn digest(&self) -> Digest {
        Digest::of(&self.written)
    }

    /// The digest of the signed payload alone, by which a reader remembers a
    /// move that it took. What stands around the payload is not signed, so
    /// whoever hands the envelope on can write it another way, and this digest
    /// stays.
    pub fn payload_digest(&self) -> Digest {
        Digest::of(&self.payload)
    }
}

impl Dsse {
    fn held(self) -> Result<Sealed, serde_json::Error> {
        let bytes = |what: &str, text: &str| {
            decoded(text)
                .map_err(|e| serde_json::Error::custom(format!("its {what} is not base64: {e}")))
        };
        Ok(Sealed {
            payload: bytes("payload", &self.payload)?,
            payload_type: self.payload_type,
            signatures: self
                .signatures
                .into_iter()
                .map(|s| {
                    Ok(Signature {
                        signer: s.signer,
                        keyid: s.keyid,
                        sig: bytes("signature", &s.sig)?,
                        material: s.material,
                    })
                })
                .collect::<Result<_, serde_json::Error>>()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An envelope keeps the bytes it is read from, whatever stands between its
    /// members, and its digest is of them.
    #[test]
    fn an_envelope_keeps_its_bytes_and_its_digest() {
        let given = br#"{ "payload": "cA==",  "payloadType": "t", "signatures": [] }"#;
        let read = Envelope::read(given).unwrap();
        assert_eq!(read.written(), given);
        assert_eq!(read.digest(), Digest::of(given));
        let again: Envelope = read.to_string().parse().unwrap();
        assert_eq!(again, read);
    }

    /// The members of DSSE's document by their names, timber's own two beside
    /// them, and none for a hint or a material that there is not.
    #[test]
    fn an_envelope_is_written_as_dsse_says() {
        let mut held = Sealed {
            payload_type: "t".into(),
            payload: b"p".to_vec(),
            signatures: vec![Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![1, 2],
                material: None,
            }],
        };
        assert_eq!(
            std::str::from_utf8(Envelope::of(held.clone()).written()).unwrap(),
            r#"{"payload":"cA==","payloadType":"t","signatures":[{"sig":"AQI=","signer":"host"}]}"#
        );
        held.signatures[0].keyid = "SHA256:studio".into();
        held.signatures[0].material = Some(serde_json::json!({ "log": 1 }));
        assert_eq!(
            std::str::from_utf8(Envelope::of(held).written()).unwrap(),
            r#"{"payload":"cA==","payloadType":"t","signatures":[{"keyid":"SHA256:studio","sig":"AQI=","signer":"host","material":{"log":1}}]}"#
        );
    }

    /// Another producer's envelope: a member that timber does not know, base64
    /// for URLs with no padding, and no name beside the signature. Its digest
    /// is of the bytes given.
    #[test]
    fn envelope_of_another_producer_reads_whole() {
        let given = br#"{ "payloadType": "t", "later": {},
            "payload": "-_8", "signatures": [{ "sig": "AQI", "cert": "x" }] }"#;
        let read = Envelope::read(given).unwrap();
        assert_eq!(read.payload, [0xfb, 0xff]);
        let one = read.sole().unwrap();
        assert_eq!(
            (one.sig.as_slice(), one.keyid.as_str()),
            (&[1u8, 2][..], "")
        );
        assert_eq!(one.signer, SignerId::new(""));
        assert_eq!(read.written(), given);
        assert_eq!(read.digest(), Digest::of(given));
    }

    #[test]
    fn an_envelope_of_another_form_says_why() {
        for (given, why) in [
            (&br#"{"payload":[1]}"#[..], "expected a string"),
            (br#"{"payloadType":"t","payload":"e30="}"#, "signatures"),
            (
                br#"{"payloadType":"t","payload":"%","signatures":[]}"#,
                "its payload is not base64",
            ),
            (
                br#"{"payloadType":"t","payload":"e30=","signatures":[],"later":{"a":1,"a":2}}"#,
                "it gives `a` twice",
            ),
        ] {
            let said = Envelope::read(given).unwrap_err().to_string();
            assert!(said.contains(why), "{said}");
        }
    }
}
