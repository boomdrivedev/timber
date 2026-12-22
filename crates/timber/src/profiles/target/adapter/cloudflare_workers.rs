//! timber's own `cloudflare_workers` adapter, a definition timber ships
//! with no code, read by the one reader as a host's or a repository's is,
//! and bound on every host by its name: a site deployed to a Worker with
//! static files, in the site's folder of the checkout at the version's
//! revision. Its apply runs `bun install --frozen-lockfile`, unpacks the
//! version's archive into a folder of the operation's own, and runs
//! `bun x --bun wrangler deploy --assets <folder> --tag <version>
//! --message <index>`; the site's Wrangler configuration names the Worker
//! and its custom domains. No run reads the host's own Cloudflare or
//! Wrangler settings, and each credential is handed by value in the
//! variable the installation names. It names no read, so current and
//! report answer that it reads nothing of what runs
//! (timber-ships-an-adapter-for-each-place-a-site-is-served,
//! timber-keeps-no-credential).

/// The adapter's name.
pub const NAME: &str = "cloudflare_workers";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("cloudflare_workers.toml");

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{json, Value};
    use tempfile::TempDir;
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Given, Installation, InstallationName,
        RepositoryName, SeamError, Target,
    };

    use super::super::definition::Handed;
    use super::super::tests::{git_at, publish};
    use super::super::Adapter;
    use super::*;
    use crate::bindings::Credentials;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call, Ran};
    use crate::profiles::target::shipped;

    const CHECKOUT: &str = "/work/timber";
    const TOKEN: &str = "cf-token-1a2b3c";

    #[test]
    fn the_shipped_definition_reads() {
        let definition = shipped()
            .unwrap()
            .into_iter()
            .find(|d| d.name == NAME)
            .expect("timber ships cloudflare_workers");
        assert_eq!(definition.origin, "timber's own cloudflare_workers");
        let settings: Vec<&str> = definition.settings.keys().map(String::as_str).collect();
        assert_eq!(settings, ["archive", "folder"]);
        assert_eq!(definition.credentials, Some(Handed::Value));
        assert!(definition.at_revision);
        assert!(definition.code.is_none());
        assert!(definition.read.is_none());
    }

    /// The host's credentials, `cloudflare-sites` a file holding the
    /// token and a newline, in `dir`.
    fn credentials(dir: &Path) -> Credentials {
        let file = dir.join("cloudflare-sites");
        fs::write(&file, format!("{TOKEN}\n")).unwrap();
        Credentials {
            file: PathBuf::from("/home/a/.config/timber/config.toml"),
            paths: [("cloudflare-sites".to_string(), file)].into(),
        }
    }

    /// The installation `live` of `site`, its table `table`.
    fn live(table: Value) -> Installation {
        Installation {
            name: InstallationName::new("live"),
            channel: ChannelId::new(Some(ComponentName::new("site")), ChannelName::new("beta")),
            waits: false,
            settings: table,
        }
    }

    /// `live`'s table as timber's own policy names it.
    fn site_table() -> Value {
        json!({
            "folder": "site",
            "credentials": { "CLOUDFLARE_API_TOKEN": "cloudflare-sites" },
        })
    }

    /// The target over timber's own definition, through `store`.
    fn target(store: &FakeStore, credentials: &Credentials) -> Adapter {
        let definition = shipped()
            .unwrap()
            .into_iter()
            .find(|d| d.name == NAME)
            .unwrap();
        Adapter::new(
            definition,
            Path::new(CHECKOUT),
            Ok(RepositoryName {
                owner: "boomdrivedev".into(),
                name: "timber".into(),
            }),
            crate::profiles::target::one_store(store.clone()),
            credentials,
        )
    }

    /// A program of `name` that exits 0 printing nothing.
    fn quiet(name: &str) -> StandIn {
        StandIn::new(name, |_: &Call| Ok(Ran::exited(0, "", "")))
    }

    #[test]
    fn a_site_is_deployed_from_its_folder_at_the_versions_revision() {
        let dir = TempDir::new().unwrap();
        let store = FakeStore::new();
        let bun = quiet("bun");
        let mkdir = quiet("mkdir");
        let tar = quiet("tar");
        let _git = git_at("r2", "");
        let target = target(&store, &credentials(dir.path()));
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        target
            .apply(&live(site_table()), &version, &Given::none())
            .unwrap();

        let folder = Path::new(CHECKOUT).join("site");
        let made = mkdir.calls();
        let [made] = made.as_slice() else {
            panic!("mkdir ran {} times", made.len())
        };
        let unpacked = made.args_text()[0].clone();
        assert!(unpacked.ends_with("/site"), "{unpacked}");
        let tars = tar.calls();
        let [unpack] = tars.as_slice() else {
            panic!("tar ran {} times", tars.len())
        };
        let archive = unpack.args_text()[1].clone();
        assert!(archive.ends_with("/site.tar.gz"), "{archive}");
        assert_eq!(
            unpack.args_text(),
            ["-xzf", archive.as_str(), "-C", unpacked.as_str()]
        );
        let buns: Vec<Vec<String>> = bun.calls().iter().map(Call::args_text).collect();
        let index = version.index().to_string();
        assert_eq!(
            buns,
            [
                vec!["install", "--frozen-lockfile"],
                vec![
                    "x",
                    "--bun",
                    "wrangler",
                    "deploy",
                    "--assets",
                    unpacked.as_str(),
                    "--tag",
                    "1.2.0",
                    "--message",
                    index.as_str(),
                ],
            ]
        );
        for call in bun.calls().iter().chain(&tars).chain(&mkdir.calls()) {
            assert_eq!(call.dir.as_deref(), Some(folder.as_path()));
        }
    }

    #[test]
    fn a_lockfile_that_does_not_match_stops_the_apply() {
        let dir = TempDir::new().unwrap();
        let store = FakeStore::new();
        let bun = StandIn::new("bun", |_: &Call| {
            Ok(Ran::exited(
                1,
                "",
                "error: lockfile had changes, but lockfile is frozen\n",
            ))
        });
        let tar = quiet("tar");
        let mkdir = quiet("mkdir");
        let _git = git_at("r2", "");
        let target = target(&store, &credentials(dir.path()));
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        match target.apply(&live(site_table()), &version, &Given::none()) {
            Err(SeamError::Unreadable(u)) => {
                let said = u.said.unwrap_or_default();
                assert!(said.contains("lockfile is frozen"), "{said}");
            }
            other => panic!("the apply answered {other:?}"),
        }
        assert_eq!(bun.calls().len(), 1);
        assert!(tar.calls().is_empty());
        assert!(mkdir.calls().is_empty());
    }

    #[test]
    fn a_checkout_at_another_revision_runs_nothing() {
        let dir = TempDir::new().unwrap();
        let store = FakeStore::new();
        let bun = quiet("bun");
        let _git = git_at("r3", "");
        let target = target(&store, &credentials(dir.path()));
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        match target.apply(&live(site_table()), &version, &Given::none()) {
            Err(SeamError::Refused(r)) => {
                let words = format!("{r:?}");
                assert!(words.contains("r2") && words.contains("r3"), "{words}");
            }
            other => panic!("the apply answered {other:?}"),
        }
        assert!(bun.calls().is_empty());
    }

    #[test]
    fn no_run_reads_the_hosts_own_cloudflare_or_wrangler_settings() {
        let dir = TempDir::new().unwrap();
        let store = FakeStore::new();
        let bun = quiet("bun");
        let _mkdir = quiet("mkdir");
        let _tar = quiet("tar");
        let _git = git_at("r2", "");
        let target = target(&store, &credentials(dir.path()));
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        let host = [
            ("CLOUDFLARE_ACCOUNT_ID", "the host's account"),
            ("CLOUDFLARE_API_TOKEN", "the host's token"),
            ("CF_API_TOKEN", "the host's old token"),
            ("WRANGLER_LOG", "debug"),
        ];
        under_env(&host, || {
            target
                .apply(&live(site_table()), &version, &Given::none())
                .unwrap();
        });
        for call in bun.calls() {
            assert_eq!(call.var("CLOUDFLARE_ACCOUNT_ID"), None);
            assert_eq!(call.var("CF_API_TOKEN"), None);
            assert_eq!(call.var("WRANGLER_LOG"), None);
            assert_eq!(call.var("CLOUDFLARE_API_TOKEN"), Some(OsStr::new(TOKEN)));
            assert_eq!(call.var("WRANGLER_SEND_METRICS"), Some(OsStr::new("false")));
            let config = call.var("XDG_CONFIG_HOME").map(PathBuf::from);
            assert!(
                config.is_some_and(|c| c.ends_with("config")),
                "XDG_CONFIG_HOME is no folder of the operation's own"
            );
        }
    }

    #[test]
    fn current_reads_nothing_of_what_runs() {
        let dir = TempDir::new().unwrap();
        let store = FakeStore::new();
        let bun = quiet("bun");
        let target = target(&store, &credentials(dir.path()));
        for answer in [
            target
                .current(&live(site_table()), &Given::none())
                .map(drop),
            target.report(&live(site_table()), &Given::none()).map(drop),
        ] {
            match answer {
                Err(SeamError::Unreadable(u)) => {
                    let said = u.said.unwrap_or_default();
                    assert!(
                        said.contains("the cloudflare_workers adapter reads nothing of what runs"),
                        "{said}"
                    );
                }
                other => panic!("current answered {other:?}"),
            }
        }
        assert!(bun.calls().is_empty());
    }
}
