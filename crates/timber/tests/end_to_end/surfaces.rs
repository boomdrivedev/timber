//! The surfaces' group of the conformance suite over the command line and
//! over the served page: publish, verify and status asked with `--json`,
//! and a repository's `status.json` asked of the process's own handling
//! of a request, answer what the one core answers, every environment with
//! what it should run and what it runs among it
//! (every-surface-renders-the-one-cores-answer,
//! status-reads-what-an-environment-runs-from-its-reports).

use clap::Parser;
use serde_json::{json, Value};
use tempfile::TempDir;
use timber::bindings::Teller;
use timber::commands::serve::host::{name, Host};
use timber::commands::serve::{address, respond_with};
use timber::{run, Binding, Cli};
use timber_conformance::core::surfaces::{self, Question, Surface};
use timber_conformance::not_applicable;
use timber_conformance::world::FakeWorld;
use timber_core::RepositoryName;

/// The world's fakes as the one binding a surface is handed.
fn binding(world: &FakeWorld) -> Binding {
    Binding {
        drive: timber::profiles::ledger::drive::open::local(),
        seams: world.seams(),
        store: world.store(),
        signer: Some(world.host.clone()),
        gate: Teller::Job(JOB.into()),
        trust: Vec::new(),
        shared: std::sync::Arc::new(timber_fakes::FakeSharedHistory),
    }
}

/// The job the binding names as what tells the gate, so the command
/// line's publish asks it nothing.
const JOB: &str = "the gate's job in another place";

/// The drive the binding names, and its store, which a surface's
/// document names beside the core's answer
/// (timber-takes-its-drive-from-drive-timber-drive-or-local).
const DRIVE: &str = "local";
const STORE: &str = "timber_local";

/// The members `drive` and `store` of a surface's JSON document, taken
/// out of it, so what remains is the core's answer.
fn kept_in(document: &mut Value) -> [Option<Value>; 2] {
    let document = document.as_object_mut().expect("a JSON document");
    [document.remove("drive"), document.remove("store")]
}

/// The command line over a world of fakes, asked as a program asks it.
struct CommandLine {
    world: FakeWorld,
}

impl Surface for CommandLine {
    fn name(&self) -> String {
        "the command line".into()
    }

    fn world(&self) -> &FakeWorld {
        &self.world
    }

    fn ask(&self, question: &Question) -> Value {
        let args: Vec<String> = match question {
            Question::Publish { revision } => vec!["publish".into(), revision.to_string()],
            Question::Verify { version } => vec!["verify".into(), version.to_string()],
            Question::Status => vec!["status".into()],
            Question::Channels { branch } => {
                vec!["status".into(), "--branch".into(), branch.to_string()]
            }
        };
        let cli = Cli::try_parse_from(
            ["timber".to_string()]
                .into_iter()
                .chain(args)
                .chain(["--json".to_string()]),
        )
        .expect("the arguments parse");
        let mut out = Vec::new();
        run(
            &cli,
            &Ok(binding(&self.world)),
            &self.world.repo().path,
            &mut out,
        );
        let mut printed: Value = serde_json::from_slice(&out).unwrap_or_else(|e| {
            panic!(
                "{question:?} printed no JSON document ({e}): {}",
                String::from_utf8_lossy(&out)
            )
        });
        // Beside the core's answer, the drive a publish recorded in, and
        // the drive and its store status read; verify reads neither.
        let kept = kept_in(&mut printed);
        match question {
            Question::Publish { .. } => assert_eq!(kept, [Some(json!(DRIVE)), None]),
            Question::Verify { .. } => assert_eq!(kept, [None, None]),
            Question::Status | Question::Channels { .. } => {
                assert_eq!(kept, [Some(json!(DRIVE)), Some(json!(STORE))]);
            }
        }
        match question {
            // The record's part of status, every version the host
            // published.
            Question::Status => printed["value"]["published"].clone(),
            // The other thing beside the core's answer: each offered
            // version's job that tells the gate.
            Question::Publish { .. } => {
                if let Some(components) = printed["value"]["components"].as_array_mut() {
                    for component in components {
                        if let Some(gate) = component.as_object_mut().unwrap().remove("gate") {
                            assert_eq!(gate, json!({ "told_by": "job", "job": JOB }));
                        }
                    }
                }
                printed
            }
            _ => printed,
        }
    }
}

#[test]
fn the_command_line_answers_from_the_one_core() {
    timber_conformance::run(surfaces::GROUP, &surfaces::scenarios(), &|| {
        Box::new(CommandLine {
            world: FakeWorld::new(),
        })
    })
    .assert();
}

/// The served page over a world of fakes: the world's repository named
/// `o/r` in a state directory of its own, each request answered by the
/// process's own handling of it, without a socket, over the world's
/// binding.
struct Page {
    world: FakeWorld,
    host: Host,
    _state: TempDir,
}

impl Page {
    fn new() -> Page {
        let world = FakeWorld::new();
        let state = TempDir::new().expect("a temporary directory");
        let host = Host {
            state: state.path().join("timber"),
            config: state.path().join("no bindings file"),
            home: None,
            data: None,
        };
        let repository = RepositoryName {
            owner: "o".into(),
            name: "r".into(),
        };
        name(
            &host,
            &repository,
            &world.repo().path,
            &timber::profiles::ledger::drive::open::local(),
        )
        .expect("the repository is named");
        Page {
            world,
            host,
            _state: state,
        }
    }
}

impl Surface for Page {
    fn name(&self) -> String {
        "the served page".into()
    }

    fn world(&self) -> &FakeWorld {
        &self.world
    }

    fn ask(&self, question: &Question) -> Value {
        match question {
            Question::Publish { .. } | Question::Verify { .. } => not_applicable(
                "the served page is a reader: it answers status, and publishes and verifies nothing",
            ),
            Question::Status | Question::Channels { .. } => {}
        }
        let response = respond_with(
            address(),
            &self.host,
            &|_, _| Ok(binding(&self.world)),
            "GET",
            "/o/r/status.json",
        );
        let body = String::from_utf8_lossy(&response.body);
        assert_eq!(response.status, 200, "{body}");
        let mut served: Value = serde_json::from_str(&body)
            .unwrap_or_else(|e| panic!("{question:?} served no JSON document ({e}): {body}"));
        // Beside the core's answer, the drive and its store status read.
        assert_eq!(
            kept_in(&mut served),
            [Some(json!(DRIVE)), Some(json!(STORE))],
            "{body}"
        );
        match question {
            Question::Status => served["value"]["published"].clone(),
            _ => served,
        }
    }
}

#[test]
fn the_served_page_answers_from_the_one_core() {
    let report = timber_conformance::run(surfaces::GROUP, &surfaces::scenarios(), &|| {
        Box::new(Page::new())
    });
    report.assert();
    let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
    assert_eq!(
        inapplicable,
        ["the command line answers what the core answers"],
        "{report}"
    );
}
