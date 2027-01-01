//! timber's own `cloudflare_workers` adapter, a definition timber ships
//! with no code, read by the one reader as a host's or a repository's is,
//! and bound on every host by its name: a site deployed to a Worker with
//! static files, in the site's folder of a worktree at the version's
//! revision, once the site's packages are installed from its own lockfile
//! ([`super::packages`]). Its apply and its read first refuse a site whose
//! packages hold no wrangler, and run no other. The apply unpacks the
//! version's archive into a folder of the operation's own, and runs
//! `bun x --no-install --bun wrangler deploy --assets <folder> --tag <version>
//! --message <index>`; the site's Wrangler configuration names the Worker
//! and its custom domains. Its last run marks the deploy finished, with a
//! deployment whose message is `converged <index>`, since wrangler
//! attaches the domains after it moves the traffic. Its read answers the
//! index and the time of a latest deployment that holds that mark, and
//! refuses any other, asked of the wrangler the lockfile fixes. A site whose
//! settings name a build command is refused before any run ([`super::wrangler`]). The mark
//! and the read are each a script of bun's in the definition, which
//! `tests/end_to_end/cloudflare_workers_script.rs` runs. No run reads the
//! host's own Cloudflare or Wrangler settings, and each credential is
//! handed by value in the variable the installation names
//! (timber-meets-each-system-through-an-adapter,
//! timber-ships-an-adapter-for-each-place-a-site-is-served,
//! timber-keeps-no-credential).
//!
//! Its `keys` say what the token must be allowed, and how `timber init` makes
//! one by Cloudflare's own `cf`, under a profile of timber's
//! (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->

use timber_seams::{Installation, SeamResult, TargetPlace};

use super::runs::Operation;
use super::table::{names_the_channel, parts, Table};

/// The adapter's name.
pub const NAME: &str = "cloudflare_workers";

/// Where timber's own definition of it is written, as an answer names it.
pub const ORIGIN: &str = "timber's own cloudflare_workers";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("cloudflare_workers.toml");

/// The Worker that the site's Wrangler configuration names. The configuration is
/// a file of the repository, which names no channel, so a `folder` that holds the
/// channel is told as written and gives no channel a Worker of its own. Another
/// folder's configuration can name the same Worker, so no setting says the place.
pub fn place(installation: &Installation, table: &Table) -> Option<TargetPlace> {
    let written = names_the_channel(installation, "folder");
    let folder = written.unwrap_or_else(|| table.string("folder"));
    let folder = match parts(folder).as_slice() {
        [] => "the checkout".to_string(),
        parts => parts.join("/"),
    };
    Some(TargetPlace {
        place: format!("the Worker that the Wrangler configuration in {folder} names"),
        also: None,
        setting: None,
        holds_the_channel: false,
        not_taken: None,
    })
}

/// How wrangler ends the words of an error that Cloudflare answers for a Worker
/// that the account does not hold. A key it does not take, an account that the
/// key does not reach and a network that fails each have other words.
const NO_WORKER: &str = "[code: 10007]";

/// Whether wrangler failed saying that the account it deploys to holds no such
/// Worker.
pub fn nothing(operation: &Operation<'_>, read: &SeamResult<Vec<u8>>) -> bool {
    read.is_err() && operation.failed_saying(NO_WORKER)
}

/// Whether `script`, one of the definition's, is the one that refuses a site whose
/// lockfile holds no wrangler.
#[cfg(test)]
pub(crate) fn checks(script: &str) -> bool {
    script.contains("lockfile holds no wrangler")
}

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

    use super::super::definition::{Definition, Handed, Kind, Typed};
    use super::super::making::encoded_in;
    use super::super::packages::Installer;
    use super::super::tests::{git_at, in_a_tree_of_its_own, locked, publish, refused};
    use super::super::Adapter;
    use super::*;
    use crate::credentials::file::stand_in::given as handing;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call, Ran};
    use crate::profiles::setup::making::tests::Bench;
    use crate::profiles::setup::making::{Known, Maker as _, Of};
    use crate::profiles::setup::Hidden;
    use crate::profiles::target::shipped;

    const TOKEN: &str = "cf-token-1a2b3c";

    /// The one key that the definition says how to make.
    const KEY: &str = "CLOUDFLARE_API_TOKEN";

    fn definition() -> Definition {
        let mut shipped = shipped().unwrap().into_iter();
        shipped.find(|it| it.name == NAME).expect("timber ships it")
    }

    fn the_key(definition: &Definition) -> Of<'_> {
        Of::Key(definition, KEY, &definition.making.keys[KEY])
    }

    fn known() -> Known {
        let known = [
            ("account", "acc1"),
            ("key_name", "timber acme/shop site/live KEY"),
        ];
        let known = known.map(|(name, value)| (name.to_string(), value.to_string()));
        Known::from(known)
    }

    /// Cloudflare's `cf`, over one account.
    fn cf(call: &Call) -> Ran {
        let args = call.args_text();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let printed = match args.as_slice() {
            ["accounts", "list", ..] => r#"[{"id":"acc1","name":"Acme"}]"#.to_string(),
            ["accounts", "tokens", "create", ..] => {
                json!({ "id": "t1", "value": TOKEN }).to_string()
            }
            _ => String::new(),
        };
        Ran::exited(0, printed, "")
    }

    /// Every run of the key's making and of its try, with a sign-in of the
    /// person's own in the shell.
    fn runs() -> Vec<Call> {
        let definition = definition();
        let of = the_key(&definition);
        let bench = Bench::new(&["npm"], cf);
        let shell = [
            (KEY, "old"),
            ("CF_API_TOKEN", "old"),
            ("WRANGLER_AUTH_URL", "https://old.example"),
            KEYCHAIN,
        ];
        bench.under(&shell, |programs| {
            programs.open(of).unwrap();
            let accounts = programs.accounts(of, &Known::new(), None).unwrap();
            assert_eq!(
                (accounts[0].id.as_str(), accounts[0].name.as_str()),
                ("acc1", "Acme")
            );
            let made = programs.make_key(of, &known()).unwrap();
            assert_eq!(made.secret(), TOKEN.as_bytes());
            assert_eq!(programs.close(), Vec::<String>::new());
            let new = Hidden::new(b"new".to_vec());
            programs.try_key(of, &known(), &new, false).unwrap();
        });
        let calls = bench.calls();
        // The first is npm's.
        calls.into_iter().skip(1).collect()
    }

    /// The one run of [`runs`] that begins with `words`.
    fn run_of(words: &[&str]) -> Call {
        let mut of = runs().into_iter().filter(|call| {
            call.args_text()
                .starts_with(&words.iter().map(ToString::to_string).collect::<Vec<_>>())
        });
        let one = of.next().expect("the run");
        assert!(of.next().is_none(), "{words:?} ran twice");
        one
    }

    // Requirement: The cloudflare_workers adapter says what its key must be allowed

    #[test]
    fn key_is_made_on_a_page_that_holds_its_right_and_its_name() {
        let definition = definition();
        let words = &definition.making.keys[KEY].words;
        assert_eq!(words.provider, "Cloudflare");
        assert_eq!(words.rights, "Workers Scripts Write, on one account");
        let page = encoded_in(words.page.as_deref().unwrap(), &known());
        let page = url::Url::parse(&page).unwrap();
        assert_eq!(
            (page.scheme(), page.host_str()),
            ("https", Some("dash.cloudflare.com"))
        );
        let held: std::collections::BTreeMap<_, _> = page.query_pairs().into_owned().collect();
        assert_eq!(held["to"], "/:account/api-tokens");
        assert_eq!(held["name"], "timber acme/shop site/live KEY");
        let rights: Value = serde_json::from_str(&held["permissionGroupKeys"]).unwrap();
        assert_eq!(
            rights,
            json!([{ "key": "workers_scripts", "type": "edit" }])
        );
    }

    // Requirement: The cloudflare_workers adapter makes its key with that right alone

    #[test]
    fn key_has_one_permission_on_the_one_account() {
        let args = run_of(&["accounts", "tokens", "create"]).args_text();
        let given = |option: &str| {
            let at: Vec<usize> = (0..args.len()).filter(|at| args[*at] == option).collect();
            assert_eq!(at.len(), 1, "{option} in {args:?}");
            args[at[0] + 1].clone()
        };
        assert_eq!(given("--name"), "timber acme/shop site/live KEY");
        let policies: Value = serde_json::from_str(&given("--policies")).unwrap();
        assert_eq!(
            policies,
            json!([{
                "effect": "allow",
                "permission_groups": [{ "id": "e086da7e2179491d91ee5f35b3ca210a" }],
                "resources": { "com.cloudflare.api.account.acc1": "*" },
            }])
        );
    }

    // Requirement: The cloudflare_workers adapter signs in under a profile of timber's

    #[test]
    fn key_is_made_under_timbers_own_profile_with_three_scopes() {
        let calls = runs();
        let name = calls[0].args_text()[2].clone();
        assert!(
            name.starts_with("timber-init-") && name.len() > 20,
            "{name}"
        );
        let runs: Vec<String> = calls
            .iter()
            .map(|call| call.args_text().join(" "))
            .collect();
        assert_eq!(
            runs[0],
            format!("auth create {name} --scopes account:read account_api_tokens:create workers-scripts.write")
        );
        assert_eq!(runs[1], format!("accounts list --profile {name}"));
        assert!(runs[2].starts_with(&format!("accounts tokens create --profile {name} ")));
        assert_eq!(runs[3], format!("auth delete {name}"));
        assert_eq!(runs[4], "workers scripts search");
        assert_eq!(runs.len(), 5);
    }

    // Requirement: The cloudflare_workers adapter's key is made with nothing of the shell's

    /// That `call` sees no variable of Cloudflare's but those of `set`.
    fn sees_alone(call: &Call, set: &[(&str, &str)]) {
        let begins = ["CLOUDFLARE_", "CF_", "WRANGLER_"];
        let mut seen: Vec<(String, String)> = call
            .env
            .iter()
            .map(|(name, value)| (name.to_string_lossy(), value.to_string_lossy()))
            .filter(|(name, _)| begins.iter().any(|begin| name.starts_with(begin)))
            .map(|(name, value)| (name.into_owned(), value.into_owned()))
            .collect();
        seen.sort();
        let set: Vec<(String, String)> = set
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        assert_eq!(seen, set, "{:?}", call.args_text());
    }

    const ACCOUNT: (&str, &str) = ("CLOUDFLARE_ACCOUNT_ID", "acc1");

    /// The person's word that `cf` keeps no sign-in in a plain file.
    const KEYCHAIN: (&str, &str) = ("CLOUDFLARE_AUTH_USE_KEYRING", "true");

    #[test]
    fn shell_is_unseen_by_the_runs_of_the_session() {
        sees_alone(&run_of(&["auth", "create"]), &[KEYCHAIN]);
        sees_alone(&run_of(&["auth", "delete"]), &[KEYCHAIN]);
    }

    #[test]
    fn shell_is_unseen_by_the_run_that_lists_the_accounts() {
        sees_alone(&run_of(&["accounts", "list"]), &[KEYCHAIN]);
    }

    #[test]
    fn shell_is_unseen_by_the_run_that_makes_the_key() {
        sees_alone(
            &run_of(&["accounts", "tokens", "create"]),
            &[ACCOUNT, KEYCHAIN],
        );
    }

    #[test]
    fn shell_is_unseen_by_the_try_which_sees_the_new_key() {
        sees_alone(
            &run_of(&["workers", "scripts", "search"]),
            &[ACCOUNT, (KEY, "new"), KEYCHAIN],
        );
    }

    #[test]
    fn the_shipped_definition_reads() {
        let definition = shipped()
            .unwrap()
            .into_iter()
            .find(|d| d.name == NAME)
            .expect("timber ships cloudflare_workers");
        assert_eq!(definition.origin, ORIGIN);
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
        assert!(checks(script(&read.run[0])));
        assert_eq!(read.run.len(), 2);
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
        .shipped(place, Some(nothing))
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
                ["-e", script] if checks(script) => Ran::exited(0, "", ""),
                ["-e", _] => match &*mark.borrow() {
                    Some(index) => {
                        Ran::exited(0, json!({ "index": index, "at": MARKED }).to_string(), "")
                    }
                    None => Ran::exited(
                        2,
                        "",
                        "cloudflare_workers: the latest deployment has no message\n",
                    ),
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

    // Requirement: The cloudflare_workers adapter runs the wrangler of the lockfile alone

    /// The runs that ask wrangler themselves too, in a script.
    #[test]
    fn no_run_has_bun_get_a_wrangler() {
        let definition = definition();
        let read = definition.read.unwrap();
        let runs = definition.apply.iter().chain(&read.run).flatten();
        let words: Vec<&str> = runs.map(String::as_str).collect();
        let text = words.join(" ").replace(['"', ','], "");
        assert_eq!(text.matches("--bun wrangler").count(), 3);
        assert_eq!(text.matches("x --no-install --bun wrangler").count(), 3);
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
        let apply = &target.definition().apply;
        let (check, mark) = (script(&apply[0]), script(apply.last().unwrap()));
        assert!(checks(check), "{check}");
        assert_eq!(
            buns,
            [
                vec!["install", "--frozen-lockfile", "--ignore-scripts"],
                vec!["-e", check],
                vec![
                    "x",
                    "--no-install",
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
            in_a_tree_of_its_own(call.dir.as_deref(), "site");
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
                let said = u.said.unwrap();
                assert!(said.starts_with("the custom domain is taken\n"), "{said}");
            }
            other => panic!("the apply answered {other:?}"),
        }
        let first: Vec<String> = bun
            .calls()
            .iter()
            .map(|c| c.args_text()[0].clone())
            .collect();
        assert_eq!(first, ["install", "-e", "x"]);
    }

    // Requirement: No answer shows a script

    #[test]
    fn a_script_that_fails_is_named_and_not_shown() {
        let store = FakeStore::new();
        let _bun = StandIn::new("bun", |call: &Call| {
            let args = call.args_text();
            Ok(match args[0].as_str() {
                "-e" if !checks(&args[1]) => {
                    Ran::exited(2, "", "cloudflare_workers: another version\n")
                }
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
                assert_eq!(u.what, format!("bun -e <script> {}", version.index()));
                let said = u.said.unwrap_or_default();
                assert_eq!(
                    said.lines().next(),
                    Some("cloudflare_workers: another version")
                );
                assert!(!said.contains("const "), "{said}");
            }
            other => panic!("the apply answered {other:?}"),
        }
    }

    #[test]
    fn a_checkout_given_at_another_revision_deploys_nothing() {
        let store = FakeStore::new();
        let bun = quiet("bun");
        let _git = git_at("r3", "");
        let checkout = locked("site");
        let target = target(&store, checkout.path());
        target.run_in(Some(checkout.path()));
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

    // Requirement: The cloudflare_workers adapter builds nothing

    /// Refused before the first read, which would be handed the key, in the checkout
    /// as it landed and in a worktree, and again by an apply that no read began.
    #[test]
    fn a_site_whose_settings_name_a_build_command_runs_nothing() {
        const BUILDS: &str = "{ // ours\n \"build\": { \"command\": \"bun run build\" } }";
        for head in ["r2", "r3"] {
            let store = FakeStore::new();
            let (bun, mkdir, tar) = (quiet("bun"), quiet("mkdir"), quiet("tar"));
            let _git = git_at(head, "");
            let checkout = locked("site");
            std::fs::write(checkout.path().join("site/wrangler.jsonc"), BUILDS).unwrap();
            let target = target(&store, checkout.path());
            let version = publish(&store, Some("r2"), &[("site.tar.gz", "the site")], &[]);
            let live = live(site_table());
            for answer in [
                target.starts(&live, &version, &given()),
                target.apply(&live, &version, &given()),
            ] {
                let said = refused(answer);
                let words = "site/wrangler.jsonc names build.command, and a deploy builds nothing";
                assert!(said.contains(words), "{said}");
            }
            for program in [bun, mkdir, tar] {
                assert!(program.calls().is_empty(), "{:?} ran", program.program());
            }
        }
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
        assert_eq!(bun.calls().len(), 7);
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
        target.ended();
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
            vec!["-e", script(&read.run[1])],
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
    fn nothing_is_live_only_where_cloudflare_names_no_such_worker() {
        let checkout = locked("site");
        let target = target(&FakeStore::new(), checkout.path());
        let current = |words: &'static str| {
            let _bun = StandIn::new("bun", move |call: &Call| {
                let install = call.args_text()[0] == "install";
                Ok(Ran::exited(if install { 0 } else { 1 }, "", words))
            });
            target.current(&live(site_table()), &given())
        };
        let absent = current("This Worker does not exist on your account. [code: 10007]\n");
        assert!(matches!(absent, Err(SeamError::Absent(_))), "{absent:?}");
        for (words, first) in [
            (
                "Authentication error [code: 10000]\n",
                "Authentication error [code: 10000]",
            ),
            (
                "Could not route to /accounts/x, perhaps your object identifier is invalid? \
                 [code: 7003]\n",
                "Could not route to /accounts/x",
            ),
            ("\u{1b}[31mfetch failed\u{1b}[0m\n", "fetch failed ("),
            ("", "exit"),
        ] {
            match current(words) {
                Err(SeamError::Unreadable(u)) => {
                    let said = u.said.unwrap();
                    assert!(said.contains(first), "{said}");
                    assert!(said.contains("check the installation's key"), "{said}");
                    // What the test's own shell has held back follows on a line.
                    let own = said.split("\ntimber held back").next();
                    assert_eq!(own.unwrap().lines().count(), 1, "{said}");
                    assert_eq!(u.what, "what installation live of site runs");
                }
                other => panic!("{words}: {other:?}"),
            }
        }
    }

    /// The key `1000` is in the code that says so.
    #[test]
    fn a_first_deploy_is_known_though_a_key_is_in_cloudflares_words() {
        let absent = std::thread::spawn(|| {
            timber_seams::keep_out_of_words(b"1000");
            let checkout = locked("site");
            let target = target(&FakeStore::new(), checkout.path());
            let _bun = StandIn::new("bun", |call: &Call| {
                let install = call.args_text()[0] == "install";
                Ok(Ran::exited(if install { 0 } else { 1 }, "", NO_WORKER))
            });
            target.current(&live(site_table()), &given())
        });
        let absent = absent.join().unwrap();
        assert!(matches!(absent, Err(SeamError::Absent(_))), "{absent:?}");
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
                    // What the test's own shell has held back follows.
                    u.said.unwrap_or_default().lines().next(),
                    Some("cloudflare_workers: the latest deployment has no message")
                ),
                other => panic!("the read answered {other:?}"),
            }
        }
    }
}
