//! A person who owns the scratch host's own trust domain, with a security
//! key made in software: the domain made in `ledger_local` of a state
//! folder, its first entry signed by the key, and what the person signs as
//! DSSE's JSON, one `sshsig` in `timber-claim` over DSSE's encoding of the
//! statement
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! a-person-signs-each-act-with-the-key-itself). Nothing of it is
//! committed (no-credential-in-the-repository).

use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};
use timber::profiles::domain::LocalLedger;
use timber_core::domain::{
    ask_person_key, ask_revoke, domain_made, fingerprint, read, Ask, Domain, Revocation, NAMESPACE,
};
use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::{KeyEvent, KeyLine, Ledger, Sshsig};
use timber_seams::{Digest, Envelope, Signature, SignerId, IN_TOTO};
use timber_verify::profiles::signer::host_key::pae;

/// The namespace a person signs a claim in.
const CLAIM: &str = "timber-claim";

/// The owner of a scratch host's own trust domain.
pub struct Person {
    key: SoftKey,
    /// The id of the person's principal, which is their domain's digest,
    /// since the domain's first entry is the owner's first key event.
    pub id: Digest,
}

impl Person {
    /// The domain made in the ledger of timber's state folder `state`,
    /// owned by a security key made from `seed`.
    pub fn owning(state: &Path, seed: u8) -> Person {
        let key = SoftKey::new(SoftType::Ed25519Sk, seed);
        let at = "2026-12-22T09:00:00.000Z";
        let first = LocalLedger::at(state)
            .append(
                None,
                &KeyEvent::First {
                    key: key.line(),
                    signature: Sshsig::new(
                        key.sign(NAMESPACE, &domain_made(&key.line(), at))
                            .expect("the key signs"),
                    ),
                    at: at.into(),
                },
            )
            .expect("the domain's first entry is written");
        Person {
            key,
            id: first.leaf,
        }
    }

    /// The person's key, as a public key's line.
    pub fn key(&self) -> KeyLine {
        self.key.line()
    }

    /// The policy file's tables that pin the domain as `acme` and list the
    /// person as `name`, who may claim a promotion.
    pub fn listed(&self, name: &str) -> String {
        format!(
            "[roots.acme]\ndomain = \"{0}\"\n\n\
             [signers.{name}]\nkey = \"{0}@acme\"\nkinds = [\"promotion\"]\n\n",
            self.id
        )
    }

    /// The person's signature of `payload`, in `timber-claim` over DSSE's
    /// encoding of it.
    fn signature(&self, payload: &[u8]) -> String {
        self.key
            .sign(CLAIM, &pae(IN_TOTO, payload))
            .expect("the key signs")
    }

    /// `payload` signed, as DSSE's JSON.
    pub fn signs(&self, payload: &[u8]) -> Value {
        dsse(payload, &self.signature(payload))
    }

    /// The statement of `asked`, an ask of timber's that a person signs,
    /// signed over the very bytes that `asked` names in `signs`, as DSSE's
    /// JSON.
    pub fn yes(&self, asked: &Value) -> Value {
        let text = |value: &Value| {
            value
                .as_str()
                .unwrap_or_else(|| panic!("nothing to sign: {asked}"))
                .to_string()
        };
        let signs = STANDARD.decode(text(&asked["signs"])).expect("base64");
        let signature = self.key.sign(CLAIM, &signs).expect("the key signs");
        dsse(text(&asked["statement"]["payload"]).as_bytes(), &signature)
    }

    /// The person's next security key, made from `seed`, registered in
    /// `ledger`, their domain's, and the key they held revoked there, both
    /// signed by the key they held.
    pub fn changes_key(&mut self, ledger: &LocalLedger, seed: u8) {
        let next = SoftKey::new(SoftType::Ed25519Sk, seed);
        let at = "2026-12-22T10:00:00.000Z";
        let domain = || -> Domain {
            read(&ledger.entries().expect("the ledger reads"))
                .expect("the domain reads")
                .expect("the domain was made")
        };
        let signed = |key: &SoftKey, message: &[u8]| {
            Sshsig::new(key.sign(NAMESPACE, message).expect("the key signs"))
        };
        let write = |ask: &Ask| {
            let possession = ask.possession.as_ref().map(|m| signed(&next, m));
            let event = ask.signed(signed(&self.key, &ask.message), possession);
            ledger
                .append(Some(&ask.head), &event)
                .expect("the entry is written");
        };
        let held = self.key();
        write(&ask_person_key(&domain(), &held, &next.line(), at).expect("the next key's ask"));
        match ask_revoke(&domain(), &held, &fingerprint(&held), at) {
            Ok(Revocation::Ask(ask)) => write(&ask),
            _ => panic!("the key held is not revoked"),
        }
        self.key = next;
    }

    /// `payload` signed, as timber carries it.
    pub fn envelope(&self, payload: Vec<u8>) -> Envelope {
        let sig = self.signature(&payload).into_bytes();
        Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new(fingerprint(&self.key())),
                keyid: String::new(),
                sig,
                material: None,
            },
        )
    }
}

/// `payload` and its armored `signature`, as DSSE's JSON: `sig` is the
/// base64 of the signature's binary form, which is the armor's body
/// without its lines.
fn dsse(payload: &[u8], signature: &str) -> Value {
    let sig: String = signature
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect();
    json!({
        "payloadType": IN_TOTO,
        "payload": STANDARD.encode(payload),
        "signatures": [{ "sig": sig }],
    })
}
