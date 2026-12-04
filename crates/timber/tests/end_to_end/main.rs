//! timber's binary tier, in one test program: every test of the crate
//! that runs the binary or a real tool, git, moon, sluice, OpenSSH,
//! npm, cargo, Nix or a registry the test starts, under the sealed
//! scratch home; and, under `live`, the runs against a person's or a
//! vendor's service, which only a person runs, each by its own tag
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). Without the
//! `tools` feature it compiles to nothing, so the crate's unit and seam
//! tests run alone in `cli:test`; `cli:tools` runs it, skipping `live`,
//! in main's gate alone
//! (a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier).
//!
//! A test that sets a variable of the process sets one that no test of
//! another module reads, or a path ahead of the ones they read, and puts
//! it back: the registry store's credential helper and Docker
//! configuration, and the Cachix proof's settings, which `live` runs
//! alone.

#![cfg(feature = "tools")]

#[path = "../fixtures/mod.rs"]
mod fixtures;
#[path = "../kms/mod.rs"]
mod kms;
#[path = "../npm/mod.rs"]
mod npm;
#[path = "../ports/mod.rs"]
mod ports;
mod registry;
mod scratch;

mod build_moon;
mod build_stamp;
mod cargo_projection;
mod cargo_served;
mod clan_push;
mod cli;
mod herdr_documents;
mod host;
mod landing_branch;
mod landing_sluice;
mod landings_end_to_end;
mod laptop;
mod ledger_git_ref;
mod moon_cache;
mod nix_cache;
mod npm_projection;
mod npm_served;
mod one_host;
mod policy_file;
mod pool_run_publish;
mod promote;
mod prune;
mod publish_tells_the_gate;
mod push_after_landing;
mod registry_store;
mod serve;
mod shared_history;
mod status_across_machines;
mod surfaces;

/// The runs against a service of a person or a vendor: each refuses to
/// run, naming the setting, on a host that names none, and each runs by
/// hand under a tag of its own, filtered to its module, in no gate
/// (no-gate-check-needs-a-persons-sign-in).
mod live {
    mod cachix;
    mod dash0;
    mod github_release;
    mod kms_account;
    mod nix_fleet_push;
    mod registry_ecr;
    mod registry_ghcr;
}
