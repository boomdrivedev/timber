//! The target seam's profiles, each by the profile name an installation's
//! `target` table names it by, and the binding of every one built. The
//! repository's installations pick among them
//! (the-host-binds-its-seams-in-one-file): a profile bound once serves
//! every installation that names it, each handed its own settings as the
//! policy answers them. Every profile reads a version's files through
//! [`file_artifact`], the Nix profiles a closure's form through
//! [`nix_closure`], and the targets whose tool takes a token only in a
//! variable, the GitHub release target and the Nix cache target on
//! Cachix, read that token at use through [`token`], which they share, so
//! none calls another (each-seam-is-reached-through-one-interface).
//!
//! Each target is an adapter by the name an installation's `target` table
//! names (timber-meets-each-system-through-an-adapter): the four profiles
//! in code are adapters of timber's own by their names, and [`adapter`]
//! holds the target over a definition in TOML, timber's own, the host's
//! or the repository's, and the maker of targets from the repository's.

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

use timber_seams::{
    DriveStore, RepositoryName, Seam, SeamError, SeamResult, Source, Store, Stores, Target,
    TargetProfile,
};

use crate::bindings::Credentials;
use adapter::definition::Definition;
use adapter::Adapter;
use dash0::Dash0;
use github_release::GithubRelease;
use nix_cache::NixCache;
use nix_fleet::push::{self, ClanPush};

/// Every target profile built, by its profile name
/// (the-host-binds-its-seams-in-one-file), each reading a version's index
/// and its files in the store the version's record names, which a clone
/// of `stores`, the binding's opener, opens for it, since a store is not
/// shared (a-published-version-stays-where-it-was-published): the Dash0 target, which names its markers for
/// `repository`, the checkout's repository, and hands Dash0's CLI the
/// path of the token `credentials`, the host's, names; the GitHub release
/// target, which makes its releases in `repository` on github.com, and
/// reads the token `credentials` names at the moment of use, since `gh`
/// takes no file, and finds the latest release's version by its record in
/// `drive_store`, the binding's, or in `store`, the bound one, where no
/// record names it; the Nix cache, which pushes to a Cachix cache with the
/// token `credentials` names, read when apply pushes, since `cachix`
/// takes no file either
/// (the-nix-cache-target-pushes-to-cachix-and-to-attic); and the clan
/// push profile, which runs the fleet's own tools against `checkout`, the
/// checkout's path, and keeps its markers under `repository`. A profile
/// whose repository is unread answers why at every operation that needs
/// it; `credentials` are as the bindings file's `[credentials]` names
/// them, and the binding opens none
/// (a-github-release-target-runs-gh-with-a-token-read-at-use).
///
/// Beside them, each definition timber ships, read through the one reader
/// of definitions, and then each of `adapters`, the host's, read from its
/// bindings file, each an [`Adapter`] in `checkout` over an opener of its
/// own: a definition of the host's stands over timber's own of its name,
/// a code profile or a definition, whole
/// (timber-meets-each-system-through-an-adapter).
pub fn bound<R: Stores + Clone + 'static>(
    stores: &R,
    drive_store: Box<dyn DriveStore>,
    store: Box<dyn Store>,
    checkout: &Path,
    repository: SeamResult<RepositoryName>,
    credentials: &Credentials,
    adapters: &[Definition],
) -> SeamResult<BTreeMap<TargetProfile, Box<dyn Target>>> {
    let mut bound = code(
        stores,
        drive_store,
        store,
        checkout,
        repository,
        credentials,
    )?;
    for definition in shipped()?.iter().chain(adapters) {
        bound.insert(
            TargetProfile::new(definition.name.as_str()),
            Box::new(Adapter::new(
                definition.clone(),
                checkout,
                Box::new(stores.clone()),
                credentials,
            )),
        );
    }
    Ok(bound)
}

/// The definitions timber ships, each a TOML file embedded in the binary
/// holding `[adapters.<name>]`, by its name.
const SHIPPED: &[(&str, &str)] = &[(adapter::alchemy::NAME, adapter::alchemy::DEFINITION)];

/// Each definition timber ships, read through the one reader with the
/// origin `timber's own <name>`.
pub fn shipped() -> SeamResult<Vec<Definition>> {
    SHIPPED
        .iter()
        .map(|(name, text)| {
            let source = Source::new(Seam::Target, *name);
            let origin = format!("timber's own {name}");
            let unreadable = |said: String| {
                SeamError::unreadable(&source, format!("{origin} definition"), Some(said))
            };
            let file: toml::Table = toml::from_str(text).map_err(|e| unreadable(e.to_string()))?;
            let table = file
                .get("adapters")
                .and_then(|a| a.get(*name))
                .and_then(toml::Value::as_table)
                .ok_or_else(|| unreadable(format!("it holds no [adapters.{name}]")))?;
            adapter::definition::read(table, name, &origin).map_err(unreadable)
        })
        .collect()
}

/// The four target profiles timber holds in code, by their names.
fn code<R: Stores + Clone + 'static>(
    stores: &R,
    drive_store: Box<dyn DriveStore>,
    store: Box<dyn Store>,
    checkout: &Path,
    repository: SeamResult<RepositoryName>,
    credentials: &Credentials,
) -> SeamResult<BTreeMap<TargetProfile, Box<dyn Target>>> {
    Ok(BTreeMap::from([
        (
            TargetProfile::new(dash0::PROFILE),
            Box::new(Dash0::new(
                Box::new(stores.clone()),
                repository.clone(),
                credentials,
            )) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(github_release::PROFILE),
            Box::new(GithubRelease::new(
                Box::new(stores.clone()),
                drive_store,
                store,
                repository.clone(),
                credentials,
            )) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(nix_cache::PROFILE),
            Box::new(NixCache::new(Box::new(stores.clone()), credentials)) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(push::PROFILE),
            Box::new(ClanPush::new(
                Box::new(stores.clone()),
                checkout,
                repository,
            )) as Box<dyn Target>,
        ),
    ]))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;
    use timber_seams::{ChannelId, ChannelName, ComponentName, Installation, InstallationName};

    use super::*;
    use crate::profiles::store::recorded::Recorded;

    fn stores() -> Recorded {
        Recorded::new(repository())
    }

    fn repository() -> SeamResult<RepositoryName> {
        Ok(RepositoryName {
            owner: "acme".into(),
            name: "web".into(),
        })
    }

    #[test]
    fn the_hosts_definition_stands_over_timbers_code() {
        let host = adapter::definition::read(
            &toml::from_str(
                "apply = [[\"attic\", \"push\", \"{{cache}}\"]]\n[settings]\ncache = {}\n",
            )
            .unwrap(),
            "nix_cache",
            "/home/a/.config/timber/config.toml",
        )
        .unwrap();
        let credentials = Credentials {
            file: PathBuf::from("/home/a/.config/timber/config.toml"),
            paths: BTreeMap::new(),
        };
        let bound = bound(
            &stores(),
            Box::new(timber_fakes::FakeDriveStore::new()),
            Box::new(timber_fakes::FakeStore::new()),
            Path::new("/work/checkout"),
            repository(),
            &credentials,
            &[host],
        )
        .unwrap();
        let names: Vec<&str> = bound.keys().map(TargetProfile::as_str).collect();
        assert_eq!(
            names,
            ["alchemy", "clan", "dash0", "github_release", "nix_cache"]
        );
        let installation = Installation {
            name: InstallationName::new("cache"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("beta")),
            waits: false,
            settings: json!({ "cache": "fleet" }),
        };
        match bound[&TargetProfile::new("nix_cache")].current(&installation) {
            Err(timber_seams::SeamError::Unreadable(u)) => assert_eq!(
                u.said.as_deref(),
                Some(
                    "the nix_cache adapter reads nothing of what runs, so it holds no marker of \
                     what it applied"
                ),
                "{u:?}"
            ),
            other => panic!("the target bound as nix_cache answered {other:?}"),
        }
    }
}
