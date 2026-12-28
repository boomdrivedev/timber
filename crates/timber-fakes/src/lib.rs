//! In-memory fakes of the eight seams and of the trust domain's ledger,
//! one per trait of `timber_seams`,
//! each implementing that trait and no other
//! (each-seam-is-reached-through-one-interface), so the core and the
//! conformance suite run with no registry, build, landing, key or target
//! on the host (every-profile-passes-the-one-conformance-suite).
//!
//! | seam | fake | holds |
//! |---|---|---|
//! | the store | [`FakeStore`] | bytes and manifests by digest, attestations, names |
//! | the opener of a record's store | [`FakeStores`] | the binding's own store, and each other a test adds, by name |
//! | an opener of one store | [`OneStore`] | any store, opened whatever a record names |
//! | the build | [`FakeBuild`] | what each revision left of each output, what each checkout's run left |
//! | the landing | [`FakeLanding`] | revisions landed per branch, verdicts per revision |
//! | the signer | [`FakeSigner`] | the identity at hand, the identities expired |
//! | the policy | [`FakePolicy`] | what each audience requires, per revision, the channels that follow each publish, the installations each bound channel comes after, the installations each revision declares, and the trust domains it pins |
//! | a projection | [`FakeProjection`] | its ecosystem, the name each output takes, whether it packs cache entries, the build identities it holds no archive for, each checkout's pins, each render of artifacts |
//! | a target | [`FakeTarget`] | per installation, what it runs or why it cannot be read; whether it holds a marker, and the settings keys it reads |
//! | the maker of targets from definitions | [`FakeAdapters`] | per adapter's name, the fake target it makes or the words it refuses with, and each name and definition handed |
//! | the drive store | [`FakeDriveStore`] | per channel and its component, a chain of promotion claims |
//! | the trust domain's ledger | [`FakeDomainLedger`] | the domain's key events, in order, each with its number and a leaf of its own form |
//!
//! Beside the ledger, [`FakeKeys`] answers who holds a key and how an act
//! stands in each domain a test sets.
//!
//! Beside them, [`SoftKeys`] gives keys made in software from a seed that
//! sign as a security key signs, through weir-sign's signer of a person's
//! act (every-tool-takes-a-passkey-and-both-security-key-types).
//!
//! Beside them, [`FakeCredentials`] is the binding's reader of an
//! installation's credentials, giving the values a test sets;
//! [`FakeRoots`] answers the binding's roots: the root a test binds, none
//! by default, and a store and a drive store per root left;
//! [`FakeKept`] the addresses kept where the binding runs, the one a test
//! sets for an installation; and [`FakeTools`] records what each tool that
//! is turned on is told of a deploy.
//!
//! Each fake is a [`Fake`] over its state and the one [`Script`] every
//! fake shares: every clone is a view of the same state, so a test keeps
//! one handle and binds another; a test sets what the fake holds with its
//! scripting methods, makes any operation refused or unreadable with
//! [`Fake::fault`], and reads every operation asked, in order, with
//! [`Fake::calls`]. [`Fakes`] keeps a handle on each and binds clones of
//! them as one [`Seams`] (the-host-binds-its-seams-in-one-file).
//!
//! [`form`] writes a claim in the form that stays, which timber reads and
//! does not sign yet, and every fake signer signs in it within
//! [`form::signed_in`].
//!
//! A fake that stamps a moment reads a clock of its own, [`NOW`] until a
//! test sets another, and never the host's
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).
//!
//! The fakes are none of the profiles a host binds: they bind no host,
//! and count as no seam's second profile
//! (a-seam-with-one-profile-says-why-one-is-enough).

use std::collections::BTreeMap;

use timber_seams::{CiWords, Ecosystem, Member, Root, Seams, SignerId, TargetProfile};

pub mod build;
pub mod credentials;
pub mod domain;
pub mod drive_store;
pub mod form;
pub mod kept;
pub mod keys;
pub mod landing;
pub mod merge;
pub mod policy;
pub mod projection;
pub mod roots;
pub mod script;
pub mod shared;
pub mod signer;
pub mod store;
pub mod target;
pub mod tools;
pub mod wrong;

pub use build::*;
pub use credentials::*;
pub use domain::*;
pub use drive_store::*;
pub use form::Form;
pub use kept::*;
pub use keys::*;
pub use landing::*;
pub use merge::*;
pub use policy::*;
pub use projection::*;
pub use roots::*;
pub use script::*;
pub use shared::*;
pub use signer::*;
pub use store::*;
pub use target::*;
pub use tools::*;

/// The moment, in seconds since the Unix epoch, that every fake's clock
/// reads until a test sets another.
pub const NOW: u64 = 1_800_000_000;

/// The words of a CI service that does not exist and no profile knows, so a
/// test tells the words that the core was given from words of its own.
pub const CI_WORDS: CiWords = CiWords {
    service: "builds",
    setup_on: "a machine that is signed in to Builds",
    keeps_none: "Builds keeps none for it",
    shares: "one on Builds",
};

/// A fake of every seam with a handle kept on each, ready to bind
/// (the-host-binds-its-seams-in-one-file).
pub struct Fakes {
    pub store: FakeStore,
    pub build: FakeBuild,
    pub landing: FakeLanding,
    pub signer: FakeSigner,
    pub policy: FakePolicy,
    pub drive_store: FakeDriveStore,
    pub domain: FakeDomainLedger,
    pub keys: FakeKeys,
    pub projections: BTreeMap<Ecosystem, FakeProjection>,
    pub targets: BTreeMap<TargetProfile, FakeTarget>,
    pub adapters: FakeAdapters,
    pub credentials: FakeCredentials,
    pub roots: FakeRoots,
    pub stores: FakeStores,
    pub kept: FakeKept,
    pub tools: FakeTools,
}

impl Default for Fakes {
    fn default() -> Self {
        Self::new()
    }
}

impl Fakes {
    /// One fake of each seam holding nothing, with no projection, no
    /// target and no root bound, and a maker that makes no adapter.
    pub fn new() -> Self {
        let store = FakeStore::new();
        let drive_store = FakeDriveStore::new();
        Fakes {
            stores: FakeStores::new(store.clone()),
            store,
            build: FakeBuild::new(),
            landing: FakeLanding::new(),
            signer: FakeSigner::new(),
            policy: FakePolicy::new(),
            keys: FakeKeys::new(&drive_store),
            drive_store,
            domain: FakeDomainLedger::new(),
            projections: BTreeMap::new(),
            targets: BTreeMap::new(),
            adapters: FakeAdapters::new(),
            credentials: FakeCredentials::new(),
            roots: FakeRoots::new(),
            kept: FakeKept::new(),
            tools: FakeTools::new(),
        }
    }

    /// `identity` is `member` listed under `root` from now, as the fake
    /// signer tells it ([`FakeSigner::member`]), and the ledger of the
    /// domain that `root` pins holds their key, registered at its entry 1.
    pub fn member(&self, identity: &SignerId, member: &Member, root: &Root) {
        self.signer.member(identity, member, root);
        self.keys.holds(&root.domain, member, 1);
    }

    /// The projection bound for `ecosystem`, bound now if none is.
    pub fn projection(&mut self, ecosystem: &Ecosystem) -> FakeProjection {
        self.projections
            .entry(ecosystem.clone())
            .or_insert_with(|| FakeProjection::new(ecosystem.clone()))
            .clone()
    }

    /// The target bound for `profile`, bound now if none is.
    pub fn target(&mut self, profile: &TargetProfile) -> FakeTarget {
        self.targets.entry(profile.clone()).or_default().clone()
    }

    /// Clones of every fake as the one binding the core is handed: what
    /// the core asks through it, the handles kept here see.
    pub fn seams(&self) -> Seams {
        Seams {
            store: Box::new(self.store.clone()),
            build: Box::new(self.build.clone()),
            landing: Box::new(self.landing.clone()),
            policy: Box::new(self.policy.clone()),
            drive_store: Box::new(self.drive_store.clone()),
            domain: Box::new(self.domain.clone()),
            keys: Box::new(self.keys.clone()),
            heads: timber_seams::domain::Heads::none(),
            signers: vec![Box::new(self.signer.clone())],
            projections: self
                .projections
                .iter()
                .map(|(e, p)| (e.clone(), Box::new(p.clone()) as _))
                .collect(),
            targets: self
                .targets
                .iter()
                .map(|(p, t)| (p.clone(), Box::new(t.clone()) as _))
                .collect(),
            adapters: Box::new(self.adapters.clone()),
            credentials: Box::new(self.credentials.clone()),
            roots: Box::new(self.roots.clone()),
            stores: Box::new(self.stores.clone()),
            kept: Box::new(self.kept.clone()),
            tools: Box::new(self.tools.clone()),
            ci: CI_WORDS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Requirement: The fakes give the words of a CI service that does not
    // exist

    #[test]
    fn the_ci_words_are_of_no_real_service() {
        let words = Fakes::new().seams().ci;
        assert_eq!(words, CI_WORDS);
        assert_eq!(words.service, "builds");
        for said in [words.setup_on, words.keeps_none, words.shares] {
            assert!(said.contains("Builds"), "{said} does not name Builds");
            assert!(!said.contains("GitHub"), "{said} names GitHub");
        }
    }
}
