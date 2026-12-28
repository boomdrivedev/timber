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
//! A head holds an act only by the store's own tree: its size reaches the
//! act, and its root is the root of the store, as the store lies now, at
//! that size ([`OwnTrees`]). A head of another tree, one of the store before
//! it was rebuilt among them, holds nothing, and the answer names it. Nor does
//! a head by a key that the cloud does not list for its heads, which the
//! answer names by that key's fingerprint.
//!
//! The signer is the principal for whom the ledger holds the key that made
//! the signature, as the signer seam told it, never a name that the
//! envelope writes (who-signed-is-read-from-the-key). Nothing here reads a
//! clock or a time that a claim names: the ledger's order alone decides.

use std::cell::RefCell;
use std::fmt;

use serde::Serialize;
use timber_seams::keys::{HeldHead, Place, Standing};
use timber_seams::{
    Digest, DriveStore, Made, NamedSigner, Placed, Seam, SeamError, SeamResult, Seams, SignerId,
    Source, Why,
};

use crate::domain::fingerprint;
use crate::BOUND;

/// How a person's act stands: the digest of its envelope; the signer who
/// made it, as the policy lists them, and the fingerprint of the key that
/// did; the store and the drive that hold it, none where the drive's store
/// holds it not; and its standing in the ledger of the domain that the
/// signer's root pins, with the first head of the ledger whose size reaches
/// the act and that is of another tree than the store's, or by a key that the
/// cloud does not list, so holds it not.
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_tree: Option<HeldHead>,
}

/// Which heads of a ledger are of the tree of the store that holds an act,
/// as the drive store answers the root of its own tree at each head's size,
/// with the first one that is of another, or by an unlisted key.
pub(crate) struct OwnTrees<'a> {
    drive_store: &'a dyn DriveStore,
    other: RefCell<Option<HeldHead>>,
}

impl<'a> OwnTrees<'a> {
    pub(crate) fn of(drive_store: &'a dyn DriveStore) -> Self {
        OwnTrees {
            drive_store,
            other: RefCell::default(),
        }
    }

    /// Whether each of `heads` has the root of the store's own tree at its
    /// size; one of a size past the store's log has not.
    pub(crate) fn own(&self, heads: &[HeldHead]) -> SeamResult<Vec<bool>> {
        let sizes: Vec<u64> = heads.iter().map(|head| head.size).collect();
        let roots = self.drive_store.roots(&sizes)?;
        let owned: Vec<bool> = heads
            .iter()
            .enumerate()
            .map(|(at, head)| roots.get(at).and_then(Option::as_ref) == Some(&head.root))
            .collect();
        if let Some((other, _)) = heads.iter().zip(&owned).find(|(_, owned)| !**owned) {
            self.other.borrow_mut().get_or_insert_with(|| other.clone());
        }
        Ok(owned)
    }

    /// The first head answered that is of another tree, or by an unlisted
    /// key.
    pub(crate) fn other(self) -> Option<HeldHead> {
        self.other.into_inner()
    }
}

/// The place of the act whose envelope's digest is `act` in the drive's
/// store, none where it has none yet, with the store and the drive that hold
/// it, none where the store holds it not.
pub(crate) fn placed(
    drive_store: &dyn DriveStore,
    act: &Digest,
) -> SeamResult<(Option<Place>, Option<(String, String)>)> {
    Ok(match drive_store.place(act) {
        Err(SeamError::Absent(_)) => (None, None),
        answer => match answer? {
            Placed::At(place) => {
                let held = (place.store.clone(), place.drive.clone());
                (Some(place), Some(held))
            }
            Placed::NoneYet { store, drive } => (None, Some((store, drive))),
        },
    })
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
    let (place, held) = placed(seams.drive_store.as_ref(), act)?;
    let trees = OwnTrees::of(seams.drive_store.as_ref());
    let standing = seams
        .keys
        .standing(
            &root.domain,
            &member.key,
            &member.principal,
            place.as_ref(),
            &|heads| trees.own(heads),
        )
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
        other_tree: trees.other(),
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
            self.other_words(),
        ))
    }

    /// The words of the head that is of another tree than the store's, or by
    /// an unlisted key, where one reached the act.
    fn other_words(&self) -> Option<String> {
        let head = self.other_tree.as_ref()?;
        let why = match &head.unlisted {
            Some(key) => {
                format!("is signed by the key {key}, which the cloud does not list for its heads")
            }
            None => "is of another tree than the store's own".into(),
        };
        Some(format!(
            "the ledger's head at the entry {}, over {} events, {why}, and holds nothing",
            head.entry, head.size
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
                self.other_words(),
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
/// held; and then the head that is of another tree than the store's, or by an
/// unlisted key.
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
        }?;
        match self.other_words() {
            Some(words) => write!(f, "; {words}"),
            None => Ok(()),
        }
    }
}
