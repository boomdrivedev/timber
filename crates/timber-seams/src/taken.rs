//! What a drive store took of a repository before its claims had the names,
//! and each address that the claims it holds name: what a check needs to
//! count a claim that names no repository, or an earlier address
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    Address, Claim, ClaimKind, Digest, Envelope, NamedRepository, Promotion, RepositoryName,
};

/// A record of a claim that a drive store holds: the root it is held under,
/// the claim's kind, the index of the version it publishes where it is a
/// publish, and its envelope, none for a publish with no link.
#[derive(Clone, Copy, Debug)]
pub struct Took<'a> {
    pub root: &'a RepositoryName,
    pub kind: ClaimKind,
    pub publishes: Option<&'a Digest>,
    pub envelope: Option<&'a Envelope>,
}

/// An address that a link or a move names, and the root it is held under.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldAddress {
    pub address: Address,
    pub root: RepositoryName,
}

/// What a drive store took of a repository before the names: each address
/// that a held link or move names; for each kind, each claim taken before the
/// first of that kind that names its repository or says that it has none; and
/// the index of each version whose publish, or a move to which, was taken so;
/// and each kind of which it holds a claim that has the names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taken {
    pub addresses: Vec<HeldAddress>,
    pub unnamed: BTreeMap<ClaimKind, BTreeSet<Digest>>,
    pub versions: BTreeSet<Digest>,
    pub named: BTreeSet<ClaimKind>,
}

impl Taken {
    /// What `records`, in the order the store recorded them, say. An envelope
    /// that holds no claim of its record's kind says nothing.
    pub fn of<'a>(records: impl IntoIterator<Item = Took<'a>>) -> Taken {
        let mut taken = Taken::default();
        for record in records {
            let Some(envelope) = record.envelope else {
                // A publish recorded before links names nothing.
                if !taken.named.contains(&record.kind) {
                    taken.versions.extend(record.publishes.cloned());
                }
                continue;
            };
            let Some(claim) = Claim::from_envelope(envelope).filter(|c| c.kind == record.kind)
            else {
                continue;
            };
            match claim.names() {
                NamedRepository::NotSaid if !taken.named.contains(&record.kind) => {
                    let moved = Promotion::of(&claim).map(|promotion| promotion.to.index);
                    taken.versions.extend(record.publishes.cloned().or(moved));
                    let unnamed = taken.unnamed.entry(record.kind).or_default();
                    unnamed.insert(envelope.digest());
                }
                NamedRepository::NotSaid => {}
                NamedRepository::NoAddress => {
                    taken.named.insert(record.kind);
                }
                NamedRepository::At(address) => {
                    if address.ends_in(record.root) {
                        taken.named.insert(record.kind);
                    }
                    taken.hold(record.kind, address, record.root);
                }
            }
        }
        taken
    }

    /// `address` held as one that a link or a move under `root` names.
    fn hold(&mut self, kind: ClaimKind, address: Address, root: &RepositoryName) {
        let held = HeldAddress {
            address,
            root: root.clone(),
        };
        if matches!(kind, ClaimKind::Link | ClaimKind::Promotion) && !self.addresses.contains(&held)
        {
            self.addresses.push(held);
        }
    }

    /// Whether `address` is one of the repository's own: a held link or move
    /// names it, and it ends in the root that holds that claim, so a claim
    /// of another project that reached the store makes none.
    pub fn earlier(&self, address: &Address) -> bool {
        self.addresses
            .iter()
            .any(|held| held.address == *address && address.ends_in(&held.root))
    }

    /// Whether the store took the claim of `kind` whose envelope's digest is
    /// `envelope` before the names.
    pub fn claim(&self, kind: ClaimKind, envelope: &Digest) -> bool {
        self.unnamed
            .get(&kind)
            .is_some_and(|taken| taken.contains(envelope))
    }

    /// Whether the store took the publish of the version at `index`, or a
    /// move to it, before the names.
    pub fn version(&self, index: &Digest) -> bool {
        self.versions.contains(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ChannelName, ComponentName, Link, Moved, Origin, Revision, Satisfied, Signature, SignerId,
        Version, IN_TOTO,
    };

    fn root(name: &str) -> RepositoryName {
        RepositoryName {
            owner: "acme".into(),
            name: name.into(),
        }
    }

    fn address(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    fn at(text: &str) -> Origin {
        Origin {
            address: Some(address(text)),
            branch: None,
        }
    }

    fn index(version: &str) -> Digest {
        Digest::of(version.as_bytes())
    }

    /// `claim`, named as `origin` says or not at all, in an envelope.
    fn sealed(claim: Claim, origin: Option<&Origin>) -> Envelope {
        let claim = match origin {
            Some(origin) => claim.naming(origin, Some(&ComponentName::new("web"))),
            None => claim,
        };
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

    fn link(version: &str, origin: Option<&Origin>) -> Envelope {
        let link = Link {
            index: index(version),
            revision: Revision::new("4f2a9c1"),
            verdicts: vec![],
        };
        sealed(link.claim(), origin)
    }

    fn promotion(version: &str, origin: Option<&Origin>) -> Envelope {
        let promotion = Promotion {
            channel: ChannelName::new("beta"),
            component: ComponentName::new("web"),
            to: Moved {
                version: Version::new(version),
                index: index(version),
            },
            from: None,
            predecessor: None,
            asked_by: None,
            asker: None,
            cause: None,
            executor: None,
            policy: Satisfied {
                revision: Revision::new("4f2a9c1"),
                claims: vec![],
            },
            at: 1,
        };
        sealed(promotion.claim(Revision::new("4f2a9c1")), origin)
    }

    fn other(kind: ClaimKind, n: u8, origin: Option<&Origin>) -> Envelope {
        let claim = Claim {
            subject: Digest::of(&[n]),
            kind,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: serde_json::json!({ "n": n }),
        };
        sealed(claim, origin)
    }

    fn took<'a>(root: &'a RepositoryName, kind: ClaimKind, envelope: &'a Envelope) -> Took<'a> {
        Took {
            root,
            kind,
            publishes: None,
            envelope: Some(envelope),
        }
    }

    #[test]
    fn names_taken_holds_each_publish_before_the_first_that_names_its_repository() {
        let (shop, named) = (root("shop"), at("https://github.com/acme/shop"));
        let links = [
            link("1.0.0", None),
            link("1.1.0", None),
            link("1.2.0", Some(&named)),
            link("1.3.0", None),
        ];
        let versions = ["1.0.0", "1.1.0", "1.2.0", "1.3.0"].map(index);
        let taken = Taken::of(links.iter().zip(&versions).map(|(link, version)| Took {
            publishes: Some(version),
            ..took(&shop, ClaimKind::Link, link)
        }));
        assert!(taken.earlier(&address("https://github.com/acme/shop")));
        assert_eq!(taken.versions, versions[..2].iter().cloned().collect());
        for (n, link) in links.iter().enumerate() {
            assert_eq!(taken.claim(ClaimKind::Link, &link.digest()), n < 2, "{n}");
        }
    }

    #[test]
    fn names_taken_holds_a_publish_with_no_link_as_one_of_before() {
        let (shop, named) = (root("shop"), at("https://github.com/acme/shop"));
        let (first, second, third) = (index("1.0.0"), index("1.1.0"), index("1.2.0"));
        let link = link("1.1.0", Some(&named));
        let bare = |version| Took {
            root: &shop,
            kind: ClaimKind::Link,
            publishes: Some(version),
            envelope: None,
        };
        let taken = Taken::of([
            bare(&first),
            Took {
                envelope: Some(&link),
                ..bare(&second)
            },
            bare(&third),
        ]);
        assert!(taken.version(&first));
        assert!(!taken.version(&second));
        assert!(!taken.version(&third));
    }

    #[test]
    fn names_taken_holds_each_kind_by_its_own_first() {
        let (shop, named) = (root("shop"), at("https://github.com/acme/shop"));
        let moves = [
            promotion("1.0.0", None),
            promotion("1.1.0", Some(&named)),
            promotion("1.2.0", None),
        ];
        let reports = [1, 2].map(|n| other(ClaimKind::Report, n, None));
        let signed = [3, 4].map(|n| other(ClaimKind::PolicyChange, n, None));
        let taken = Taken::of([
            took(&shop, ClaimKind::Promotion, &moves[0]),
            took(&shop, ClaimKind::Report, &reports[0]),
            took(&shop, ClaimKind::Promotion, &moves[1]),
            took(&shop, ClaimKind::Promotion, &moves[2]),
            took(&shop, ClaimKind::Report, &reports[1]),
            took(&shop, ClaimKind::PolicyChange, &signed[0]),
        ]);
        let holds = |kind, envelope: &Envelope| taken.claim(kind, &envelope.digest());
        assert!(holds(ClaimKind::Promotion, &moves[0]));
        assert!(!holds(ClaimKind::Promotion, &moves[1]));
        assert!(!holds(ClaimKind::Promotion, &moves[2]));
        assert!(reports.iter().all(|r| holds(ClaimKind::Report, r)));
        assert!(holds(ClaimKind::PolicyChange, &signed[0]));
        assert!(!holds(ClaimKind::PolicyChange, &signed[1]), "never taken");
        assert_eq!(taken.versions, [index("1.0.0")].into_iter().collect());
    }

    #[test]
    fn names_taken_ends_at_a_claim_that_says_there_is_none() {
        let shop = root("shop");
        let moves = [
            promotion("1.0.0", None),
            promotion("1.1.0", Some(&Origin::NONE)),
            promotion("1.2.0", None),
        ];
        let taken = Taken::of(moves.iter().map(|m| took(&shop, ClaimKind::Promotion, m)));
        assert_eq!(taken.addresses, []);
        assert_eq!(taken.versions, [index("1.0.0")].into_iter().collect());
        assert!(!taken.claim(ClaimKind::Promotion, &moves[2].digest()));
        assert_eq!(taken.named, [ClaimKind::Promotion].into_iter().collect());
    }

    #[test]
    fn names_taken_makes_no_earlier_address_of_one_that_ends_in_no_root_of_its_own() {
        let (shop, store) = (root("shop"), root("store"));
        let site = at("https://github.com/acme/site");
        let moves = [
            promotion("1.0.0", Some(&at("https://github.com/acme/shop"))),
            promotion("1.1.0", Some(&site)),
        ];
        let taken = Taken::of([
            took(&shop, ClaimKind::Promotion, &moves[0]),
            took(&store, ClaimKind::Promotion, &moves[1]),
        ]);
        assert_eq!(taken.addresses.len(), 2, "each named is answered");
        assert!(taken.earlier(&address("https://github.com/acme/shop")));
        assert!(!taken.earlier(&address("https://github.com/acme/site")));
        assert!(!taken.earlier(&address("https://gitlab.com/acme/shop")));
    }

    #[test]
    fn names_taken_goes_on_past_a_claim_of_another_repository() {
        let shop = root("shop");
        let site = at("https://github.com/acme/site");
        let moves = [promotion("1.0.0", Some(&site)), promotion("1.1.0", None)];
        let taken = Taken::of(moves.iter().map(|m| took(&shop, ClaimKind::Promotion, m)));
        assert!(taken.claim(ClaimKind::Promotion, &moves[1].digest()));
    }

    #[test]
    fn names_taken_reads_back_from_its_json() {
        let shop = root("shop");
        let moves = [
            promotion("1.0.0", None),
            promotion("1.1.0", Some(&at("https://github.com/acme/shop"))),
        ];
        crate::round_trip(Taken::of(
            moves.iter().map(|m| took(&shop, ClaimKind::Promotion, m)),
        ));
    }
}
