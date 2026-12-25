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
//! Everything else is passed over, whatever its shape.
//!
//! What one record says decides whether a version counts, so a member that
//! is read here and stands twice is refused, and so is a list or a null in
//! the place of an object, a text, or a true or false. No part of the
//! payload is read into a JSON value first, which would keep the last of
//! two members in silence.
//!
//! The typed read of the statement passes over an entry of `configuration`
//! and a mark, whatever each is, and [`parts`] then finds its bytes in the
//! payload. They are not kept with `serde_json`'s feature `raw_value`, which
//! changes what every other reader of the program reads into a value.
//!
//! The files and the word of their push are read here and held to their
//! form by [`super::files`], as for sluice's own form.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use timber_seams::Outcome;

use super::files::{self, Files};
use super::records::{self, Run, RunResult};

/// A `T` that is read from an object alone: a derived struct reads a list of
/// its members too, in their order.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Members<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Members<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, members: A) -> Result<Object<T>, A::Error> {
                T::deserialize(MapAccessDeserializer::new(members)).map(Object)
            }
        }
        from.deserialize_map(Members(PhantomData))
    }
}

/// A member that may be left out, and that is a `T` where it stands: an
/// `Option` alone reads a null as left out.
fn given<'de, D: Deserializer<'de>, T: Deserialize<'de>>(from: D) -> Result<Option<T>, D::Error> {
    T::deserialize(from).map(Some)
}

#[derive(Deserialize)]
struct Statement {
    #[serde(rename = "_type")]
    statement: String,
    subject: Vec<Object<Subject>>,
    predicate: Object<TestResult>,
}

#[derive(Deserialize)]
struct Subject {
    name: String,
    digest: Object<Sha256>,
    #[serde(default, deserialize_with = "given")]
    annotations: Option<Object<Replayed>>,
}

/// A subject's digest. in-toto lets it hold one of another algorithm too,
/// which no run is counted by.
#[derive(Deserialize)]
struct Sha256 {
    #[serde(default, deserialize_with = "given")]
    sha256: Option<String>,
}

/// A subject's annotations: whether the mark stands, once. [`marked`] reads
/// it from its bytes, so that a refusal can print it.
#[derive(Deserialize)]
struct Replayed {
    #[serde(default, deserialize_with = "given")]
    replayed: Option<IgnoredAny>,
}

/// The predicate. An entry of `configuration` is passed over here, since
/// only two of them are read, each by [`entry`].
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TestResult {
    result: String,
    configuration: Vec<IgnoredAny>,
    #[serde(default)]
    passed_tests: Vec<String>,
    #[serde(default)]
    warned_tests: Vec<String>,
    #[serde(default)]
    failed_tests: Vec<String>,
}

/// An entry of `configuration`: whether it has a name, of any shape, once.
#[derive(Deserialize)]
struct Named {
    #[serde(default)]
    name: Option<IgnoredAny>,
}

/// The entry `combination`.
#[derive(Deserialize)]
struct Combination {
    #[serde(default, deserialize_with = "given")]
    digest: Option<Object<GitCommit>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GitCommit {
    #[serde(default, deserialize_with = "given")]
    git_commit: Option<String>,
}

/// The entry `executor`.
#[derive(Deserialize)]
struct Executor {
    #[serde(default, deserialize_with = "given")]
    annotations: Option<Object<Pushed>>,
}

/// The executor's annotations, the mark read as in [`Replayed`].
#[derive(Deserialize)]
struct Pushed {
    #[serde(default, deserialize_with = "given")]
    pushed: Option<IgnoredAny>,
}

/// The run that `payload`, a statement of a Test Result, holds; or the first
/// point of the form that it breaks.
pub(super) fn read(payload: &[u8]) -> Result<Run, String> {
    let Object(statement): Object<Statement> = serde_json::from_slice(payload)
        .map_err(|e| format!("the envelope holds no Test Result: {e}"))?;
    records::is_in_totos(&statement.statement)?;
    let run = run(&statement, payload)?;
    files::subjects(&run)?;
    Ok(run)
}

/// The run that `statement`, as `payload` gives it, holds, its files not yet
/// held to every point of their form.
fn run(statement: &Statement, payload: &[u8]) -> Result<Run, String> {
    let Object(read) = &statement.predicate;
    let configuration = at(payload, &["predicate", "configuration"]);
    let configuration: Vec<&[u8]> = with_bytes(&read.configuration, configuration)
        .map(|(_, entry)| entry)
        .collect();
    let (Object(combination), _): (Object<Combination>, _) = entry(&configuration, "combination")?;
    let combination = combination
        .digest
        .and_then(|Object(digest)| digest.git_commit)
        .ok_or(
            "the entry combination has no gitCommit, and must give the commit that the run tested",
        )?;
    let (Object(executor), bytes): (Object<Executor>, _) = entry(&configuration, "executor")?;
    let pushed = (executor.annotations)
        .and_then(|Object(marks)| marks.pushed)
        .map(|_| at(bytes, &["annotations", "pushed"]));
    let pushed = marked("the entry executor", "pushed", pushed)?;
    let mut outcomes = Outcomes::of(read)?;

    let mut on: Option<&str> = None;
    let mut named: BTreeSet<&str> = BTreeSet::new();
    let mut results: Vec<RunResult> = Vec::new();
    for (Object(subject), bytes) in with_bytes(&statement.subject, at(payload, &["subject"])) {
        let name = subject.name.as_str();
        let digest = (subject.digest.0.sha256.as_ref())
            .ok_or_else(|| format!("the subject {name} has no sha256 digest"))?;
        let replayed = (subject.annotations.as_ref())
            .and_then(|Object(marks)| marks.replayed)
            .map(|_| at(bytes, &["annotations", "replayed"]));
        let replayed = marked(&format!("the subject {name}"), "replayed", replayed)?;
        let Some((check, system)) = name.rsplit_once('@') else {
            let Some(made_by) = results.last_mut() else {
                return Err(format!(
                    "the file {name} comes before any check, and must follow the check that \
                     made it"
                ));
            };
            made_by.files.add(&made_by.check, name, digest)?;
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
    agrees(read)?;
    Ok(Run {
        combination,
        system: system.into(),
        results,
        pushed: pushed.into(),
    })
}

/// The one entry of `configuration` named `name`, read as a `T`, with its
/// bytes.
fn entry<'a, T: Deserialize<'a>>(
    configuration: &[&'a [u8]],
    name: &str,
) -> Result<(T, &'a [u8]), String> {
    let mut found = Vec::new();
    for entry in configuration {
        if name_of(entry)?.as_deref() == Some(name) {
            found.push(*entry);
        }
    }
    match found.as_slice() {
        [one] => serde_json::from_slice(one)
            .map(|read| (read, *one))
            .map_err(|e| format!("the entry {name} is not a Test Result's: {e}")),
        _ => Err(format!(
            "configuration holds {} entries named {name}, and must hold one",
            found.len()
        )),
    }
}

/// The name of `entry`; none where it is no object or has no text as its
/// name, since such an entry is passed over; or a refusal where it gives its
/// name twice.
fn name_of(entry: &[u8]) -> Result<Option<String>, String> {
    if !entry.starts_with(b"{") {
        return Ok(None);
    }
    let named: Named = serde_json::from_slice(entry)
        .map_err(|e| format!("an entry of configuration does not read: {e}"))?;
    Ok(named
        .name
        .and_then(|_| serde_json::from_slice(at(entry, &["name"])).ok()))
}

/// The true or false that the bytes of the mark `name` of `of` are, none
/// where it is left out. Any other shape is refused, a null among them.
fn marked(of: &str, name: &str, mark: Option<&[u8]>) -> Result<Option<bool>, String> {
    match mark {
        None => Ok(None),
        Some(b"true") => Ok(Some(true)),
        Some(b"false") => Ok(Some(false)),
        Some(other) => Err(format!(
            "{of} has {name} {}, and it must be true or false",
            String::from_utf8_lossy(other)
        )),
    }
}

/// The bytes of each value that `whole`, the JSON of a list or an object,
/// holds: a list's items, or an object's names and members in turn. `whole`
/// has been read before, so that it is JSON is not told here.
fn parts(whole: &[u8]) -> Vec<&[u8]> {
    let between = |b: &u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b',' | b':');
    let mut parts = Vec::new();
    let mut rest = whole.trim_ascii_start().get(1..).unwrap_or_default();
    loop {
        let start = rest.iter().take_while(|b| between(b)).count();
        rest = &rest[start..];
        let mut values = serde_json::Deserializer::from_slice(rest).into_iter::<IgnoredAny>();
        // The end of the list or the object is no value.
        let Some(Ok(_)) = values.next() else {
            return parts;
        };
        let (part, after) = rest.split_at(values.byte_offset());
        parts.push(part);
        rest = after;
    }
}

/// The bytes of the member that `path` leads to from the object `whole`,
/// each name of it given once; empty, which is no JSON, where it leads to
/// none.
fn at<'a>(whole: &'a [u8], path: &[&str]) -> &'a [u8] {
    path.iter().fold(whole, |object, name| {
        let named = |key: &[u8]| serde_json::from_slice::<String>(key).is_ok_and(|k| k == *name);
        parts(object)
            .as_chunks()
            .0
            .iter()
            .find(|[key, _]| named(key))
            .map_or(&[], |[_, member]| member)
    })
}

/// Each item of `read` with its bytes in `list`, the JSON that it was read
/// from.
fn with_bytes<'a, T>(read: &'a [T], list: &'a [u8]) -> impl Iterator<Item = (&'a T, &'a [u8])> {
    let none: &[u8] = &[];
    read.iter()
        .zip(parts(list).into_iter().chain(std::iter::repeat(none)))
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
    use serde_json::{json, Value};
    use timber_seams::{Seam, Source};

    use super::super::dsse;
    use super::super::fixtures::{NAMED, TEST_RESULT_STATEMENT};
    use super::super::records::tests::{in_a_pools_bundle, read, read_payload, signed};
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

    /// The answer to the example's text with `now` in the place of the first
    /// `was`, for a member that stands twice or in another shape.
    fn rewritten(was: &str, now: &str) -> Result<Run, String> {
        assert!(TEST_RESULT_STATEMENT.contains(was), "{was}");
        read_payload(&TEST_RESULT_STATEMENT.replacen(was, now, 1))
    }

    /// Holds each rewriting of the example, `(was, now)`, to a refusal that
    /// has `why` in its words.
    fn each_refused(cases: &[(&str, &str, &str)]) {
        for (was, now, why) in cases {
            let said = rewritten(was, now).expect_err(now);
            assert!(said.contains(why), "{now}: {said}");
        }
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
        assert_eq!(
            refused(|s| subjects(s).insert(2, file(&first))),
            format!(
                "cli:build names the file {first} after {second}, and must name its files in \
                 the byte order of their names"
            )
        );
        let twice = format!("cli:build names the file {second} twice, and must name it once");
        assert_eq!(refused(|s| subjects(s).insert(2, file(second))), twice);
        assert_eq!(
            refused(|s| {
                subjects(s).insert(2, file(&format!("{BUILD}.zip")));
                subjects(s).insert(3, file(second));
            }),
            twice
        );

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

    #[test]
    fn a_member_that_stands_twice_in_a_test_result_is_refused() {
        let replayed = r#""annotations": { "replayed": true }"#;
        let build = r#""name": "cli:build@linux-x64","#;
        let commit = r#""gitCommit": "f0b4e0048365b49a1ca11509b749ce04bbb4170e""#;
        each_refused(&[
            (
                replayed,
                r#""annotations": { "replayed": true, "replayed": false }"#,
                "duplicate field `replayed`",
            ),
            (
                replayed,
                r#""annotations": { "replayed": true, "replayed": null }"#,
                "duplicate field `replayed`",
            ),
            (
                replayed,
                r#""annotations": { "replayed": true }, "annotations": {}"#,
                "duplicate field `annotations`",
            ),
            (
                build,
                r#""name": "cli:docs@linux-x64", "name": "cli:build@linux-x64","#,
                "duplicate field `name`",
            ),
            (
                build,
                r#""digest": { "sha256": "00" }, "name": "cli:build@linux-x64","#,
                "duplicate field `digest`",
            ),
            (
                r#""digest": { "sha256""#,
                r#""digest": { "sha256": "00", "sha256""#,
                "duplicate field `sha256`",
            ),
            (
                r#""result": "FAILED""#,
                r#""result": "PASSED", "result": "FAILED""#,
                "duplicate field `result`",
            ),
            (
                r#""passedTests""#,
                r#""passedTests": [], "passedTests""#,
                "duplicate field `passedTests`",
            ),
            (
                r#""failedTests""#,
                r#""failedTests": ["cli:lint@linux-x64"], "failedTests""#,
                "duplicate field `failedTests`",
            ),
            (
                r#""warnedTests""#,
                r#""warnedTests": ["cli:lint@linux-x64"], "warnedTests""#,
                "duplicate field `warnedTests`",
            ),
            (
                r#""configuration""#,
                r#""configuration": [], "configuration""#,
                "duplicate field `configuration`",
            ),
            (
                r#""name": "combination""#,
                r#""name": "runner", "name": "combination""#,
                "an entry of configuration does not read: duplicate field `name`",
            ),
            (
                r#""name": "combination","#,
                r#""name": "combination", "digest": { "gitCommit": "c0ffee" },"#,
                "the entry combination is not a Test Result's: duplicate field `digest`",
            ),
            (
                commit,
                &format!(r#""gitCommit": "c0ffee", {commit}"#),
                "the entry combination is not a Test Result's: duplicate field `gitCommit`",
            ),
            (
                r#""name": "executor","#,
                r#""name": "executor", "annotations": { "pushed": false },"#,
                "the entry executor is not a Test Result's: duplicate field `annotations`",
            ),
            (
                r#""pushed": true"#,
                r#""pushed": false, "pushed": true"#,
                "the entry executor is not a Test Result's: duplicate field `pushed`",
            ),
        ]);
    }

    #[test]
    fn bytes_after_a_test_result_are_refused_as_such() {
        let whole = TEST_RESULT_STATEMENT.trim_end();
        for after in ["{}", "x", "\n]"] {
            let said = read_payload(&format!("{whole}{after}")).unwrap_err();
            assert!(
                said.starts_with("the envelope holds no Test Result: trailing characters at line "),
                "{after}: {said}"
            );
        }
        assert_eq!(read_payload(&format!("{whole}\n \t")), read(&example()));
    }

    /// A mark is told as it is written, and a member's name is what it
    /// spells.
    #[test]
    fn a_mark_keeps_its_text() {
        for (mark, shown) in [
            (r#""\u0074rue""#, r#""\u0074rue""#),
            ("1.0", "1.0"),
            (r#"{ "of" : [1,  2] }"#, r#"{ "of" : [1,  2] }"#),
        ] {
            assert_eq!(
                rewritten(r#""replayed": true"#, &format!(r#""replayed" : {mark} "#)),
                Err(format!(
                    "the subject site:archive@linux-x64 has replayed {shown}, and it must be \
                     true or false"
                ))
            );
            assert_eq!(
                rewritten(r#""pushed": true"#, &format!(r#""pushed" : {mark} "#)),
                Err(format!(
                    "the entry executor has pushed {shown}, and it must be true or false"
                ))
            );
        }
        assert_eq!(
            rewritten(r#""replayed""#, r#""re\u0070layed""#),
            read(&example())
        );
    }

    /// Each has the shape that a derived struct reads from a list, or an
    /// `Option` from a null.
    #[test]
    fn a_member_of_another_shape_in_a_test_result_is_refused() {
        let replayed = r#""annotations": { "replayed": true }"#;
        let commit = r#"{ "gitCommit": "f0b4e0048365b49a1ca11509b749ce04bbb4170e" }"#;
        let sha256 =
            r#"{ "sha256": "8819760256c2c828f9a1c02b8f9777612e7213963d15f36459b93c95df283a0d" }"#;
        let list = "invalid type: sequence, expected an object";
        each_refused(&[
            (replayed, r#""annotations": [true]"#, list),
            (replayed, r#""annotations": [{ "replayed": true }]"#, list),
            (
                replayed,
                r#""annotations": "replayed""#,
                "invalid type: string \"replayed\", expected an object",
            ),
            (
                replayed,
                r#""annotations": null"#,
                "invalid type: null, expected an object",
            ),
            (
                replayed,
                r#""annotations": { "replayed": null }"#,
                "the subject site:archive@linux-x64 has replayed null, and it must be true or false",
            ),
            (sha256, r#"["00"]"#, list),
            (sha256, r#"{ "sha256": null }"#, "invalid type: null, expected a string"),
            (commit, r#"["c0ffee"]"#, list),
            (commit, r#"{ "gitCommit": null }"#, "invalid type: null, expected a string"),
            (
                r#""pushed": true"#,
                r#""pushed": null"#,
                "the entry executor has pushed null, and it must be true or false",
            ),
            (
                r#""warnedTests": []"#,
                r#""warnedTests": null"#,
                "invalid type: null, expected a sequence",
            ),
        ]);

        let mut marks = example();
        configuration(&mut marks)[1]["annotations"] = json!([true]);
        let said = read(&marks).unwrap_err();
        assert!(said.starts_with(&format!(
            "the entry executor is not a Test Result's: {list}"
        )));
        let mut marks = example();
        configuration(&mut marks)[1]["annotations"] = Value::Null;
        let said = read(&marks).unwrap_err();
        assert!(
            said.contains("invalid type: null, expected an object"),
            "{said}"
        );

        // The members of each object as a list, in the order that they are
        // read in.
        let as_lists: [fn(&mut Value); 2] = [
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
        ];
        for as_list in as_lists {
            let said = refused(as_list);
            assert!(said.contains(list), "{said}");
        }
        assert_eq!(
            refused(|s| {
                let entry = configuration(s)[0].take();
                configuration(s)[0] = json!([entry["name"], entry["digest"]]);
            }),
            "configuration holds 0 entries named combination, and must hold one"
        );
    }

    #[test]
    fn what_a_test_result_holds_beside_is_passed_over_in_any_shape() {
        let whole = read(&example()).unwrap();
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        for entry in [
            "7",
            "null",
            r#""combination""#,
            r#"["combination"]"#,
            "{}",
            r#"{ "name": 7 }"#,
            r#"{ "name": null }"#,
            r#"{ "name": "\ud800" }"#,
            r#""\ud800""#,
            "1e999",
            r#"{ "name": "runner", "digest": 7, "digest": [], "annotations": [true] }"#,
            &format!(r#"{{ "name": "runner", "content": "\ud800", "annotations": {deep} }}"#),
        ] {
            let now = format!(r#""configuration": [{entry},"#);
            assert_eq!(
                rewritten(r#""configuration": ["#, &now),
                Ok(whole.clone()),
                "{entry}"
            );
        }
        for (was, now) in [
            (
                r#""result""#,
                format!(r#""url": 7, "url": {deep}, "result""#),
            ),
            (
                r#""_type""#,
                r#""more": "\ud800", "more": null, "_type""#.into(),
            ),
            (
                r#""confined""#,
                r#""cpus": 4, "cpus": null, "confined""#.into(),
            ),
            (
                r#""content""#,
                r#""digest": 7, "digest": null, "content""#.into(),
            ),
            (
                r#""replayed": true"#,
                format!(r#""replayed": true, "took": {deep}, "took": 1"#),
            ),
            (
                r#""digest": { "sha256""#,
                r#""digest": { "sha512": 7, "sha256""#.into(),
            ),
        ] {
            assert_eq!(rewritten(was, &now), Ok(whole.clone()), "{now}");
        }
    }
}
