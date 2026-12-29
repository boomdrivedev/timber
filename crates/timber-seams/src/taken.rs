//! Each address that the links and moves a drive store holds of a repository
//! name: what a check needs to count a claim of an earlier address
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).

use serde::{Deserialize, Serialize};

use crate::{Address, Claim, ClaimKind, Envelope, NamedRepository, RepositoryName};

/// A record of a claim that a drive store holds: the root it is held under,
/// the claim's kind and its envelope.
#[derive(Clone, Copy, Debug)]
pub struct Took<'a> {
    pub root: &'a RepositoryName,
    pub kind: ClaimKind,
    pub envelope: &'a Envelope,
}

/// An address that a link or a move names, and the root it is held under.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldAddress {
    pub address: Address,
    pub root: RepositoryName,
}

/// Each address that a link or a move that a drive store holds of a
/// repository names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taken {
    pub addresses: Vec<HeldAddress>,
}

impl Taken {
    /// What `records`, in the order the store recorded them, say. An envelope
    /// that holds no claim of its record's kind says nothing.
    pub fn of<'a>(records: impl IntoIterator<Item = Took<'a>>) -> Taken {
        let mut addresses = Vec::new();
        for record in records {
            if !matches!(record.kind, ClaimKind::Link | ClaimKind::Promotion) {
                continue;
            }
            let claim = Claim::from_envelope(record.envelope).filter(|c| c.kind == record.kind);
            if let Some(NamedRepository::At(address)) = claim.map(|claim| claim.names()) {
                let held = HeldAddress {
                    address,
                    root: record.root.clone(),
                };
                if !addresses.contains(&held) {
                    addresses.push(held);
                }
            }
        }
        Taken { addresses }
    }

    /// Whether `address` is one of the repository's own: a held link or move
    /// names it, and it ends in the root that holds that claim, so a claim
    /// of another project that reached the store makes none.
    pub fn earlier(&self, address: &Address) -> bool {
        self.addresses
            .iter()
            .any(|held| held.address == *address && address.ends_in(&held.root))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ComponentName, Digest, Link, Origin, Revision, Signature, SignerId, IN_TOTO};

    fn root(name: &str) -> RepositoryName {
        RepositoryName {
            owner: "acme".into(),
            name: name.into(),
        }
    }

    fn address(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    /// A publish's link of a version, its repository at `named`, or with no
    /// address.
    fn link(version: &str, named: Option<&str>) -> Envelope {
        let origin = Origin {
            address: named.map(address),
            branch: None,
        };
        let link = Link {
            index: Digest::of(version.as_bytes()),
            revision: Revision::new("4f2a9c1"),
            verdicts: vec![],
        };
        let claim = link
            .claim()
            .naming(&origin, Some(&ComponentName::new("web")));
        Envelope::signed(
            IN_TOTO,
            claim.payload(),
            Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        )
    }

    fn took<'a>(root: &'a RepositoryName, envelope: &'a Envelope) -> Took<'a> {
        Took {
            root,
            kind: ClaimKind::Link,
            envelope,
        }
    }

    /// Each address is answered once, and one that ends in no root of its own
    /// is no earlier address.
    #[test]
    fn an_address_that_ends_in_no_root_of_its_own_is_no_earlier_one() {
        let (shop, store) = (root("shop"), root("store"));
        let links = [
            link("1.0.0", Some("https://github.com/acme/shop")),
            link("1.1.0", Some("https://github.com/acme/shop")),
            link("1.2.0", Some("https://github.com/acme/site")),
            link("1.3.0", None),
        ];
        let taken = Taken::of([
            took(&shop, &links[0]),
            took(&shop, &links[1]),
            took(&store, &links[2]),
            took(&shop, &links[3]),
        ]);
        assert_eq!(taken.addresses.len(), 2, "each named is answered");
        assert!(taken.earlier(&address("https://github.com/acme/shop")));
        assert!(!taken.earlier(&address("https://github.com/acme/site")));
        assert!(!taken.earlier(&address("https://gitlab.com/acme/shop")));
        crate::round_trip(taken);
    }
}
