//! The map between each event of the pinned set that a local domain's
//! ledger holds and the seam's [`KeyEvent`], each field as the published
//! event names it: `v2.LocalDomainMade`, the domain's first entry, and
//! `v2.LocalOwnerKeyRegistered`, its owner's later key, whose principal is
//! the owner, by the domain's digest, the leaf of the ledger's first
//! entry, and whose head read is its `size` and `head`. Every other event
//! of the set is answered by its name, and counts for nothing.

use timber_seams::domain::{Head, KeyEvent, KeyLine, Principal, Sshsig};
use timber_seams::Digest;

use super::events::{v2, Event};

/// The full name of the domain's first entry's event.
pub const FIRST: &str = "v2.LocalDomainMade";

/// The full name of the owner's later key's event.
pub const LATER: &str = "v2.LocalOwnerKeyRegistered";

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
        Ok(Event::LocalDomainMade(event)) => Ok(KeyEvent::First {
            key: KeyLine::new(event.key.0),
            signature: Sshsig::new(event.signature.0),
            at: event.at,
        }),
        Ok(Event::LocalOwnerKeyRegistered(event)) => Ok(KeyEvent::Later {
            principal: Principal::Owner(domain.clone()),
            key: KeyLine::new(event.key.0),
            previous: digest("previous", &event.previous.0)?,
            head: Head {
                number: u64::try_from(event.size.0)
                    .map_err(|_| format!("{name}'s size {} is below 0", event.size.0))?,
                leaf: digest("head", &event.head.0)?,
            },
            signature: Sshsig::new(event.signature.0),
            possession: Sshsig::new(event.possession.0),
            at: event.at,
        }),
        Ok(_) => Ok(KeyEvent::Unmapped {
            name: name.to_string(),
        }),
        Err(_) if name != FIRST && name != LATER => Ok(KeyEvent::Unmapped {
            name: name.to_string(),
        }),
        Err(refused) => Err(format!("{name} cannot be read: {refused}")),
    }
}

/// The published event that writes `event` in the ledger of the domain
/// whose digest is `domain`, none where the ledger holds no entry yet; the
/// words why the profile writes none of it: an event it does not map, or a
/// later key of a principal that is not the domain's owner.
pub fn published(event: &KeyEvent, domain: Option<&Digest>) -> Result<Event, String> {
    match event {
        KeyEvent::First { key, signature, at } => Ok(Event::LocalDomainMade(v2::LocalDomainMade {
            at: at.clone(),
            key: v2::PersonKey(key.as_str().to_string()),
            signature: v2::Sshsig(signature.as_str().to_string()),
        })),
        KeyEvent::Later {
            principal: Principal::Owner(owner),
            key,
            previous,
            head,
            signature,
            possession,
            at,
        } => {
            if domain != Some(owner) {
                return Err(format!(
                    "the later key names the owner {owner}, and the ledger's owner is {}: a local domain's ledger holds its own owner's keys alone",
                    domain.map_or_else(|| "none, since it holds no entry".into(), Digest::to_string)
                ));
            }
            let size = i64::try_from(head.number)
                .map_err(|_| format!("the head read, entry {}, is past a size", head.number))?;
            Ok(Event::LocalOwnerKeyRegistered(
                v2::LocalOwnerKeyRegistered {
                    at: at.clone(),
                    head: v2::Digest(head.leaf.to_string()),
                    key: v2::PersonKey(key.as_str().to_string()),
                    possession: v2::Sshsig(possession.as_str().to_string()),
                    previous: v2::Digest(previous.to_string()),
                    signature: v2::Sshsig(signature.as_str().to_string()),
                    size: v2::Size(size),
                },
            ))
        }
        KeyEvent::Unmapped { name } => Err(format!(
            "{name} is an event the profile does not map, and it writes none"
        )),
    }
}
