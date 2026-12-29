//! A person who owns the scratch host's own trust domain, made in
//! `ledger_local` of a data folder by `timber init --key` on a key that the
//! test makes, and what the person signs as DSSE's JSON, one `sshsig` in
//! `timber-claim` over DSSE's encoding of the statement. The key is a plain
//! one, whose signature marks no touch
//! (no-gate-task-signs-with-a-persons-key), and the ledger registers it as
//! the owner's, so it signs the domain's key events and each of the
//! person's acts alike
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! a-person-signs-each-act-with-the-key-itself). Nothing of it is
//! committed (no-credential-in-the-repository).

use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};
use timber_command::profiles::domain::LocalLedger;
use timber_core::domain::{
    add_person_key, ask_machine_key, fingerprint, init, read, revoke, InitAsk, NAMESPACE,
};
use timber_fakes::{SoftKey, SoftKeys, SoftType};
use timber_seams::domain::{KeyLine, Ledger as _, Sshsig};
use timber_seams::{Digest, Envelope, Signature, SignerId, IN_TOTO};
use timber_verify::profiles::signer::host_key::pae;
use weir_sign::Key;

/// The namespace a person signs a claim in.
const CLAIM: &str = "timber-claim";

/// The ledger of the host whose state directory, which is its data
/// directory too, is `state`.
pub fn host_ledger(state: &Path) -> LocalLedger {
    LocalLedger::under(Some(state), &state.join("timber"))
}

/// The plain key made from `seed`.
fn plain(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Plain, seed)
}

/// The owner of a scratch host's own trust domain, and the key that they
/// hold now.
pub struct Person {
    key: SoftKey,
    /// The id of the person's principal, which is their domain's digest,
    /// since the domain's first entry is the owner's first key event.
    pub id: Digest,
}

impl Person {
    /// The domain that `timber init --key` makes in `ledger` on the plain
    /// key made from `seed`, and its owner.
    pub fn owning(ledger: &LocalLedger, seed: u8) -> Person {
        let (key, keys) = (plain(seed), SoftKeys::new());
        keys.add("owner", key.clone());
        let asked = InitAsk {
            key: Some(Key::at("owner")),
            second_key: None,
            at: "2026-12-22T09:00:00.000Z".into(),
        };
        let made = init(ledger, &keys, &mut || None, &mut || Ok(None), &asked)
            .expect("timber init makes a domain");
        Person {
            key,
            id: made.domain.owner,
        }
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

    /// The person's next key, made from `seed`, registered in `ledger`,
    /// their domain's, as `timber keys add` registers it, and the key they
    /// held revoked there, each signed by the key they held.
    pub fn changes_key(&mut self, ledger: &LocalLedger, seed: u8) {
        let (next, keys) = (plain(seed), SoftKeys::new());
        keys.add("held", self.key.clone());
        keys.add("next", next.clone());
        let at = "2026-12-22T10:00:00.000Z";
        let held = Key::at("held");
        add_person_key(ledger, &keys, &held, &Key::at("next"), at)
            .expect("the next key is registered");
        revoke(ledger, &keys, &held, &fingerprint(&self.key.line()), at)
            .expect("the key held is revoked");
        self.key = next;
    }

    /// The machine `name`'s key registered in `ledger`, the person's own
    /// domain's, signed by the key that they hold.
    pub fn adds_machine(&self, ledger: &LocalLedger, name: &str, key: &KeyLine) {
        let domain = read(&ledger.entries().expect("the ledger reads"))
            .expect("the domain reads")
            .expect("the domain was made");
        let at = "2026-12-22T09:30:00.000Z";
        let ask = ask_machine_key(&domain, &self.key.line(), name, key, None, at)
            .expect("the machine's key is asked");
        let signature = self
            .key
            .sign(NAMESPACE, &ask.message)
            .expect("the key signs");
        ledger
            .append(Some(&ask.head), &ask.signed(Sshsig::new(signature), None))
            .expect("the entry is written");
    }

    /// `payload` signed, as timber carries it.
    pub fn envelope(&self, payload: Vec<u8>) -> Envelope {
        let sig = self.signature(&payload).into_bytes();
        Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new(fingerprint(&self.key.line())),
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
