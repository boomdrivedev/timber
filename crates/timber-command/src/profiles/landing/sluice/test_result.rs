//! A run signed as in-toto's Test Result
//! (every-record-a-signer-signs-is-a-kind-from-in-totos-catalogue), read to
//! the run that sluice's own form reads to.
//!
//! sluice owns this form, and its change
//! `sluice-signs-each-run-as-a-test-result` fixes it. Its `configuration`
//! names the combination and the executor. A subject named
//! `<check>@<system>` is a check, with its key as the SHA-256, and one with
//! no `@` is a file of the check before it. A check is listed by its
//! subject's name in `passedTests` or in `failedTests`, or its subject is
//! marked `replayed` (an-outcome-is-observed-and-a-replay-says-it-is-one).
//! Everything else is passed over.
//!
//! The files and the word of their push are read here and held to their
//! form by [`super::files`], as for sluice's own form.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::Value;
use timber_seams::Outcome;

use super::files::{Files, Pushed};
use super::records::{Run, RunResult, Stated};

/// What this reader takes of a Test Result's predicate. An entry of
/// `configuration` stays JSON, since only two of them are read.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TestResult {
    result: String,
    configuration: Vec<Value>,
    #[serde(default)]
    passed_tests: Vec<String>,
    #[serde(default)]
    warned_tests: Vec<String>,
    #[serde(default)]
    failed_tests: Vec<String>,
}

/// The run that `predicate`, a Test Result's, and its statement's
/// `subjects` hold; or the first point of the form that they break. The
/// caller holds the run's files to their form.
pub(super) fn run(predicate: Value, subjects: &[Stated]) -> Result<Run, String> {
    let read: TestResult = serde_json::from_value(predicate)
        .map_err(|e| format!("the statement's predicate is not a Test Result: {e}"))?;
    let combination = entry(&read.configuration, "combination")?["digest"]["gitCommit"]
        .as_str()
        .ok_or(
            "the entry combination has no gitCommit, and must give the commit that the run tested",
        )?;
    let executor = entry(&read.configuration, "executor")?;
    let pushed: Pushed = annotated("the entry executor", &executor["annotations"], "pushed")?;
    let mut outcomes = Outcomes::of(&read)?;

    let mut on: Option<&str> = None;
    let mut named: BTreeSet<&str> = BTreeSet::new();
    let mut results: Vec<RunResult> = Vec::new();
    for Stated {
        subject,
        annotations,
    } in subjects
    {
        let name = subject.name.as_str();
        let digest = subject
            .digest
            .get("sha256")
            .ok_or_else(|| format!("the subject {name} has no sha256 digest"))?;
        let Some((check, system)) = name.rsplit_once('@') else {
            let Some(made_by) = results.last_mut() else {
                return Err(format!(
                    "the file {name} comes before any check, and must follow the check that \
                     made it"
                ));
            };
            made_by.files.add(name, digest);
            continue;
        };
        if !named.insert(name) {
            return Err(format!(
                "two subjects are named {name}, and each check must be named once"
            ));
        }
        let first = *on.get_or_insert(system);
        if first != system {
            return Err(format!(
                "the subjects name the systems {} and {}, and must name one",
                shown(first),
                shown(system)
            ));
        }
        let replayed: Option<bool> =
            annotated(&format!("the subject {name}"), annotations, "replayed")?;
        results.push(RunResult {
            check: check.into(),
            key: digest.clone(),
            observed: outcomes.take(name, replayed == Some(true))?,
            files: Files::default(),
        });
    }
    let Some(system) = on else {
        return Err(
            "the statement names no check, and must have a subject <check>@<system> for each"
                .into(),
        );
    };
    outcomes.all_taken()?;
    agrees(&read)?;
    Ok(Run {
        combination: combination.into(),
        system: system.into(),
        results,
        pushed,
    })
}

/// The one entry of `configuration` named `name`.
fn entry<'a>(configuration: &'a [Value], name: &str) -> Result<&'a Value, String> {
    let named: Vec<&Value> = configuration.iter().filter(|e| e["name"] == name).collect();
    match named.as_slice() {
        [one] => Ok(one),
        _ => Err(format!(
            "configuration holds {} entries named {name}, and must hold one",
            named.len()
        )),
    }
}

/// The true or false that `annotations`, those of `of`, give `name`, none
/// where they leave it out. A mark of another shape is refused, since a
/// replay could then be taken for a pass.
fn annotated<'a, T: Deserialize<'a>>(
    of: &str,
    annotations: &'a Value,
    name: &str,
) -> Result<T, String> {
    let given = &annotations[name];
    T::deserialize(given)
        .map_err(|_| format!("{of} has {name} {given}, and it must be true or false"))
}

/// A system's name as a refusal prints it.
fn shown(system: &str) -> &str {
    if system.is_empty() {
        "\"\""
    } else {
        system
    }
}

/// Each check that a Test Result lists, by its subject's name, with the
/// list that names it and the outcome that the list gives.
struct Outcomes<'a>(BTreeMap<&'a str, (&'static str, Outcome)>);

impl<'a> Outcomes<'a> {
    /// The lists of `read`, which name each check once and none in
    /// `warnedTests`.
    fn of(read: &'a TestResult) -> Result<Outcomes<'a>, String> {
        if let Some(name) = read.warned_tests.first() {
            return Err(format!(
                "warnedTests names {name}, and a check must be in passedTests or failedTests"
            ));
        }
        let passed = read
            .passed_tests
            .iter()
            .map(|n| (n, "passedTests", Outcome::Pass));
        let failed = read
            .failed_tests
            .iter()
            .map(|n| (n, "failedTests", Outcome::Fail));
        let mut listed = BTreeMap::new();
        for (name, list, outcome) in passed.chain(failed) {
            if listed.insert(name.as_str(), (list, outcome)).is_some() {
                return Err(format!(
                    "{name} is named twice in passedTests and failedTests, and must be named once"
                ));
            }
        }
        Ok(Outcomes(listed))
    }

    /// What the run observed of the check whose subject is `name`, taken
    /// from the lists: its outcome, or none where it was `replayed`.
    fn take(&mut self, name: &str, replayed: bool) -> Result<Option<Outcome>, String> {
        match (self.0.remove(name), replayed) {
            (Some((_, outcome)), false) => Ok(Some(outcome)),
            (None, true) => Ok(None),
            (None, false) => Err(format!(
                "{name} has no outcome, and must be in passedTests or failedTests, or be \
                 marked replayed"
            )),
            (Some((list, _)), true) => Err(format!(
                "{name} is marked replayed and is in {list}, and a replay must be in neither list"
            )),
        }
    }

    /// Whether each listed name was a check's subject.
    fn all_taken(&self) -> Result<(), String> {
        match self.0.first_key_value() {
            Some((name, (list, _))) => {
                Err(format!("{list} names {name}, which is no check's subject"))
            }
            None => Ok(()),
        }
    }
}

/// Whether the `result` of `read` is the one that its failed checks make.
fn agrees(read: &TestResult) -> Result<(), String> {
    let (must, failed) = if read.failed_tests.is_empty() {
        ("PASSED", "no")
    } else {
        ("FAILED", "a")
    };
    if read.result == must {
        return Ok(());
    }
    Err(format!(
        "result is {}, and must be {must}, as failedTests names {failed} check",
        read.result
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{Seam, Source};

    use super::super::dsse;
    use super::super::fixtures::{NAMED, TEST_RESULT_STATEMENT};
    use super::super::records::tests::{in_a_pools_bundle, read, signed};
    use super::super::records::{record, Record};
    use super::*;

    /// The keys of the example's `cli:build` and `cli:test`.
    const BUILD: &str = "8819760256c2c828f9a1c02b8f9777612e7213963d15f36459b93c95df283a0d";
    const TEST: &str = "422ef5165bdbf037b64a247f9ee6c72b526651410c2f2491eb9b232e5fb4fc7f";

    /// The example's statement: `cli:build` passed and made a file,
    /// `cli:lint` passed, `cli:test` failed and `site:archive` was replayed.
    fn example() -> Value {
        serde_json::from_str(TEST_RESULT_STATEMENT).unwrap()
    }

    /// The answer to the example with `change` made to it.
    fn answered(change: impl FnOnce(&mut Value)) -> Result<Run, String> {
        let mut statement = example();
        change(&mut statement);
        read(&statement)
    }

    /// The refusal of the example with `change` made to it.
    fn refused(change: impl FnOnce(&mut Value)) -> String {
        answered(change).expect_err("the record reads")
    }

    fn subjects(statement: &mut Value) -> &mut Vec<Value> {
        statement["subject"].as_array_mut().unwrap()
    }

    fn configuration(statement: &mut Value) -> &mut Vec<Value> {
        statement["predicate"]["configuration"]
            .as_array_mut()
            .unwrap()
    }

    /// The record that `bytes` hold, under the example's combination.
    fn recorded(bytes: &[u8]) -> Record {
        let path = "f0b4e0048365b49a1ca11509b749ce04bbb4170e/linux-x64/0123456789abcdef.json";
        let source = Source::new(Seam::Landing, "sluice");
        record(&source, "origin", "box", path, bytes).unwrap()
    }

    /// A statement of checks alone, each by its subject's name, with a key of
    /// its own, the names that passed and those that were replayed.
    fn checks(passed: &[&str], replayed: &[&str]) -> Value {
        let mut statement = example();
        let subject = |name: &&str| json!({ "name": name, "digest": { "sha256": TEST } });
        *subjects(&mut statement) = passed
            .iter()
            .map(subject)
            .chain(replayed.iter().map(|name| {
                let mut subject = subject(name);
                subject["annotations"] = json!({ "replayed": true });
                subject
            }))
            .collect();
        statement["predicate"]["passedTests"] = json!(passed);
        statement["predicate"]["failedTests"] = json!([]);
        statement["predicate"]["result"] = json!("PASSED");
        let executor = &mut configuration(&mut statement)[1]["annotations"];
        executor.as_object_mut().unwrap().remove("pushed").unwrap();
        statement
    }

    #[test]
    fn one_run_reads_the_same_in_the_two_forms() {
        let own = recorded(NAMED.as_bytes()).run;
        assert_eq!(own.results.len(), 4);
        assert_eq!(recorded(&signed(&example(), "k")).run, own);
        let more = answered(|s| {
            s["predicate"]["url"] = json!("https://ci.example.com/runs/7");
            configuration(s)[1]["annotations"]["network"] = json!("localhost");
            subjects(s)[0]["annotations"] = json!({ "took_ms": 84210 });
            subjects(s)[0]["digest"]["sha512"] = json!("a1".repeat(64));
        });
        assert_eq!(more, Ok(own));
    }

    #[test]
    fn a_test_result_in_a_pools_bundle_reads_and_is_kept_whole() {
        let bare = signed(&example(), "k");
        let bundle = in_a_pools_bundle(std::str::from_utf8(&bare).unwrap());
        let host = recorded(&bare);
        let pool = recorded(&bundle);
        assert_eq!(pool.run, host.run);
        assert_eq!(dsse::write(&pool.envelope), bundle);
        let mut unbundled = pool.envelope;
        assert!(unbundled.signatures[0].material.take().is_some());
        assert_eq!(unbundled, host.envelope);
    }

    #[test]
    fn a_test_result_names_one_combination_and_one_executor() {
        for (at, name) in [(0, "combination"), (1, "executor")] {
            let none = refused(|s| {
                configuration(s).remove(at);
            });
            assert_eq!(
                none,
                format!("configuration holds 0 entries named {name}, and must hold one")
            );
            let two = refused(|s| {
                let again = configuration(s)[at].clone();
                configuration(s).push(again);
            });
            assert_eq!(
                two,
                format!("configuration holds 2 entries named {name}, and must hold one")
            );
        }
        assert_eq!(
            refused(|s| configuration(s)[0]["digest"] = json!({ "sha256": BUILD })),
            "the entry combination has no gitCommit, and must give the commit that the run tested"
        );
        let more = answered(|s| {
            configuration(s).push(json!({
                "name": "runner",
                "uri": "https://ci.example.com",
                "annotations": { "pushed": "later" },
            }));
        });
        assert_eq!(more, read(&example()));
    }

    #[test]
    fn each_check_is_one_subject_on_one_system() {
        assert_eq!(
            read(&checks(&[], &[])),
            Err(
                "the statement names no check, and must have a subject <check>@<system> for each"
                    .into()
            )
        );
        assert_eq!(
            refused(|s| {
                let again = subjects(s)[3].clone();
                subjects(s).push(again);
            }),
            "two subjects are named cli:test@linux-x64, and each check must be named once"
        );
        assert_eq!(
            read(&checks(
                &["cli:lint@linux-x64", "cli:test@macos-arm64"],
                &[]
            )),
            Err(
                "the subjects name the systems linux-x64 and macos-arm64, and must name one".into()
            )
        );
        assert_eq!(
            read(&checks(&["cli:lint@", "cli:test@macos-arm64"], &[])),
            Err("the subjects name the systems \"\" and macos-arm64, and must name one".into())
        );
        for (at, name) in [
            (1, format!("{BUILD}.tar.gz")),
            (2, "cli:lint@linux-x64".into()),
        ] {
            assert_eq!(
                refused(|s| subjects(s)[at]["digest"] = json!({ "sha512": BUILD })),
                format!("the subject {name} has no sha256 digest")
            );
        }

        let unnamed = read(&checks(&["cli:lint@", "npx tool@1.2@"], &[])).unwrap();
        assert_eq!(unnamed.system, "");
        let named: Vec<&str> = unnamed.results.iter().map(|r| r.check.as_str()).collect();
        assert_eq!(named, ["cli:lint", "npx tool@1.2"]);
    }

    #[test]
    fn each_check_passed_failed_or_was_replayed() {
        let list = |s: &mut Value, list: &str, name: &str| {
            s["predicate"][list]
                .as_array_mut()
                .unwrap()
                .push(json!(name));
        };
        assert_eq!(
            refused(|s| s["predicate"]["passedTests"] = json!(["cli:build@linux-x64"])),
            "cli:lint@linux-x64 has no outcome, and must be in passedTests or failedTests, or \
             be marked replayed"
        );
        assert_eq!(
            refused(|s| subjects(s)[4]["annotations"]["replayed"] = json!(false)),
            "site:archive@linux-x64 has no outcome, and must be in passedTests or failedTests, \
             or be marked replayed"
        );
        for named in ["passedTests", "failedTests"] {
            assert_eq!(
                refused(|s| list(s, named, "site:archive@linux-x64")),
                format!(
                    "site:archive@linux-x64 is marked replayed and is in {named}, and a replay \
                     must be in neither list"
                )
            );
            assert_eq!(
                refused(|s| list(s, named, "cli:test@linux-x64")),
                "cli:test@linux-x64 is named twice in passedTests and failedTests, and must be \
                 named once"
            );
            // Neither a check's name alone nor a file's is a check's subject.
            for name in ["cli:docs@linux-x64", "cli:lint", &format!("{BUILD}.tar.gz")] {
                assert_eq!(
                    refused(|s| list(s, named, name)),
                    format!("{named} names {name}, which is no check's subject")
                );
            }
        }
        // A mark that is no yes or no is never read as a check that ran.
        assert_eq!(
            refused(|s| {
                subjects(s)[4]["annotations"]["replayed"] = json!("true");
                list(s, "passedTests", "site:archive@linux-x64");
            }),
            "the subject site:archive@linux-x64 has replayed \"true\", and it must be true or false"
        );
    }

    #[test]
    fn the_result_agrees_with_the_lists() {
        for word in ["PASSED", "WARNED"] {
            assert_eq!(
                refused(|s| s["predicate"]["result"] = json!(word)),
                format!("result is {word}, and must be FAILED, as failedTests names a check")
            );
        }
        for word in ["FAILED", "WARNED"] {
            let mut passed = checks(&["cli:lint@linux-x64"], &[]);
            passed["predicate"]["result"] = json!(word);
            assert_eq!(
                read(&passed),
                Err(format!(
                    "result is {word}, and must be PASSED, as failedTests names no check"
                ))
            );
        }
        assert_eq!(
            refused(|s| {
                s["predicate"]["passedTests"] = json!(["cli:build@linux-x64"]);
                s["predicate"]["warnedTests"] = json!(["cli:lint@linux-x64"]);
            }),
            "warnedTests names cli:lint@linux-x64, and a check must be in passedTests or \
             failedTests"
        );
        let replays = read(&checks(&[], &["cli:lint@linux-x64", "cli:test@linux-x64"])).unwrap();
        let observed: Vec<_> = replays.results.iter().map(|r| r.observed).collect();
        assert_eq!(observed, [None, None]);
    }

    #[test]
    fn a_test_results_files_are_held_to_the_same_rules() {
        let file = |name: &str| json!({ "name": name, "digest": { "sha256": "a1".repeat(32) } });
        let built = format!("{BUILD}.tar.gz");
        assert_eq!(
            refused(|s| subjects(s).swap(0, 1)),
            format!(
                "the file {built} comes before any check, and must follow the check that made it"
            )
        );
        assert_eq!(
            refused(|s| subjects(s).insert(4, file(TEST))),
            format!("cli:test failed and names the file {TEST}")
        );
        let replayed = example()["subject"][4]["digest"]["sha256"].clone();
        let replayed = replayed.as_str().unwrap();
        assert_eq!(
            refused(|s| subjects(s).push(file(replayed))),
            format!("site:archive was replayed and names the file {replayed}")
        );
        assert_eq!(
            refused(|s| subjects(s)[1] = file(TEST)),
            format!(
                "cli:build names the file {TEST}, which is not its key, alone or followed by a \
                 dot and an ending, in letters, digits, '.', '_' and '-'"
            )
        );

        let (first, second) = (format!("{BUILD}.Zip"), &built);
        assert!(answered(|s| subjects(s).insert(1, file(&first))).is_ok());
        for out_of_order_or_twice in [&first, second] {
            assert_eq!(
                refused(|s| subjects(s).insert(2, file(out_of_order_or_twice))),
                "the statement's subjects are not its results and their files"
            );
        }

        let unsaid = refused(|s| {
            let executor = &mut configuration(s)[1]["annotations"];
            executor.as_object_mut().unwrap().remove("pushed").unwrap();
        });
        assert_eq!(
            unsaid,
            "the run names files and does not say whether it pushed them"
        );
        assert_eq!(
            refused(|s| configuration(s)[1]["annotations"]["pushed"] = json!("yes")),
            "the entry executor has pushed \"yes\", and it must be true or false"
        );
        assert_eq!(
            refused(|s| {
                subjects(s).remove(1);
            }),
            "the run names no file and says whether it pushed them"
        );
    }
}
