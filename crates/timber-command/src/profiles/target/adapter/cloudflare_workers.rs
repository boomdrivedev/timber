//! timber's own `cloudflare_workers` adapter, a definition timber ships
//! with no code, read by the one reader as a host's or a repository's is,
//! and bound on every host by its name: a site deployed to a Worker with
//! static files, in the site's folder of the checkout at the version's
//! revision, once the site's packages are installed from its own lockfile
//! ([`super::packages`]). Its apply unpacks the
//! version's archive into a folder of the operation's own, and runs
//! `bun x --bun wrangler deploy --assets <folder> --tag <version>
//! --message <index>`; the site's Wrangler configuration names the Worker
//! and its custom domains. Its last run marks the deploy finished, with a
//! deployment whose message is `converged <index>`, since wrangler
//! attaches the domains after it moves the traffic. Its read answers the
//! index and the time of a latest deployment that holds that mark, and
//! refuses any other, asked of the wrangler the lockfile fixes. The mark
//! and the read are each a script of bun's in the definition, which
//! `tests/end_to_end/cloudflare_workers_script.rs` runs. No run reads the
//! host's own Cloudflare or Wrangler settings, and each credential is
//! handed by value in the variable the installation names
//! (timber-meets-each-system-through-an-adapter,
//! timber-ships-an-adapter-for-each-place-a-site-is-served,
//! timber-keeps-no-credential).

/// The adapter's name.
pub const NAME: &str = "cloudflare_workers";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("cloudflare_workers.toml");

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    use serde_json::{json, Value};
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Digest, Given, Installation, InstallationName,
        OutputName, OutputSetting, RepositoryName, Running, SeamError, Target,
    };

    use super::super::definition::{Handed, Kind, Typed};
    use super::super::packages::Installer;
    use super::super::tests::{git_at, locked, publish, refused};
    use super::super::Adapter;
    use super::*;
    use crate::credentials::file::stand_in::given as handing;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call, Ran};
    use crate::profiles::target::shipped;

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
        let (archive, folder) = (
            &definition.settings["archive"],
            &definition.settings["folder"],
        );
        assert_eq!((archive.kind, folder.kind), (Kind::Output, Kind::String));
        assert_eq!(
            archive.default,
            Some(Typed::Output(OutputName::new("{{component}}.tar.gz")))
        );
        assert_eq!(definition.credentials, Some(Handed::Value));
        assert!(definition.at_revision);
        assert_eq!(definition.packages, Some(Installer::Bun));
        assert!(definition.code.is_none());
        let read = definition.read.expect("the definition names a read");
        assert_eq!(read.run.len(), 1);
        assert_eq!((read.index.as_str(), read.at.as_str()), ("/index", "/at"));
    }

    /// What the core hands each operation: `CLOUDFLARE_SITES`, the token
    /// and a newline.
    fn given() -> Given {
        handing(&[("CLOUDFLARE_SITES", &format!("{TOKEN}\n"))])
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
            "credentials": { "CLOUDFLARE_API_TOKEN": "CLOUDFLARE_SITES" },
        })
    }

    /// The target over timber's own definition in `checkout`, through
    /// `store`.
    fn target(store: &FakeStore, checkout: &Path) -> Adapter {
        let definition = shipped()
            .unwrap()
            .into_iter()
            .find(|d| d.name == NAME)
            .unwrap();
        Adapter::new(
            definition,
            checkout,
            Ok(RepositoryName {
                owner: "boomdrivedev".into(),
                name: "timber".into(),
            }),
            crate::profiles::target::one_store(store.clone()),
        )
    }

    /// A program of `name` that exits 0 printing nothing.
    fn quiet(name: &str) -> StandIn {
        StandIn::new(name, |_: &Call| Ok(Ran::exited(0, "", "")))
    }

    /// When the stand-in's mark was made, as Cloudflare writes it.
    const MARKED: &str = "2026-12-22T21:09:00.5Z";

    /// A site as a stand-in `bun` keeps it: the mark's script, handed the
    /// index, keeps it, and the read's, handed nothing, prints it with
    /// [`MARKED`], or the read's words where there is none.
    fn site() -> StandIn {
        let mark: Rc<RefCell<Option<String>>> = Rc::default();
        StandIn::new("bun", move |call: &Call| {
            let args = call.args_text();
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            Ok(match args.as_slice() {
                ["-e", _, index] => {
                    *mark.borrow_mut() = Some(index.to_string());
                    Ran::exited(0, "", "")
                }
                ["-e", _] => match &*mark.borrow() {
                    Some(index) => {
                        Ran::exited(0, json!({ "index": index, "at": MARKED }).to_string(), "")
                    }
                    None => Ran::exited(2, "", "the latest deployment has no message\n"),
                },
                _ => Ran::exited(0, "", ""),
            })
        })
    }

    /// The text of the script a run of the definition holds.
    fn script(run: &[String]) -> &str {
        assert_eq!(&run[..2], ["bun", "-e"]);
        &run[2]
    }

    #[test]
    fn a_site_is_deployed_from_its_folder_at_the_versions_revision() {
        let store = FakeStore::new();
        let bun = quiet("bun");
        let mkdir = quiet("mkdir");
        let tar = quiet("tar");
        let _git = git_at("r2", "");
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        target
            .apply(&live(site_table()), &version, &given())
            .unwrap();

        let folder = checkout.path().join("site");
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
        let mark = script(target.definition().apply.last().unwrap());
        assert_eq!(
            buns,
            [
                vec!["install", "--frozen-lockfile", "--ignore-scripts"],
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
                vec!["-e", mark, index.as_str()],
            ]
        );
        for call in bun.calls().iter().chain(&tars).chain(&mkdir.calls()) {
            assert_eq!(call.dir.as_deref(), Some(folder.as_path()));
        }
    }

    // Requirement: The cloudflare_workers adapter's archive names one output

    #[test]
    fn an_archive_that_is_a_path_runs_nothing() {
        let store = FakeStore::new();
        let bun = quiet("bun");
        let git = git_at("r2", "");
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        let mut table = site_table();
        table["archive"] = json!("../site.tar.gz");
        match target.apply(&live(table), &version, &given()) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.what, "setting archive of installation live of site");
                let said = u.said.unwrap_or_default();
                assert!(said.contains("\"../site.tar.gz\""), "{said}");
            }
            other => panic!("the apply answered {other:?}"),
        }
        assert!(bun.calls().is_empty() && git.calls().is_empty());
    }

    #[test]
    fn a_version_without_the_archive_runs_nothing() {
        let store = FakeStore::new();
        let bun = quiet("bun");
        let _git = git_at("r2", "");
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        let version = publish(&store, Some("r2"), &[("docs.tar.gz", "the docs")], &[]);
        let said = refused(target.apply(&live(site_table()), &version, &given()));
        assert!(
            said.contains("version 1.2.0") && said.contains("site.tar.gz"),
            "{said}"
        );
        assert!(bun.calls().is_empty());
        assert_eq!(
            target.outputs(&live(site_table())),
            Ok(vec![OutputSetting {
                key: "archive".into(),
                required: false,
                names: vec![OutputName::new("site.tar.gz")],
            }])
        );
    }

    #[test]
    fn a_lockfile_that_does_not_match_stops_the_apply() {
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
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        let said = refused(target.apply(&live(site_table()), &version, &given()));
        assert!(said.contains("lockfile is frozen"), "{said}");
        assert_eq!(bun.calls().len(), 1);
        assert!(tar.calls().is_empty());
        assert!(mkdir.calls().is_empty());
    }

    #[test]
    fn a_deploy_that_fails_is_not_marked() {
        let store = FakeStore::new();
        let bun = StandIn::new("bun", |call: &Call| {
            Ok(match call.args_text()[0].as_str() {
                "x" => Ran::exited(1, "", "the custom domain is taken\n"),
                _ => Ran::exited(0, "", ""),
            })
        });
        let _mkdir = quiet("mkdir");
        let _tar = quiet("tar");
        let _git = git_at("r2", "");
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        match target.apply(&live(site_table()), &version, &given()) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.said.as_deref(), Some("the custom domain is taken"));
            }
            other => panic!("the apply answered {other:?}"),
        }
        let first: Vec<String> = bun
            .calls()
            .iter()
            .map(|c| c.args_text()[0].clone())
            .collect();
        assert_eq!(first, ["install", "x"]);
    }

    #[test]
    fn a_checkout_at_another_revision_deploys_nothing() {
        let store = FakeStore::new();
        let bun = quiet("bun");
        let _git = git_at("r3", "");
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        match target.apply(&live(site_table()), &version, &given()) {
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
        let store = FakeStore::new();
        let bun = site();
        let _mkdir = quiet("mkdir");
        let _tar = quiet("tar");
        let _git = git_at("r2", "");
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        let host = [
            ("CLOUDFLARE_ACCOUNT_ID", "the host's account"),
            ("CLOUDFLARE_API_TOKEN", "the host's token"),
            ("CF_API_TOKEN", "the host's old token"),
            ("WRANGLER_LOG", "debug"),
        ];
        under_env(&host, || {
            target
                .apply(&live(site_table()), &version, &given())
                .unwrap();
            target.current(&live(site_table()), &given()).unwrap();
        });
        assert_eq!(bun.calls().len(), 5);
        for call in bun.calls() {
            assert_eq!(call.var("CLOUDFLARE_ACCOUNT_ID"), None);
            assert_eq!(call.var("CF_API_TOKEN"), None);
            assert_eq!(call.var("WRANGLER_LOG"), None);
            let installs = call.args_text()[0] == "install";
            assert_eq!(
                call.var("CLOUDFLARE_API_TOKEN"),
                (!installs).then_some(OsStr::new(TOKEN))
            );
            assert_eq!(call.var("WRANGLER_SEND_METRICS"), Some(OsStr::new("false")));
            let config = call.var("XDG_CONFIG_HOME").map(PathBuf::from);
            assert!(
                config.is_some_and(|c| c.ends_with("config")),
                "XDG_CONFIG_HOME is no folder of the operation's own"
            );
        }
    }

    #[test]
    fn current_and_report_read_the_mark_a_finished_deploy_leaves() {
        let store = FakeStore::new();
        let bun = site();
        let _mkdir = quiet("mkdir");
        let _tar = quiet("tar");
        let _git = git_at("r2", "");
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
        target
            .apply(&live(site_table()), &version, &given())
            .unwrap();
        let applied = bun.calls().len();
        let index: Digest = version.index().clone();
        assert_eq!(
            target.current(&live(site_table()), &given()),
            Ok(index.clone())
        );
        assert_eq!(
            target.report(&live(site_table()), &given()),
            Ok(Running {
                digest: index,
                converged_at: MARKED.into(),
                note: None,
            })
        );
        let read = target.definition().read.as_ref().unwrap();
        let asked = [
            vec!["install", "--frozen-lockfile", "--ignore-scripts"],
            vec!["-e", script(&read.run[0])],
        ];
        let calls = bun.calls();
        let reads: Vec<Vec<String>> = calls[applied..].iter().map(Call::args_text).collect();
        assert_eq!(reads, [asked.clone(), asked].concat());
        for call in &calls[applied..] {
            assert_eq!(
                call.dir.as_deref(),
                Some(checkout.path().join("site").as_path())
            );
        }
    }

    #[test]
    fn a_site_with_no_mark_is_unread_in_the_reads_words() {
        let _bun = site();
        let checkout = locked("site");
        let target = target(&FakeStore::new(), checkout.path());
        for answer in [
            target.current(&live(site_table()), &given()).map(drop),
            target.report(&live(site_table()), &given()).map(drop),
        ] {
            match answer {
                Err(SeamError::Unreadable(u)) => assert_eq!(
                    u.said.as_deref(),
                    Some("the latest deployment has no message")
                ),
                other => panic!("the read answered {other:?}"),
            }
        }
    }
}
