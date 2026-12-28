//! A run record's bytes as sluice wrote them, given back from the seams'
//! envelope that holds them, and the digest that a landing commit names the
//! record by (timber-signs-only-what-its-own-party-observed).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use timber_seams::{Digest, Envelope};

use crate::profiles::signer::workflow::CARRIED;

/// The envelope's JSON, its fields in the order sluice writes them.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Dsse {
    pub payload: String,
    pub payload_type: String,
    pub signatures: Vec<DsseSignature>,
}

/// A signature of an envelope, with its key's id where it has one.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DsseSignature {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub keyid: String,
    pub sig: String,
}

/// `envelope` as sluice wrote it: the bundle its one signature carries,
/// byte for byte, for a pool's record; DSSE's own form for a host's.
pub fn written(envelope: &Envelope) -> Vec<u8> {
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

/// The digest that a landing commit names the signed result in `envelope`
/// by: the SHA-256 of its whole bytes as sluice wrote them ([`written`]),
/// the signature included. The envelope's own digest is of timber's form of
/// it, with the name it was found under, and is another.
pub fn digest(envelope: &Envelope) -> Digest {
    Digest::of(&written(envelope))
}

/// The bundle `envelope`'s one signature carries whole, where it
/// carries one.
fn carried(envelope: &Envelope) -> Option<&str> {
    envelope.sole()?.material.as_ref()?.get(CARRIED)?.as_str()
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_fakes::form::{sealed, Form};
    use timber_seams::{
        BuildId, Check, Claim, Ecosystem, EcosystemName, Outcome, OutputName, Revision, Signature,
        SignerId, Verdict, Version, IN_TOTO,
    };

    use super::*;
    use crate::provenance::{Carried, Provenance};

    /// The statement `{}` in an envelope as sluice writes a host's record.
    const HOST: &str = r#"{"payload":"e30=","payloadType":"application/vnd.in-toto+json","signatures":[{"keyid":"SHA256:studio","sig":"AQID"}]}"#;

    /// The same envelope in a bundle as sluice writes a pool's record, with
    /// the newline after it.
    const POOL: &str = "{\"mediaType\":\"application/vnd.dev.sigstore.bundle.v0.3+json\",\"verificationMaterial\":{},\"dsseEnvelope\":{\"payload\":\"e30=\",\"payloadType\":\"application/vnd.in-toto+json\",\"signatures\":[{\"sig\":\"AQID\"}]}}\n";

    /// The envelope of the statement `{}` signed with `sig`, as the landing
    /// reads a host's record.
    fn by(keyid: &str, sig: &[u8]) -> Envelope {
        Envelope::signed(
            IN_TOTO,
            b"{}".to_vec(),
            Signature {
                signer: SignerId::new("studio"),
                keyid: keyid.into(),
                sig: sig.to_vec(),
                material: None,
            },
        )
    }

    /// [`POOL`] as the landing reads it, its one signature carrying it whole.
    fn pooled() -> Envelope {
        let mut envelope = by("", &[1, 2, 3]);
        envelope.signatures[0].material = Some(json!({ CARRIED: POOL }));
        envelope
    }

    /// `envelope` read back from a provenance that carries it, signed in
    /// `form`.
    fn carried_back(envelope: &Envelope, form: Form) -> Envelope {
        let revision = Revision::new("7b0e3d9");
        let verdict = Verdict {
            check: Check::new("site:release"),
            build: BuildId::new("b7e1"),
            outcome: Outcome::Pass,
            signer: SignerId::new("studio"),
            envelope: envelope.clone(),
            found: "a test".into(),
            files: vec![],
            replays: vec![],
        };
        let provenance = Provenance {
            output: OutputName::new("site"),
            ecosystem: Ecosystem::new("generic"),
            name: EcosystemName::new("site"),
            version: Version::new("0.2.0"),
            outcome: Outcome::Pass,
            made_by: None,
            executor: None,
            carried: vec![Carried::from_landing(&verdict, &revision)],
        };
        let claim = provenance.claim(Digest::of(b"the site"), revision, BuildId::new("b7e1"));
        let claim = Claim::from_envelope(&sealed(&claim, form, "studio")).expect("a claim");
        let mut read = Provenance::of(&claim).expect("a provenance");
        read.carried.remove(0).envelope
    }

    #[test]
    fn a_results_digest_is_of_the_bytes_that_sluice_wrote() {
        for (envelope, bytes) in [(by("SHA256:studio", &[1, 2, 3]), HOST), (pooled(), POOL)] {
            let named = Digest::of(bytes.as_bytes());
            assert_eq!(written(&envelope), bytes.as_bytes());
            assert_eq!(digest(&envelope), named);
            assert_ne!(envelope.digest(), named);
            for form in Form::ALL {
                assert_eq!(digest(&carried_back(&envelope, form)), named, "{form:?}");
            }
        }
    }

    #[test]
    fn another_signature_gives_another_digest() {
        let one = by("SHA256:studio", &[1, 2, 3]);
        let other = by("SHA256:laptop", &[4, 5, 6]);
        assert_eq!(one.payload, other.payload);
        assert_ne!(digest(&one), digest(&other));
    }
}
