//! The proof of a version: the signed records that it was judged by, in
//! one JSON form, so a deploy tool can check the version by itself. A
//! followed channel's records are in the same form, [`Bytes`] and
//! [`text`](crate::envelope::text), so one reader reads both. An envelope
//! stands in it as the bytes that it was written in, DSSE's own JSON.
//!
//! The proof names nobody to trust: it holds no signer list, no policy, no
//! root and no answer of timber's check, and nobody signs it. Whoever
//! reads it brings a policy of their own
//! (an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version).

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::once::Once;
use crate::{Digest, Envelope};

/// The form of a proof that this timber writes, and the one it reads. A
/// later form has a greater number.
pub const FORMAT: &str = "timber-proof/1";

/// Bytes as a record holds them, base64 in its JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bytes(pub Vec<u8>);

impl Serialize for Bytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        STANDARD.encode(&self.0).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Bytes, D::Error> {
        let text = String::deserialize(deserializer)?;
        STANDARD
            .decode(&text)
            .map(Bytes)
            .map_err(|e| serde::de::Error::custom(format!("bytes that are no base64: {e}")))
    }
}

/// What was signed for a version: its index as its store holds it, by its
/// digest; the manifest of each artifact that the index names, in the same
/// way, so that a signed record leads to each file's own SHA-256; every claim beside the index and beside each of its artifacts;
/// and the moves of its channel, oldest first. Each envelope stands as its
/// signer made it. Its JSON begins with [`FORMAT`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Once")]
pub struct Proof {
    format: Format,
    pub indexes: BTreeMap<Digest, Bytes>,
    pub manifests: BTreeMap<Digest, Bytes>,
    #[serde(with = "crate::envelope::text")]
    pub claims: Vec<Envelope>,
    #[serde(with = "crate::envelope::text")]
    pub moves: Vec<Envelope>,
}

impl Proof {
    pub fn new(
        indexes: BTreeMap<Digest, Bytes>,
        manifests: BTreeMap<Digest, Bytes>,
        claims: Vec<Envelope>,
        moves: Vec<Envelope>,
    ) -> Proof {
        Proof {
            format: Format,
            indexes,
            manifests,
            claims,
            moves,
        }
    }
}

/// [`FORMAT`], the one form that a [`Proof`] is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Format;

impl Serialize for Format {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        FORMAT.serialize(serializer)
    }
}

/// A proof's members beside its form, which was read before them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Members {
    indexes: BTreeMap<Digest, Bytes>,
    manifests: BTreeMap<Digest, Bytes>,
    #[serde(with = "crate::envelope::text")]
    claims: Vec<Envelope>,
    #[serde(with = "crate::envelope::text")]
    moves: Vec<Envelope>,
}

impl TryFrom<Once> for Proof {
    type Error = String;

    /// The form is read first, so a later one is refused by its name and
    /// not by a member that it added.
    fn try_from(Once(value): Once) -> Result<Proof, String> {
        let Value::Object(mut members) = value else {
            return Err("a proof is one JSON object".into());
        };
        match members.remove("format") {
            Some(Value::String(format)) if format == FORMAT => {}
            Some(format) => {
                return Err(format!(
                    "a proof of the format {format}, and this timber reads \"{FORMAT}\""
                ))
            }
            None => return Err(format!("no format, which a proof gives as \"{FORMAT}\"")),
        }
        let Members {
            indexes,
            manifests,
            claims,
            moves,
        } = serde_json::from_value(Value::Object(members)).map_err(|e| e.to_string())?;
        Ok(Proof::new(indexes, manifests, claims, moves))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::{Signature, SignerId, IN_TOTO};

    fn envelope(payload: &[u8]) -> Envelope {
        Envelope::signed(
            IN_TOTO,
            payload.to_vec(),
            Signature {
                signer: SignerId::new("ci"),
                keyid: String::new(),
                sig: vec![7, 7],
                material: None,
            },
        )
    }

    fn proof(index: &[u8], claims: &[Vec<u8>], moves: &[Vec<u8>]) -> Proof {
        Proof::new(
            BTreeMap::from([(Digest::of(index), Bytes(index.to_vec()))]),
            BTreeMap::from([(Digest::of(b"manifest"), Bytes(b"manifest".to_vec()))]),
            claims.iter().map(|payload| envelope(payload)).collect(),
            moves.iter().map(|payload| envelope(payload)).collect(),
        )
    }

    fn refused(value: Value) -> String {
        serde_json::from_value::<Proof>(value)
            .expect_err("it was read")
            .to_string()
    }

    // Requirement: The proof is one file that says its own form

    proptest! {
        /// It holds the same envelopes in the same order, and writes the same
        /// bytes again.
        #[test]
        fn a_proof_reads_back_and_writes_the_same_bytes(
            index in any::<Vec<u8>>(),
            claims in prop::collection::vec(any::<Vec<u8>>(), 0..4),
            moves in prop::collection::vec(any::<Vec<u8>>(), 0..4),
        ) {
            let proof = proof(&index, &claims, &moves);
            let written = serde_json::to_string(&proof).unwrap();
            let read: Proof = serde_json::from_str(&written).unwrap();
            prop_assert_eq!(&read, &proof);
            prop_assert_eq!(serde_json::to_string(&read).unwrap(), written);
        }
    }

    #[test]
    fn a_proof_is_written_with_its_form_first_and_five_members() {
        let proof = proof(b"index", &[b"claim".to_vec()], &[b"move".to_vec()]);
        let base64 = |payload: &[u8]| STANDARD.encode(envelope(payload).written());
        assert_eq!(
            serde_json::to_string(&proof).unwrap(),
            format!(
                r#"{{"format":"timber-proof/1","indexes":{{"{}":"aW5kZXg="}},"manifests":{{"{}":"bWFuaWZlc3Q="}},"claims":["{}"],"moves":["{}"]}}"#,
                Digest::of(b"index"),
                Digest::of(b"manifest"),
                base64(b"claim"),
                base64(b"move"),
            )
        );
    }

    /// An entry is DSSE's own JSON, by its members alone.
    #[test]
    fn an_entry_is_an_envelope_in_dsses_own_form() {
        let written = json!(proof(b"index", &[b"claim".to_vec()], &[]));
        let entry = STANDARD.decode(written["claims"][0].as_str().unwrap());
        let entry: Value = serde_json::from_slice(&entry.unwrap()).unwrap();
        let signature = json!({ "sig": "Bwc=", "signer": "ci" });
        let expected = json!({
            "payload": "Y2xhaW0=",
            "payloadType": IN_TOTO,
            "signatures": [signature],
        });
        assert_eq!(entry, expected);
    }

    /// An entry keeps the bytes that it came in, whatever stands between its
    /// members, so its digest is theirs.
    #[test]
    fn an_entrys_digest_is_of_the_bytes_that_it_holds() {
        let mut bytes = envelope(b"claim").written().to_vec();
        bytes.splice(1..1, *b"\n  ");
        let mut written = json!(proof(b"index", &[], &[]));
        written["claims"] = json!([STANDARD.encode(&bytes)]);
        let read: Proof = serde_json::from_value(written.clone()).unwrap();
        assert_eq!(read.claims[0].payload, b"claim");
        assert_eq!(read.claims[0].digest(), Digest::of(&bytes));
        assert_eq!(json!(read), written);
    }

    // Requirement: A form that a reader does not know is refused

    /// The form is refused before the member that it added.
    #[test]
    fn a_later_form_is_refused_by_its_name() {
        let said = refused(json!({ "format": "timber-proof/2", "logs": [] }));
        assert!(
            said.contains("timber-proof/2") && said.contains(FORMAT),
            "{said}"
        );
        assert!(!said.contains("logs"), "{said}");
        assert!(refused(json!({ "claims": [] })).contains("no format"));
        assert!(refused(json!([])).contains("one JSON object"));
    }

    #[test]
    fn another_member_is_refused_by_its_name() {
        let mut written = json!(proof(b"index", &[], &[]));
        written["trusted"] = json!(["ci"]);
        let said = refused(written);
        assert!(said.contains("trusted"), "{said}");
    }

    #[test]
    fn a_member_that_stands_twice_is_refused_by_its_name() {
        let written = serde_json::to_string(&proof(b"index", &[], &[])).unwrap();
        let twice = written.replace(r#""moves":[]"#, r#""moves":[],"moves":[]"#);
        let not = serde_json::from_str::<Proof>(&twice).unwrap_err();
        assert!(not.to_string().contains("it gives `moves` twice"), "{not}");
    }

    #[test]
    fn a_member_that_lacks_is_refused_by_its_name() {
        for member in ["indexes", "manifests", "claims", "moves"] {
            let mut written = json!(proof(b"index", &[], &[]));
            written.as_object_mut().unwrap().remove(member);
            let said = refused(written);
            assert!(said.contains(member), "{said}");
        }
    }
}
