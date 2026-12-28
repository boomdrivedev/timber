//! The fake of the trust domain's ledger, and a person's keys made in
//! software.
//!
//! The fake ledger holds its entries in memory, in order, each numbered
//! from 1 with a leaf of its own form, the SHA-256 of the canonical JSON
//! of its number and its event, the same on every read and different
//! between entries; it takes an append only after its head, refusing one
//! after another head naming its head, a store's head as a key event,
//! and records every call. A test
//! makes `entries` unreadable with its words through [`Fake::fault`],
//! holds an entry no call wrote with [`FakeDomainLedger::holds`], as a
//! ledger's store holds what another writer wrote, and cuts an entry in
//! before the next append is judged with [`FakeDomainLedger::cut_in`], as
//! another writer's append between a caller's read and its own.
//!
//! [`SoftKeys`] gives, through weir-sign's [`Keys`] and [`Signer`], keys
//! made in software from a seed. A plain `ssh-ed25519` key signs an act in
//! the namespace it is given as `ssh-keygen` signs with one, and its
//! signature marks no touch. A key of either security key type signs with
//! its user-presence flag unset, always, since no person touched it: an
//! armored `sshsig` over the authenticator's data, the application's hash,
//! the flags, the counter and the hash of the signed data. A key may give
//! no signature, refusing with the test's words. They reach no device, no
//! file and no program (every-tool-takes-a-passkey-and-both-security-key-types,
//! no-gate-task-signs-with-a-persons-key).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use base64::Engine as _;
use ed25519_dalek::Signer as _;
use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};
use ssh_key::public::{Ed25519PublicKey, KeyData, SkEcdsaSha2NistP256, SkEd25519};
use ssh_key::{HashAlg, PublicKey, SshSig};
use timber_seams::domain::{head_of, Entry, Head, KeyEvent, KeyLine, Ledger, Root};
use timber_seams::{canonical, Digest, Seam, SeamError, SeamResult, Why};
use weir_sign::{check_key_type, public_key_path, Key, Keys, SignError, Signer};

use crate::Fake;

/// The fake ledger's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainOp {
    Entries,
    Append,
}

/// What the fake ledger holds, in order, and the events a test cuts in
/// before the next append is judged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DomainState {
    entries: Vec<Entry>,
    cut_in: Vec<KeyEvent>,
}

impl DomainState {
    /// `event` held at the next number, with the fake's leaf.
    fn push(&mut self, event: KeyEvent) -> Entry {
        let number = self.entries.len() as u64 + 1;
        let entry = Entry {
            number,
            leaf: leaf(number, &event),
            event,
        };
        self.entries.push(entry.clone());
        entry
    }
}

/// The fake's leaf of the entry `number` holding `event`: the SHA-256 of
/// the canonical JSON of the two, its own form, which no store computes.
pub fn leaf(number: u64, event: &KeyEvent) -> Digest {
    Digest::of(&canonical(&json!({ "number": number, "event": event })))
}

/// A trust domain's ledger in memory.
pub type FakeDomainLedger = Fake<DomainState, DomainOp>;

impl Default for FakeDomainLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeDomainLedger {
    /// A ledger holding no entry.
    pub fn new() -> Self {
        Fake::with(Seam::Domain, DomainState::default())
    }

    /// `event` held at the next number with no call recorded, as a
    /// ledger's store holds what another writer wrote, checked by no one;
    /// answers the entry. `entries` answers it as held, so the core's
    /// check of each entry's proof runs over it, as over an entry with no
    /// owner's signature that a host pushed into its copy
    /// (seam-fakes: The fake ledger takes an entry a test writes as held;
    /// a-key-event-counts-only-with-its-domains-proof).
    pub fn holds(&self, event: KeyEvent) -> Entry {
        self.state().push(event)
    }

    /// Every entry the ledger holds, with no call recorded.
    pub fn held(&self) -> Vec<Entry> {
        self.state().entries.clone()
    }

    /// `event` held at the next number when the next append is asked,
    /// before its head is judged: another writer's append between a
    /// caller's read and its own.
    pub fn cut_in(&self, event: KeyEvent) {
        self.state().cut_in.push(event);
    }
}

impl Ledger for FakeDomainLedger {
    fn entries(&self) -> SeamResult<Vec<Entry>> {
        self.ask(
            DomainOp::Entries,
            json!({}),
            "the ledger's entries",
            |s, _| Ok(s.entries.clone()),
        )
    }

    fn append(&self, after: Option<&Head>, event: &KeyEvent) -> SeamResult<Entry> {
        let given = json!({ "after": after, "event": event });
        self.ask(DomainOp::Append, given, "the ledger", |s, source| {
            for cut in std::mem::take(&mut s.cut_in) {
                s.push(cut);
            }
            let head = head_of(&s.entries);
            if after != head.as_ref() {
                return Err(SeamError::refused(
                    source,
                    Why::NotLedgersHead { head },
                    None,
                ));
            }
            Ok(s.push(event.clone()))
        })
    }
}

/// The type of a key made in software.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoftType {
    /// A security key, `sk-ssh-ed25519@openssh.com`, which no one touches.
    Ed25519Sk,
    /// A security key, `sk-ecdsa-sha2-nistp256@openssh.com`, which no one
    /// touches.
    EcdsaSk,
    /// A plain key, `ssh-ed25519`, which signs with no touch.
    Plain,
}

/// The application a security key made by `ssh-keygen -t ed25519-sk` or
/// `-t ecdsa-sk` names.
const APPLICATION: &str = "ssh:";

/// The flags of every signature that a security key made in software
/// makes: none, the user-presence bit among those unset, since no person
/// touched it (no-gate-task-signs-with-a-persons-key).
const FLAGS: u8 = 0;

/// The signature counter of every signature the software keys make.
const COUNTER: u32 = 1;

/// The tree of a made-up tool's store of up to three events, whose leaves are
/// made up from a seed, so two seeds give two histories of one store.
#[derive(Clone, Copy, Debug)]
pub struct ToolTree(u8);

impl ToolTree {
    /// The tree of `seed`.
    pub fn new(seed: u8) -> ToolTree {
        ToolTree(seed)
    }

    /// The event `number`, from 1, as a store's log records it.
    fn event(self, number: u64) -> Value {
        json!({
            "number": number,
            "parent": number - 1,
            "name": "v1.MadeUp",
            "args": { "seed": self.0 },
            "client": "client",
            "session": "session",
        })
    }

    /// The event's leaf, as weir's tree computes it: the SHA-256 of the byte
    /// 0 and the RFC 8785 JSON of the event with the SHA-256 of its arguments
    /// in their place. The members are sorted here, since serde_json keeps an
    /// object's own order where a crate of the build takes its
    /// `preserve_order`; the arguments have one member.
    fn leaf(self, number: u64) -> [u8; 32] {
        let mut event = self.event(number);
        event["args"] = Digest::of(&canonical(&event["args"])).hex().into();
        let members = event.as_object().expect("an event is an object");
        let sorted: BTreeMap<&String, &Value> = members.iter().collect();
        let leaf = [&[0][..], &canonical(&sorted)].concat();
        Sha256::digest(leaf).into()
    }

    /// The RFC 9162 root of the first `size` events, from 1 to 3.
    fn hash(self, size: u64) -> [u8; 32] {
        let node = |left: [u8; 32], right: [u8; 32]| {
            let mut hashed = Sha256::new();
            hashed.update([1]);
            hashed.update(left);
            hashed.update(right);
            hashed.finalize().into()
        };
        match size {
            1 => self.leaf(1),
            2 => node(self.leaf(1), self.leaf(2)),
            3 => node(self.hash(2), self.leaf(3)),
            _ => panic!("a made-up tree has 1 to 3 events, not {size}"),
        }
    }

    /// The root at `size`, as a ledger's entry holds it.
    pub fn root(self, size: u64) -> Root {
        Root::new(base64::engine::general_purpose::STANDARD.encode(self.hash(size)))
    }

    /// The one perfect subtree of the first `size` events, 1 or 2, in
    /// hexadecimal.
    fn before(self, size: u64) -> String {
        assert!(size == 1 || size == 2, "size {size} has two subtrees");
        self.hash(size).iter().map(|b| format!("{b:02x}")).collect()
    }

    /// The head of the store `store` in `drive`, a drive that is not `local`,
    /// at `size`, as its tool gives it to timber, with its events since the
    /// head at `from`, 1 or 2.
    pub fn head(self, store: &str, drive: &str, size: u64, from: Option<u64>) -> Value {
        json!({
            "store": store,
            "drive": drive,
            "size": size,
            "root": self.root(size),
            "before": from.map_or_else(Vec::new, |from| vec![self.before(from)]),
            "events": from.map_or_else(Vec::new, |from| {
                (from + 1..=size).map(|number| self.event(number)).collect()
            }),
        })
    }
}

/// A key made in software from a seed: its type, its seed, and the words
/// it refuses with where it gives no signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftKey {
    made: SoftType,
    seed: u8,
    silent: Option<String>,
}

impl SoftKey {
    /// A key of type `made` from `seed`, from 1 to 254, whose signatures
    /// mark no touch.
    pub fn new(made: SoftType, seed: u8) -> SoftKey {
        assert!((1..=254).contains(&seed), "a seed from 1 to 254");
        SoftKey {
            made,
            seed,
            silent: None,
        }
    }

    /// The same key, giving no signature, as a touch that never comes:
    /// each signing is refused with `words`.
    pub fn silent(self, words: impl Into<String>) -> SoftKey {
        SoftKey {
            silent: Some(words.into()),
            ..self
        }
    }

    fn ed25519(&self) -> ed25519_dalek::SigningKey {
        ed25519_dalek::SigningKey::from_bytes(&[self.seed; 32])
    }

    fn ecdsa(&self) -> p256::ecdsa::SigningKey {
        p256::ecdsa::SigningKey::from_bytes(&[self.seed; 32].into())
            .expect("a seed from 1 to 254 is a scalar")
    }

    /// The key's public half, with no comment.
    pub fn public_key(&self) -> PublicKey {
        let data = match self.made {
            SoftType::Plain => {
                KeyData::Ed25519(Ed25519PublicKey(self.ed25519().verifying_key().to_bytes()))
            }
            SoftType::Ed25519Sk => KeyData::SkEd25519(SkEd25519::new(
                Ed25519PublicKey(self.ed25519().verifying_key().to_bytes()),
                APPLICATION,
            )),
            SoftType::EcdsaSk => KeyData::SkEcdsaSha2NistP256(SkEcdsaSha2NistP256::new(
                self.ecdsa().verifying_key().to_encoded_point(false),
                APPLICATION,
            )),
        };
        PublicKey::new(data, "")
    }

    /// The key's public half as one OpenSSH line, as the ledger holds it.
    pub fn line(&self) -> KeyLine {
        KeyLine::new(weir_sign::key_line(&self.public_key()))
    }

    /// The file of a plain key as OpenSSH writes one with no passphrase, whose
    /// comment is `comment`, for a signer that reads its key from a file.
    pub fn openssh_file(&self, comment: &str) -> String {
        assert_eq!(
            self.made,
            SoftType::Plain,
            "a security key has no such file"
        );
        let pair = ssh_key::private::Ed25519Keypair::from_seed(&[self.seed; 32]);
        ssh_key::PrivateKey::new(pair.into(), comment)
            .and_then(|key| key.to_openssh(ssh_key::LineEnding::LF))
            .expect("a key writes as a file")
            .to_string()
    }

    /// `text` as a C2SP signed note by a plain key: the text, a blank
    /// line, and one signature line under the key name that is the text's
    /// first line, its key hash the first four bytes of the SHA-256 of
    /// that name, a newline, the byte 1 and the key's 32 bytes, and its
    /// signature Ed25519 over the text; none for a security key, whose
    /// signature covers an authenticator's data and no note.
    pub fn sign_note(&self, text: &str) -> Option<String> {
        if self.made != SoftType::Plain {
            return None;
        }
        let name = text.lines().next().unwrap_or_default();
        let key = self.ed25519();
        let mut hashed = Sha256::new();
        hashed.update(name.as_bytes());
        hashed.update(b"\n\x01");
        hashed.update(key.verifying_key().as_bytes());
        let mut signature = hashed.finalize()[..4].to_vec();
        signature.extend_from_slice(&key.sign(text.as_bytes()).to_bytes());
        let encoded = base64::engine::general_purpose::STANDARD.encode(signature);
        Some(format!("{text}\n\u{2014} {name} {encoded}\n"))
    }

    /// The armored SSH signature of `act` in `namespace`, hashed with
    /// SHA-512, written byte by byte as `ssh-keygen -Y sign` writes a
    /// security key's (PROTOCOL.sshsig, PROTOCOL.u2f); refused with the
    /// key's words where it gives no signature.
    pub fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
        if let Some(words) = &self.silent {
            return Err(SignError::NotSigned {
                program: PathBuf::from("a software key"),
                why: words.clone(),
            });
        }
        let signed = SshSig::signed_data(namespace, HashAlg::Sha512, act)
            .expect("an act's signed data is made");
        let mut inner = Vec::new();
        match self.made {
            SoftType::Plain => {
                put_string(&mut inner, b"ssh-ed25519");
                put_string(&mut inner, &self.ed25519().sign(&signed).to_bytes());
            }
            SoftType::Ed25519Sk => {
                put_string(&mut inner, b"sk-ssh-ed25519@openssh.com");
                let signature = self.ed25519().sign(&self.authenticated(&signed));
                put_string(&mut inner, &signature.to_bytes());
                self.put_flags_and_counter(&mut inner);
            }
            SoftType::EcdsaSk => {
                put_string(&mut inner, b"sk-ecdsa-sha2-nistp256@openssh.com");
                let signature: p256::ecdsa::Signature = p256::ecdsa::signature::Signer::sign(
                    &self.ecdsa(),
                    &self.authenticated(&signed),
                );
                let (r, s) = signature.split_bytes();
                let mut ecdsa = Vec::new();
                put_mpint(&mut ecdsa, &r);
                put_mpint(&mut ecdsa, &s);
                put_string(&mut inner, &ecdsa);
                self.put_flags_and_counter(&mut inner);
            }
        }
        Ok(envelope(&self.public_key(), namespace, &inner))
    }

    /// What an authenticator signs over `signed`: the application's hash,
    /// the flags, the counter and the hash of `signed`.
    fn authenticated(&self, signed: &[u8]) -> Vec<u8> {
        let mut data = Sha256::digest(APPLICATION.as_bytes()).to_vec();
        self.put_flags_and_counter(&mut data);
        data.extend_from_slice(&Sha256::digest(signed));
        data
    }

    fn put_flags_and_counter(&self, out: &mut Vec<u8>) {
        out.push(FLAGS);
        out.extend_from_slice(&COUNTER.to_be_bytes());
    }
}

/// An armored SSH signature by `key` in `namespace`, hashed with SHA-512,
/// that wraps the signature `inner`.
fn envelope(key: &PublicKey, namespace: &str, inner: &[u8]) -> String {
    let mut blob = b"SSHSIG".to_vec();
    blob.extend_from_slice(&1u32.to_be_bytes());
    put_string(&mut blob, &key.to_bytes().expect("a public key encodes"));
    put_string(&mut blob, namespace.as_bytes());
    put_string(&mut blob, b"");
    put_string(&mut blob, HashAlg::Sha512.as_str().as_bytes());
    put_string(&mut blob, inner);
    let encoded = base64::engine::general_purpose::STANDARD.encode(blob);
    let mut text = String::from("-----BEGIN SSH SIGNATURE-----\n");
    for line in encoded.as_bytes().chunks(70) {
        text.push_str(std::str::from_utf8(line).expect("base64 is text"));
        text.push('\n');
    }
    text.push_str("-----END SSH SIGNATURE-----\n");
    text
}

/// Appends `bytes` to `out` as an SSH string: its length, then itself.
fn put_string(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(
        &u32::try_from(bytes.len())
            .expect("a field under 4 GiB")
            .to_be_bytes(),
    );
    out.extend_from_slice(bytes);
}

/// Appends a scalar's big-endian bytes to `out` as an SSH mpint.
fn put_mpint(out: &mut Vec<u8>, scalar: &[u8]) {
    let start = scalar
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(scalar.len());
    let mut bytes = Vec::new();
    if scalar.get(start).is_some_and(|byte| byte & 0x80 != 0) {
        bytes.push(0);
    }
    bytes.extend_from_slice(&scalar[start..]);
    put_string(out, &bytes);
}

/// One signing asked of a software key: the key's file, the namespace
/// and the act.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub key: PathBuf,
    pub namespace: String,
    pub act: Vec<u8>,
}

/// The software keys by the file a caller names each by, each signing
/// asked and each word told, in order.
#[derive(Debug, Default)]
struct Soft {
    keys: BTreeMap<PathBuf, SoftKey>,
    asked: Vec<Asked>,
    told: Vec<String>,
}

/// weir-sign's [`Keys`] over keys made in software, each by the file a
/// caller names it by; every clone a view of the same keys and record.
#[derive(Clone, Debug, Default)]
pub struct SoftKeys(Rc<RefCell<Soft>>);

impl SoftKeys {
    pub fn new() -> SoftKeys {
        SoftKeys::default()
    }

    /// `key` named by the file `path`, over a key named so before.
    pub fn add(&self, path: impl Into<PathBuf>, key: SoftKey) {
        self.0.borrow_mut().keys.insert(path.into(), key);
    }

    /// Every signing asked of any key, in order.
    pub fn asked(&self) -> Vec<Asked> {
        self.0.borrow().asked.clone()
    }

    /// Every word a signer told its person, in order.
    pub fn told(&self) -> Vec<String> {
        self.0.borrow().told.clone()
    }
}

impl Keys for SoftKeys {
    /// The signer of the software key `key.path` names, refused as
    /// `ssh-keygen`'s is: naming `<path>.pub` where no key is named by
    /// the path, as a key whose public half is not there, and naming the
    /// type of a key that signs no person's act.
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
        let soft = self.0.borrow().keys.get(&key.path).cloned();
        let Some(soft) = soft else {
            return Err(SignError::PublicKey {
                path: public_key_path(&key.path),
                why: "No such file or directory: no software key is named by it".into(),
            });
        };
        let public_key = soft.public_key();
        check_key_type(&public_key).map_err(|_| SignError::KeyType {
            found: public_key.algorithm().as_str().to_owned(),
        })?;
        Ok(Box::new(SoftSigner {
            keys: self,
            path: key.path.clone(),
            key: soft,
            public_key,
        }))
    }
}

struct SoftSigner<'a> {
    keys: &'a SoftKeys,
    path: PathBuf,
    key: SoftKey,
    public_key: PublicKey,
}

impl Signer for SoftSigner<'_> {
    fn public_key(&self) -> &PublicKey {
        &self.public_key
    }

    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
        self.keys.0.borrow_mut().asked.push(Asked {
            key: self.path.clone(),
            namespace: namespace.to_owned(),
            act: act.to_vec(),
        });
        self.key.sign(namespace, act)
    }

    fn tell(&self, words: &str) {
        self.keys.0.borrow_mut().told.push(words.to_owned());
    }
}
