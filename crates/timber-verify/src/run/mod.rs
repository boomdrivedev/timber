//! The merge queue's signed statement of one run, the one reader of it:
//! in-toto's Test Result
//! (every-record-a-signer-signs-is-a-kind-from-in-totos-catalogue), read as
//! [`Tested`] reads a test's. Its `configuration` names the commit that it is
//! for, under `combination`, and what ran it, under `executor`, with the
//! system that it ran on and when it ended. A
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

use serde::Deserialize;
use timber_seams::catalogue::{Tested, TEST_RESULT};
use timber_seams::{BuildId, Check, Envelope, Outcome, TestOutcome, IN_TOTO, STATEMENT};

use self::files::Files;

pub mod files;

/// The entry of a run's configuration that names the commit it is for.
const COMBINATION: &str = "combination";
/// The entry of a run's configuration that says what ran it.
const EXECUTOR: &str = "executor";

#[derive(Deserialize)]
struct Statement {
    #[serde(rename = "_type")]
    statement: String,
    subject: Vec<Subject>,
    #[serde(rename = "predicateType")]
    predicate_type: String,
    predicate: Tested,
}

/// A subject of a run's statement: a check, or a file of the check before it.
#[derive(Deserialize)]
struct Subject {
    name: String,
    digest: Sha256,
    #[serde(default)]
    annotations: Marks,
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

/// What timber reads of a run: its results, the system it ran on, the
/// commit it is for and when it ran; every other member is sluice's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub results: Vec<RunResult>,
    pub system: String,
    pub combination: String,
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
        let statement: Statement = serde_json::from_slice(&envelope.payload)
            .map_err(|e| format!("the envelope holds no run's statement: {e}"))?;
        if statement.statement != STATEMENT {
            return Err(format!(
                "the statement is {}, not {STATEMENT}",
                statement.statement
            ));
        }
        if statement.predicate_type != TEST_RESULT {
            return Err(format!(
                "the statement's predicate is {}, not a run",
                statement.predicate_type
            ));
        }
        Run::of(&statement)
    }

    fn of(statement: &Statement) -> Result<Run, String> {
        let tested = &statement.predicate;
        let entry = |name: &str| {
            tested.entry(name).map_err(|held| {
                format!("configuration holds {held} entries named {name}, and must hold one")
            })
        };
        let combination = entry(COMBINATION)?
            .digest
            .git_commit
            .as_ref()
            .ok_or("the entry combination names no commit")?;
        let executor = &entry(EXECUTOR)?.annotations;
        let mut outcomes = Outcomes::of(tested)?;
        let mut systems = BTreeSet::new();
        let mut named = BTreeSet::new();
        let mut results: Vec<RunResult> = Vec::new();
        for subject in &statement.subject {
            let (name, digest) = (&subject.name, &subject.digest.sha256);
            let Some((check, system)) = name.rsplit_once('@') else {
                let made_by = results
                    .last_mut()
                    .ok_or_else(|| format!("the file {name} comes before any check"))?;
                made_by.files.add(name, digest)?;
                continue;
            };
            if !named.insert(name) {
                return Err(format!("two subjects are named {name}"));
            }
            systems.insert(system);
            results.push(RunResult {
                check: check.into(),
                key: digest.clone(),
                outcome: outcomes.take(name, subject.annotations.replayed)?,
                files: Files::default(),
            });
        }
        outcomes.all_taken()?;
        let failed = results.iter().any(|r| r.outcome == Some(Outcome::Fail));
        if failed != (tested.result == TestOutcome::Failed) {
            return Err("the run's result is not the one that its checks make".into());
        }
        let systems: Vec<&str> = systems.into_iter().collect();
        let [system] = systems.as_slice() else {
            return Err(format!(
                "the run's checks name {} systems, and must name one",
                systems.len()
            ));
        };
        let run = Run {
            results,
            system: (*system).into(),
            combination: combination.to_string(),
            at: executor.at.clone(),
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

/// Each check that a run lists, by its subject's name, with the outcome of
/// the list that names it.
struct Outcomes<'a>(BTreeMap<&'a str, Outcome>);

impl<'a> Outcomes<'a> {
    fn of(tested: &'a Tested) -> Result<Outcomes<'a>, String> {
        if let Some(name) = tested.warned_tests.first() {
            return Err(format!(
                "warnedTests names {name}, and a check passed or failed"
            ));
        }
        let passed = tested.passed_tests.iter().map(|n| (n, Outcome::Pass));
        let failed = tested.failed_tests.iter().map(|n| (n, Outcome::Fail));
        let mut listed = BTreeMap::new();
        for (name, outcome) in passed.chain(failed) {
            if listed.insert(name.as_str(), outcome).is_some() {
                return Err(format!("{name} is listed twice, and came to one outcome"));
            }
        }
        Ok(Outcomes(listed))
    }

    /// What the run observed of the check whose subject is `name`: its
    /// outcome, or none where it was `replayed`.
    fn take(&mut self, name: &str, replayed: bool) -> Result<Option<Outcome>, String> {
        match (self.0.remove(name), replayed) {
            (Some(outcome), false) => Ok(Some(outcome)),
            (None, true) => Ok(None),
            (None, false) => Err(format!("{name} has no outcome, and is not marked replayed")),
            (Some(_), true) => Err(format!("{name} is marked replayed and has an outcome")),
        }
    }

    /// Whether each listed name was a check's subject.
    fn all_taken(&self) -> Result<(), String> {
        match self.0.keys().next() {
            Some(name) => Err(format!("{name} has an outcome and is no check's subject")),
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
                "marked replayed and has an outcome",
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
                "no check's subject",
            ),
            (
                &|s| s["predicate"]["result"] = json!("PASSED"),
                "not the one that its checks make",
            ),
            (
                &|s| s["predicate"]["configuration"][0]["digest"] = json!({}),
                "names no commit",
            ),
            (
                &|s| s["predicate"]["configuration"][1]["name"] = json!("host"),
                "0 entries named executor",
            ),
            (
                &|s| s["predicateType"] = json!("https://example.com/run/v1"),
                "not a run",
            ),
        ] {
            let said = refused(change);
            assert!(said.contains(why), "{said}");
        }
    }
}
