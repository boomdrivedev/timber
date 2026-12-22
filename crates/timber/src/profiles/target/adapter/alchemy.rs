//! timber's own `alchemy` adapter, a definition timber ships, read by the
//! one reader as a host's or a repository's is, and bound on every host by
//! its name: a stage of an Alchemy program, deployed with `alchemy deploy
//! <program> --stage <stage>` in the program's folder of the checkout at
//! the version's revision, which in a terminal shows its plan and asks the
//! person there, and with no terminal, as in a job, is given `--yes`; and
//! read with `alchemy state read
//! <stack>/<stage>/output`. The program returns `timber`, holding
//! `TIMBER_INDEX` as `index` and `TIMBER_AT` as `at`, among its stack's
//! outputs. No run reads the host's own Alchemy or Cloudflare settings:
//! `ALCHEMY_HOME` is the operation's empty folder, and each credential is
//! handed by value in the variable the installation names
//! (timber-meets-each-system-through-an-adapter, timber-keeps-no-credential).

/// The adapter's name.
pub const NAME: &str = "alchemy";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("alchemy.toml");

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    use serde_json::{json, Value};
    use tempfile::TempDir;
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Given, Installation, InstallationName,
        RepositoryName, Target,
    };

    use super::super::definition::Handed;
    use super::super::tests::{git_at, publish};
    use super::super::Adapter;
    use super::*;
    use crate::bindings::Credentials;
    use crate::profiles::run::stand_in::{at_terminal, StandIn};
    use crate::profiles::run::{under_env, Call, Ran};
    use crate::profiles::target::shipped;

    const CHECKOUT: &str = "/work/control-plane";
    const TOKEN: &str = "cf-token-1a2b3c";
    const NEVER: &str = "Error: no state at control-plane/production/output\n";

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
    }

    /// The host's credentials, `cf-production` a file holding the token
    /// and a newline, in `dir`.
    fn credentials(dir: &Path) -> Credentials {
        let file = dir.join("cf-production");
        fs::write(&file, format!("{TOKEN}\n")).unwrap();
        Credentials {
            file: PathBuf::from("/home/a/.config/timber/config.toml"),
            paths: [("cf-production".to_string(), file)].into(),
        }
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
    /// output holding them, or Alchemy's words for a stage never deployed.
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
                    None => Ran::exited(1, "", NEVER),
                },
            })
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
                owner: "acme".into(),
                name: "control-plane".into(),
            }),
            crate::profiles::target::one_store(store.clone()),
            credentials,
        )
    }

    #[test]
    fn a_stage_alone_is_deployed_and_read_in_the_checkouts_root() {
        let dir = TempDir::new().unwrap();
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _git = git_at("r2", "");
        let target = target(&store, &credentials(dir.path()));
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        target
            .apply(&installation, &version, &Given::none())
            .unwrap();
        assert_eq!(
            target.current(&installation, &Given::none()),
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
            assert_eq!(call.dir.as_deref(), Some(Path::new(CHECKOUT)));
        }
        let deploy = &calls[0];
        for variable in [
            "TIMBER_INDEX",
            "TIMBER_VERSION",
            "TIMBER_TAG",
            "TIMBER_FILES",
            "TIMBER_AT",
        ] {
            assert!(
                deploy.var(variable).is_some(),
                "the deploy saw no {variable}"
            );
        }
    }

    #[test]
    fn in_a_terminal_the_deploy_asks_the_person_there_and_in_a_job_is_given_yes() {
        let dir = TempDir::new().unwrap();
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _git = git_at("r2", "");
        let target = target(&store, &credentials(dir.path()));
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        at_terminal(|| target.apply(&installation, &version, &Given::none())).unwrap();
        at_terminal(|| target.current(&installation, &Given::none())).unwrap();
        target
            .apply(&installation, &version, &Given::none())
            .unwrap();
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
        let dir = TempDir::new().unwrap();
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _git = git_at("r2", "");
        let target = target(&store, &credentials(dir.path()));
        let installation = production(json!({
            "stage": "staging",
            "folder": "workers/control-plane",
        }));
        let version = publish(&store, Some("r2"), &[], &[]);
        target
            .apply(&installation, &version, &Given::none())
            .unwrap();
        target.report(&installation, &Given::none()).unwrap();
        let folder = Path::new(CHECKOUT).join("workers/control-plane");
        for call in alchemy.calls() {
            assert_eq!(call.dir.as_deref(), Some(folder.as_path()));
            assert!(call.args_text().contains(&"alchemy.run.ts".to_string()));
        }
    }

    #[test]
    fn no_run_reads_the_hosts_own_alchemy_or_cloudflare_settings() {
        let dir = TempDir::new().unwrap();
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
        let target = target(&store, &credentials(dir.path()));
        let host = [
            ("ALCHEMY_PROFILE", "the host's"),
            ("ALCHEMY_STAGE", "the host's stage"),
            ("CLOUDFLARE_API_TOKEN", "the host's token"),
        ];
        let named = production(json!({
            "stage": "production",
            "credentials": { "CLOUDFLARE_API_TOKEN": "cf-production" },
        }));
        let unnamed = production(json!({ "stage": "production" }));
        under_env(&host, || {
            let _ = target.current(&named, &Given::none());
            let _ = target.current(&unnamed, &Given::none());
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
