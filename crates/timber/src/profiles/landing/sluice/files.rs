//! The files that a signed run names and its word of whether it pushed
//! them: the one reader of a result's `files` and a run's `pushed`.
//!
//! sluice owns this form, and its change
//! `sluice-reads-a-signed-run-that-names-its-files` fixes it at commit
//! 905d7231a. A result that ran and passed may name each file that its
//! check made, by the result's key, with the SHA-256 of the file's bytes
//! (a-pass-names-the-digest-of-each-file-its-check-made). A run that names
//! a file says whether it pushed its files
//! (a-run-ends-with-the-push-of-its-cache-entries). The run's statement
//! has one subject for each result, followed by one for each of its files.
//!
//! Both members are read by this module alone, so no file is taken from a
//! run that was not held to the form.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::records::{Run, Subject};

/// The files that a result names, each by its name with its digest, in
/// the byte order of their names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub(super) struct Files(BTreeMap<String, String>);

/// Whether the run pushed the files that it names, where it says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub(super) struct Pushed(Option<bool>);

/// The subjects that the statement of `run` must have: for each result in
/// order, its check's, and then one for each file that it names.
pub(super) fn subjects(run: &Run) -> Result<Vec<Subject>, String> {
    let mut subjects = Vec::new();
    for result in &run.results {
        subjects.push(subject(
            format!("{}@{}", result.check, run.claims.system),
            &result.key,
        ));
        for (file, digest) in &result.files.0 {
            subjects.push(subject(file.clone(), digest));
        }
    }
    Ok(subjects)
}

/// The subject named `name` whose SHA-256 is `digest`.
fn subject(name: String, digest: &str) -> Subject {
    Subject {
        name,
        digest: BTreeMap::from([("sha256".to_string(), digest.to_string())]),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::super::records::tests::statement;
    use super::*;

    const KEY: &str = "4863a9af";

    /// The predicate of a run of two checks that name no file.
    fn plain() -> Value {
        let results = [
            json!({ "check": "app:build", "key": KEY, "outcome": "pass" }),
            json!({ "check": "app:test", "key": "6de6b709", "outcome": "fail" }),
        ];
        statement("c0ffee", "linux-x64", &results)["predicate"].take()
    }

    #[test]
    fn a_run_that_names_no_file_has_its_results_as_subjects() {
        let mut empty = plain();
        empty["results"][0]["files"] = json!({});
        let mut null = plain();
        null["pushed"] = Value::Null;
        for predicate in [plain(), empty, null] {
            let run: Run = serde_json::from_value(predicate.clone()).unwrap();
            assert_eq!(
                subjects(&run),
                Ok(vec![
                    subject("app:build@linux-x64".into(), KEY),
                    subject("app:test@linux-x64".into(), "6de6b709"),
                ]),
                "{predicate}"
            );
        }
        for files in [Value::Null, json!({ KEY: 7 })] {
            let mut predicate = plain();
            predicate["results"][0]["files"] = files;
            assert!(
                serde_json::from_value::<Run>(predicate.clone()).is_err(),
                "{predicate}"
            );
        }
    }
}
