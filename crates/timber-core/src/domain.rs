//! The host's local trust domain, read from its ledger
//! (`trust-domain`, `ledger`,
//! a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign).
//!
//! The domain's digest is the leaf of its ledger's first entry, and its
//! owner's id is that digest, since the first entry is the owner's first
//! key event (`principal`, a-policy-pins-its-trust-domain-by-its-first-entry).
//! [`read`] replays the ledger from its first entry, and counts an entry
//! only where each signature that its rule asks verifies through
//! weir-sign's check in the namespace [`NAMESPACE`], over the message
//! rebuilt from the entry's own fields, with the user-presence flag, by a
//! key that stands at its place, and where it names its principal's last
//! key event and a head the ledger held
//! (a-key-event-counts-only-with-its-domains-proof,
//! each-principals-key-events-form-their-own-chain,
//! a-person-signs-each-act-with-the-key-itself,
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//! A first entry that counts for nothing leaves no domain, so the ledger
//! reads as unreadable. [`check`] holds a signed entry to the same rules
//! before an append, and [`init`] answers `timber init`: it makes the
//! domain's first entry and registers the owner's second key, or answers
//! the domain the host has.
//!
//! Each message is the one that the published stable schema's event of
//! the ledger's version 2 describes, over the event's fields and the
//! head read
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! a-local-domain-and-each-machines-keys-are-version-2-of-the-ledger),
//! its lines each ending in a newline: the first
//! entry's, [`domain_made`]; a later key's, signed by a standing owner key,
//! [`owner_registered`]; and the new key's own, [`holds`].

use serde::Serialize;
use timber_seams::domain::{Entry, Head, KeyEvent, KeyLine, Ledger, Principal, Sshsig};
use timber_seams::{Digest, Seam, SeamError, SeamResult, Source, BOUND};
use weir_sign::PublicKey;

/// The namespace every signature of a key event is made in.
pub const NAMESPACE: &str = "timber-key";

/// The first line of every message of a key event.
const FORM: &str = "timber-key/1";

/// How many keys sign as an owner, at most
/// (a-trust-domain-keeps-two-keys-that-sign-as-an-owner).
pub const OWNER_KEYS: usize = 2;

fn lines(lines: &[&str]) -> Vec<u8> {
    lines
        .iter()
        .flat_map(|line| [line.as_bytes(), b"\n"])
        .flatten()
        .copied()
        .collect()
}

/// The message the domain's first entry's key signs: `timber-key/1`,
/// `domain-made`, the key and `at` as the entry writes it. It names no
/// domain, since the domain's digest is the entry's leaf.
pub fn domain_made(key: &KeyLine, at: &str) -> Vec<u8> {
    lines(&[FORM, "domain-made", key.as_str(), at])
}

/// The message a standing owner key signs to register `key` for the owner
/// of `domain`: `timber-key/1`, `owner-registered`, the domain's digest,
/// the key, the owner's previous key event, and the head its signer read,
/// its number and its leaf.
pub fn owner_registered(domain: &Digest, key: &KeyLine, previous: &Digest, head: &Head) -> Vec<u8> {
    let size = head.number.to_string();
    lines(&[
        FORM,
        "owner-registered",
        domain.as_str(),
        key.as_str(),
        previous.as_str(),
        &size,
        head.leaf.as_str(),
    ])
}

/// The message the new key signs, that the owner of `domain` holds it:
/// `timber-key/1`, `holds`, the domain's digest, which is the owner's id,
/// and the key.
pub fn holds(domain: &Digest, key: &KeyLine) -> Vec<u8> {
    lines(&[FORM, "holds", domain.as_str(), key.as_str()])
}

/// A key that stands for the owner: its line, its fingerprint and the
/// number of the entry that registered it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OwnerKey {
    pub key: KeyLine,
    pub fingerprint: String,
    pub entry: u64,
}

/// An entry that counts for nothing, by its number, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Uncounted {
    pub entry: u64,
    pub why: String,
}

/// The domain as its ledger's entries give it: its digest, the owner's
/// id, each standing owner key with its entry, the owner's last key
/// event, the ledger's head, and each entry that counts for nothing with
/// why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Domain {
    pub digest: Digest,
    pub owner: Digest,
    pub keys: Vec<OwnerKey>,
    pub last_key_event: Digest,
    pub head: Head,
    pub uncounted: Vec<Uncounted>,
}

impl Domain {
    /// The standing owner key whose line is `key`, if one is.
    pub fn owner_key(&self, key: &KeyLine) -> Option<&OwnerKey> {
        self.keys.iter().find(|owner| owner.key == *key)
    }
}

/// The source the core's answers of the domain name.
fn source() -> Source {
    Source::new(Seam::Domain, BOUND)
}

/// `line` as a public key.
fn public_key(line: &KeyLine) -> Result<PublicKey, String> {
    PublicKey::from_openssh(line.as_str())
        .map_err(|error| format!("its key {} is not an OpenSSH public key: {error}", line))
}

/// That `signature` verifies over `message` by `key`, in [`NAMESPACE`],
/// with the user-presence flag; or the check's words why not.
fn verifies(key: &KeyLine, message: &[u8], signature: &Sshsig) -> Result<(), String> {
    let public = public_key(key)?;
    weir_sign::verify(NAMESPACE, &public, message, signature.as_str()).map_err(|r| r.to_string())
}

/// The fingerprint of `key`, as a person reads a key's name.
pub fn fingerprint(key: &KeyLine) -> String {
    public_key(key).map_or_else(|why| why, |public| weir_sign::fingerprint(&public))
}

/// Why the first entry, `event`, counts for nothing, where it does not:
/// it is no domain's first entry, or its signature is not its own key's
/// over its own fields.
fn first_counts(event: &KeyEvent) -> Result<(), String> {
    match event {
        KeyEvent::First { key, signature, at } => verifies(key, &domain_made(key, at), signature)
            .map_err(|why| format!("its signature does not count: {why}")),
        KeyEvent::Later { .. }
        | KeyEvent::Revoked { .. }
        | KeyEvent::MachineRegistered { .. }
        | KeyEvent::MachineRevoked { .. } => {
            Err("it is a later key event, and a domain begins with its first entry".into())
        }
        KeyEvent::Unmapped { name } => Err(format!(
            "it is the event {name}, and a domain begins with its first entry"
        )),
    }
}

/// Why `event` counts for nothing in `domain`, where it does not: it is
/// no later key of the domain's owner, names another place in the owner's
/// chain than its last key event, a head `held` does not take, a key the
/// owner holds or held, or comes while two keys stand; or a signature its
/// rule asks does not verify.
fn later_counts(
    domain: &Domain,
    held: &[KeyLine],
    event: &KeyEvent,
    head_held: impl Fn(&Head) -> bool,
) -> Result<(), String> {
    let (principal, key, previous, head, signature, possession) = match event {
        KeyEvent::Later {
            principal,
            key,
            previous,
            head,
            signature,
            possession,
            ..
        } => (principal, key, previous, head, signature, possession),
        KeyEvent::First { .. } => {
            return Err("it is a first entry, and the domain has its first already".into())
        }
        KeyEvent::Revoked { .. }
        | KeyEvent::MachineRegistered { .. }
        | KeyEvent::MachineRevoked { .. } => {
            return Err("it is an event of a key that the core counts for nothing".into())
        }
        KeyEvent::Unmapped { name } => {
            return Err(format!(
                "it is the event {name}, which the core counts for nothing"
            ))
        }
    };
    if *principal != Principal::Owner(domain.owner.clone()) {
        return Err(format!(
            "it names {principal}, and the domain's owner is {}",
            domain.owner
        ));
    }
    if *previous != domain.last_key_event {
        return Err(format!(
            "it names {previous} as the owner's previous key event, and the owner's last is {}",
            domain.last_key_event
        ));
    }
    if !head_held(head) {
        return Err(format!(
            "it was signed after {head}, which the ledger does not hold there"
        ));
    }
    if held.contains(key) {
        return Err(format!(
            "its key {} is one the ledger holds or held already",
            fingerprint(key)
        ));
    }
    if domain.keys.len() >= OWNER_KEYS {
        return Err(format!("{OWNER_KEYS} keys sign as an owner already"));
    }
    let message = owner_registered(&domain.digest, key, previous, head);
    let mut whys = Vec::new();
    let signed = domain.keys.iter().any(|standing| {
        verifies(&standing.key, &message, signature)
            .map_err(|why| whys.push(format!("by {}: {why}", standing.fingerprint)))
            .is_ok()
    });
    if !signed {
        return Err(format!(
            "its signature is by no standing owner key: {}",
            whys.join("; ")
        ));
    }
    verifies(key, &holds(&domain.digest, key), possession)
        .map_err(|why| format!("its new key's own signature does not count: {why}"))
}

/// The domain the ledger's `entries`, in order from the first, give; none
/// where they are none. An entry counts only with the domain's proof, and
/// one that does not is named among the domain's uncounted with why. A
/// first entry that counts for nothing answers unreadable naming entry 1
/// and why, since no domain stands without it.
pub fn read(entries: &[Entry]) -> SeamResult<Option<Domain>> {
    let Some(first) = entries.first() else {
        return Ok(None);
    };
    first_counts(&first.event).map_err(|why| {
        SeamError::unreadable(
            &source(),
            format!("entry {} of the trust domain's ledger", first.number),
            Some(why),
        )
    })?;
    let key = first
        .event
        .key()
        .expect("a first entry registers a key")
        .clone();
    let mut held = vec![key.clone()];
    let mut domain = Domain {
        digest: first.leaf.clone(),
        owner: first.leaf.clone(),
        keys: vec![OwnerKey {
            fingerprint: fingerprint(&key),
            key,
            entry: first.number,
        }],
        last_key_event: first.leaf.clone(),
        head: first.head(),
        uncounted: Vec::new(),
    };
    for (at, entry) in entries.iter().enumerate().skip(1) {
        let earlier = &entries[..at];
        let head_held = |head: &Head| {
            earlier
                .iter()
                .any(|e| e.number == head.number && e.leaf == head.leaf)
        };
        match later_counts(&domain, &held, &entry.event, head_held) {
            Ok(()) => {
                let key = entry
                    .event
                    .key()
                    .expect("a later key registers a key")
                    .clone();
                held.push(key.clone());
                domain.keys.push(OwnerKey {
                    fingerprint: fingerprint(&key),
                    key,
                    entry: entry.number,
                });
                domain.last_key_event = entry.leaf.clone();
            }
            Err(why) => domain.uncounted.push(Uncounted {
                entry: entry.number,
                why,
            }),
        }
        domain.head = entry.head();
    }
    Ok(Some(domain))
}

/// Holds `event`, signed and about to be appended after the head that
/// `domain` was read at, or as the first entry where `domain` is none, to
/// [`read`]'s rules; the words why it would count for nothing. A later
/// key's head must be the head the domain was read at.
pub fn check(domain: Option<&Domain>, event: &KeyEvent) -> Result<(), String> {
    match domain {
        None => first_counts(event),
        Some(domain) => {
            let held: Vec<KeyLine> = domain.keys.iter().map(|k| k.key.clone()).collect();
            later_counts(domain, &held, event, |head| *head == domain.head)
        }
    }
}

/// What `timber init` is asked: the file of the owner's key, `--key`, the
/// file of the owner's second key, `--second-key`, each as weir-sign's
/// signer takes it, its public half beside it, and the moment each entry
/// it writes names, as the entry writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitAsk {
    pub key: Option<weir_sign::Key>,
    pub second_key: Option<weir_sign::Key>,
    pub at: String,
}

/// What `timber init` answers: the domain as its ledger holds it once the
/// run is over, each entry the run wrote, the warning while fewer than
/// two keys sign as an owner, and the refusal that ended the run after it
/// wrote an entry, which stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Initialized {
    pub domain: Domain,
    pub written: Vec<Entry>,
    pub warning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<SeamError>,
}

/// The warning while fewer than two keys sign as an owner, in two lines:
/// what it means, and the command that adds the second key
/// (a-trust-domain-keeps-two-keys-that-sign-as-an-owner).
pub const ONE_OWNER_KEY: &str = "one key signs as an owner; a lost key leaves no owner who can sign\nadd a second security key: timber init --second-key <file> --key <file>";

/// A refusal of `timber init`, in `said`'s words.
fn refused(said: impl Into<String>) -> SeamError {
    SeamError::refused(&source(), timber_seams::Why::Said, Some(said.into()))
}

/// A key named by its file, its signer and its public half's line.
struct Named<'k> {
    key: weir_sign::Key,
    signer: Box<dyn weir_sign::Signer + 'k>,
    line: KeyLine,
}

impl Named<'_> {
    fn file(&self) -> String {
        self.key.path.display().to_string()
    }

    /// The key's signature over `message`, told first what it signs; a
    /// refusal naming the key and the signer's words where it gives none.
    fn sign(&self, tell: &str, message: &[u8]) -> SeamResult<Sshsig> {
        self.signer.tell(tell);
        self.signer
            .sign(NAMESPACE, message)
            .map(Sshsig::new)
            .map_err(|error| refused(format!("the key {} did not sign: {error}", self.file())))
    }
}

/// The signer of `key`, named by `flag`, refused before any key signs
/// where its public half cannot be read or is of no security key's type.
fn named<'k>(
    keys: &'k dyn weir_sign::Keys,
    flag: &str,
    key: &weir_sign::Key,
) -> SeamResult<Named<'k>> {
    let file = key.path.display();
    let signer = keys.signer(key).map_err(|error| match &error {
        weir_sign::SignError::KeyType { found } => refused(format!(
            "{flag} {file} is a key of type {found}, and an owner's key is a security key, {} or {}",
            weir_sign::TYPES[0],
            weir_sign::TYPES[1]
        )),
        _ => refused(format!("{flag} {file}: {error}")),
    })?;
    let line = KeyLine::new(weir_sign::key_line(signer.public_key()));
    Ok(Named {
        key: key.clone(),
        signer,
        line,
    })
}

/// The domain the ledger holds now, read from its entries.
fn domain_now(ledger: &dyn Ledger) -> SeamResult<Option<Domain>> {
    read(&ledger.entries()?)
}

/// The answer once the run is over: the domain the ledger holds, what the
/// run wrote, and the warning while fewer than two keys sign as an owner.
fn answered(
    ledger: &dyn Ledger,
    written: Vec<Entry>,
    refusal: Option<SeamError>,
) -> SeamResult<Initialized> {
    let domain = domain_now(ledger)?.ok_or_else(|| refused("the ledger holds no domain"))?;
    let warning = (domain.keys.len() < OWNER_KEYS).then(|| ONE_OWNER_KEY.to_string());
    Ok(Initialized {
        domain,
        written,
        warning,
        refused: refusal,
    })
}

/// Why `second` is refused as the owner's next key of `domain`, held by
/// `holding`, before any key signs: a key the ledger holds or held, or one
/// past the two that sign as an owner.
fn second_refused(domain: &Domain, second: &Named) -> Option<SeamError> {
    if domain.keys.iter().any(|k| k.key == second.line) {
        return Some(refused(format!(
            "--second-key {} is {}, a key the ledger holds already",
            second.file(),
            fingerprint(&second.line)
        )));
    }
    (domain.keys.len() >= OWNER_KEYS).then(|| {
        refused(format!(
            "{OWNER_KEYS} keys sign as an owner already, so the domain takes no other owner key"
        ))
    })
}

/// The entry that registers `second` for the owner of `domain`, signed by
/// `by`, a standing owner key, and by `second` itself, after the head the
/// domain was read at, held to [`check`] and appended after that head.
fn register(
    ledger: &dyn Ledger,
    domain: &Domain,
    by: &Named,
    second: &Named,
    at: &str,
) -> SeamResult<Entry> {
    let head = domain.head.clone();
    let previous = domain.last_key_event.clone();
    let signature = by.sign(
        "touch your security key to register the owner's second key\n",
        &owner_registered(&domain.digest, &second.line, &previous, &head),
    )?;
    let possession = second.sign(
        "touch your second security key to sign that the owner holds it\n",
        &holds(&domain.digest, &second.line),
    )?;
    let event = KeyEvent::Later {
        principal: Principal::Owner(domain.owner.clone()),
        key: second.line.clone(),
        previous,
        head: head.clone(),
        signature,
        possession,
        at: at.to_string(),
    };
    check(Some(domain), &event).map_err(|why| {
        refused(format!(
            "the second key's entry would count for nothing: {why}"
        ))
    })?;
    ledger.append(Some(&head), &event)
}

/// `timber init` over the trust domain's ledger `ledger`, each key asked
/// through `keys`, the second key asked of `ask` where the owner would
/// hold one key, the request's `--key` names it and the request names no
/// second key
/// (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
/// a-trust-domain-keeps-two-keys-that-sign-as-an-owner,
/// no-one-adds-a-key-for-another-person).
///
/// It reads the domain first, and refuses every case that needs no
/// signature before any key signs: no `--key` on a host with no domain; a
/// key whose public half cannot be read or is of no security key's type;
/// the same key twice; a third owner key; a second key with no `--key`,
/// or a `--key` that is no standing owner key. Only then it asks for the
/// second key, where a `--key` could sign it, and then asks each key to
/// sign, holds each signed entry to
/// [`check`], and appends it after the head it read, so a ledger that
/// moved meanwhile refuses it naming its head. A key that gives no
/// signature writes no entry of its own, and an entry written before it
/// stands, answered with the refusal.
pub fn init(
    ledger: &dyn Ledger,
    keys: &dyn weir_sign::Keys,
    ask: &mut dyn FnMut() -> Option<weir_sign::Key>,
    request: &InitAsk,
) -> SeamResult<Initialized> {
    let domain = domain_now(ledger)?;
    let key = request
        .key
        .as_ref()
        .map(|key| named(keys, "--key", key))
        .transpose()?;
    let mut second = request
        .second_key
        .as_ref()
        .map(|key| named(keys, "--second-key", key))
        .transpose()?;
    let same = |key: &Option<Named>, second: &Named| {
        key.as_ref().is_some_and(|key| key.line == second.line)
    };
    match &domain {
        None => {
            let Some(owner) = &key else {
                return Err(refused(
                    "the host has no trust domain: name the owner's security key with --key <file>",
                ));
            };
            if let Some(second) = second.as_ref().filter(|second| same(&key, second)) {
                return Err(refused(format!(
                    "--second-key {} is the key of --key, {}, which the ledger would hold already",
                    second.file(),
                    fingerprint(&second.line)
                )));
            }
            if second.is_none() {
                if let Some(asked) = ask() {
                    let asked = named(keys, "the second key", &asked)?;
                    if same(&key, &asked) {
                        return Err(refused(format!(
                            "the second key {} is the key of --key, which the ledger would hold already",
                            asked.file()
                        )));
                    }
                    second = Some(asked);
                }
            }
            let signature = owner.sign(
                "touch your security key to sign the domain's first entry\n",
                &domain_made(&owner.line, &request.at),
            )?;
            let event = KeyEvent::First {
                key: owner.line.clone(),
                signature,
                at: request.at.clone(),
            };
            check(None, &event).map_err(|why| {
                refused(format!("the first entry would count for nothing: {why}"))
            })?;
            let first = ledger.append(None, &event)?;
            let mut written = vec![first];
            let Some(second) = &second else {
                return answered(ledger, written, None);
            };
            let made = domain_now(ledger)?.ok_or_else(|| refused("the ledger holds no domain"))?;
            match register(ledger, &made, owner, second, &request.at) {
                Ok(entry) => {
                    written.push(entry);
                    answered(ledger, written, None)
                }
                Err(not) => answered(ledger, written, Some(not)),
            }
        }
        Some(domain) => {
            if let Some(key) = &key {
                if domain.owner_key(&key.line).is_none() {
                    return Err(refused(format!(
                        "--key {} is {}, which is no standing owner key of the domain {}",
                        key.file(),
                        fingerprint(&key.line),
                        domain.digest
                    )));
                }
            }
            if let Some(second) = &second {
                if let Some(not) = second_refused(domain, second) {
                    return Err(not);
                }
                if same(&key, second) {
                    return Err(refused(format!(
                        "--second-key {} is the key of --key, which the ledger holds already",
                        second.file()
                    )));
                }
                if key.is_none() {
                    return Err(refused(
                        "name the standing owner key that signs the second key with --key <file>",
                    ));
                }
            }
            let Some(owner) = &key else {
                return answered(ledger, Vec::new(), None);
            };
            if second.is_none() && domain.keys.len() < OWNER_KEYS {
                if let Some(asked) = ask() {
                    let asked = named(keys, "the second key", &asked)?;
                    if let Some(not) = second_refused(domain, &asked) {
                        return Err(not);
                    }
                    second = Some(asked);
                }
            }
            let Some(second) = &second else {
                return answered(ledger, Vec::new(), None);
            };
            let entry = register(ledger, domain, owner, second, &request.at)?;
            answered(ledger, vec![entry], None)
        }
    }
}
