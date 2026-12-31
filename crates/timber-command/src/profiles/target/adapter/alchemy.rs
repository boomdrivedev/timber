//! timber's own `alchemy` adapter, a definition timber ships, read by the
//! one reader as a host's or a repository's is, and bound on every host by
//! its name: a stage of an Alchemy program, deployed with `alchemy deploy
//! <program> --stage <stage>` in the program's folder of the checkout at
//! the version's revision, once the program's packages are installed from
//! its own lockfile ([`super::packages`]), which in a terminal shows its plan and asks the
//! person there, and with no terminal, as in a job, is given `--yes`; and
//! read with `alchemy state read
//! <stack>/<stage>/output`. The program returns `timber`, holding
//! `TIMBER_INDEX` as `index` and `TIMBER_AT` as `at`, among its stack's
//! outputs. No run reads the host's own Alchemy or Cloudflare settings:
//! `ALCHEMY_HOME` is the operation's empty folder, and each credential is
//! handed by value in the variable the installation names
//! (timber-meets-each-system-through-an-adapter, timber-keeps-no-credential).

use timber_seams::{Installation, SeamError, SeamResult, TargetPlace};

use super::runs::Operation;
use super::table::{parts, Table};

/// The adapter's name.
pub const NAME: &str = "alchemy";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("alchemy.toml");

/// The stage of the stack, by which a deploy finds what it replaces. Alchemy
/// takes no `/` in one, which the channel of each branch holds. The deploy is of
/// the program alone, which names its stack itself, so two tables of one program
/// and stage meet though `stack`, by which the stage is read, says two.
pub fn place(_: &Installation, table: &Table) -> Option<TargetPlace> {
    let stage = table.string("stage");
    let not_taken = stage
        .contains('/')
        .then(|| format!("its stage fills to {stage}, and Alchemy takes no / in a stage"));
    let program = format!("{}/{}", table.string("folder"), table.string("program"));
    let program = parts(&program).join("/");
    Some(TargetPlace {
        place: format!("the stage {stage} of the stack {}", table.string("stack")),
        also: Some(format!("the stage {stage} of the program {program}")),
        setting: Some("stage".into()),
        holds_the_channel: true,
        not_taken,
    })
}

/// Whether Alchemy's state holds no such stage. A read of an output that no
/// deploy recorded prints `null`, which a stage whose first deploy stopped
/// half way answers too, so the state is then asked for the stage itself.
pub fn nothing(operation: &Operation<'_>, read: &SeamResult<Vec<u8>>) -> bool {
    if !matches!(read, Ok(printed) if printed.trim_ascii() == b"null") {
        return false;
    }
    let table = operation.runs.table;
    let stage = format!("{}/{}", table.string("stack"), table.string("stage"));
    let program = table.string("program");
    let list = ["alchemy", "state", "list", &stage, "--config", program];
    let listed = operation.run(&[list.map(String::from).to_vec()], None);
    let missing = format!("{stage}: path does not exist");
    matches!(listed, Err(SeamError::Unreadable(u))
        if u.ended.is_some() && u.said.as_ref().is_some_and(|said| said.contains(&missing)))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    use serde_json::{json, Value};
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Given, Installation, InstallationName,
        RepositoryName, SeamError, Target,
    };

    use super::super::definition::Handed;
    use super::super::packages::Installer;
    use super::super::tests::{git_at, locked, publish};
    use super::super::Adapter;
    use super::*;
    use crate::credentials::file::stand_in::given as handing;
    use crate::profiles::run::stand_in::{at_terminal, StandIn};
    use crate::profiles::run::{under_env, Call, Ran};
    use crate::profiles::target::shipped;

    const TOKEN: &str = "cf-token-1a2b3c";
    const NEVER: &str = "control-plane/production: path does not exist\n";

    #[test]
    fn the_shipped_definition_reads() {
        let shipped = shipped().unwrap();
        let alchemy = shipped
            .iter()
            .find(|d| d.name == NAME)
            .expect("timber ships alchemy");
        assert_eq!(alchemy.origin, "timber's own alchemy");
        let settings: Vec<&str> = alchemy.settings.keys().map(String::as_str).collect();
        assert_eq!(settings, ["folder", "program", "stack", "stage"]);
        assert_eq!(alchemy.settings["stage"].default, None);
        assert_eq!(alchemy.credentials, Some(Handed::Value));
        assert!(alchemy.at_revision);
        assert_eq!(alchemy.packages, Some(Installer::Bun));
    }

    /// What the core hands each operation: `CF_PRODUCTION`, the token and
    /// a newline.
    fn given() -> Given {
        handing(&[("CF_PRODUCTION", &format!("{TOKEN}\n"))])
    }

    /// The installation `production` of `control-plane`, its table `table`.
    fn production(table: Value) -> Installation {
        Installation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(
                Some(ComponentName::new("control-plane")),
                ChannelName::new("stable"),
            ),
            waits: false,
            settings: table,
        }
    }

    /// A stage as a stand-in `alchemy` keeps it: a deploy keeps
    /// `TIMBER_INDEX` and `TIMBER_AT`, and `state read` prints the stack's
    /// output holding them, or `null` for a stage never deployed, which
    /// `state list` does not know.
    fn alchemy() -> StandIn {
        let stage: Rc<RefCell<Option<(String, String)>>> = Rc::default();
        StandIn::new("alchemy", move |call: &Call| {
            let var = |name| call.var(name).unwrap().to_string_lossy().into_owned();
            Ok(match call.args_text()[0].as_str() {
                "deploy" => {
                    *stage.borrow_mut() = Some((var("TIMBER_INDEX"), var("TIMBER_AT")));
                    Ran::exited(0, "", "")
                }
                _ => match &*stage.borrow() {
                    Some((index, at)) => Ran::exited(
                        0,
                        json!({
                            "url": "https://app.example.com",
                            "timber": { "index": index, "at": at },
                        })
                        .to_string(),
                        "",
                    ),
                    None if call.args_text()[1] == "list" => Ran::exited(1, "", NEVER),
                    None => Ran::exited(0, "null\n", ""),
                },
            })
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
                owner: "acme".into(),
                name: "control-plane".into(),
            }),
            crate::profiles::target::one_store(store.clone()),
        )
        .shipped(place, Some(nothing))
    }

    // Scenario: A stage never deployed

    #[test]
    fn nothing_is_live_only_where_alchemys_state_holds_no_such_stage() {
        let _bun = StandIn::quiet("bun");
        let checkout = locked(".");
        let target = target(&FakeStore::new(), checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let never = alchemy();
        let current = target.current(&installation, &given());
        assert!(matches!(current, Err(SeamError::Absent(_))), "{current:?}");
        let asked: Vec<Vec<String>> = never.calls().iter().map(Call::args_text).collect();
        assert_eq!(
            asked[1],
            [
                "state",
                "list",
                "control-plane/production",
                "--config",
                "alchemy.run.ts"
            ]
        );
        drop(never);

        // A deploy that stopped half way leaves resources and no output, and
        // a store that does not answer says nothing of the stage.
        for (read, list) in [
            (
                Ran::exited(0, "null\n", ""),
                Ran::exited(0, "control-plane/production/worker\n", ""),
            ),
            (
                Ran::exited(0, "null\n", ""),
                Ran::exited(1, "", "fetch failed\n"),
            ),
            (
                Ran::exited(1, "", "fetch failed\n"),
                Ran::exited(1, "", NEVER),
            ),
        ] {
            let _alchemy = StandIn::new("alchemy", move |call: &Call| {
                let list_asked = call.args_text()[1] == "list";
                Ok(if list_asked {
                    list.clone()
                } else {
                    read.clone()
                })
            });
            let current = target.current(&installation, &given());
            assert!(
                matches!(current, Err(SeamError::Unreadable(_))),
                "{current:?}"
            );
        }
    }

    #[test]
    fn a_stage_alone_is_deployed_and_read_in_the_checkouts_root() {
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _git = git_at("r2", "");
        let bun = StandIn::quiet("bun");
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        target.apply(&installation, &version, &given()).unwrap();
        assert_eq!(
            target.current(&installation, &given()),
            Ok(version.index().clone())
        );
        let calls = alchemy.calls();
        let asked: Vec<Vec<String>> = calls.iter().map(Call::args_text).collect();
        assert_eq!(
            asked,
            [
                vec!["deploy", "alchemy.run.ts", "--stage", "production", "--yes"],
                vec![
                    "state",
                    "read",
                    "control-plane/production/output",
                    "--config",
                    "alchemy.run.ts"
                ],
            ]
        );
        for call in &calls {
            assert_eq!(call.dir.as_deref(), Some(checkout.path()));
        }
        // Once before the deploy, and once before the read, which loads the
        // program too.
        let installs = bun.calls();
        assert_eq!(installs.len(), 2);
        for install in &installs {
            assert_eq!(
                install.args_text(),
                ["install", "--frozen-lockfile", "--ignore-scripts"]
            );
            assert_eq!(install.dir.as_deref(), Some(checkout.path()));
        }
        let deploy = &calls[0];
        for variable in [
            "TIMBER_INDEX",
            "TIMBER_VERSION",
            "TIMBER_TAG",
            "TIMBER_FILES",
            "TIMBER_AT",
            "TIMBER_PROOF",
        ] {
            assert!(
                deploy.var(variable).is_some(),
                "the deploy saw no {variable}"
            );
        }
    }

    #[test]
    fn a_failed_install_deploys_nothing() {
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _bun = StandIn::new("bun", |_: &Call| {
            Ok(Ran::exited(1, "", "error: ConnectionRefused\n"))
        });
        let _git = git_at("r2", "");
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        match target.apply(&installation, &version, &given()) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.said.as_deref(), Some("error: ConnectionRefused"));
            }
            other => panic!("the apply answered {other:?}"),
        }
        assert!(alchemy.calls().is_empty());
    }

    #[test]
    fn in_a_terminal_the_deploy_asks_the_person_there_and_in_a_job_is_given_yes() {
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _git = git_at("r2", "");
        let _bun = StandIn::quiet("bun");
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        at_terminal(|| target.apply(&installation, &version, &given())).unwrap();
        at_terminal(|| target.current(&installation, &given())).unwrap();
        target.apply(&installation, &version, &given()).unwrap();
        let ran: Vec<(Vec<String>, bool)> = alchemy
            .calls()
            .iter()
            .map(|call| (call.args_text(), call.terminal))
            .collect();
        let deploy = |yes: &[&str]| -> Vec<String> {
            ["deploy", "alchemy.run.ts", "--stage", "production"]
                .iter()
                .chain(yes)
                .map(|arg| arg.to_string())
                .collect()
        };
        let read: Vec<String> = [
            "state",
            "read",
            "control-plane/production/output",
            "--config",
            "alchemy.run.ts",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(
            ran,
            [
                (deploy(&[]), true),
                (read, false),
                (deploy(&["--yes"]), false),
            ]
        );
    }

    #[test]
    fn a_program_in_a_folder_of_its_own_runs_there() {
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _git = git_at("r2", "");
        let _bun = StandIn::quiet("bun");
        let checkout = locked("workers/control-plane");
        let target = target(&store, checkout.path());
        let installation = production(json!({
            "stage": "staging",
            "folder": "workers/control-plane",
        }));
        let version = publish(&store, Some("r2"), &[], &[]);
        target.apply(&installation, &version, &given()).unwrap();
        target.report(&installation, &given()).unwrap();
        let folder = checkout.path().join("workers/control-plane");
        for call in alchemy.calls() {
            assert_eq!(call.dir.as_deref(), Some(folder.as_path()));
            assert!(call.args_text().contains(&"alchemy.run.ts".to_string()));
        }
    }

    #[test]
    fn no_run_reads_the_hosts_own_alchemy_or_cloudflare_settings() {
        let store = FakeStore::new();
        let seen: Rc<RefCell<Vec<(Call, Option<bool>)>>> = Rc::default();
        let kept = seen.clone();
        let _alchemy = StandIn::new("alchemy", move |call: &Call| {
            let home = call.var("ALCHEMY_HOME").map(PathBuf::from);
            let empty = home
                .and_then(|h| fs::read_dir(h).ok())
                .map(|mut d| d.next().is_none());
            kept.borrow_mut().push((call.clone(), empty));
            Ok(Ran::exited(1, "", NEVER))
        });
        let _git = git_at("r2", "");
        let _bun = StandIn::quiet("bun");
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let host = [
            ("ALCHEMY_PROFILE", "the host's"),
            ("ALCHEMY_STAGE", "the host's stage"),
            ("CLOUDFLARE_API_TOKEN", "the host's token"),
        ];
        let named = production(json!({
            "stage": "production",
            "credentials": { "CLOUDFLARE_API_TOKEN": "CF_PRODUCTION" },
        }));
        let unnamed = production(json!({ "stage": "production" }));
        under_env(&host, || {
            let _ = target.current(&named, &given());
            let _ = target.current(&unnamed, &given());
        });
        let seen = seen.borrow();
        let [(named, named_empty), (unnamed, unnamed_empty)] = seen.as_slice() else {
            panic!("alchemy ran {} times", seen.len())
        };
        for (call, empty) in [(named, named_empty), (unnamed, unnamed_empty)] {
            assert_eq!(call.var("ALCHEMY_PROFILE"), None);
            assert_eq!(call.var("ALCHEMY_STAGE"), None);
            assert_eq!(
                *empty,
                Some(true),
                "ALCHEMY_HOME is no empty folder of its own"
            );
            assert_eq!(
                call.var("ALCHEMY_TELEMETRY_DISABLED"),
                Some(OsStr::new("1"))
            );
        }
        assert_eq!(named.var("CLOUDFLARE_API_TOKEN"), Some(OsStr::new(TOKEN)));
        assert_eq!(unnamed.var("CLOUDFLARE_API_TOKEN"), None);
        assert_ne!(named.var("ALCHEMY_HOME"), unnamed.var("ALCHEMY_HOME"));
    }
}
