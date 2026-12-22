//! How a person's act stands: the one rule that counts a move of a channel
//! and a signed policy alike, by where the act lies in its store's log and
//! by what the ledger that the policy pins holds of the store's heads and
//! of the act's key
//! (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//!
//! An act counts for good once a head of its store that holds it is in the
//! ledger before any revocation of its key, waits while no head does and
//! its key stands, and counts for nothing once its key was revoked first or
//! where the ledger never held the key for its signer. A record, a layout
//! and a chain read back count what waits ([`Stands::counts`]); a gate,
//! which moves a channel's name or applies an installation, counts for good
//! alone ([`Stands::for_good`],
//! a-release-moves-only-on-a-yes-that-counts-for-good).
//!
//! The signer is the principal for whom the ledger holds the key that made
//! the signature, as the signer seam told it, never a name that the
//! envelope writes (who-signed-is-read-from-the-key). Nothing here reads a
//! clock or a time that a claim names: the ledger's order alone decides.

use std::fmt;

use serde::Serialize;
use timber_seams::keys::Standing;
use timber_seams::{
    Digest, Made, NamedSigner, Placed, Seam, SeamError, SeamResult, Seams, SignerId, Source, Why,
};

use crate::domain::fingerprint;
use crate::BOUND;

/// How a person's act stands: the digest of its envelope; the signer who
/// made it, as the policy lists them, and the fingerprint of the key that
/// did; the store and the drive that hold it, none where the drive's store
/// holds it not; and its standing in the ledger of the domain that the
/// signer's root pins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Stands {
    pub act: Digest,
    pub signer: SignerId,
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive: Option<String>,
    pub standing: Standing,
}

/// How the act in the envelope whose digest is `act` stands, `made` what
/// the signer seam told of its signature through `signers`, the listings it
/// was told by: its place asked of the drive store, then its standing of the
/// ledger of the domain that the signer's root pins, in one read of the
/// ledger for the command. An act that the drive store holds not, or whose
/// place is not settled, is asked with no place, so its key answers for it
/// at the last head. A signature that no member made is no person's act,
/// and is refused; a ledger that cannot be read is unreadable naming the
/// signer, the root and the domain, and never told as one that holds no
/// key.
pub fn stands(
    seams: &Seams,
    signers: &[NamedSigner],
    made: &Made,
    act: &Digest,
) -> SeamResult<Stands> {
    let source = Source::new(Seam::Domain, BOUND);
    let told = made.member.as_ref().and_then(|member| {
        let root = signers
            .iter()
            .find(|listed| listed.id == made.signer)?
            .root
            .as_ref()?;
        Some((member, root))
    });
    let Some((member, root)) = told else {
        return Err(SeamError::refused(
            &source,
            Why::Said,
            Some(format!(
                "{} made {act}, and is listed under no root that pins a domain",
                made.signer
            )),
        ));
    };
    let placed = match seams.drive_store.place(act) {
        Err(SeamError::Absent(_)) => None,
        answer => Some(answer?),
    };
    let (place, held) = match placed {
        Some(Placed::At(place)) => {
            let held = (place.store.clone(), place.drive.clone());
            (Some(place), Some(held))
        }
        Some(Placed::NoneYet { store, drive }) => (None, Some((store, drive))),
        None => (None, None),
    };
    let standing = seams
        .keys
        .standing(&root.domain, &member.key, &member.principal, place.as_ref())
        .map_err(|not| {
            SeamError::unreadable(
                &source,
                format!(
                    "how the act {act} of the signer {} stands under the root {}, whose domain is {}",
                    made.signer, root.name, root.domain
                ),
                Some(not.to_string()),
            )
        })?;
    let (store, drive) = held.unzip();
    Ok(Stands {
        act: act.clone(),
        signer: made.signer.clone(),
        key: fingerprint(&member.key),
        store,
        drive,
        standing,
    })
}

impl Stands {
    /// The act counts where a record, a layout or a chain read back counts
    /// it, for good or while it waits; refused otherwise naming its signer,
    /// its key's fingerprint and, where the key was revoked, the ledger's
    /// entry that revoked it.
    pub fn counts(&self) -> SeamResult<()> {
        let why = match self.standing {
            Standing::ForGood { .. } | Standing::Waits => return Ok(()),
            Standing::Revoked { entry } => Why::KeyRevoked {
                signer: self.signer.clone(),
                key: self.key.clone(),
                entry,
            },
            Standing::NeverHeld => Why::KeyNeverHeld {
                signer: self.signer.clone(),
                key: self.key.clone(),
            },
        };
        Err(SeamError::refused(
            &Source::new(Seam::Domain, BOUND),
            why,
            None,
        ))
    }

    /// The act counts for good, as a gate counts it, at the ledger's entry
    /// answered; refused otherwise, one that waits naming the store whose
    /// head it waits for, and absent naming it where the drive's store holds
    /// it not, since no head can hold it then.
    pub fn for_good(&self) -> SeamResult<u64> {
        self.counts()?;
        match (self.standing, &self.store, &self.drive) {
            (Standing::ForGood { entry }, _, _) => Ok(entry),
            (_, Some(store), Some(drive)) => Err(SeamError::refused(
                &Source::new(Seam::Domain, BOUND),
                Why::ActWaits {
                    signer: self.signer.clone(),
                    act: self.act.clone(),
                    store: store.clone(),
                    drive: drive.clone(),
                },
                None,
            )),
            _ => Err(SeamError::absent(
                &Source::new(Seam::DriveStore, BOUND),
                format!("the act {} of {}", self.act, self.signer),
            )),
        }
    }
}

/// How the act stands, as every surface says it: for good with the ledger's
/// entry, waiting for its store's head, revoked with the entry, or never
/// held.
impl fmt::Display for Stands {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.standing, &self.store, &self.drive) {
            (Standing::ForGood { entry }, _, _) => {
                write!(f, "it counts for good, at the ledger's entry {entry}")
            }
            (Standing::Waits, Some(store), Some(drive)) => write!(
                f,
                "it waits for a head of the store {store} of the drive {drive} in the ledger"
            ),
            (Standing::Waits, _, _) => write!(f, "it waits for its store's head in the ledger"),
            (Standing::Revoked { entry }, _, _) => write!(
                f,
                "it counts for nothing: its key {} was revoked at the ledger's entry {entry}",
                self.key
            ),
            (Standing::NeverHeld, _, _) => write!(
                f,
                "it counts for nothing: the ledger did not hold its key {} for {} there",
                self.key, self.signer
            ),
        }
    }
}
