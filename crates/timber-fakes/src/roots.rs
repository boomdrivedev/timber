//! The fake roots: the root the binding's store is bound for, none until
//! a test binds one, and per root the repository left a fake store and a
//! fake drive store the test binds, handed out as clones so the test's
//! handles see every asking.

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{RepositoryName, RootLeft, Roots, Seam, SeamError, SeamResult, Source};

use crate::{Fake, FakeDriveStore, FakeStore, PROFILE};

/// The fake roots' operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootsOp {
    Bound,
    Left,
}

/// The root bound, and each root left's store and drive store by the root
/// lowercased, as two roots differing only in case are one.
#[derive(Clone, Default)]
pub struct RootsState {
    bound: Option<RepositoryName>,
    left: BTreeMap<RepositoryName, (FakeStore, FakeDriveStore)>,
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
    /// No root bound and no root left bound.
    pub fn new() -> Self {
        Fake::with(Seam::Host, RootsState::default())
    }

    /// `root` answered as the root the store is bound for.
    pub fn bind(&self, root: &RepositoryName) {
        self.state().bound = Some(root.clone());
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
