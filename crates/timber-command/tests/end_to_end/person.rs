//! A person who owns the scratch host's own trust domain, made in
//! `ledger_local` of a data folder, and what the person signs as DSSE's
//! JSON, one `sshsig` in `timber-claim` over DSSE's encoding of the
//! statement. Each move and each policy is signed by a plain key, whose
//! signature marks no touch (no-gate-task-signs-with-a-persons-key). The
//! host's own ledger registers no plain key for a person, so the test's
//! binding answers for each plain key as the real ledger does for the key
//! it registers in its place ([`Person::over`]). That key, a security key
//! made in software, signs the domain's key events alone, which count only
//! with a touch
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! a-person-signs-each-act-with-the-key-itself). Nothing of it is
//! committed (no-credential-in-the-repository).

use std::path::Path;
use std::sync::{Arc, Mutex};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};
use timber_command::profiles::domain::LocalLedger;
use timber_command::profiles::signer::person_key::PersonKey;
use timber_command::Binding;
use timber_core::domain::{
    ask_machine_key, ask_person_key, ask_revoke, domain_made, fingerprint, read, Ask, Domain,
    Revocation, NAMESPACE,
};
use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::{KeyEvent, KeyLine, Ledger, Sshsig};
use timber_seams::keys::{Holder, LedgerKeys, OwnTree, Place, Standing};
use timber_seams::{Digest, Envelope, SeamResult, Signature, SignerId, IN_TOTO};
use timber_verify::profiles::signer::host_key::pae;

/// The namespace a person signs a claim in.
const CLAIM: &str = "timber-claim";

/// The ledger of the host whose state directory, which is its data
/// directory too, is `state`.
pub fn host_ledger(state: &Path) -> LocalLedger {
    LocalLedger::under(Some(state), &state.join("timber"))
}

/// Each plain key that a person signs acts with, beside the key that the
/// host's own ledger registers in its place, shared with the bindings.
#[derive(Clone, Default)]
struct Pairs(Arc<Mutex<Vec<(KeyLine, KeyLine)>>>);

impl Pairs {
    /// The line that the ledger registers for `key`: its pair's, or itself.
    fn registered(&self, key: &KeyLine) -> KeyLine {
        let pairs = self.0.lock().unwrap();
        pairs
            .iter()
            .find(|(plain, _)| plain == key)
            .map_or_else(|| key.clone(), |(_, registered)| registered.clone())
    }
}

/// The keys of the host's ledgers as the binding reads them, asked of a
/// plain key as of the one registered in its place.
struct PlainKeys {
    pairs: Pairs,
    ledgers: Arc<dyn LedgerKeys>,
}

impl LedgerKeys for PlainKeys {
    fn unheld(&self, domain: &Digest) -> SeamResult<Option<String>> {
        self.ledgers.unheld(domain)
    }

    fn holder(&self, domain: &Digest, key: &KeyLine) -> SeamResult<Holder> {
        self.ledgers.holder(domain, &self.pairs.registered(key))
    }

    fn standing(
        &self,
        domain: &Digest,
        key: &KeyLine,
        principal: &Digest,
        place: Option<&Place>,
        own: &OwnTree,
    ) -> SeamResult<Standing> {
        let key = self.pairs.registered(key);
        self.ledgers.standing(domain, &key, principal, place, own)
    }
}

/// The plain key made from `seed`, which signs the person's acts.
fn plain(seed: u8) -> SoftKey {
    SoftKey::new(SoftType::Plain, seed)
}

/// What puts a person's plain keys into a binding.
#[derive(Clone)]
pub struct Signs(Pairs);

impl Signs {
    /// `binding`, whose keys and whose profile of a person's key answer for
    /// the person's plain keys.
    pub fn over(&self, mut binding: Binding) -> Binding {
        let ledgers: Arc<dyn LedgerKeys> = Arc::from(binding.seams.keys);
        let keys = || {
            Box::new(PlainKeys {
                pairs: self.0.clone(),
                ledgers: Arc::clone(&ledgers),
            })
        };
        binding.seams.keys = keys();
        // Each binding's signers end with the profile of a person's key.
        let last = binding
            .seams
            .signers
            .last_mut()
            .expect("a binding's signers");
        *last = Box::new(PersonKey::new(keys()));
        binding
    }
}

/// The owner of a scratch host's own trust domain: the key that the ledger
/// registers, which signs its key events, and the plain key that signs the
/// person's acts.
pub struct Person {
    registered: SoftKey,
    key: SoftKey,
    pairs: Pairs,
    /// The id of the person's principal, which is their domain's digest,
    /// since the domain's first entry is the owner's first key event.
    pub id: Digest,
}

impl Person {
    /// The domain made in `ledger`, owned by a security key made from
    /// `seed`, and the person's plain key made from it.
    pub fn owning(ledger: &LocalLedger, seed: u8) -> Person {
        let key = SoftKey::new(SoftType::Ed25519Sk, seed);
        let at = "2026-12-22T09:00:00.000Z";
        let first = ledger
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
        let person = Person {
            registered: key,
            key: plain(seed),
            pairs: Pairs::default(),
            id: first.leaf,
        };
        person.pair();
        person
    }

    /// Pairs the plain key held now with the one registered.
    fn pair(&self) {
        let pair = (self.key.line(), self.registered.line());
        self.pairs.0.lock().unwrap().push(pair);
    }

    /// What puts the person's plain keys, those held later too, into a
    /// binding.
    pub fn signs_in(&self) -> Signs {
        Signs(self.pairs.clone())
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
    /// signed by the key they held; and the next plain key in its place.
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
            let event = ask.signed(signed(&self.registered, &ask.message), possession);
            ledger
                .append(Some(&ask.head), &event)
                .expect("the entry is written");
        };
        let held = self.registered.line();
        write(&ask_person_key(&domain(), &held, &next.line(), at).expect("the next key's ask"));
        match ask_revoke(&domain(), &held, &fingerprint(&held), at) {
            Ok(Revocation::Ask(ask)) => write(&ask),
            _ => panic!("the key held is not revoked"),
        }
        self.registered = next;
        self.key = plain(seed);
        self.pair();
    }

    /// The machine `name`'s key registered in `ledger`, the person's own
    /// domain's, signed by the key registered for them.
    pub fn adds_machine(&self, ledger: &LocalLedger, name: &str, key: &KeyLine) {
        let domain = read(&ledger.entries().expect("the ledger reads"))
            .expect("the domain reads")
            .expect("the domain was made");
        let at = "2026-12-22T09:30:00.000Z";
        let ask = ask_machine_key(&domain, &self.registered.line(), name, key, None, at)
            .expect("the machine's key is asked");
        let signature = self
            .registered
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
