//! The keys of the host's ledgers: one interface beside the eight,
//! holding `unheld`, `holder` and `standing` and no other operation, by which the
//! core learns who holds a key and how a person's act stands in a pinned
//! trust domain, whichever ledger of the host holds that domain, its own
//! or its copy of an account's
//! (each-account-has-one-ledger-of-its-keys-and-its-stores-heads,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//! It reads and never writes, and it names no event of any ledger.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::{KeyLine, Root};
use crate::{Digest, SeamResult};

/// Where a store holds an act: the store by its name, its drive, the host
/// that answered, and the number of the act's event in the store's log, as
/// the store's object ordered it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Place {
    pub store: String,
    pub drive: String,
    pub host: String,
    pub number: u64,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "event {} of the store {} of the drive {}",
            self.number, self.store, self.drive
        )
    }
}

/// What a principal of a ledger is: a person, who is a local domain's owner
/// or an account's member, or a machine or a host, which signs with no
/// person at hand. Only a person's key makes a person's act.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrincipalKind {
    Owner,
    Member,
    Machine,
    Host,
}

impl PrincipalKind {
    /// Whether the principal is a person: an owner or a member.
    pub fn is_person(self) -> bool {
        match self {
            PrincipalKind::Owner | PrincipalKind::Member => true,
            PrincipalKind::Machine | PrincipalKind::Host => false,
        }
    }
}

impl fmt::Display for PrincipalKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PrincipalKind::Owner => "owner",
            PrincipalKind::Member => "member",
            PrincipalKind::Machine => "machine",
            PrincipalKind::Host => "host",
        })
    }
}

/// Who holds a key in a domain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Holder {
    /// The key was registered for the principal whose id is `principal`
    /// and whose kind is `kind`, at the ledger's entry `registered`, and revoked at `revoked`, none
    /// where the ledger as read holds no revocation of it.
    Held {
        principal: Digest,
        kind: PrincipalKind,
        registered: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        revoked: Option<u64>,
    },
    /// No entry of the domain's ledger registered the key.
    Never,
}

/// How a person's act stands in a domain's ledger, whose order alone
/// decides it, never a time
/// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// The first head that holds the act is the ledger's entry `entry`,
    /// after the key's registration and before any revocation of it.
    ForGood { entry: u64 },
    /// No head in the ledger holds the act, and its key stands: it counts
    /// on its host alone until one does.
    Waits,
    /// The key was revoked at `entry`, before any head that holds the act.
    Revoked { entry: u64 },
    /// The ledger held no registration of the key for its signer there.
    NeverHeld,
}

impl Standing {
    /// Whether the act counts on its host: for good, or while it waits.
    pub fn counts(self) -> bool {
        matches!(self, Standing::ForGood { .. } | Standing::Waits)
    }
}

/// A store's head that a ledger holds and counts, as one that may hold an
/// act: the ledger's entry that holds it, and its tree's size and root. A
/// head by a key that the cloud does not list for its heads holds no act: it
/// is given to be named, by the key's fingerprint, and with an empty root,
/// which no store's tree has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldHead {
    pub entry: u64,
    pub size: u64,
    pub root: Root,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlisted: Option<String>,
}

/// Whether each head given is a head of the store's own tree: the store,
/// as it lies now, has that root at that size. The core answers it of the
/// drive's store, and a ledger asks it of each head whose size reaches an
/// act before that head holds the act
/// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
pub type OwnTree<'a> = dyn Fn(&[HeldHead]) -> SeamResult<Vec<bool>> + 'a;

/// The first of `heads`, in the ledger's order, that is of the store's own
/// tree, as `own` answers: the first alone is asked, and the rest only
/// where it is of another. One by an unlisted key is asked, so that its
/// asker can name it, and is never the store's.
pub fn first_own(heads: &[HeldHead], own: &OwnTree) -> SeamResult<Option<HeldHead>> {
    let Some((first, rest)) = heads.split_first() else {
        return Ok(None);
    };
    if own(std::slice::from_ref(first))? == [true] && first.unlisted.is_none() {
        return Ok(Some(first.clone()));
    }
    if rest.is_empty() {
        return Ok(None);
    }
    let owned = own(rest)?;
    Ok(rest
        .iter()
        .zip(owned)
        .find_map(|(head, owned)| (owned && head.unlisted.is_none()).then(|| head.clone())))
}

/// The keys of the ledgers that the host holds.
pub trait LedgerKeys {
    /// Why this host holds no ledger of the domain whose digest is
    /// `domain`, none where it holds one. A ledger that the host may hold and
    /// that cannot be read, one that another process holds among them, is
    /// unreadable, and never answered as one that it does not hold.
    fn unheld(&self, domain: &Digest) -> SeamResult<Option<String>>;

    /// Who holds `key` in the domain whose digest is `domain`: the
    /// principal and its kind, the entry that registered it and the entry that revoked
    /// it, or never held, which is no absence. A domain that the host
    /// holds no ledger of is unreadable naming it, and never answered as
    /// one that holds no key.
    fn holder(&self, domain: &Digest, key: &KeyLine) -> SeamResult<Holder>;

    /// How an act that `key` signed as `principal` stands in the domain
    /// whose digest is `domain`: `place` where its store holds it, none
    /// where its store's object has not taken it or no store of the host
    /// holds it. With no place it is answered by the last head alone,
    /// waiting where the key stands. A head whose size reaches the act
    /// holds it only where `own` answers that it is of the store's own
    /// tree; any other holds nothing, and the next is asked. A domain that
    /// the host holds no ledger of is unreadable naming it.
    fn standing(
        &self,
        domain: &Digest,
        key: &KeyLine,
        principal: &Digest,
        place: Option<&Place>,
        own: &OwnTree,
    ) -> SeamResult<Standing>;
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::{arbitrary, round_trip};

    proptest! {
        /// Each value that crosses the keys' seam, an act's place, a
        /// key's holder and an act's standing, reads back from its JSON as
        /// written.
        #[test]
        fn each_value_of_the_keys_reads_back_as_written(
            place in arbitrary::place(),
            placed in arbitrary::placed(),
            holder in arbitrary::holder(),
            standing in arbitrary::standing(),
        ) {
            round_trip(place);
            round_trip(placed);
            round_trip(holder);
            round_trip(standing);
        }
    }

    /// A head of another tree is passed over for the first of the store's
    /// own, and the rest are asked only where the first is not.
    #[test]
    fn the_first_head_of_the_stores_own_tree_is_answered() {
        let head = |entry, root: &str| HeldHead {
            entry,
            size: 5,
            root: Root::new(root),
            unlisted: None,
        };
        let heads = [head(4, "another"), head(7, "own"), head(9, "own")];
        let asked = std::cell::RefCell::new(Vec::new());
        let own = |heads: &[HeldHead]| {
            asked.borrow_mut().push(heads.len());
            Ok(heads.iter().map(|h| h.root.as_str() == "own").collect())
        };
        assert_eq!(first_own(&heads, &own), Ok(Some(heads[1].clone())));
        assert_eq!(asked.take(), [1, 2]);
        assert_eq!(first_own(&heads[1..], &own), Ok(Some(heads[1].clone())));
        assert_eq!(asked.take(), [1]);
        assert_eq!(first_own(&heads[..1], &own), Ok(None));
        assert_eq!(first_own(&[], &own), Ok(None));
        let unlisted = HeldHead {
            unlisted: Some("1a2b3c4d".into()),
            ..head(3, "own")
        };
        assert_eq!(first_own(std::slice::from_ref(&unlisted), &own), Ok(None));
        assert_eq!(
            first_own(&[heads[0].clone(), unlisted, heads[2].clone()], &own),
            Ok(Some(heads[2].clone()))
        );
    }

    /// Each of the four answers names itself and its entry where it names
    /// one, and only the first two count on the act's host
    /// (seam-contracts: standing answers how an act stands).
    #[test]
    fn each_of_the_four_answers_is_told_apart() {
        for (standing, written, counts) in [
            (
                Standing::ForGood { entry: 30 },
                json!({ "for_good": { "entry": 30 } }),
                true,
            ),
            (Standing::Waits, json!("waits"), true),
            (
                Standing::Revoked { entry: 28 },
                json!({ "revoked": { "entry": 28 } }),
                false,
            ),
            (Standing::NeverHeld, json!("never_held"), false),
        ] {
            assert_eq!(serde_json::to_value(standing).unwrap(), written);
            assert_eq!(standing.counts(), counts, "{standing:?}");
            round_trip(standing);
        }
    }

    /// A key revoked names its principal and both entries, one that stands
    /// writes no revocation, and one never held is an answer of its own
    /// (seam-contracts: holder answers who holds a key).
    #[test]
    fn a_holder_names_its_principal_and_its_entries() {
        let principal = Digest::of(b"chuck's first key event");
        let revoked = Holder::Held {
            principal: principal.clone(),
            kind: PrincipalKind::Member,
            registered: 12,
            revoked: Some(35),
        };
        assert_eq!(
            serde_json::to_value(&revoked).unwrap(),
            json!({ "held": { "principal": principal, "kind": "member", "registered": 12, "revoked": 35 } })
        );
        let stands = Holder::Held {
            principal: principal.clone(),
            kind: PrincipalKind::Member,
            registered: 12,
            revoked: None,
        };
        assert_eq!(
            serde_json::to_value(&stands).unwrap(),
            json!({ "held": { "principal": principal, "kind": "member", "registered": 12 } })
        );
        assert_eq!(serde_json::to_value(Holder::Never).unwrap(), json!("never"));
        for holder in [revoked, stands, Holder::Never] {
            round_trip(holder);
        }
    }
}
