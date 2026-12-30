//! The merge queue's signed statement of one run, the one reader of it:
//! in-toto's Test Result
//! (every-record-a-signer-signs-is-a-kind-from-in-totos-catalogue), read as
//! [`Tested`] reads a test's. Its `configuration` names the commit that it is
//! for, under `combination`, and what ran it, under `executor`, with the
//! system that it ran on, when it ended and the repository that it is for,
//! by its address or as null for one that has none; an entry of another name
//! is another tool's, and is passed over in any shape ([`object`]). A run that
//! says nothing of its repository reads, and counts for none
//! ([`crate::names::of_result`]). A
//! subject named `<check>@<system>` is a check, its key the SHA-256, and one
//! with no `@` is a file of the check before it ([`files`]). A check that ran
//! is listed by its subject's name in `passedTests` or in `failedTests`, and
//! one answered from an earlier run has its subject marked `replayed` and is
//! in neither (an-outcome-is-observed-and-a-replay-says-it-is-one).
//!
//! What a check came to is what this says and nothing written beside it: a
//! landing reads its verdicts from it, and whoever counts a result holds the
//! words around the envelope to it
//! (a-claim-counts-only-through-a-signer-the-policy-names).

use std::collections::{BTreeMap, BTreeSet};

use timber_seams::catalogue::{Committed, Tested, EXECUTOR, TEST_RESULT};
use timber_seams::{
    Address, BuildId, Check, Envelope, NamedRepository, Outcome, TestOutcome, IN_TOTO, STATEMENT,
};

use self::files::Files;
use self::object::{entry_of, Entry, Object};
use serde::{Deserialize, Deserializer};

pub mod files;
mod object;

/// The entry of a run's configuration that names the commit it is for.
const COMBINATION: &str = "combination";

/// What a statement is, read before the rest of it, so that one of another
/// kind is told as that.
#[derive(Deserialize)]
struct Kind {
    #[serde(rename = "_type")]
    statement: String,
    #[serde(rename = "predicateType")]
    predicate_type: String,
}

#[derive(Deserialize)]
struct Statement {
    subject: Vec<Object<Subject>>,
    predicate: Object<Tested<Entry>>,
}

/// A subject of a run's statement: a check, or a file of the check before it.
#[derive(Deserialize)]
struct Subject {
    name: String,
    digest: Object<Sha256>,
    #[serde(default)]
    annotations: Object<Marks>,
}

#[derive(Deserialize)]
struct Sha256 {
    sha256: String,
}

#[derive(Default, Deserialize)]
struct Marks {
    #[serde(default)]
    replayed: bool,
}

/// The entry [`COMBINATION`].
#[derive(Deserialize)]
struct Combination {
    #[serde(default)]
    digest: Object<Committed>,
}

/// The entry [`EXECUTOR`].
#[derive(Deserialize)]
struct Executor {
    #[serde(default)]
    annotations: Object<Annotated>,
}

#[derive(Default, Deserialize)]
struct Annotated {
    #[serde(default)]
    at: Option<String>,
    #[serde(default, deserialize_with = "address_or_none")]
    repository: NamedRepository,
}

/// The repository that a member which is there names: an address, or null for
/// a repository that has none.
fn address_or_none<'de, D: Deserializer<'de>>(from: D) -> Result<NamedRepository, D::Error> {
    let address = Option::<Address>::deserialize(from)?;
    Ok(address.map_or(NamedRepository::NoAddress, NamedRepository::At))
}

/// What timber reads of a run: its results, the system it ran on, the
/// commit and the repository it is for and when it ran; every other member is
/// sluice's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub results: Vec<RunResult>,
    pub system: String,
    pub combination: String,
    /// The repository that the run says it is for.
    pub repository: NamedRepository,
    /// When the run says it ended, in RFC 3339, for a person to read.
    pub at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunResult {
    pub check: String,
    pub key: String,
    /// What the check came to in this run; none where the run answered it
    /// from an earlier one.
    pub outcome: Option<Outcome>,
    pub files: Files,
}

impl Run {
    /// The run that `envelope` states, or why it states none: it holds no
    /// in-toto statement of a run, or one that breaks sluice's form. It
    /// asks nothing of a signature.
    pub fn read(envelope: &Envelope) -> Result<Run, String> {
        if envelope.payload_type != IN_TOTO {
            return Err(format!(
                "the envelope holds {}, not an in-toto statement",
                envelope.payload_type
            ));
        }
        let none = |e| format!("the envelope holds no run's statement: {e}");
        let Object(kind): Object<Kind> = serde_json::from_slice(&envelope.payload).map_err(none)?;
        if kind.statement != STATEMENT {
            return Err(format!(
                "the statement is {}, and must be {STATEMENT}",
                kind.statement
            ));
        }
        if kind.predicate_type != TEST_RESULT {
            return Err(format!(
                "the statement's predicate is {}, and a run's must be {TEST_RESULT}",
                kind.predicate_type
            ));
        }
        let Object(statement): Object<Statement> =
            serde_json::from_slice(&envelope.payload).map_err(none)?;
        Run::of(&statement, &envelope.payload)
    }

    /// The run that `statement`, read from `payload`, states.
    fn of(statement: &Statement, payload: &[u8]) -> Result<Run, String> {
        let Object(tested) = &statement.predicate;
        let combination: Combination = entry_of(payload, &tested.configuration, COMBINATION)?;
        let Object(Committed { git_commit }) = combination.digest;
        let combination = git_commit.ok_or(
            "the entry combination has no gitCommit, and must give the commit that the run is for",
        )?;
        let executor: Executor = entry_of(payload, &tested.configuration, EXECUTOR)?;
        let Object(annotated) = executor.annotations;
        let mut outcomes = Outcomes::of(tested)?;
        let mut systems = BTreeSet::new();
        let mut named = BTreeSet::new();
        let mut results: Vec<RunResult> = Vec::new();
        for Object(subject) in &statement.subject {
            let (name, digest) = (&subject.name, &subject.digest.0.sha256);
            let Some((check, system)) = name.rsplit_once('@') else {
                let made_by = results.last_mut().ok_or_else(|| {
                    format!(
                        "the file {name} comes before any check, and must follow the check that \
                         made it"
                    )
                })?;
                made_by.files.add(&made_by.check, name, digest)?;
                continue;
            };
            if !named.insert(name) {
                return Err(format!(
                    "two subjects are named {name}, and each must be named once"
                ));
            }
            systems.insert(system);
            results.push(RunResult {
                check: check.into(),
                key: digest.clone(),
                outcome: outcomes.take(name, subject.annotations.0.replayed)?,
                files: Files::default(),
            });
        }
        outcomes.all_taken()?;
        let failed = results.iter().any(|r| r.outcome == Some(Outcome::Fail));
        let must = if failed {
            TestOutcome::Failed
        } else {
            TestOutcome::Passed
        };
        if tested.result != must {
            return Err(format!(
                "result is {}, and must be {}, as failedTests names {} check",
                word(tested.result),
                word(must),
                if failed { "a" } else { "no" }
            ));
        }
        let systems: Vec<&str> = systems.into_iter().collect();
        let [system] = systems.as_slice() else {
            return Err(several(&systems));
        };
        let run = Run {
            results,
            system: (*system).into(),
            combination: combination.to_string(),
            repository: annotated.repository,
            at: annotated.at,
        };
        files::held_to_the_form(&run)?;
        Ok(run)
    }

    /// What `check` came to on the key `build` in this run, where it ran
    /// there: failed where any result of the two says so. None where it did
    /// not run, a result answered from an earlier run being none.
    pub fn ran(&self, check: &Check, build: &BuildId) -> Option<Outcome> {
        let mut of_it = self.of_the(check, build).filter_map(|r| r.outcome);
        let first = of_it.next()?;
        let failed = first == Outcome::Fail || of_it.any(|outcome| outcome == Outcome::Fail);
        Some(if failed { Outcome::Fail } else { Outcome::Pass })
    }

    /// Whether this run answered for `check` on the key `build` from an
    /// earlier run, whose result says what it came to.
    pub fn replayed(&self, check: &Check, build: &BuildId) -> bool {
        self.of_the(check, build).any(|r| r.outcome.is_none())
    }

    fn of_the<'a>(
        &'a self,
        check: &'a Check,
        build: &'a BuildId,
    ) -> impl Iterator<Item = &'a RunResult> {
        self.results
            .iter()
            .filter(move |r| r.check == check.as_str() && r.key == build.as_str())
    }
}

/// `outcome` as a Test Result writes it.
fn word(outcome: TestOutcome) -> &'static str {
    match outcome {
        TestOutcome::Passed => "PASSED",
        TestOutcome::Warned => "WARNED",
        TestOutcome::Failed => "FAILED",
    }
}

/// Why `systems`, those that a run's checks name, are not the one that they
/// must name.
fn several(systems: &[&str]) -> String {
    if systems.is_empty() {
        return "the run names no check, and must have a subject <check>@<system> for each".into();
    }
    let named: Vec<&str> = systems
        .iter()
        .map(|system| if system.is_empty() { "\"\"" } else { system })
        .collect();
    format!(
        "the run's checks name the systems {}, and must name one",
        named.join(" and ")
    )
}

/// Each check that a run lists, by its subject's name, with the list that
/// names it and the list's outcome.
struct Outcomes<'a>(BTreeMap<&'a str, (&'static str, Outcome)>);

impl<'a> Outcomes<'a> {
    fn of(tested: &'a Tested<Entry>) -> Result<Outcomes<'a>, String> {
        if let Some(name) = tested.warned_tests.first() {
            return Err(format!(
                "warnedTests names {name}, and a check must be in passedTests or failedTests"
            ));
        }
        let passed = tested.passed_tests.iter();
        let failed = tested.failed_tests.iter();
        let passed = passed.map(|name| (name, ("passedTests", Outcome::Pass)));
        let failed = failed.map(|name| (name, ("failedTests", Outcome::Fail)));
        let mut listed = BTreeMap::new();
        for (name, by) in passed.chain(failed) {
            if listed.insert(name.as_str(), by).is_some() {
                return Err(format!(
                    "{name} is listed twice in passedTests and failedTests, and must be listed once"
                ));
            }
        }
        Ok(Outcomes(listed))
    }

    /// What the run observed of the check whose subject is `name`: its
    /// outcome, or none where it was `replayed`.
    fn take(&mut self, name: &str, replayed: bool) -> Result<Option<Outcome>, String> {
        match (self.0.remove(name), replayed) {
            (Some((_, outcome)), false) => Ok(Some(outcome)),
            (None, true) => Ok(None),
            (None, false) => Err(format!(
                "{name} has no outcome, and must be in passedTests or failedTests, or be marked \
                 replayed"
            )),
            (Some((list, _)), true) => Err(format!(
                "{name} is marked replayed and is in {list}, and a replay must be in neither list"
            )),
        }
    }

    /// Whether each listed name was a check's subject.
    fn all_taken(&self) -> Result<(), String> {
        match self.0.first_key_value() {
            Some((name, (list, _))) => Err(format!(
                "{list} names {name}, which is no check's subject, and must name a subject \
                 <check>@<system>"
            )),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use timber_fakes::form::{run, signed_by};

    use super::*;

    /// The run that `statement` states, or why it states none.
    pub fn read(statement: &Value) -> Result<Run, String> {
        Run::read(&signed_by("box", serde_json::to_vec(statement).unwrap()))
    }

    /// A run of `test`, which passed, and of `lint`, which failed.
    fn two() -> Value {
        let of =
            |check: &str, outcome: &str| json!({ "check": check, "key": "a1", "outcome": outcome });
        run(
            "c0ffee",
            "linux-x64",
            &[of("test", "pass"), of("lint", "fail")],
        )
    }

    #[test]
    fn a_run_reads_from_a_test_result() {
        let read = read(&two()).unwrap();
        assert_eq!(read.combination, "c0ffee");
        assert_eq!(read.system, "linux-x64");
        let outcomes: Vec<_> = read
            .results
            .iter()
            .map(|r| (r.check.as_str(), r.key.as_str(), r.outcome))
            .collect();
        assert_eq!(
            outcomes,
            [
                ("test", "a1", Some(Outcome::Pass)),
                ("lint", "a1", Some(Outcome::Fail)),
            ]
        );
    }

    /// The statement that sluice keeps as its own example of what it signs
    /// (its `tests/signing/run-with-files/statement.json`), so the form that
    /// timber reads is held to what sluice writes.
    #[test]
    fn sluices_own_example_of_a_run_reads() {
        let statement = serde_json::from_str(include_str!("sluices-statement.json")).unwrap();
        let read = read(&statement).unwrap();
        assert_eq!(read.system, "linux-x64");
        assert_eq!(read.combination, "f0b4e0048365b49a1ca11509b749ce04bbb4170e");
        assert_eq!(read.at.as_deref(), Some("2026-12-22T12:00:00Z"));
        assert!(matches!(read.repository, NamedRepository::At(_)));
        let results: Vec<_> = read
            .results
            .iter()
            .map(|r| (r.check.as_str(), r.outcome, r.files.digests().len()))
            .collect();
        assert_eq!(
            results,
            [
                ("cli:build", Some(Outcome::Pass), 1),
                ("cli:lint", Some(Outcome::Pass), 0),
                ("cli:test", Some(Outcome::Fail), 0),
                ("site:archive", None, 0),
            ]
        );
    }

    #[test]
    fn what_a_check_came_to_is_what_its_own_results_say() {
        let of = |check: &str, key: &str, outcome: &str, replayed: bool| json!({ "check": check, "key": key, "outcome": outcome, "replayed": replayed });
        let read = read(&run(
            "c0ffee",
            "linux-x64",
            &[
                of("test", "a1", "pass", false),
                of("lint", "a1", "fail", false),
                of("old", "a1", "pass", true),
            ],
        ))
        .unwrap();
        let ran = |check: &str, key: &str| read.ran(&Check::new(check), &BuildId::new(key));
        let replayed = |check: &str| read.replayed(&Check::new(check), &BuildId::new("a1"));
        assert_eq!(ran("test", "a1"), Some(Outcome::Pass));
        assert_eq!(ran("test", "b2"), None);
        assert_eq!(ran("lint", "a1"), Some(Outcome::Fail));
        assert_eq!((ran("old", "a1"), replayed("old")), (None, true));
        assert!(!replayed("test"));
    }

    /// A run names its repository, says that it has none, or says nothing,
    /// and each is told from the others.
    #[test]
    fn a_run_says_which_repository_it_is_for() {
        let named = |change: &dyn Fn(&mut Value)| {
            let mut statement = two();
            change(&mut statement["predicate"]["configuration"][1]["annotations"]);
            read(&statement).map(|run| run.repository)
        };
        let own = NamedRepository::At(timber_fakes::address());
        assert_eq!(named(&|_| ()), Ok(own));
        assert_eq!(
            named(&|a| a["repository"] = json!(null)),
            Ok(NamedRepository::NoAddress)
        );
        assert_eq!(
            named(&|a| drop(a.as_object_mut().unwrap().remove("repository"))),
            Ok(NamedRepository::NotSaid)
        );
        for other in [
            json!("git@github.com:acme/app.git"),
            json!("https://github.com/acme/app/"),
            json!(""),
            json!(7),
        ] {
            named(&|a| a["repository"] = other.clone()).unwrap_err();
        }
        let twice = "\"repository\": null, \"repository\"";
        rewritten("\"repository\"", twice).unwrap_err();
    }

    /// Each point of the form that a run breaks is told.
    #[test]
    fn a_run_that_breaks_its_form_is_none() {
        let refused = |change: &dyn Fn(&mut Value)| {
            let mut statement = two();
            change(&mut statement);
            read(&statement).expect_err("it reads")
        };
        for (change, why) in [
            (
                (&|s: &mut Value| s["predicate"]["passedTests"] = json!([])) as &dyn Fn(&mut Value),
                "test@linux-x64 has no outcome",
            ),
            (
                &|s| s["subject"][0]["annotations"] = json!({ "replayed": true }),
                "marked replayed and is in passedTests, and a replay must be in neither list",
            ),
            (
                &|s| s["predicate"]["warnedTests"] = json!(["test@linux-x64"]),
                "warnedTests names",
            ),
            (
                &|s| s["predicate"]["passedTests"] = json!(["test@linux-x64", "lint@linux-x64"]),
                "listed twice",
            ),
            (
                &|s| s["predicate"]["passedTests"] = json!(["test@linux-x64", "pack@linux-x64"]),
                "passedTests names pack@linux-x64, which is no check's subject",
            ),
            (
                &|s| s["predicate"]["result"] = json!("PASSED"),
                "result is PASSED, and must be FAILED, as failedTests names a check",
            ),
            (
                &|s| s["predicate"]["configuration"][0]["digest"] = json!({}),
                "must give the commit that the run is for",
            ),
            (
                &|s| s["predicate"]["configuration"][1]["name"] = json!("host"),
                "0 entries named executor",
            ),
            (
                &|s| s["predicateType"] = json!("https://example.com/run/v1"),
                "is https://example.com/run/v1, and a run's must be \
                 https://in-toto.io/attestation/test-result/v0.1",
            ),
        ] {
            let said = refused(change);
            assert!(said.contains(why), "{said}");
        }
    }

    /// The example of sluice's own, as text.
    const EXAMPLE: &str = include_str!("sluices-statement.json");

    /// The answer to the example's text with `now` in the place of the first
    /// `was`, for a member of another shape or one that stands twice.
    fn rewritten(was: &str, now: &str) -> Result<Run, String> {
        assert!(EXAMPLE.contains(was), "{was}");
        let text = EXAMPLE.replacen(was, now, 1);
        Run::read(&signed_by("box", text.into_bytes()))
    }

    const REPLAYED: &str = "\"annotations\": {\n        \"replayed\": true\n      }";

    /// A run passed or it failed: a warning is a result of neither.
    #[test]
    fn a_run_that_warned_with_nothing_failed_is_none() {
        for (outcome, must) in [
            ("pass", "PASSED, as failedTests names no check"),
            ("fail", "FAILED, as failedTests names a check"),
        ] {
            let checks = [json!({ "check": "test", "key": "a1", "outcome": outcome })];
            let mut statement = run("c0ffee", "linux-x64", &checks);
            assert!(read(&statement).is_ok(), "{outcome}");
            statement["predicate"]["result"] = json!("WARNED");
            let said = read(&statement).unwrap_err();
            assert_eq!(said, format!("result is WARNED, and must be {must}"));
        }
    }

    /// The systems are named, and a run of no check says what it must name.
    #[test]
    fn a_run_on_two_systems_or_of_no_check_names_what_must_stand() {
        let moved = |from: &str, to: &str| {
            let text = two().to_string().replace(from, to);
            read(&serde_json::from_str(&text).unwrap()).unwrap_err()
        };
        assert_eq!(
            moved("lint@linux-x64", "lint@macos-arm64"),
            "the run's checks name the systems linux-x64 and macos-arm64, and must name one"
        );
        assert_eq!(
            moved("lint@linux-x64", "lint@"),
            "the run's checks name the systems \"\" and linux-x64, and must name one"
        );
        assert_eq!(
            read(&run("c0ffee", "linux-x64", &[])).unwrap_err(),
            "the run names no check, and must have a subject <check>@<system> for each"
        );
    }

    /// A statement of another kind is told as that, whatever its predicate
    /// holds.
    #[test]
    fn a_statement_of_another_kind_names_the_kind_that_a_run_is() {
        let provenance = json!({
            "_type": STATEMENT,
            "subject": [],
            "predicateType": "https://slsa.dev/provenance/v1",
            "predicate": { "buildDefinition": {} },
        });
        assert_eq!(
            read(&provenance).unwrap_err(),
            format!(
                "the statement's predicate is https://slsa.dev/provenance/v1, and a run's must \
                 be {TEST_RESULT}"
            )
        );
    }

    /// Where an object must stand, a list of what its members hold is
    /// refused, and never read as the object.
    #[test]
    fn a_list_where_an_object_must_stand_is_none() {
        let list = "invalid type: sequence, expected an object";
        for (was, now) in [
            (REPLAYED, "\"annotations\": [true]"),
            (REPLAYED, "\"annotations\": [{ \"replayed\": true }]"),
            (
                "\"digest\": {\n        \"sha256\": \"6b88148335eb09484dfc9b4a994a543a984b85e3e8debd076b6e27bcbe859667\"\n      }",
                "\"digest\": [\"6b88148335eb09484dfc9b4a994a543a984b85e3e8debd076b6e27bcbe859667\"]",
            ),
            (
                "\"digest\": {\n          \"gitCommit\": \"f0b4e0048365b49a1ca11509b749ce04bbb4170e\"\n        }",
                "\"digest\": [\"f0b4e0048365b49a1ca11509b749ce04bbb4170e\"]",
            ),
        ] {
            let said = rewritten(was, now).expect_err(now);
            assert!(said.contains(list), "{now}: {said}");
        }
        let as_lists: [fn(&mut Value); 3] = [
            |s| {
                let subject = s["subject"][0].take();
                s["subject"][0] = json!([subject["name"], subject["digest"], {}]);
            },
            |s| {
                let p = s["predicate"].take();
                s["predicate"] = json!([
                    p["result"],
                    p["configuration"],
                    p["passedTests"],
                    p["warnedTests"],
                    p["failedTests"]
                ]);
            },
            |s| s["predicate"]["configuration"][1]["annotations"] = json!(["2026-12-22T12:00:00Z"]),
        ];
        for as_list in as_lists {
            let mut statement = two();
            as_list(&mut statement);
            let said = read(&statement).unwrap_err();
            assert!(said.contains(list), "{said}");
        }
    }

    /// Each member that timber reads stands once.
    #[test]
    fn a_member_that_stands_twice_is_none() {
        let commit = "\"gitCommit\": \"f0b4e0048365b49a1ca11509b749ce04bbb4170e\"";
        for (was, now, why) in [
            (
                REPLAYED,
                "\"annotations\": { \"replayed\": true, \"replayed\": false }",
                "duplicate field `replayed`",
            ),
            (
                "\"result\": \"FAILED\"",
                "\"result\": \"PASSED\", \"result\": \"FAILED\"",
                "duplicate field `result`",
            ),
            (
                "\"failedTests\"",
                "\"failedTests\": [], \"failedTests\"",
                "duplicate field `failedTests`",
            ),
            (
                commit,
                &format!("\"gitCommit\": \"c0ffee\", {commit}"),
                "duplicate field `gitCommit`",
            ),
            (
                "\"name\": \"executor\",",
                "\"name\": \"executor\", \"annotations\": {},",
                "duplicate field `annotations`",
            ),
            (
                "\"name\": \"combination\",",
                "\"name\": \"runner\", \"name\": \"combination\",",
                "the entry combination gives its name twice",
            ),
        ] {
            let said = rewritten(was, now).expect_err(now);
            assert!(said.contains(why), "{now}: {said}");
        }
    }

    /// What another tool wrote beside a run's own members is passed over
    /// whatever its shape, and the run reads as it did.
    #[test]
    fn another_tools_side_note_refuses_no_run() {
        let whole = rewritten("FAILED", "FAILED").unwrap();
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        for entry in [
            "7",
            "-1.5",
            "true",
            "null",
            r#""combination""#,
            r#"["combination"]"#,
            "{}",
            r#"{ "name": 7 }"#,
            r#"{ "name": null }"#,
            r#"{ "name": ["combination"] }"#,
            r#"{ "name": { "name": "combination" } }"#,
            r#"{ "name": "runner", "digest": 7, "digest": [], "annotations": [true] }"#,
            r#"{ "name": "runner", "annotations": { "at": 7, "build": [] } }"#,
            &format!(r#"{{ "name": "runner", "content": "\ud800", "annotations": {deep} }}"#),
        ] {
            let now = format!(r#""configuration": [{entry},"#);
            let read = rewritten(r#""configuration": ["#, &now);
            assert_eq!(read, Ok(whole.clone()), "{entry}");
        }
        for (was, now) in [
            (
                r#""result""#,
                format!(r#""url": 7, "url": {deep}, "result""#),
            ),
            (
                r#""confined""#,
                r#""build": 7, "suite": [], "confined""#.into(),
            ),
            (
                r#""content""#,
                r#""digest": 7, "digest": null, "content""#.into(),
            ),
            (r#""branch""#, r#""at": 7, "branch""#.into()),
        ] {
            assert_eq!(rewritten(was, &now), Ok(whole.clone()), "{now}");
        }
    }
}
