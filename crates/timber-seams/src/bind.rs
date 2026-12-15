//! Binding the contracts: the one binding the core is handed, and
//! reaches every seam through (the-host-binds-its-seams-in-one-file,
//! each-seam-is-reached-through-one-interface), with the roots its
//! store is bound for.

use std::collections::BTreeMap;

use crate::{
    Adapters, Build, Ecosystem, Landing, Ledger, Policy, Projection, RepositoryName, Seam,
    SeamError, SeamResult, Signer, Source, Store, Target, TargetProfile,
};

/// Exactly one store written, one build asked, one landing read, one
/// policy and one ledger appended to; the host's copy of its trust
/// domain's ledger, reached through that ledger's interface alone; the
/// signers bound for the host; any
/// number of projections, by ecosystem, and targets, by the adapter each
/// is bound as, which an installation's target names
/// (the-host-binds-its-seams-in-one-file); and one maker of targets from
/// the repository's definitions
/// (timber-meets-each-system-through-an-adapter). How the host's bindings
/// file fills it is a profile's.
pub struct Seams {
    pub store: Box<dyn Store>,
    pub build: Box<dyn Build>,
    pub landing: Box<dyn Landing>,
    pub policy: Box<dyn Policy>,
    pub ledger: Box<dyn Ledger>,
    /// The host's copy of its trust domain's ledger, which the core reads
    /// only to count a report of an installation that a roster gives a
    /// machine (a-policy-signer-names-every-machine-of-its-domain-for-reports).
    pub domain: Box<dyn crate::domain::Ledger>,
    /// The heads of the drive store the act's writes leave in the trust
    /// domain's ledger: the identity they are signed as, the clock that
    /// stamps them, and the words of each left out, which the act's answer
    /// carries (each-store-writes-its-signed-head-into-the-ledger).
    pub heads: crate::domain::Heads,
    pub signers: Vec<Box<dyn Signer>>,
    pub projections: BTreeMap<Ecosystem, Box<dyn Projection>>,
    pub targets: BTreeMap<TargetProfile, Box<dyn Target>>,
    /// The binding's one maker of targets from the repository's
    /// definitions, which the core asks where an installation's target
    /// carries one (timber-meets-each-system-through-an-adapter).
    pub adapters: Box<dyn Adapters>,
    /// The root the one store written is bound for, and the store and
    /// ledger of a root the repository left, which are that store's and
    /// that ledger's over another repository of it
    /// (the-host-binds-its-seams-in-one-file).
    pub roots: Box<dyn Roots>,
}

impl Seams {
    /// The projection bound for `ecosystem`, or `None` when none is.
    pub fn projection(&self, ecosystem: &Ecosystem) -> Option<&dyn Projection> {
        self.projections.get(ecosystem).map(|p| p.as_ref())
    }

    /// The target bound for `profile`, or `None` when none is.
    pub fn target(&self, profile: &TargetProfile) -> Option<&dyn Target> {
        self.targets.get(profile).map(|t| t.as_ref())
    }
}

/// The roots of the binding's one store: the repository it is bound for,
/// whose root holds the repository's own spaces, and, asked for a root
/// the repository left, the store and ledger bound there.
pub trait Roots {
    /// The repository the store is bound for, whose root holds its
    /// spaces; none where the store places no name by repository.
    fn bound(&self) -> SeamResult<Option<RepositoryName>>;
    /// The store and the ledger bound for `from`, a root the repository
    /// left for the bound one, reading past the mark naming the bound
    /// one.
    fn left(&self, from: &RepositoryName) -> SeamResult<RootLeft>;
}

/// A root the repository left, bound: its store, which reads past the mark
/// naming the root bound, the ledger over it, and the store's source as a
/// copy's answers name it, as `copy::End` takes it. It is no build's
/// `Left`, which names what a checkout's run left
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
pub struct RootLeft {
    pub store: Box<dyn Store>,
    pub ledger: Box<dyn Ledger>,
    pub source: Source,
}

/// The roots of a binding whose store places no name by repository, as a
/// layout does, and of every binding in a test that moves no repository:
/// no root bound, and every root left absent naming the root asked.
pub struct NoRoots;

impl Roots for NoRoots {
    fn bound(&self) -> SeamResult<Option<RepositoryName>> {
        Ok(None)
    }

    fn left(&self, from: &RepositoryName) -> SeamResult<RootLeft> {
        Err(SeamError::absent(
            &Source::new(Seam::Host, "no roots"),
            format!("root left {from}"),
        ))
    }
}
