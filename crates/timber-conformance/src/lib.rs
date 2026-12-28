//! The one conformance suite that holds every profile to the statement's
//! clauses on what must hold of timber and on the contracts across its
//! seams (every-profile-passes-the-one-conformance-suite): a profile that
//! fails it is not one. Every scenario cites the clauses it exercises by
//! number, as data the coverage check reads, and asserts what each clause
//! it cites requires of the case it sets up.
//!
//! # The groups
//!
//! Scenarios sit in groups, each a module whose `scenarios()` lists them in
//! order and whose `GROUP` names it:
//!
//! | group | module | runs over |
//! |---|---|---|
//! | the store | [`seams::store`] | a [`StoreRig`](seams::store::StoreRig) |
//! | the build | [`seams::build`] | a [`BuildRig`](seams::build::BuildRig) |
//! | the landing | [`seams::landing`] | a [`LandingRig`](seams::landing::LandingRig) |
//! | the signer | [`seams::signer`] | a [`SignerRig`](seams::signer::SignerRig) |
//! | the policy | [`seams::policy`] | a [`PolicyRig`](seams::policy::PolicyRig) |
//! | a projection | [`seams::projection`] | a [`ProjectionRig`](seams::projection::ProjectionRig) |
//! | a target | [`seams::target`] | a [`TargetRig`](seams::target::TargetRig) |
//! | the drive store | [`seams::drive_store`] | a [`DriveStoreRig`](seams::drive_store::DriveStoreRig) |
//! | the binding | [`seams::binding`] | a [`BindingRig`](seams::binding::BindingRig) |
//! | the host | [`seams::host`] | a [`HostRig`](seams::host::HostRig) |
//! | version | [`core::version`] | the [`FakeWorld`](world::FakeWorld) |
//! | publish | [`core::publish`] | the `FakeWorld` |
//! | verify | [`core::verify`] | the `FakeWorld` |
//! | status | [`core::status`] | the `FakeWorld` |
//! | the surfaces | [`core::surfaces`] | a [`Surface`](core::surfaces::Surface) |
//! | the check of a move | [`core::check`] | the `FakeWorld` |
//! | the policy's move | [`core::follow`] | the `FakeWorld` |
//! | promotion | [`core::promotion`] | the `FakeWorld` |
//! | the cache | [`core::cache`] | the `FakeWorld` |
//! | the record | [`core::record`] | the `FakeWorld` |
//! | the layouts | [`core::layouts`] | the `FakeWorld` |
//! | copy | [`core::copy`] | the `FakeWorld` and a second fake store |
//! | store naming | [`core::naming`] | the `FakeWorld` |
//! | apply | [`core::apply`] | the `FakeWorld` |
//! | after | [`core::after`] | the `FakeWorld` |
//! | the adapters | [`seams::adapters`] | an [`AdaptersRig`](seams::adapters::AdaptersRig) |
//! | the trust domain's ledger | [`seams::domain`] | a [`DomainRig`](seams::domain::DomainRig) |
//! | the keys of the host's ledgers | [`seams::keys`] | a [`KeysRig`](seams::keys::KeysRig) |
//!
//! A seam's group runs over a rig: the seam's profile, what a scenario
//! sets up through it, and how it makes the source unreachable. The core's
//! groups run over one world of fakes and a real git history, since many of
//! them script what no real profile can be told to do.
//!
//! # Adding to a group
//!
//! The last line of every group's list is its marker. A later unit adds
//! its scenarios below the marker of the group named for what it builds,
//! and the functions they name below the module's last function, and
//! changes nothing above the marker, so units of one bolt add side by
//! side without touching each other's lines. A unit that builds a new
//! part of the core adds its module and one line at the end of
//! [`groups`]. A clause a scenario cites for the first time leaves the
//! register in the same commit (`register`,
//! every-profile-passes-the-one-conformance-suite).
//!
//! # Running a seam's group over a profile
//!
//! A profile's own tests write the rig for its seam and run the seam's
//! group with [`run`], a fresh rig for each scenario:
//!
//! ```ignore
//! use timber_conformance::{run, seams::store};
//!
//! #[test]
//! fn the_profile_keeps_the_stores_contract() {
//!     run(store::GROUP, &store::scenarios(), &|| Box::new(TheProfilesRig::new())).assert();
//! }
//! ```
//!
//! [`Report::assert`] fails the test with one report naming the profile,
//! the group, and per failed scenario what it plays, its clauses and why,
//! the same for a fake as for any profile
//! (every-profile-passes-the-one-conformance-suite). A scenario that stages
//! what the rig says its profile does not do calls [`not_applicable`], and
//! the report names it as not applicable with the rig's reason, counting it
//! neither passed nor failed. The fakes run every group here, in
//! `tests/fakes.rs`; the command line runs the surfaces' group and the
//! host's in its own crate's tests.

pub mod core;
pub mod coverage;
pub mod fakes;
pub mod fixture;
pub mod merge;
pub mod register;
pub mod scenario;
pub mod seams;
pub mod shared;
pub mod statement;
pub mod world;

pub use scenario::*;

/// What `asked` answered, or a panic naming what it answered instead.
pub(crate) fn ok<T>(answer: timber_seams::SeamResult<T>, asked: &str) -> T {
    match answer {
        Ok(value) => value,
        Err(not) => panic!("{asked} answered {not:?}"),
    }
}

/// A scenario's citations, as the coverage check reads them: its group,
/// its name, the statement scenario it plays, and its clauses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cited {
    pub group: &'static str,
    pub name: &'static str,
    pub plays: Option<&'static str>,
    pub cites: &'static [u16],
}

/// A group, by name, and its scenarios' citations in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub name: &'static str,
    pub scenarios: Vec<Cited>,
}

fn group<R: ?Sized>(name: &'static str, scenarios: Vec<Scenario<R>>) -> Group {
    Group {
        name,
        scenarios: scenarios
            .into_iter()
            .map(|s| Cited {
                group: name,
                name: s.name,
                plays: s.plays,
                cites: s.cites,
            })
            .collect(),
    }
}

/// Every group of the suite, in order.
pub fn groups() -> Vec<Group> {
    use crate::core::{
        after, apply, cache, check, copy, follow, layouts, naming, promotion, publish, record,
        status, surfaces, verify, version, version_stores,
    };
    use crate::seams::{
        adapters, binding, build, domain, drive_store, host, keys, landing, policy, projection,
        signer, store, target,
    };
    vec![
        group(store::GROUP, store::scenarios()),
        group(build::GROUP, build::scenarios()),
        group(landing::GROUP, landing::scenarios()),
        group(signer::GROUP, signer::scenarios()),
        group(policy::GROUP, policy::scenarios()),
        group(projection::GROUP, projection::scenarios()),
        group(target::GROUP, target::scenarios()),
        group(drive_store::GROUP, drive_store::scenarios()),
        group(binding::GROUP, binding::scenarios()),
        group(host::GROUP, host::scenarios()),
        group(version::GROUP, version::scenarios()),
        group(publish::GROUP, publish::scenarios()),
        group(verify::GROUP, verify::scenarios()),
        group(status::GROUP, status::scenarios()),
        group(surfaces::GROUP, surfaces::scenarios()),
        group(follow::GROUP, follow::scenarios()),
        group(check::GROUP, check::scenarios()),
        group(promotion::GROUP, promotion::scenarios()),
        group(cache::GROUP, cache::scenarios()),
        group(record::GROUP, record::scenarios()),
        group(layouts::GROUP, layouts::scenarios()),
        group(copy::GROUP, copy::scenarios()),
        group(naming::GROUP, naming::scenarios()),
        group(apply::GROUP, apply::scenarios()),
        group(after::GROUP, after::scenarios()),
        group(version_stores::GROUP, version_stores::scenarios()),
        group(adapters::GROUP, adapters::scenarios()),
        group(domain::GROUP, domain::scenarios()),
        group(keys::GROUP, keys::scenarios()),
    ]
}

/// Every scenario's citations, group by group.
pub fn citations() -> Vec<Cited> {
    groups().into_iter().flat_map(|g| g.scenarios).collect()
}
