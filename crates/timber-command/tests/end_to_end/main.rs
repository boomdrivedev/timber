//! timber's binary tier, in one test program: every test of the crate
//! that runs the binary or a real tool, git, moon, sluice, OpenSSH,
//! npm, cargo, Nix or a registry the test starts, under the sealed
//! scratch home; and, under `live`, the runs against a person's or a
//! vendor's service, which only a person runs, each by its own tag
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). Without the
//! `tools` feature it compiles to nothing, so the crate's unit and seam
//! tests run alone in `command:test`; `command:tools` runs it, skipping `live`,
//! in main's gate.
//!
//! A test that sets a variable of the process sets one that no test of
//! another module reads, or a path ahead of the ones they read, and puts
//! it back: the registry store's credential helper and Docker
//! configuration, and the Cachix proof's settings, which `live` runs
//! alone.

#![cfg(feature = "tools")]

#[path = "../fixtures/mod.rs"]
mod fixtures;
#[path = "../keyless/mod.rs"]
mod keyless;
#[path = "../kms/mod.rs"]
mod kms;
#[path = "../npm/mod.rs"]
mod npm;
#[path = "../ports/mod.rs"]
mod ports;
mod registry;
mod scratch;
mod terminal;
#[path = "../upstream/mod.rs"]
mod upstream;

mod adapter;
mod alchemy_script;
mod attached_computer;
mod bare_clone;
mod build_moon;
mod cargo_projection;
mod cargo_served;
mod ci_job;
mod clan_push;
mod cli;
mod cloudflare_workers_script;
mod credentials;
mod follow;
mod handed;
mod herdr_documents;
mod host;
mod init;
mod init_actions;
mod init_makes;
mod init_setup;
mod integrations;
mod keys;
mod kinds;
mod landing_branch;
mod landing_sluice;
mod laptop;
mod ledger;
mod machine;
mod masks;
mod merges;
mod newer_sluice;
mod nix_cache;
mod nix_cache_script;
mod npm_projection;
mod npm_served;
mod own_computer;
mod person;
mod policy_check;
mod policy_file;
mod policy_signed;
mod pool_run_publish;
mod program;
mod promote;
mod prune;
mod publish_no_outputs;
mod push_after_landing;
mod registry_store;
mod serve;
mod setups;
mod shared_history;
mod signed_results;
mod starts;
mod status_across_machines;
mod surfaces;

/// The runs against a service of a person or a vendor, and what those on
/// GitHub share, `github`: each run refuses to run, naming the setting, on
/// a host that names none, and each runs by hand under a tag of its own,
/// filtered to its module, in no gate
/// (no-gate-check-needs-a-persons-sign-in).
mod live {
    mod actions_workflow;
    mod cachix;
    mod dash0;
    mod github;
    mod github_release;
    mod hosted_registry;
    mod keyless_instance;
    mod kms_account;
    mod nix_fleet_push;
    mod registry_ecr;
    mod registry_ghcr;
    mod setup_cloudflare;
    mod setup_github;
    mod setup_onepassword;
    mod sign_in_registry;

    /// What `setting` names; a panic naming the setting, and that it is to
    /// be `what`, where the host sets none.
    fn the_setting(setting: &str, what: &str) -> String {
        let named = std::env::var(setting).unwrap_or_default();
        let named = named.trim();
        assert!(
            !named.is_empty(),
            "the proof names no account: set env.{setting} in devenv.local.nix to {what}"
        );
        named.to_string()
    }

    /// The seconds since the epoch, by which a proof names what it makes.
    fn seconds() -> u64 {
        let now = std::time::SystemTime::now();
        let since = now.duration_since(std::time::UNIX_EPOCH);
        since.expect("the clock is past the epoch").as_secs()
    }
}
