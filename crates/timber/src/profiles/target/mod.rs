//! The target seam's profiles, each by the profile name an environment's
//! `target` table names it by, and the binding of every one built. The
//! repository's environments pick among them
//! (the-host-binds-its-seams-in-one-file): a profile bound once serves
//! every environment that names it, each handed its own settings as the
//! policy answers them. Every profile reads a version's files through
//! [`file_artifact`], the Nix profiles a closure's form through
//! [`nix_closure`], and the targets whose tool takes a token only in a
//! variable, the GitHub release target and the Nix cache target on
//! Cachix, read that token at use through [`token`], which they share, so
//! none calls another (each-seam-is-reached-through-one-interface).

pub mod adapter;
pub mod dash0;
pub mod file_artifact;
pub mod github_release;
pub mod nix_cache;
pub mod nix_closure;
pub mod nix_fleet;
pub mod token;

use std::collections::BTreeMap;
use std::path::Path;

use timber_seams::{RepositoryName, SeamResult, Store, Target, TargetProfile};

use crate::bindings::Credentials;
use dash0::Dash0;
use github_release::GithubRelease;
use nix_cache::NixCache;
use nix_fleet::push::{self, ClanPush};

/// Every target profile built, by its profile name
/// (the-host-binds-its-seams-in-one-file), each reading a version's index
/// and its files through a store of its own, which `store` binds, since a
/// store is not shared: the Dash0 target, which names its markers for
/// `repository`, the checkout's repository, and hands Dash0's CLI the
/// path of the token `credentials`, the host's, names; the GitHub release
/// target, which makes its releases in `repository` on github.com, and
/// reads the token `credentials` names at the moment of use, since `gh`
/// takes no file; the Nix cache, which pushes to a Cachix cache with the
/// token `credentials` names, read when apply pushes, since `cachix`
/// takes no file either
/// (the-nix-cache-target-pushes-to-cachix-and-to-attic); and the clan
/// push profile, which runs the fleet's own tools against `checkout`, the
/// checkout's path, and keeps its markers under `repository`. A profile
/// whose repository is unread answers why at every operation that needs
/// it; `credentials` are as the bindings file's `[credentials]` names
/// them, and the binding opens none
/// (a-github-release-target-runs-gh-with-a-token-read-at-use).
pub fn bound(
    store: &dyn Fn() -> SeamResult<Box<dyn Store>>,
    checkout: &Path,
    repository: SeamResult<RepositoryName>,
    credentials: &Credentials,
) -> SeamResult<BTreeMap<TargetProfile, Box<dyn Target>>> {
    Ok(BTreeMap::from([
        (
            TargetProfile::new(dash0::PROFILE),
            Box::new(Dash0::new(store()?, repository.clone(), credentials)) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(github_release::PROFILE),
            Box::new(GithubRelease::new(
                store()?,
                repository.clone(),
                credentials,
            )) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(nix_cache::PROFILE),
            Box::new(NixCache::new(store()?, credentials)) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(push::PROFILE),
            Box::new(ClanPush::new(store()?, checkout, repository)) as Box<dyn Target>,
        ),
    ]))
}
