//! The target seam's profiles, each by the profile name an installation's
//! `target` table names it by, and the binding of every one built. The
//! repository's installations pick among them
//! (the-host-binds-its-seams-in-one-file): a profile bound once serves
//! every installation that names it, each handed its own settings as the
//! policy answers them. Every profile reads a version's files through
//! [`file_artifact`], the clan push profile a closure's form through
//! [`nix_closure`], and the targets whose tool takes a token only in a
//! variable, the GitHub release target and every adapter that hands its
//! credentials by value, read that token at use through [`token`], which
//! they share, so none calls another
//! (each-seam-is-reached-through-one-interface).
//!
//! Each target is an adapter by the name an installation's `target` table
//! names (timber-meets-each-system-through-an-adapter): the three profiles
//! in code are adapters of timber's own by their names, and [`adapter`]
//! holds the target over a definition in TOML, timber's own, `alchemy`
//! and `nix_cache`, the host's or the repository's, and the maker of
//! targets from the repository's.

pub mod adapter;
pub mod dash0;
pub mod file_artifact;
pub mod github_release;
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
use github_release::GithubRelease;
use nix_fleet::push::{self, ClanPush};

/// Every target profile built, by its profile name
/// (the-host-binds-its-seams-in-one-file), each reading a version's index
/// and its files through a store of its own, which `store` binds, since a
/// store is not shared: the Dash0 target, which names its markers for
/// `repository`, the checkout's repository, and hands Dash0's CLI the
/// path of the token `credentials`, the host's, names; the GitHub release
/// target, which makes its releases in `repository` on github.com, and
/// reads the token `credentials` names at the moment of use, since `gh`
/// takes no file; and the clan push profile, which runs the fleet's own
/// tools against `checkout`, the checkout's path, and keeps its markers
/// under `repository`. A profile whose repository is unread answers why at
/// every operation that needs it; `credentials` are as the bindings file's
/// `[credentials]` names them, and the binding opens none
/// (a-github-release-target-runs-gh-with-a-token-read-at-use).
///
/// Beside them, each definition timber ships, `alchemy` and `nix_cache`,
/// read through the one reader of definitions, and then each of
/// `adapters`, the host's, read from its bindings file, each an
/// [`Adapter`] in `checkout` over a store of its own: a definition of the
/// host's stands over timber's own of its name, a code profile or a
/// definition, whole (timber-meets-each-system-through-an-adapter).
pub fn bound(
    store: &dyn Fn() -> SeamResult<Box<dyn Store>>,
    checkout: &Path,
    repository: SeamResult<RepositoryName>,
    credentials: &Credentials,
    adapters: &[Definition],
) -> SeamResult<BTreeMap<TargetProfile, Box<dyn Target>>> {
    let mut bound = code(store, checkout, repository, credentials)?;
    for definition in shipped()?.iter().chain(adapters) {
        bound.insert(
            TargetProfile::new(definition.name.as_str()),
            Box::new(Adapter::new(
                definition.clone(),
                checkout,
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
    (adapter::nix_cache::NAME, adapter::nix_cache::DEFINITION),
];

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
            TargetProfile::new(github_release::PROFILE),
            Box::new(GithubRelease::new(
                store()?,
                repository.clone(),
                credentials,
            )) as Box<dyn Target>,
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
        ChannelId, ChannelName, ComponentName, IndexMeta, Installation, InstallationName, Manifest,
        Verified, Version,
    };

    use super::*;
    use crate::profiles::run::stand_in::StandIn;

    fn store() -> SeamResult<Box<dyn Store>> {
        Ok(Box::new(FakeStore::new()))
    }

    fn repository() -> SeamResult<RepositoryName> {
        Ok(RepositoryName {
            owner: "acme".into(),
            name: "web".into(),
        })
    }

    /// The host's `[adapters.<name>]` of `text`, as its bindings file
    /// writes it.
    fn hosts(name: &str, text: &str) -> Definition {
        adapter::definition::read(
            &toml::from_str(text).unwrap(),
            name,
            "/home/a/.config/timber/config.toml",
        )
        .unwrap()
    }

    /// Every target bound on a host whose bindings file defines `host`.
    fn bound_with(host: Definition) -> BTreeMap<TargetProfile, Box<dyn Target>> {
        let credentials = Credentials {
            file: PathBuf::from("/home/a/.config/timber/config.toml"),
            paths: BTreeMap::new(),
        };
        bound(
            &store,
            Path::new("/work/checkout"),
            repository(),
            &credentials,
            &[host],
        )
        .unwrap()
    }

    /// The installation `cache` of `web`, its table `settings`.
    fn cache(settings: serde_json::Value) -> Installation {
        Installation {
            name: InstallationName::new("cache"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("beta")),
            waits: false,
            settings,
        }
    }

    // Requirement: The repository's definition stands over the host's, and the host's over timber's own

    /// The host's `[adapters.dash0]` is bound by that name in place of
    /// timber's Dash0 target in code: its current answers in the adapter's
    /// words, and no program runs.
    #[test]
    fn the_hosts_definition_stands_over_timbers_code() {
        let bound = bound_with(hosts(
            "dash0",
            "apply = [[\"dash0\", \"apply\", \"{{dataset}}\"]]\n[settings]\ndataset = {}\n",
        ));
        let names: Vec<&str> = bound.keys().map(TargetProfile::as_str).collect();
        assert_eq!(
            names,
            ["alchemy", "clan", "dash0", "github_release", "nix_cache"]
        );
        match bound[&TargetProfile::new("dash0")].current(&cache(json!({ "dataset": "web" }))) {
            Err(SeamError::Unreadable(u)) => assert_eq!(
                u.said.as_deref(),
                Some(
                    "the dash0 adapter reads nothing of what runs, so it holds no marker of what \
                     it applied"
                ),
                "{u:?}"
            ),
            other => panic!("the target bound as dash0 answered {other:?}"),
        }
    }

    /// The host's `[adapters.nix_cache]` is bound by that name in place of
    /// timber's shipped definition, whole: its apply runs the host's
    /// program alone, never the shipped `sh`, and its table is the host's,
    /// so a table the shipped definition reads names keys it does not.
    #[test]
    fn the_hosts_definition_stands_over_timbers_shipped_nix_cache() {
        let attic = StandIn::quiet("attic");
        let sh = StandIn::quiet("sh");
        let fake = FakeStore::new();
        let opened = fake.clone();
        let opening = move || Ok(Box::new(opened.clone()) as Box<dyn Store>);
        let credentials = Credentials {
            file: PathBuf::from("/home/a/.config/timber/config.toml"),
            paths: BTreeMap::new(),
        };
        let bound = bound(
            &opening,
            Path::new("/work/checkout"),
            repository(),
            &credentials,
            &[hosts(
                "nix_cache",
                "apply = [[\"attic\", \"push\", \"{{cache}}\"]]\n[settings]\ncache = {}\n",
            )],
        )
        .unwrap();
        let target = &bound[&TargetProfile::new("nix_cache")];
        let version = Version::new("1.2.0");
        let index = IndexMeta::new(ComponentName::new("web"), version.clone(), vec![]).unwrap();
        let digest = fake.put_artifact(&Manifest::Index(index)).unwrap().digest;
        let verified = Verified::new(digest, version, "web-v1.2.0");
        target
            .apply(&cache(json!({ "cache": "fleet" })), &verified)
            .unwrap();
        let pushed: Vec<Vec<String>> = attic.calls().iter().map(|c| c.args_text()).collect();
        assert_eq!(pushed, [vec!["push", "fleet"]]);
        assert!(sh.calls().is_empty(), "the shipped definition's sh ran");

        let shipped = json!({ "attic": "fleet:site", "build": "packages", "list": "site" });
        match target.desired(&cache(shipped), &|| Ok(verified.index().clone())) {
            Err(SeamError::Unreadable(u)) => assert!(
                u.said.as_deref().is_some_and(|said| said.starts_with(
                    "the table names attic, which the \
                                                          nix_cache adapter does not read"
                )),
                "{u:?}"
            ),
            other => panic!("the host's nix_cache read the shipped table: {other:?}"),
        }
    }
}
