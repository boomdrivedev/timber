//! The registry store, its run against ECR: the conformance suite's store
//! group and the cache manifest's scenarios under the root the host names
//! in `env.TIMBER_TOOLS_ECR` of its `devenv.local.nix`, bound for the
//! repository `timber-checks/store`, so the creation templates cover
//! `<root>/timber-checks/store/` and `<root>/artifact/`, reached with the
//! host's Docker credentials, ECR's helper among them, every name they
//! pass prefixed by the run so no run's names meet an earlier one's,
//! through the live rig the run against GitHub's registry shares, in
//! `registry/mod.rs`, in one test. It refuses to run, naming the setting,
//! on a host that names no root, rather than pass without running.

use crate::registry;

use registry::{
    cache_entries, live, run_prefix, signed_results, store_group_against, Prefixed, PUT_AT,
};

/// The setting a host names its ECR root by.
const SETTING: &str = "TIMBER_TOOLS_ECR";

/// The root the host names; a panic naming the setting where it names
/// none.
fn repository() -> String {
    match std::env::var(SETTING) {
        Ok(repository) if !repository.trim().is_empty() => repository.trim().to_string(),
        _ => panic!(
            "the ECR run names no root: set env.{SETTING} in devenv.local.nix to the ECR root \
             the ECR check pushes under, with the AWS_PROFILE its credential helper \
             reads and the registry host mapped to ecr-login in the Docker configuration's \
             credHelpers"
        ),
    }
}

/// The store group, a signed result in a root where none was pushed before,
/// and then the cache manifest's scenarios, under the root the host names.
#[test]
fn ecr_keeps_the_stores_contract_and_names_a_cache_entry_through_a_cache_manifest() {
    let repository = repository();
    store_group_against(&repository);
    signed_results(&repository);

    let registry = live(&repository)
        .bound_for("moon", false)
        .with_clock(Box::new(|| PUT_AT));
    let within = registry.bound();
    let prefix = format!("{}-cache-", run_prefix());
    cache_entries(
        &Prefixed {
            registry,
            prefix: prefix.clone(),
        },
        within,
        &prefix,
    );
}
