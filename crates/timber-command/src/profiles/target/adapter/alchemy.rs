//! timber's own `alchemy` adapter, a definition timber ships, read by the
//! one reader as a host's or a repository's is, and bound on every host by
//! its name: a stage of an Alchemy program, deployed with `alchemy deploy
//! <program> --stage <stage>` in the program's folder of a worktree at
//! the version's revision, once the program's packages are installed from
//! its own lockfile ([`super::packages`]), by the Alchemy among them, which
//! shows its plan and asks where a person is at the terminal and gave no yes, and is
//! given `--yes` in every other run ([`Target::asks`](timber_seams::Target::asks)); and
//! read with `alchemy state read
//! <stack>/<stage>/output`. The program returns `timber`, holding
//! `TIMBER_INDEX` as `index` and `TIMBER_AT` as `at`, among its stack's
//! outputs. No run reads the host's own Alchemy or Cloudflare settings:
//! `ALCHEMY_HOME` is the operation's empty folder, and each credential is
//! handed by value in the variable the installation names. A program that keeps
//! its state in a folder is refused, since the worktree goes away
//! (timber-meets-each-system-through-an-adapter, timber-keeps-no-credential).

use serde_json::Value;
use timber_seams::{Installation, SeamResult, TargetPlace};

use super::answer::answer;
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
/// half way answers too, so the state is then asked for the stage itself. What is
/// printed before the `null` is no part of the answer.
pub fn nothing(operation: &Operation<'_>, read: &SeamResult<Vec<u8>>) -> bool {
    let is_null = |printed: &Vec<u8>| matches!(answer(printed), Ok(Value::Null));
    if !read.as_ref().is_ok_and(is_null) {
        return false;
    }
    let table = operation.runs.table;
    let stage = format!("{}/{}", table.string("stack"), table.string("stage"));
    let program = table.string("program");
    // Of the lockfile alone, since the run has the installation's key.
    let run = ["bun", "x", "--no-install", "--bun", "alchemy"];
    let list = [&run[..], &["state", "list", &stage, "--config", program]].concat();
    let listed = operation.run(&[list.into_iter().map(String::from).collect()], None);
    let missing = format!("{stage}: path does not exist");
    listed.is_err() && operation.failed_saying(&missing)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    use serde_json::json;
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Given, Installation, InstallationName,
        RepositoryName, SeamError, Target,
    };

    use super::super::definition::Handed;
    use super::super::packages::Installer;
    use super::super::tests::{git_at, in_a_tree_of_its_own, locked, publish};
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
        let state = alchemy.state.as_deref();
        assert_eq!(state, Some(".alchemy/state/{{stack}}/{{stage}}"));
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

    /// How a run of the program's own Alchemy begins.
    const OWN: [&str; 4] = ["x", "--no-install", "--bun", "alchemy"];

    /// The arguments that `call`, of `bun`, hands the program's own Alchemy; none
    /// where it runs something else.
    fn asked(call: &Call) -> Option<Vec<String>> {
        let args = call.args_text();
        args.starts_with(&OWN.map(String::from))
            .then(|| args[OWN.len()..].to_vec())
    }

    /// Each run of the program's own Alchemy that `bun` made, with what it was asked.
    fn ran(bun: &StandIn) -> Vec<(Call, Vec<String>)> {
        let calls = bun.calls().into_iter();
        calls
            .filter_map(|call| asked(&call).map(|args| (call, args)))
            .collect()
    }

    /// A stand-in `bun`, each run of the program's own Alchemy answered by `answer`,
    /// and anything else as done.
    fn alchemy_that(answer: impl Fn(&Call, &[String]) -> Ran + 'static) -> StandIn {
        StandIn::new("bun", move |call: &Call| {
            Ok(match asked(call) {
                Some(args) => answer(call, &args),
                None => Ran::exited(0, "", ""),
            })
        })
    }

    /// A stage as the program's Alchemy keeps it: a deploy keeps
    /// `TIMBER_INDEX` and `TIMBER_AT`, and `state read` prints the stack's
    /// output holding them, or `null` for a stage never deployed, which
    /// `state list` does not know.
    fn alchemy() -> StandIn {
        alchemy_saying("")
    }

    /// What Alchemy 2.0.0-beta.85 prints on its standard output before its answer,
    /// where the program keeps its state in Cloudflare's store and the key is in a
    /// variable, and then a line of the program's own.
    const SPOKEN: &str = "\
[10:00:00.000] INFO: Cloudflare: using environment variables (CLOUDFLARE_API_TOKEN).
\u{2022} Refreshing Cloudflare State Store credentials
\u{2713} Refreshing Cloudflare State Store credentials
\u{2022}   url:     https://store.example.workers.dev
{ a line of the program's own }
";

    /// [`alchemy`], which prints `words` before each answer.
    fn alchemy_saying(words: &'static str) -> StandIn {
        let stage: Rc<RefCell<Option<(String, String)>>> = Rc::default();
        alchemy_that(move |call, args| {
            let var = |name| call.var(name).unwrap().to_string_lossy().into_owned();
            match args[0].as_str() {
                "deploy" => {
                    *stage.borrow_mut() = Some((var("TIMBER_INDEX"), var("TIMBER_AT")));
                    Ran::exited(0, words, "")
                }
                _ => match &*stage.borrow() {
                    Some((index, at)) => {
                        let output = json!({
                            "url": "https://app.example.com",
                            "timber": { "index": index, "at": at },
                        });
                        Ran::exited(0, format!("{words}{output:#}\n"), "")
                    }
                    None if args[1] == "list" => Ran::exited(1, words, NEVER),
                    None => Ran::exited(0, format!("{words}null\n"), ""),
                },
            }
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

    /// The key is the stage's own name.
    #[test]
    fn a_first_deploy_is_known_though_a_key_is_in_alchemys_words() {
        let absent = std::thread::spawn(|| {
            timber_seams::keep_out_of_words(b"production");
            let checkout = locked(".");
            let target = target(&FakeStore::new(), checkout.path());
            let _never = alchemy();
            target.current(&production(json!({ "stage": "production" })), &given())
        });
        let absent = absent.join().unwrap();
        assert!(matches!(absent, Err(SeamError::Absent(_))), "{absent:?}");
    }

    #[test]
    fn nothing_is_live_only_where_alchemys_state_holds_no_such_stage() {
        let checkout = locked(".");
        let target = target(&FakeStore::new(), checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let never = alchemy();
        let current = target.current(&installation, &given());
        assert!(matches!(current, Err(SeamError::Absent(_))), "{current:?}");
        // Each run is of the program's own Alchemy, and none of another's.
        let asked: Vec<Vec<String>> = ran(&never).into_iter().map(|(_, args)| args).collect();
        assert_eq!(asked.len(), 2);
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
            let _alchemy = alchemy_that(move |_, args| match args[1] == "list" {
                true => list.clone(),
                false => read.clone(),
            });
            let current = target.current(&installation, &given());
            assert!(
                matches!(current, Err(SeamError::Unreadable(_))),
                "{current:?}"
            );
        }
    }

    #[test]
    fn a_stage_alone_is_deployed_and_read_in_the_root_of_its_revision() {
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _git = git_at("r2", "");
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        target.apply(&installation, &version, &given()).unwrap();
        let runs = target.report(&installation, &given()).unwrap();
        assert_eq!(&runs.digest, version.index());
        let ran = ran(&alchemy);
        let asked: Vec<Vec<String>> = ran.iter().map(|(_, args)| args.clone()).collect();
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
        for (call, _) in &ran {
            in_a_tree_of_its_own(call.dir.as_deref(), ".");
        }
        // Once before the deploy, and once before the read, which loads the
        // program too.
        let mut installs = alchemy.calls();
        installs.retain(|call| call.args_text()[0] == "install");
        assert_eq!(installs.len(), 2);
        for install in &installs {
            assert_eq!(
                install.args_text(),
                ["install", "--frozen-lockfile", "--ignore-scripts"]
            );
            in_a_tree_of_its_own(install.dir.as_deref(), ".");
        }
        let deploy = &ran[0].0;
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

    // Scenario: An Alchemy that speaks before its answer

    /// At each of the three calls: the read before a first deploy, the report after
    /// it, and the read of a next try, which finds the version live.
    #[test]
    fn what_alchemy_says_before_its_answer_is_no_part_of_it() {
        let store = FakeStore::new();
        let _alchemy = alchemy_saying(SPOKEN);
        let _git = git_at("r2", "");
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        let before = target.current(&installation, &given());
        target.apply(&installation, &version, &given()).unwrap();
        let report = target.report(&installation, &given());
        let next = target.current(&installation, &given());
        let live = version.index().clone();
        assert!(
            matches!(before, Err(SeamError::Absent(_)))
                && report.as_ref().map(|runs| &runs.digest) == Ok(&live)
                && next.as_ref() == Ok(&live),
            "before: {before:?}\nreport: {report:?}\nnext: {next:?}"
        );
    }

    #[test]
    fn a_failed_install_deploys_nothing() {
        let store = FakeStore::new();
        let alchemy = StandIn::new("bun", |_: &Call| {
            Ok(Ran::exited(1, "", "error: ConnectionRefused\n"))
        });
        let _git = git_at("r2", "");
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        match target.apply(&installation, &version, &given()) {
            Err(SeamError::Unreadable(u)) => {
                let said = u.said.unwrap();
                assert!(said.starts_with("error: ConnectionRefused\n"), "{said}");
            }
            other => panic!("the apply answered {other:?}"),
        }
        assert_eq!(alchemy.calls().len(), 1, "a run after the install");
    }

    /// What the command says decides, and never timber's own stdin, which is a
    /// terminal in each case.
    #[test]
    fn the_deploy_asks_a_person_who_is_there_and_is_given_yes_where_none_is() {
        let store = FakeStore::new();
        let alchemy = alchemy();
        let _git = git_at("r2", "");
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        at_terminal(|| {
            target.apply(&installation, &version, &given()).unwrap();
            target.asks(true);
            target.apply(&installation, &version, &given()).unwrap();
            target.current(&installation, &given()).unwrap();
            target.asks(false);
            target.apply(&installation, &version, &given()).unwrap();
        });
        let ran: Vec<(Vec<String>, bool)> = ran(&alchemy)
            .into_iter()
            .map(|(call, args)| (args, call.terminal))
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
                (deploy(&["--yes"]), false),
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
        let checkout = locked("workers/control-plane");
        let target = target(&store, checkout.path());
        let installation = production(json!({
            "stage": "staging",
            "folder": "workers/control-plane",
        }));
        let version = publish(&store, Some("r2"), &[], &[]);
        target.apply(&installation, &version, &given()).unwrap();
        target.report(&installation, &given()).unwrap();
        let ran = ran(&alchemy);
        assert_eq!(ran.len(), 2);
        for (call, args) in ran {
            in_a_tree_of_its_own(call.dir.as_deref(), "workers/control-plane");
            assert!(args.contains(&"alchemy.run.ts".to_string()));
        }
    }

    /// Where Alchemy's own store on a disk keeps the stage that [`production`] names.
    const STATE: &str = ".alchemy/state/control-plane/production";

    /// A stand-in `alchemy` whose program keeps its state on the disk, as Alchemy
    /// does, beside its log, and whose deploy then exits with `code`.
    fn keeping_state(code: i32) -> StandIn {
        alchemy_that(move |call, args| {
            let dir = call.dir.clone().unwrap();
            fs::create_dir_all(dir.join(".alchemy/log")).unwrap();
            fs::write(dir.join(".alchemy/log/one.ndjson"), "{}").unwrap();
            let output = dir.join(STATE).join("__stack_output__.json");
            if args[0] == "deploy" {
                let var = |name| call.var(name).unwrap().to_string_lossy().into_owned();
                let timber = json!({ "index": var("TIMBER_INDEX"), "at": var("TIMBER_AT") });
                fs::create_dir_all(dir.join(STATE)).unwrap();
                fs::write(&output, json!({ "timber": timber }).to_string()).unwrap();
                return Ran::exited(code, "", "Error: no such zone\n");
            }
            match fs::read_to_string(&output) {
                Ok(held) => Ran::exited(0, held, ""),
                Err(_) => Ran::exited(1, "", NEVER),
            }
        })
    }

    /// The stage's state in the folder of the first run, as an answer writes it.
    fn state_of(alchemy: &StandIn) -> PathBuf {
        let dir = ran(alchemy)[0].0.dir.clone().unwrap();
        dir.join(STATE).components().collect()
    }

    fn refused(answer: Result<(), SeamError>) -> String {
        match answer {
            Err(SeamError::Refused(r)) => r.said.unwrap_or_default(),
            other => panic!("answered {other:?}, not refused"),
        }
    }

    /// The stage's state is in the checkout, or in the version's own commit, which
    /// the worktree is a copy of here: either is refused by its place, and nothing
    /// runs. The state of another stage, as a person's own, stops nothing.
    #[test]
    fn a_stage_whose_state_is_in_a_folder_is_refused_before_a_run() {
        let store = FakeStore::new();
        let _git = git_at("r3", "");
        let checkout = locked("app");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production", "folder": "app" }));
        let version = publish(&store, Some("r2"), &[], &[]);

        let alchemy = alchemy();
        let own = checkout.path().join("app/.alchemy/state/control-plane/dev");
        fs::create_dir_all(&own).unwrap();
        fs::write(own.join("one.json"), "{}").unwrap();
        target.apply(&installation, &version, &given()).unwrap();
        target.ended();
        let before = ran(&alchemy).len();

        let state = checkout.path().join("app").join(STATE);
        fs::create_dir_all(&state).unwrap();
        target.apply(&installation, &version, &given()).unwrap();
        target.ended();
        assert!(ran(&alchemy).len() > before, "an empty folder is no state");
        let before = ran(&alchemy).len();
        fs::write(state.join("__stack_output__.json"), "{}").unwrap();
        let said = refused(target.apply(&installation, &version, &given()));
        target.ended();
        for words in [STATE, "in a store that it reaches from anywhere"] {
            assert!(said.contains(words), "no {words:?} in {said}");
        }
        assert_eq!(ran(&alchemy).len(), before, "a program was run");
    }

    /// The deploy goes well, and its state is in the worktree alone: that stays,
    /// the report names it, and the next deploy, which would make the stage's
    /// resources a second time, is refused by its place.
    #[test]
    fn a_worktree_in_which_a_deploy_left_its_state_stays_and_is_named() {
        let store = FakeStore::new();
        let _git = git_at("r3", "");
        let alchemy = keeping_state(0);
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        target.apply(&installation, &version, &given()).unwrap();
        let report = target.report(&installation, &given()).unwrap();
        target.ended();
        let state = state_of(&alchemy);
        assert!(state.join("__stack_output__.json").is_file(), "it is gone");
        let note = report.note.expect("the report names the state");
        let store = state.ancestors().nth(2).unwrap();
        assert!(note.contains(&store.display().to_string()), "{note}");
        assert!(!note.contains('\n'), "{note}");

        let before = ran(&alchemy).len();
        let said = refused(target.apply(&installation, &version, &given()));
        target.ended();
        assert!(said.contains(&state.display().to_string()), "{said}");
        assert_eq!(ran(&alchemy).len(), before, "a program was run");
        assert!(state.join("__stack_output__.json").is_file(), "swept away");
    }

    #[test]
    fn a_deploy_that_fails_names_the_state_that_it_left() {
        let store = FakeStore::new();
        let _git = git_at("r3", "");
        let alchemy = keeping_state(1);
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        let said = match target.apply(&installation, &version, &given()) {
            Err(SeamError::Unreadable(u)) => u.said.unwrap_or_default(),
            other => panic!("the apply answered {other:?}"),
        };
        target.ended();
        let state = state_of(&alchemy);
        assert!(said.starts_with("Error: no such zone\n"), "{said}");
        let store = state.ancestors().nth(2).unwrap();
        assert!(said.contains(&store.display().to_string()), "{said}");
        assert!(state.is_dir(), "the state is gone");
    }

    /// Alchemy writes its log beside its state, whatever store a program has.
    #[test]
    fn a_worktree_that_holds_no_state_goes_away_with_the_log_in_it() {
        let store = FakeStore::new();
        let _git = git_at("r3", "");
        let alchemy = alchemy_that(|call, _| {
            let log = call.dir.clone().unwrap().join(".alchemy/log");
            fs::create_dir_all(&log).unwrap();
            fs::write(log.join("one.ndjson"), "{}").unwrap();
            Ran::exited(0, "", "")
        });
        let checkout = locked(".");
        let target = target(&store, checkout.path());
        let installation = production(json!({ "stage": "production" }));
        let version = publish(&store, Some("r2"), &[], &[]);
        target.apply(&installation, &version, &given()).unwrap();
        let tree = ran(&alchemy)[0].0.dir.clone().unwrap();
        assert!(tree.join(".alchemy/log").is_dir());
        target.ended();
        assert!(!tree.exists(), "the worktree outlived the apply");
    }

    #[test]
    fn no_run_reads_the_hosts_own_alchemy_or_cloudflare_settings() {
        let store = FakeStore::new();
        let seen: Rc<RefCell<Vec<(Call, Option<bool>)>>> = Rc::default();
        let kept = seen.clone();
        let _alchemy = alchemy_that(move |call, _| {
            let home = call.var("ALCHEMY_HOME").map(PathBuf::from);
            let empty = home
                .and_then(|h| fs::read_dir(h).ok())
                .map(|mut d| d.next().is_none());
            kept.borrow_mut().push((call.clone(), empty));
            Ran::exited(1, "", NEVER)
        });
        let _git = git_at("r2", "");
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
