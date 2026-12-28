//! The listings of one machine's keys, which a count of a report of that
//! machine's instance tells the report through, in the place of a signer
//! of every machine of a pinned trust domain
//! (a-policy-signer-names-every-machine-of-its-domain-for-reports).
//!
//! The listings are read from the host's copy of the pinned domain's
//! ledger, the binding's [`Seams::domain`], replayed from its first entry
//! by the domain's [`read`], so an entry counts only with the domain's
//! proof (a-key-event-counts-only-with-its-domains-proof), and a ledger with
//! a key entry that fails a check is unreadable. Each key of the machine
//! that stands gives one listing; a revoked key, an owner's key and another
//! machine's key give none, so a report they signed counts through no signer of every machine
//! (only-an-owner-adds-or-revokes-a-machines-key). A key's listing carries
//! the machine's name, its id and the key's public half, so the signer
//! profile tells a KMS key by it with no service, and the count names the
//! machine whose key made the report (who-signed-is-read-from-the-key).
//! The ledger is read for each count that asks and never otherwise.

use timber_seams::{
    Digest, ListedMachine, Machines, NamedSigner, Seam, SeamError, SeamResult, Seams, Source, BOUND,
};

use crate::domain::{read, Kind};

/// One listing for each standing key of the machine whose id is
/// `machine`, in the place of `every`, a signer of every machine of the
/// domain its root pins: `every`'s id and kinds, verified by the key's
/// line, or a KMS key's ARN, and naming the root, the domain, and the
/// machine's name, id and key. None for a machine the domain does not
/// hold, and none for a listing that names no domain's machines.
/// Unreadable naming `every`, its root and the pinned domain's digest
/// where the host's ledger cannot be read, with its words; where it holds
/// no entry, saying the host holds no copy of that domain's ledger; and
/// where it is another domain's, naming both
/// (a-listed-signer-that-cannot-be-read-is-unreadable).
pub fn listings(
    seams: &Seams,
    every: &NamedSigner,
    machine: &Digest,
) -> SeamResult<Vec<NamedSigner>> {
    let Some(machines) = &every.machines else {
        return Ok(Vec::new());
    };
    let unreadable = |said: String| {
        SeamError::unreadable(
            &Source::new(Seam::Domain, BOUND),
            format!(
                "the machines of the signer {}, every machine of the domain {} that the root {} pins",
                every.id, machines.domain, machines.root
            ),
            Some(said),
        )
    };
    let entries = seams
        .domain
        .entries()
        .map_err(|not| unreadable(format!("the host's ledger answered: {not}")))?;
    let domain = read(&entries)
        .map_err(|not| unreadable(format!("the host's ledger answered: {not}")))?
        .ok_or_else(|| {
            unreadable(format!(
                "the host holds no copy of the ledger of the domain {}",
                machines.domain
            ))
        })?;
    if domain.digest != machines.domain {
        return Err(unreadable(format!(
            "the host's ledger is of the domain {}, and the root {} pins {}",
            domain.digest, machines.root, machines.domain
        )));
    }
    let Some(held) = domain
        .principals
        .iter()
        .find(|principal| principal.kind == Kind::Machine && principal.id == *machine)
    else {
        return Ok(Vec::new());
    };
    let name = held.name.clone().unwrap_or_default();
    Ok(held
        .keys
        .iter()
        .filter(|key| key.stands())
        .map(|key| NamedSigner {
            id: every.id.clone(),
            verified_by: key
                .kms
                .clone()
                .unwrap_or_else(|| key.key.as_str().to_string()),
            kinds: every.kinds.clone(),
            installations: every.installations.clone(),
            checks: Vec::new(),
            root: None,
            machines: Some(Machines {
                root: machines.root.clone(),
                domain: machines.domain.clone(),
                machine: Some(ListedMachine {
                    name: name.clone(),
                    id: held.id.clone(),
                    key: key.key.clone(),
                }),
            }),
        })
        .collect())
}
