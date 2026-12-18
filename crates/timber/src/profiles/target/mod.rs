//! The target seam's profiles, each by the profile name an installation's
//! `target` table names it by, and the binding of every one built. The
//! repository's installations pick among them
//! (the-host-binds-its-seams-in-one-file): a profile bound once serves
//! every installation that names it, each handed its own settings as the
//! policy answers them. Every profile reads a version's files through
//! [`file_artifact`], the Nix profiles a closure's form through
//! [`nix_closure`], and the targets whose tool takes a token only in a
//! variable, an adapter whose definition hands its credentials by value,
//! timber's own `github_release` among them, and the Nix cache target on
//! Cachix, read that token at use through [`token`], which they share, so
//! none calls another (each-seam-is-reached-through-one-interface).
//!
//! Each target is an adapter by the name an installation's `target` table
//! names (timber-meets-each-system-through-an-adapter): the three profiles
//! in code, `clan`, `dash0` and `nix_cache`, are adapters of timber's own
//! by their names, and [`adapter`] holds the target over a definition in
//! TOML, timber's own, the host's or the repository's, and the maker of
//! targets from the repository's. timber ships two definitions, `alchemy`
//! and `github_release`, whose definition names timber's code for its
//! reads, [`github_release`], and each run of `gh` by its role.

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
    RepositoryName, Seam, SeamError, SeamResult, Source, Store, Target, TargetProfile,
};

use crate::bindings::Credentials;
use adapter::definition::Definition;
use adapter::Adapter;
use dash0::Dash0;
use nix_cache::NixCache;
use nix_fleet::push::{self, ClanPush};

/// Every target profile built, by its profile name
/// (the-host-binds-its-seams-in-one-file), each reading a version's index
/// and its files through a store of its own, which `store` binds, since a
/// store is not shared: the Dash0 target, which names its markers for
/// `repository`, the checkout's repository, and hands Dash0's CLI the
/// path of the token `credentials`, the host's, names; the Nix cache,
/// which pushes to a Cachix cache with the token `credentials` names,
/// read when apply pushes, since `cachix` takes no file
/// (the-nix-cache-target-pushes-to-cachix-and-to-attic); and the clan
/// push profile, which runs the fleet's own tools against `checkout`, the
/// checkout's path, and keeps its markers under `repository`. A profile
/// whose repository is unread answers why at every operation that needs
/// it; `credentials` are as the bindings file's `[credentials]` names
/// them, and the binding opens none (timber-keeps-no-credential).
///
/// Beside them, each definition timber ships, `alchemy` and
/// `github_release`, read through the one reader of definitions, and then
/// each of `adapters`, the host's, read from its bindings file, each an
/// [`Adapter`] in `checkout` and `repository` over a store of its own: a
/// definition of the host's stands over timber's own of its name, a code
/// profile or a definition, whole
/// (timber-meets-each-system-through-an-adapter,
/// a-github-release-target-runs-gh-with-a-token-read-at-use).
pub fn bound(
    store: &dyn Fn() -> SeamResult<Box<dyn Store>>,
    checkout: &Path,
    repository: SeamResult<RepositoryName>,
    credentials: &Credentials,
    adapters: &[Definition],
) -> SeamResult<BTreeMap<TargetProfile, Box<dyn Target>>> {
    let mut bound = code(store, checkout, repository.clone(), credentials)?;
    for definition in shipped()?.iter().chain(adapters) {
        bound.insert(
            TargetProfile::new(definition.name.as_str()),
            Box::new(Adapter::new(
                definition.clone(),
                checkout,
                repository.clone(),
                store()?,
                credentials,
            )),
        );
    }
    Ok(bound)
}

/// The definitions timber ships, each a TOML file embedded in the binary
/// holding `[adapters.<name>]`, by its name.
const SHIPPED: &[(&str, &str)] = &[
    (adapter::alchemy::NAME, adapter::alchemy::DEFINITION),
    (
        adapter::cloudflare_workers::NAME,
        adapter::cloudflare_workers::DEFINITION,
    ),
    (
        adapter::github_release::NAME,
        adapter::github_release::DEFINITION,
    ),
];

/// Each definition timber ships, read through the one reader with the
/// origin `timber's own <name>`.
pub fn shipped() -> SeamResult<Vec<Definition>> {
    SHIPPED
        .iter()
        .map(|(name, text)| read_shipped(name, text))
        .collect()
}

/// The definition of `name` that `text`, a file of timber's own holding
/// `[adapters.<name>]`, writes, read through the one reader with the
/// origin `timber's own <name>`.
pub fn read_shipped(name: &str, text: &str) -> SeamResult<Definition> {
    let source = Source::new(Seam::Target, name);
    let origin = format!("timber's own {name}");
    let unreadable =
        |said: String| SeamError::unreadable(&source, format!("{origin} definition"), Some(said));
    let file: toml::Table = toml::from_str(text).map_err(|e| unreadable(e.to_string()))?;
    let table = file
        .get("adapters")
        .and_then(|a| a.get(name))
        .and_then(toml::Value::as_table)
        .ok_or_else(|| unreadable(format!("it holds no [adapters.{name}]")))?;
    adapter::definition::read(table, name, &origin).map_err(unreadable)
}

/// The three target profiles timber holds in code, by their names.
fn code(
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
            TargetProfile::new(nix_cache::PROFILE),
            Box::new(NixCache::new(store()?, credentials)) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(push::PROFILE),
            Box::new(ClanPush::new(store()?, checkout, repository)) as Box<dyn Target>,
        ),
    ]))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, CredentialName, Digest, Installation,
        InstallationName,
    };

    use super::*;

    fn store() -> SeamResult<Box<dyn Store>> {
        Ok(Box::new(FakeStore::new()))
    }

    fn repository() -> SeamResult<RepositoryName> {
        Ok(RepositoryName {
            owner: "acme".into(),
            name: "web".into(),
        })
    }

    fn credentials() -> Credentials {
        Credentials {
            file: PathBuf::from("/home/a/.config/timber/config.toml"),
            paths: BTreeMap::new(),
        }
    }

    /// The installation `github` of `flume`, its table `settings`.
    fn github(settings: serde_json::Value) -> Installation {
        Installation {
            name: InstallationName::new("github"),
            channel: ChannelId::new(
                Some(ComponentName::new("flume")),
                ChannelName::new("stable"),
            ),
            waits: false,
            settings,
        }
    }

    /// The target bound as `github_release` is the adapter over timber's
    /// own definition: it answers desired, and refuses a table, as the
    /// adapter's reader does, and names the table's credential; a host's
    /// `[adapters.github_release]` stands over it whole
    /// (timber-meets-each-system-through-an-adapter).
    #[test]
    fn timbers_own_github_release_is_its_definition() {
        let head = || Ok(Digest::of(b"head"));
        let table = json!({ "credential": "flume-releases", "assets": [] });
        let bound_here = |adapters: &[Definition]| {
            bound(
                &store,
                Path::new("/work/checkout"),
                repository(),
                &credentials(),
                adapters,
            )
            .unwrap()
        };
        let own = bound_here(&[]);
        let target = &own[&TargetProfile::new(github_release::PROFILE)];
        assert_eq!(
            target.desired(&github(table.clone()), &head),
            Ok(Digest::of(b"head"))
        );
        assert_eq!(
            target.credentials(&github(table.clone())),
            Ok(vec![CredentialName::new("flume-releases")])
        );
        let mut foreign = table.clone();
        foreign["token"] = json!("a token");
        match target.desired(&github(foreign), &head) {
            Err(SeamError::Unreadable(u)) => assert_eq!(
                u.said.as_deref(),
                Some(
                    "the table names token, which the github_release adapter does not read; the \
                     github_release adapter reads assets, draft and credential"
                ),
                "{u:?}"
            ),
            other => panic!("the target bound as github_release answered {other:?}"),
        }

        let host = adapter::definition::read(
            &toml::from_str("apply = [[\"gh\", \"release\", \"view\", \"{{tag}}\"]]\n").unwrap(),
            github_release::PROFILE,
            "/home/a/.config/timber/config.toml",
        )
        .unwrap();
        let hosts = bound_here(&[host]);
        let target = &hosts[&TargetProfile::new(github_release::PROFILE)];
        assert_eq!(
            target.desired(&github(json!({})), &head),
            Ok(Digest::of(b"head"))
        );
        match target.desired(&github(table), &head) {
            Err(SeamError::Unreadable(u)) => assert!(
                u.said
                    .as_deref()
                    .is_some_and(|said| said.ends_with("the github_release adapter reads no key")),
                "{u:?}"
            ),
            other => panic!("the host's github_release answered {other:?}"),
        }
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
            &store,
            Path::new("/work/checkout"),
            repository(),
            &credentials,
            &[host],
        )
        .unwrap();
        let names: Vec<&str> = bound.keys().map(TargetProfile::as_str).collect();
        assert_eq!(
            names,
            [
                "alchemy",
                "clan",
                "cloudflare_workers",
                "dash0",
                "github_release",
                "nix_cache"
            ]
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
