//! The trust domain's ledger: one interface beside the eight, holding
//! `entries` and `append` and no other operation, by which the core
//! reaches the ledger of its host's trust domain
//! (each-account-has-one-ledger-of-its-keys-and-its-stores-heads,
//! `ledger`). It is declared as the module `domain` and not re-exported
//! at the crate's root, where the promotion chain's trait holds the name
//! `Ledger`.
//!
//! Each entry is a key event of a principal, with its number from 1 and
//! its leaf, the family's one leaf of the event as its store records it
//! (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).
//! The domain's digest is its first entry's leaf, and its owner's id is
//! that digest (`trust-domain`, `principal`). Keys and signatures cross as
//! written: a public key as one OpenSSH line, a signature as an armored
//! `sshsig`. Each principal's key events form a chain, each naming the
//! last before it, and an entry is appended only after the head its
//! signer read (each-principals-key-events-form-their-own-chain). A
//! principal is the domain's owner, a person, or a machine, by its name,
//! whose keys only the owner's key registers and revokes
//! (only-an-owner-adds-or-revokes-a-machines-key).
//!
//! Beside the key events the ledger holds each store's head, as its tool
//! signed it: the store, its drive, the host that wrote it, its tree's
//! size and root, and its checkpoint as written
//! (each-store-writes-its-signed-head-into-the-ledger). A head changes no
//! principal's key events. A store's [`Tree`], its size and root as its
//! log gives them, is what the drive store answers for its head.

use std::cell::RefCell;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Digest, SeamResult, Signer, SignerId};

text! {
    /// A public key as one OpenSSH line, its type and the base64 of its
    /// blob, with no comment, as the ledger holds it.
    KeyLine
}

text! {
    /// An armored SSH signature, an `sshsig` as `ssh-keygen -Y sign`
    /// writes it, byte for byte, its line breaks among them.
    Sshsig
}

text! {
    /// A store's tree's root, the 32 bytes of its SHA-256 hash in base64
    /// with its padding, as a checkpoint writes it.
    Root
}

/// A store's tree as its log gives it: the store's name, its drive, the
/// number of events in its log and the root of the tree over their leaves
/// (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tree {
    pub store: String,
    pub drive: String,
    pub size: u64,
    pub root: Root,
}

/// A store's head as its tool wrote it into the ledger: the store, its
/// drive, the host that wrote it, by its id, its tree's size and root, the
/// checkpoint as signed, a C2SP signed note, byte for byte, and when it
/// was written (each-store-writes-its-signed-head-into-the-ledger).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreHead {
    pub store: String,
    pub drive: String,
    pub host: String,
    pub size: u64,
    pub root: Root,
    pub checkpoint: String,
    pub at: String,
}

/// The head of a ledger: the number of its last entry and that entry's
/// leaf. A signer names the head it read, so an entry signed over a cut
/// or another ledger shows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Head {
    pub number: u64,
    pub leaf: Digest,
}

impl fmt::Display for Head {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "entry {}, {}", self.number, self.leaf)
    }
}

/// Whose key an event registers or revokes: the domain's owner, by their
/// id, the domain's digest; or a machine, by its name in its domain, as
/// its key events name it (`principal`,
/// a-local-trust-domain-holds-one-person-its-owner).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Principal {
    Owner(Digest),
    Machine(String),
}

impl fmt::Display for Principal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Principal::Owner(id) => write!(f, "the owner {id}"),
            Principal::Machine(name) => write!(f, "the machine {name}"),
        }
    }
}

/// A key event, as the profile maps the published event the ledger holds,
/// each field as the event writes it: the domain's first entry, which
/// registers the owner's key and carries that key's own signature; or a
/// person's later key, registered for its principal after the principal's
/// previous key event and the head its signer read, signed by a key that
/// stands for the principal and by the new key
/// (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
/// a-trust-domain-keeps-two-keys-that-sign-as-an-owner); a person's key
/// revoked, after the principal's previous key event and the head read,
/// signed by a key that stands for the principal
/// (a-person-revokes-their-own-key-and-an-owner-revokes-any-members); or
/// a machine's key registered or revoked, the machine by its name, after
/// the machine's previous key event, none for its first registration, and
/// the head read, signed by the owner whose id `by` is, a KMS key with
/// its ARN (only-an-owner-adds-or-revokes-a-machines-key); or a store's
/// head, which registers and revokes no key. An event of the published
/// set that the profile does not map is answered by its name, and counts
/// for nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum KeyEvent {
    First {
        key: KeyLine,
        signature: Sshsig,
        at: String,
    },
    Later {
        principal: Principal,
        key: KeyLine,
        previous: Digest,
        head: Head,
        signature: Sshsig,
        possession: Sshsig,
        at: String,
    },
    Revoked {
        principal: Principal,
        key: KeyLine,
        previous: Digest,
        head: Head,
        signature: Sshsig,
        at: String,
    },
    MachineRegistered {
        machine: String,
        key: KeyLine,
        kms: Option<String>,
        previous: Option<Digest>,
        head: Head,
        by: Digest,
        signature: Sshsig,
        at: String,
    },
    MachineRevoked {
        machine: String,
        key: KeyLine,
        previous: Digest,
        head: Head,
        by: Digest,
        signature: Sshsig,
        at: String,
    },
    Head(StoreHead),
    Unmapped {
        name: String,
    },
}

impl KeyEvent {
    /// The key the event registers or revokes; none for a store's head
    /// or an event not mapped.
    pub fn key(&self) -> Option<&KeyLine> {
        match self {
            KeyEvent::First { key, .. }
            | KeyEvent::Later { key, .. }
            | KeyEvent::Revoked { key, .. }
            | KeyEvent::MachineRegistered { key, .. }
            | KeyEvent::MachineRevoked { key, .. } => Some(key),
            KeyEvent::Head(_) | KeyEvent::Unmapped { .. } => None,
        }
    }
}

/// One entry of the ledger: its number, from 1, its leaf and its event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub number: u64,
    pub leaf: Digest,
    pub event: KeyEvent,
}

impl Entry {
    /// The head of a ledger whose last entry this is.
    pub fn head(&self) -> Head {
        Head {
            number: self.number,
            leaf: self.leaf.clone(),
        }
    }
}

/// What a binding keeps for the heads its act's writes leave in the
/// ledger: the host's signer, which signs a store's head and nothing
/// else through it, and the identity it signs as, none where the binding
/// binds no signer for one; the binding's clock, which stamps each head
/// with the moment it is written, so the core reads no clock; and the
/// words of each head the act's writes left out and of each thing that a
/// check could not see, in order and each once, which the act's answer
/// carries (each-store-writes-its-signed-head-into-the-ledger).
pub struct Heads {
    signing: Option<(SignerId, Box<dyn Signer>)>,
    clock: fn() -> u64,
    warnings: RefCell<Vec<String>>,
}

impl Heads {
    /// Heads signed by `signing`'s signer as its identity, each stamped by
    /// `clock`, in seconds since the Unix epoch.
    pub fn new(signing: Option<(SignerId, Box<dyn Signer>)>, clock: fn() -> u64) -> Heads {
        Heads {
            signing,
            clock,
            warnings: RefCell::new(Vec::new()),
        }
    }

    /// The identity a head is signed as and the signer that signs it,
    /// none where the binding binds none.
    pub fn signing(&self) -> Option<(&SignerId, &dyn Signer)> {
        self.signing
            .as_ref()
            .map(|(identity, signer)| (identity, signer.as_ref()))
    }

    /// Heads signed by no one, which a binding that writes no store keeps.
    pub fn none() -> Heads {
        Heads::new(None, || 0)
    }

    /// The moment now, by the binding's clock.
    pub fn now(&self) -> u64 {
        (self.clock)()
    }

    /// `words`, why a head is not in the ledger, kept once.
    pub fn left_out(&self, words: impl Into<String>) {
        self.warned(words.into());
    }

    /// `words`, what a check could not see on this host, kept once.
    pub fn unseen(&self, words: impl Into<String>) {
        self.warned(words.into());
    }

    fn warned(&self, words: String) {
        let mut warnings = self.warnings.borrow_mut();
        if !warnings.contains(&words) {
            warnings.push(words);
        }
    }

    /// The words of each head left out and of each thing not seen, in
    /// order.
    pub fn warnings(&self) -> Vec<String> {
        self.warnings.borrow().clone()
    }
}

impl Default for Heads {
    fn default() -> Self {
        Heads::none()
    }
}

/// The head of a ledger holding `entries`, in order from the first; none
/// where it holds none.
pub fn head_of(entries: &[Entry]) -> Option<Head> {
    entries.last().map(Entry::head)
}

/// The trust domain's ledger (`ledger`).
pub trait Ledger {
    /// Every entry the ledger holds, in order from the first, each with
    /// its number and its leaf; an empty list, never absent, where it
    /// holds none.
    fn entries(&self) -> SeamResult<Vec<Entry>>;

    /// `event` held at the next number, answered as the entry it is, only
    /// where `after`, the head its caller read, or none for a ledger read
    /// empty, is the ledger's head; refused naming the ledger's head
    /// otherwise, the entries unchanged
    /// (each-principals-key-events-form-their-own-chain).
    fn append(&self, after: Option<&Head>, event: &KeyEvent) -> SeamResult<Entry>;
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::{json, Value};

    use super::*;
    use crate::{arbitrary, round_trip};

    proptest! {
        /// Each value that crosses the trust domain's ledger, an entry, a
        /// key event, a head, a principal, a store's head and a store's
        /// tree, reads back from its JSON as written.
        #[test]
        fn each_value_of_the_ledger_reads_back_as_written(
            entry in arbitrary::domain_entry(),
            head in arbitrary::domain_head(),
            principal in arbitrary::principal(),
            store_head in arbitrary::store_head(),
            tree in arbitrary::tree(),
        ) {
            round_trip(entry.event.clone());
            round_trip(entry);
            round_trip(head);
            round_trip(principal);
            round_trip(KeyEvent::Head(store_head.clone()));
            round_trip(store_head);
            round_trip(tree);
        }
    }

    /// An armored signature as `ssh-keygen -Y sign` writes one, its lines
    /// broken at 70 characters.
    const SIGNATURE: &str = "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgo0iRXV\n7tOxWxTOkIoNoriElDoqBc2GZGPZvLxInjTKoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQI5oCH\n-----END SSH SIGNATURE-----\n";

    /// The entry that registers the owner's second key, with its two
    /// signatures and the head its signer read, reads back as the same
    /// entry, its key line and each signature byte for byte (seam-contracts:
    /// The seams define the types of the trust domain's ledger).
    #[test]
    fn an_entry_registering_the_second_key_reads_back_byte_for_byte() {
        let domain = Digest::of(b"the first entry");
        let key = "sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBMrAuk393OF69o5E2xXTafCF/MH4NpMvR+g/eueJk/KwAAIRQss0u5v6y+pBFYQ8JG4A8mM/Ycu7yrCPBhH2RvwAAAAEc3NoOg==";
        let possession = SIGNATURE.replace("I5oCH", "AxpKA");
        let entry = Entry {
            number: 2,
            leaf: Digest::of(b"the second entry"),
            event: KeyEvent::Later {
                principal: Principal::Owner(domain.clone()),
                key: KeyLine::new(key),
                previous: domain.clone(),
                head: Head {
                    number: 1,
                    leaf: domain.clone(),
                },
                signature: Sshsig::new(SIGNATURE),
                possession: Sshsig::new(possession.clone()),
                at: "2026-12-13T09:01:00Z".into(),
            },
        };
        let json = serde_json::to_value(&entry).unwrap();
        assert_eq!(json["event"]["kind"], "later", "{json}");
        assert_eq!(
            json["event"]["principal"],
            json!({ "owner": domain.as_str() })
        );
        assert_eq!(
            json["event"]["head"],
            json!({ "number": 1, "leaf": domain.as_str() })
        );
        let read: Entry = serde_json::from_str(&serde_json::to_string(&entry).unwrap()).unwrap();
        let KeyEvent::Later {
            key: read_key,
            signature,
            possession: read_possession,
            ..
        } = &read.event
        else {
            panic!("the entry read back as {read:?}");
        };
        assert_eq!(read_key.as_str().as_bytes(), key.as_bytes());
        assert_eq!(signature.as_str().as_bytes(), SIGNATURE.as_bytes());
        assert_eq!(read_possession.as_str().as_bytes(), possession.as_bytes());
        assert_eq!(read, entry);
    }

    /// A revocation of the owner's key, a machine's first KMS key and a
    /// machine's key revoked each read back as the same event, each
    /// signature byte for byte, a machine's first key with no previous key
    /// event and an SSH key with no ARN (seam-contracts: The seams define
    /// the types of the trust domain's ledger).
    #[test]
    fn a_revocation_and_a_machines_keys_read_back_byte_for_byte() {
        let domain = Digest::of(b"the first entry");
        let head = Head {
            number: 3,
            leaf: Digest::of(b"the third entry"),
        };
        let revoked = KeyEvent::Revoked {
            principal: Principal::Owner(domain.clone()),
            key: KeyLine::new("sk-ssh-ed25519@openssh.com AAAA"),
            previous: Digest::of(b"the second entry"),
            head: head.clone(),
            signature: Sshsig::new(SIGNATURE),
            at: "2026-12-13T11:30:00Z".into(),
        };
        let kms = KeyEvent::MachineRegistered {
            machine: "deploy".into(),
            key: KeyLine::new("ecdsa-sha2-nistp256 AAAAE2VjZHNh"),
            kms: Some(
                "arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab"
                    .into(),
            ),
            previous: None,
            head: head.clone(),
            by: domain.clone(),
            signature: Sshsig::new(SIGNATURE),
            at: "2026-12-13T10:00:00Z".into(),
        };
        let ssh = KeyEvent::MachineRegistered {
            machine: "delta".into(),
            key: KeyLine::new("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5"),
            kms: None,
            previous: Some(Digest::of(b"delta's first key")),
            head: head.clone(),
            by: domain.clone(),
            signature: Sshsig::new(SIGNATURE),
            at: "2026-12-13T10:30:00Z".into(),
        };
        let machine_revoked = KeyEvent::MachineRevoked {
            machine: "delta".into(),
            key: KeyLine::new("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5"),
            previous: Digest::of(b"delta's later key"),
            head,
            by: domain.clone(),
            signature: Sshsig::new(SIGNATURE),
            at: "2026-12-13T11:00:00Z".into(),
        };
        let kinds = [
            (&revoked, "revoked"),
            (&kms, "machine_registered"),
            (&ssh, "machine_registered"),
            (&machine_revoked, "machine_revoked"),
        ];
        for (event, kind) in kinds {
            let json = serde_json::to_value(event).unwrap();
            assert_eq!(json["kind"], kind, "{json}");
            let read: KeyEvent =
                serde_json::from_str(&serde_json::to_string(event).unwrap()).unwrap();
            assert_eq!(&read, event);
            assert!(event.key().is_some(), "{event:?} names no key");
        }
        let json = serde_json::to_value(&kms).unwrap();
        assert_eq!(json["previous"], Value::Null, "{json}");
        assert_eq!(
            json["kms"],
            "arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab"
        );
        assert_eq!(serde_json::to_value(&ssh).unwrap()["kms"], Value::Null);
        assert_eq!(
            serde_json::to_value(Principal::Machine("delta".into())).unwrap(),
            json!({ "machine": "delta" })
        );
        assert_eq!(
            Principal::Machine("delta".into()).to_string(),
            "the machine delta"
        );
    }

    /// An entry holding the head of `timber_local` at size 12, with its
    /// checkpoint, reads back from its JSON as the same entry, its
    /// checkpoint byte for byte, and registers no key (seam-contracts: A
    /// store's head is an event of the trust domain's ledger).
    #[test]
    fn a_stores_head_reads_back_with_its_checkpoint_byte_for_byte() {
        let origin = "boomdrive.dev/timber/local/hst-21fe31dfa154a261626bf854046fd227";
        let root = "bQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=";
        let checkpoint = format!(
            "{origin}\n12\n{root}\n\n\u{2014} {origin} e1P7yWjsSf5FJsrDH6SYmyFird9EDqwZCP30Il3nDkj1h7GxNmXJ7kvcgG3mK8o1lxrGimvIu9m8xXBcvgyFF7n9bms=\n"
        );
        let entry = Entry {
            number: 7,
            leaf: Digest::of(b"the seventh entry"),
            event: KeyEvent::Head(StoreHead {
                store: "timber".into(),
                drive: "local".into(),
                host: "hst-21fe31dfa154a261626bf854046fd227".into(),
                size: 12,
                root: Root::new(root),
                checkpoint: checkpoint.clone(),
                at: "2026-12-15T10:00:00Z".into(),
            }),
        };
        let json = serde_json::to_value(&entry).unwrap();
        assert_eq!(json["event"]["kind"], "head", "{json}");
        assert_eq!(json["event"]["size"], 12, "{json}");
        assert_eq!(json["event"]["root"], root, "{json}");
        let read: Entry = serde_json::from_str(&serde_json::to_string(&entry).unwrap()).unwrap();
        let KeyEvent::Head(head) = &read.event else {
            panic!("the entry read back as {read:?}");
        };
        assert_eq!(head.checkpoint.as_bytes(), checkpoint.as_bytes());
        assert_eq!(read, entry);
        assert_eq!(read.event.key(), None);
    }

    #[test]
    fn an_event_not_mapped_is_named_and_registers_no_key() {
        let event = KeyEvent::Unmapped {
            name: "MachineKeyRegistered".into(),
        };
        assert_eq!(
            serde_json::to_value(&event).unwrap(),
            json!({ "kind": "unmapped", "name": "MachineKeyRegistered" })
        );
        assert_eq!(event.key(), None);
        round_trip(event);
    }

    #[test]
    fn a_ledgers_head_is_its_last_entry() {
        assert_eq!(head_of(&[]), None);
        let first = Entry {
            number: 1,
            leaf: Digest::of(b"first"),
            event: KeyEvent::First {
                key: KeyLine::new("sk-ssh-ed25519@openssh.com AAAA"),
                signature: Sshsig::new(SIGNATURE),
                at: "2026-12-13T09:00:00Z".into(),
            },
        };
        assert_eq!(
            head_of(std::slice::from_ref(&first)),
            Some(Head {
                number: 1,
                leaf: Digest::of(b"first"),
            })
        );
        assert_eq!(
            first.head().to_string(),
            format!("entry 1, {}", Digest::of(b"first"))
        );
    }
}
