//! The map between each event of the pinned set that a local domain's
//! ledger holds and the seam's [`KeyEvent`], each field as the published
//! event names it: `v4.LocalDomainMade`, the domain's first entry;
//! `v4.LocalOwnerKeyRegistered` and `v4.LocalOwnerKeyRevoked`, its
//! owner's later key and a revocation of an owner's key, whose principal
//! is the owner, by the domain's digest, the leaf of the ledger's first
//! entry, each of which holds a security key or a plain SSH key. The three
//! events of the same names in version 2, which hold a security key alone,
//! read as the same key events, and the profile writes version 4's; and `v2.MachineKeyRegistered` and `v2.MachineKeyRevoked`, a
//! machine's key registered or revoked, by the machine's name, signed by
//! the owner whose id `by` is
//! (a-local-domain-and-each-machines-keys-are-version-2-of-the-ledger).
//! `v1.HeadWritten`, a store's head as the host that keeps the store wrote
//! it, is read by its store, its drive and its size, and no profile of
//! timber writes one (each-store-writes-its-signed-head-into-the-ledger).
//! Each later event's head read is its `size` and `head`. A machine's
//! event signed by a member, whose `by` is no digest, is answered by its
//! name, as is every other event of the set, and counts for nothing.
//!
//! A store's head is `v1.HeadWritten`, each field as the head holds it,
//! and every `v1.HeadWritten` reads back as a head, its checkpoint byte for
//! byte; `v1.HourlyHeadWritten`, the store's object's in the cloud, is
//! answered by its name
//! (a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema,
//! each-store-writes-its-signed-head-into-the-ledger).

use timber_seams::domain::{Head, KeyEvent, KeyLine, Principal, Root, Sshsig, StoreHead};
use timber_seams::Digest;

use super::events::{v1, v2, v4, Event};

/// The full name of the domain's first entry's event.
pub const FIRST: &str = "v4.LocalDomainMade";

/// The full name of the owner's later key's event.
pub const LATER: &str = "v4.LocalOwnerKeyRegistered";

/// The full name of the event that revokes an owner's key.
pub const REVOKED: &str = "v4.LocalOwnerKeyRevoked";

/// The full name of a machine's key's registration.
pub const MACHINE_REGISTERED: &str = "v2.MachineKeyRegistered";

/// The full name of a machine's key's revocation.
pub const MACHINE_REVOKED: &str = "v2.MachineKeyRevoked";

/// The full name of a store's head.
pub const HEAD: &str = "v1.HeadWritten";

/// The full names in version 2 of the domain's first entry's event, the
/// owner's later key's and the one that revokes an owner's key, which the
/// profile reads and writes none of.
pub const OF_VERSION_2: [&str; 3] = [
    "v2.LocalDomainMade",
    "v2.LocalOwnerKeyRegistered",
    "v2.LocalOwnerKeyRevoked",
];

/// Each event the profile maps to a key event or a store's head.
const MAPPED: [&str; 9] = [
    OF_VERSION_2[0],
    OF_VERSION_2[1],
    OF_VERSION_2[2],
    FIRST,
    LATER,
    REVOKED,
    MACHINE_REGISTERED,
    MACHINE_REVOKED,
    HEAD,
];

/// The head an event's `size` and `head` name; the words why it reads as
/// none.
fn head_read(name: &str, size: i64, head: &str) -> Result<Head, String> {
    Ok(Head {
        number: u64::try_from(size).map_err(|_| format!("{name}'s size {size} is below 0"))?,
        leaf: Digest::parse(head).map_err(|bad| format!("{name}'s head is no digest: {bad}"))?,
    })
}

/// `size` and `head` of the head read `head`; the words why it is past a
/// size.
fn size_of(head: &Head) -> Result<(i64, String), String> {
    let size = i64::try_from(head.number)
        .map_err(|_| format!("the head read, entry {}, is past a size", head.number))?;
    Ok((size, head.leaf.to_string()))
}

/// The domain's first entry's key event, of either version's fields.
fn first(key: String, signature: String, at: String) -> KeyEvent {
    KeyEvent::First {
        key: KeyLine::new(key),
        signature: Sshsig::new(signature),
        at,
    }
}

/// The key event the entry `name` with `args` holds, its principal the
/// owner of the domain whose digest is `domain`; the words why the
/// arguments of an event the profile maps read as none.
pub fn key_event(
    name: &str,
    args: &serde_json::Value,
    domain: &Digest,
) -> Result<KeyEvent, String> {
    let digest = |field: &str, text: &str| {
        Digest::parse(text).map_err(|bad| format!("{name}'s {field} is no digest: {bad}"))
    };
    match Event::read(name, args.clone()) {
        Ok(Event::LocalDomainMade(event)) => Ok(first(event.key.0, event.signature.0, event.at)),
        Ok(Event::V4LocalDomainMade(event)) => Ok(first(event.key.0, event.signature.0, event.at)),
        Ok(Event::LocalOwnerKeyRegistered(event)) => Ok(KeyEvent::Later {
            principal: Principal::Owner(domain.clone()),
            head: head_read(name, event.size.0, &event.head.0)?,
            key: KeyLine::new(event.key.0),
            previous: digest("previous", &event.previous.0)?,
            signature: Sshsig::new(event.signature.0),
            possession: Sshsig::new(event.possession.0),
            at: event.at,
        }),
        Ok(Event::V4LocalOwnerKeyRegistered(event)) => Ok(KeyEvent::Later {
            principal: Principal::Owner(domain.clone()),
            head: head_read(name, event.size.0, &event.head.0)?,
            key: KeyLine::new(event.key.0),
            previous: digest("previous", &event.previous.0)?,
            signature: Sshsig::new(event.signature.0),
            possession: Sshsig::new(event.possession.0),
            at: event.at,
        }),
        Ok(Event::LocalOwnerKeyRevoked(event)) => Ok(KeyEvent::Revoked {
            principal: Principal::Owner(domain.clone()),
            head: head_read(name, event.size.0, &event.head.0)?,
            key: KeyLine::new(event.key.0),
            previous: digest("previous", &event.previous.0)?,
            signature: Sshsig::new(event.signature.0),
            at: event.at,
        }),
        Ok(Event::V4LocalOwnerKeyRevoked(event)) => Ok(KeyEvent::Revoked {
            principal: Principal::Owner(domain.clone()),
            head: head_read(name, event.size.0, &event.head.0)?,
            key: KeyLine::new(event.key.0),
            previous: digest("previous", &event.previous.0)?,
            signature: Sshsig::new(event.signature.0),
            at: event.at,
        }),
        Ok(Event::MachineKeyRegistered(event)) => {
            let Ok(by) = Digest::parse(&event.by.0) else {
                return Ok(unmapped(name));
            };
            Ok(KeyEvent::MachineRegistered {
                head: head_read(name, event.size.0, &event.head.0)?,
                machine: event.machine.0,
                key: KeyLine::new(event.key.0),
                kms: event.kms.map(|kms| kms.0),
                previous: event
                    .previous
                    .map(|previous| digest("previous", &previous.0))
                    .transpose()?,
                by,
                signature: Sshsig::new(event.signature.0),
                at: event.at,
            })
        }
        Ok(Event::HeadWritten(event)) => Ok(KeyEvent::Head(StoreHead {
            store: event.store.0,
            drive: event.drive.0,
            host: event.host.0,
            size: u64::try_from(event.size)
                .map_err(|_| format!("{name}'s size {} is below 0", event.size))?,
            root: Root::new(event.root.0),
            checkpoint: event.checkpoint,
            at: event.at,
        })),
        Ok(Event::MachineKeyRevoked(event)) => {
            let Ok(by) = Digest::parse(&event.by.0) else {
                return Ok(unmapped(name));
            };
            Ok(KeyEvent::MachineRevoked {
                head: head_read(name, event.size.0, &event.head.0)?,
                machine: event.machine.0,
                key: KeyLine::new(event.key.0),
                previous: digest("previous", &event.previous.0)?,
                by,
                signature: Sshsig::new(event.signature.0),
                at: event.at,
            })
        }
        Ok(_) => Ok(unmapped(name)),
        Err(_) if !MAPPED.contains(&name) => Ok(unmapped(name)),
        Err(refused) => Err(format!("{name} cannot be read: {refused}")),
    }
}

/// The event `name`, answered by its name: one the profile does not map.
fn unmapped(name: &str) -> KeyEvent {
    KeyEvent::Unmapped {
        name: name.to_string(),
    }
}

/// Refused, naming `principal` and the ledger's owner, where `principal`
/// is not the owner of the domain whose digest is `domain`.
fn owners(principal: &Principal, domain: Option<&Digest>, what: &str) -> Result<(), String> {
    match principal {
        Principal::Owner(owner) if domain == Some(owner) => Ok(()),
        other => Err(format!(
            "{what} names {other}, and the ledger's owner is {}: a local domain's ledger holds its own owner's keys alone",
            domain.map_or_else(|| "none, since it holds no entry".into(), Digest::to_string)
        )),
    }
}

/// The published event that writes `event` in the ledger of the domain
/// whose digest is `domain`, none where the ledger holds no entry yet; the
/// words why the profile writes none of it: an event it does not map, or a
/// later key or a revocation of a principal that is not the domain's
/// owner.
pub fn published(event: &KeyEvent, domain: Option<&Digest>) -> Result<Event, String> {
    match event {
        KeyEvent::First { key, signature, at } => {
            Ok(Event::V4LocalDomainMade(v4::LocalDomainMade {
                at: at.clone(),
                key: v4::PersonKey(key.as_str().to_string()),
                signature: v4::Sshsig(signature.as_str().to_string()),
            }))
        }
        KeyEvent::Later {
            principal,
            key,
            previous,
            head,
            signature,
            possession,
            at,
        } => {
            owners(principal, domain, "the later key")?;
            let (size, head) = size_of(head)?;
            Ok(Event::V4LocalOwnerKeyRegistered(
                v4::LocalOwnerKeyRegistered {
                    at: at.clone(),
                    head: v4::Digest(head),
                    key: v4::PersonKey(key.as_str().to_string()),
                    possession: v4::Sshsig(possession.as_str().to_string()),
                    previous: v4::Digest(previous.to_string()),
                    signature: v4::Sshsig(signature.as_str().to_string()),
                    size: v4::Size(size),
                },
            ))
        }
        KeyEvent::Revoked {
            principal,
            key,
            previous,
            head,
            signature,
            at,
        } => {
            owners(principal, domain, "the revocation")?;
            let (size, head) = size_of(head)?;
            Ok(Event::V4LocalOwnerKeyRevoked(v4::LocalOwnerKeyRevoked {
                at: at.clone(),
                head: v4::Digest(head),
                key: v4::PersonKey(key.as_str().to_string()),
                previous: v4::Digest(previous.to_string()),
                signature: v4::Sshsig(signature.as_str().to_string()),
                size: v4::Size(size),
            }))
        }
        KeyEvent::MachineRegistered {
            machine,
            key,
            kms,
            previous,
            head,
            by,
            signature,
            at,
        } => {
            let (size, head) = size_of(head)?;
            Ok(Event::MachineKeyRegistered(v2::MachineKeyRegistered {
                at: at.clone(),
                by: v2::Signer(by.to_string()),
                head: v2::Digest(head),
                key: v2::MachineKey(key.as_str().to_string()),
                kms: kms.clone().map(v2::KmsKey),
                machine: v2::Machine(machine.clone()),
                previous: previous.as_ref().map(|p| v2::Digest(p.to_string())),
                signature: v2::Sshsig(signature.as_str().to_string()),
                size: v2::Size(size),
            }))
        }
        KeyEvent::MachineRevoked {
            machine,
            key,
            previous,
            head,
            by,
            signature,
            at,
        } => {
            let (size, head) = size_of(head)?;
            Ok(Event::MachineKeyRevoked(v2::MachineKeyRevoked {
                at: at.clone(),
                by: v2::Signer(by.to_string()),
                head: v2::Digest(head),
                key: v2::MachineKey(key.as_str().to_string()),
                machine: v2::Machine(machine.clone()),
                previous: v2::Digest(previous.to_string()),
                signature: v2::Sshsig(signature.as_str().to_string()),
                size: v2::Size(size),
            }))
        }
        KeyEvent::Head(head) => Ok(Event::HeadWritten(v1::HeadWritten {
            at: head.at.clone(),
            checkpoint: head.checkpoint.clone(),
            drive: v1::Drive(head.drive.clone()),
            host: v1::Host(head.host.clone()),
            root: v1::Root(head.root.as_str().to_string()),
            size: i64::try_from(head.size)
                .map_err(|_| format!("the head's size {} is past a size", head.size))?,
            store: v1::Store(head.store.clone()),
        })),
        KeyEvent::Unmapped { name } => Err(format!(
            "{name} is an event the profile does not map, and it writes none"
        )),
    }
}
