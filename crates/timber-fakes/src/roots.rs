//! The fake roots: the root the binding's store is bound for, none until
//! a test binds one, and per root the repository left a fake store and a
//! fake drive store the test binds, handed out as clones so the test's
//! handles see every asking.

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::domain::KeyLine;
use timber_seams::{Address, RepositoryName, RootLeft, Roots, Seam, SeamError, SeamResult, Source};

use crate::{Fake, FakeDriveStore, FakeStore, PROFILE};

/// The fake roots' operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootsOp {
    Bound,
    Left,
    Address,
    ResultsKey,
}

/// The address that the fakes' repository has until a test gives another:
/// what [`FakeRoots`] answers, and what a [`crate::FakeSigner`] names a
/// claim with that a test leaves unnamed.
pub const ADDRESS: &str = "https://github.com/acme/app";

/// [`ADDRESS`] as a repository's address.
pub fn address() -> Address {
    Address::parse(ADDRESS).expect("the fakes' address")
}

/// The root bound, the address, none for a repository with none, and each root left's store and drive store by the root
/// lowercased, as two roots differing only in case are one.
#[derive(Clone)]
pub struct RootsState {
    bound: Option<RepositoryName>,
    address: Option<Address>,
    results_key: Option<KeyLine>,
    left: BTreeMap<RepositoryName, (FakeStore, FakeDriveStore)>,
}

impl Default for RootsState {
    fn default() -> Self {
        RootsState {
            bound: None,
            address: Some(address()),
            results_key: None,
            left: BTreeMap::new(),
        }
    }
}

/// Roots in memory, answering as the host's bindings
/// (the-host-binds-its-seams-in-one-file).
pub type FakeRoots = Fake<RootsState, RootsOp>;

impl Default for FakeRoots {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeRoots {
    /// No root bound, no root left bound, and the repository at
    /// [`ADDRESS`].
    pub fn new() -> Self {
        Fake::with(Seam::Host, RootsState::default())
    }

    /// `root` answered as the root the store is bound for.
    pub fn bind(&self, root: &RepositoryName) {
        self.state().bound = Some(root.clone());
    }

    /// The repository is at `address` from now, or has none.
    pub fn set_address(&self, address: Option<Address>) {
        self.state().address = address;
    }

    /// This computer's own merge queue signs its results by the key of
    /// `listing` from now, or by none.
    pub fn signs_results_by(&self, listing: Option<&str>) {
        self.state().results_key = listing.map(KeyLine::new);
    }

    /// The address that the repository has now, asked as no operation.
    pub fn address_now(&self) -> Option<Address> {
        self.state().address.clone()
    }

    /// `from`, a root the repository left, bound with `store` and
    /// `drive_store`, whose clones the core is handed.
    pub fn leave(&self, from: &RepositoryName, store: &FakeStore, drive_store: &FakeDriveStore) {
        self.state()
            .left
            .insert(from.lowercased(), (store.clone(), drive_store.clone()));
    }

    /// The source a root left's store is named by, as a copy's answers
    /// name it.
    pub fn source_of(from: &RepositoryName) -> Source {
        Source::new(Seam::Store, format!("{PROFILE} {}", from.lowercased()))
    }
}

impl Roots for FakeRoots {
    fn bound(&self) -> SeamResult<Option<RepositoryName>> {
        self.ask(RootsOp::Bound, json!({}), "the root bound", |s, _| {
            Ok(s.bound.clone())
        })
    }

    fn address(&self) -> SeamResult<Option<Address>> {
        let what = "the repository's address";
        self.ask(RootsOp::Address, json!({}), what, |s, _| {
            Ok(s.address.clone())
        })
    }

    fn results_key(&self) -> SeamResult<Option<KeyLine>> {
        let what = "the key of the computer's own results";
        self.ask(RootsOp::ResultsKey, json!({}), what, |s, _| {
            Ok(s.results_key.clone())
        })
    }

    fn left(&self, from: &RepositoryName, to: &RepositoryName) -> SeamResult<RootLeft> {
        let mut found = None;
        self.ask(
            RootsOp::Left,
            json!({ "from": from, "to": to }),
            format!("root left {from}"),
            |s, source| match s.left.get(&from.lowercased()) {
                Some(pair) => {
                    found = Some(pair.clone());
                    Ok(from.clone())
                }
                None => Err(SeamError::absent(source, format!("root left {from}"))),
            },
        )?;
        let (store, drive_store) = found.expect("a root left answered is one bound");
        Ok(RootLeft {
            store: Box::new(store),
            drive_store: Box::new(drive_store),
            source: FakeRoots::source_of(from),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_address_that_a_test_gives_and_else_the_fakes_own() {
        let roots = FakeRoots::new();
        assert_eq!(roots.address(), Ok(Some(address())));
        let shop = Address::parse("https://github.com/acme/shop");
        roots.set_address(shop.clone());
        assert_eq!(roots.address(), Ok(shop));
        roots.set_address(None);
        assert_eq!(roots.address(), Ok(None));
    }
}
