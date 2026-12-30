//! Binding the contracts: the one binding the core is handed, and
//! reaches every seam through (the-host-binds-its-seams-in-one-file,
//! each-seam-is-reached-through-one-interface), with the roots its
//! store is bound for.

use std::collections::BTreeMap;

use crate::{
    Adapters, Build, Credentials, DriveStore, Ecosystem, KeptAddresses, Landing, Policy,
    Projection, RepositoryName, Seam, SeamError, SeamResult, Signer, Source, Store, Stores, Target,
    TargetProfile, Tools,
};

/// Exactly one store written, one build asked, one landing read, one
/// policy and one drive store appended to; the host's copy of its trust
/// domain's ledger, reached through that ledger's interface alone; the
/// signers bound for the host; any
/// number of projections, by ecosystem, and targets, by the adapter each
/// is bound as, which an installation's target names
/// (the-host-binds-its-seams-in-one-file); and one maker of targets from
/// the repository's definitions
/// (timber-meets-each-system-through-an-adapter), one reader of an
/// installation's credentials, and one way to tell a tool of a deploy. How the host's bindings file fills it is a
/// profile's.
pub struct Seams {
    pub store: Box<dyn Store>,
    pub build: Box<dyn Build>,
    pub landing: Box<dyn Landing>,
    pub policy: Box<dyn Policy>,
    pub drive_store: Box<dyn DriveStore>,
    /// The host's copy of its trust domain's ledger, which the core reads
    /// only to count a report of an installation that a roster gives a
    /// machine (a-policy-signer-names-every-machine-of-its-domain-for-reports).
    pub domain: Box<dyn crate::domain::Ledger>,
    /// The keys of every ledger the host holds, its own and its copy of
    /// each attached account's, by which the core learns how a person's act
    /// stands
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
    pub keys: Box<dyn crate::keys::LedgerKeys>,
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
    /// The binding's one reader of an installation's credentials, which
    /// the core asks once for an apply, before the target's tool starts
    /// (timber-gets-each-credential-through-secretspec).
    pub credentials: Box<dyn Credentials>,
    /// The root the one store written is bound for, and the store and
    /// drive store of a root the repository left, which are that store's and
    /// that drive store's over another repository of it
    /// (the-host-binds-its-seams-in-one-file).
    pub roots: Box<dyn Roots>,
    /// The opener of the store each version's record names, which every
    /// reader of a version reads it in
    /// (a-published-version-stays-where-it-was-published).
    pub stores: Box<dyn Stores>,
    /// The addresses that the setup kept where this binding runs, which an
    /// apply holds the policy's to
    /// (a-repository-names-once-where-its-deploys-keys-are).
    pub kept: Box<dyn KeptAddresses>,
    /// The binding's one way to tell a tool that the repository turned on
    /// of a deploy.
    pub tools: Box<dyn Tools>,
    /// The CI service that the binding knows, and what the core's refusals
    /// say of it, since the core names none
    /// (the-core-names-no-outside-system).
    pub ci: CiWords,
}

/// A CI service, and what the core's refusals say of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CiWords {
    /// The service, as the policy's `runs` names it.
    pub service: &'static str,
    /// The machine on which a person runs the setup of an installation that
    /// the service runs, after "run timber init on".
    pub setup_on: &'static str,
    /// That the service keeps no address for an installation.
    pub keeps_none: &'static str,
    /// What two installations of one joined name would share on the service,
    /// after "one place for their keys and".
    pub shares: &'static str,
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
/// the repository left, the store and drive store bound there.
pub trait Roots {
    /// The repository the store is bound for, whose root holds its
    /// spaces; none where the store places no name by repository.
    fn bound(&self) -> SeamResult<Option<RepositoryName>>;
    /// The store and the drive store bound for `from`, a root the repository
    /// left for `to`, reading past the mark naming `to`: the bound one for
    /// the root left last, and for an older one the root after it.
    fn left(&self, from: &RepositoryName, to: &RepositoryName) -> SeamResult<RootLeft>;
    /// The address of the repository of the binding's checkout, as its
    /// landing's remote is written, or none where it has none. A binding that
    /// is not taught it is unreadable, and never one with no address
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    fn address(&self) -> SeamResult<Option<crate::Address>> {
        Err(SeamError::unreadable(
            &Source::new(Seam::Host, "untaught"),
            "the repository's address",
            Some("this binding does not answer it".into()),
        ))
    }
    /// The public half of the key by which this computer's own merge queue
    /// signs its results, the one key that a result with no address counts by
    /// in a repository with none; none where it signs by none, and on a
    /// binding that is not taught it, so no such result counts
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    fn results_key(&self) -> SeamResult<Option<crate::domain::KeyLine>> {
        Ok(None)
    }
}

/// A root the repository left, bound: its store, which reads past the mark
/// naming the root it was left for, the drive store over it, and the store's source as a
/// copy's answers name it, as `copy::End` takes it. It is no build's
/// `Left`, which names what a checkout's run left
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
pub struct RootLeft {
    pub store: Box<dyn Store>,
    pub drive_store: Box<dyn DriveStore>,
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

    fn left(&self, from: &RepositoryName, _: &RepositoryName) -> SeamResult<RootLeft> {
        Err(SeamError::absent(
            &Source::new(Seam::Host, "no roots"),
            format!("root left {from}"),
        ))
    }
}
