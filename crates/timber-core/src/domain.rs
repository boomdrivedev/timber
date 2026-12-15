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
//! before an append.
//!
//! Each message is the one that the published event of the ledger's
//! version 2 describes, its lines each ending in a newline: the first
//! entry's, [`domain_made`]; a later key's, signed by a standing owner key,
//! [`owner_registered`]; and the new key's own, [`holds`].

use serde::Serialize;
use timber_seams::domain::{Entry, Head, KeyEvent, KeyLine, Principal, Sshsig};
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
        KeyEvent::Later { .. } => {
            Err("it is a later key, and a domain begins with its first entry".into())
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
        KeyEvent::Unmapped { name } => {
            return Err(format!(
                "it is the event {name}, which the core counts for nothing"
            ))
        }
    };
    let Principal::Owner(owner) = principal;
    if *owner != domain.owner {
        return Err(format!(
            "it names the owner {owner}, and the domain's owner is {}",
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
