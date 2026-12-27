//! The files that a signed run names and its word of whether it pushed
//! them: the one reader of a result's `files` and a run's `pushed`.
//!
//! sluice owns this form, and its change
//! `sluice-reads-a-signed-run-that-names-its-files` fixes it at commit
//! 905d7231a. A result that ran and passed may name each file that its
//! check made, by the result's key, with the SHA-256 of the file's bytes
//! (a-pass-names-the-digest-of-each-file-its-check-made). The run's
//! statement has one subject for each result, followed by one for each of
//! its files.
//!
//! A run is signed in one of two forms. One signed after its push says in
//! `pushed` whether it pushed its files, and one signed before its push
//! says nothing of it, since the push then ends with the signed result
//! itself (a-run-ends-with-the-push-of-its-cache-entries). A record under a
//! signer's ref may be of a run that never pushed, so one that names files
//! must say ([`says_of_its_push`]), and they count only where it says that it
//! did ([`pushed`]). A result that the store holds
//! stands only after its files, so there they count whatever it says
//! ([`named`]). A run that names no file has none to push and says nothing.
//!
//! Both members are read by this module alone, so no file is taken from a
//! run that was not held to the form.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use timber_seams::{Digest, Outcome};

use super::{Run, RunResult, Subject};

/// The files that a result names, each by its name with its digest, in
/// the byte order of their names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct Files(BTreeMap<String, String>);

/// Whether the run pushed the files that it names, where it says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct Pushed(Option<bool>);

impl Pushed {
    /// A run's word that it pushed its files, or that it did not.
    pub fn of(pushed: bool) -> Pushed {
        Pushed(Some(pushed))
    }
}

/// The digest of each file that `result` names, where `run` pushed them:
/// what its cache entries are found by. The run was held to the form.
pub fn pushed(run: &Run, result: &RunResult) -> Vec<Digest> {
    match run.pushed.0 {
        Some(true) => named(result),
        _ => Vec::new(),
    }
}

/// Whether `run`, a record under a signer's ref, says of its push what one
/// there must: a run that names a file says whether it pushed them; or why
/// not.
pub fn says_of_its_push(run: &Run) -> Result<(), String> {
    let names = run.results.iter().any(|r| !r.files.0.is_empty());
    if names && run.pushed.0.is_none() {
        return Err("the run names files and does not say whether it pushed them".into());
    }
    Ok(())
}

/// The digest of each file that `result` names, whatever its run says of a
/// push: what a signed result read from the store is found by. The run was
/// held to the form.
pub fn named(result: &RunResult) -> Vec<Digest> {
    let files = result.files.0.values();
    files
        .filter_map(|hex| Digest::parse(&format!("sha256:{hex}")).ok())
        .collect()
}

/// The subjects that the statement of `run` must have: for each result in
/// order, its check's, and then one for each file that it names. Or the
/// first point of sluice's form that the run breaks, in the order in which
/// sluice's reader checks them.
pub(super) fn subjects(run: &Run) -> Result<Vec<Subject>, String> {
    let mut subjects = Vec::new();
    for result in &run.results {
        held_to_the_form(result)?;
        subjects.push(subject(
            format!("{}@{}", result.check, run.claims.system),
            &result.key,
        ));
        for (file, digest) in &result.files.0 {
            subjects.push(subject(file.clone(), digest));
        }
    }
    let mut named = BTreeSet::new();
    for file in run.results.iter().flat_map(|r| r.files.0.keys()) {
        if !named.insert(file) {
            return Err(format!("two results name the file {file}"));
        }
    }
    match (named.is_empty(), run.pushed.0) {
        (true, Some(_)) => Err("the run names no file and says whether it pushed them".into()),
        _ => Ok(subjects),
    }
}

/// Whether `result` may name the files that it does: it ran and passed,
/// and each file has a name of its key and a SHA-256; or why not.
fn held_to_the_form(result: &RunResult) -> Result<(), String> {
    let check = &result.check;
    if let Some(file) = result.files.0.keys().next() {
        if result.replayed {
            return Err(format!("{check} was replayed and names the file {file}"));
        }
        if result.outcome != Outcome::Pass {
            return Err(format!("{check} failed and names the file {file}"));
        }
    }
    for (file, digest) in &result.files.0 {
        if !names_a_file_of(file, &result.key) {
            return Err(format!(
                "{check} names the file {file}, which is not its key, alone or followed by \
                 a dot and an ending, in letters, digits, '.', '_' and '-'"
            ));
        }
        if !is_sha256(digest) {
            return Err(format!(
                "{check} gives the file {file} the digest {digest}, which is not 64 \
                 lowercase hex digits"
            ));
        }
    }
    Ok(())
}

/// Whether `file` is `key`, alone or followed by a dot and an ending of at
/// least one character, all of it in ASCII letters, digits, `.`, `_`, `-`.
fn names_a_file_of(file: &str, key: &str) -> bool {
    let of_the_key = file.strip_prefix(key).is_some_and(|rest| {
        rest.is_empty() || rest.strip_prefix('.').is_some_and(|e| !e.is_empty())
    });
    of_the_key
        && file
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Whether `digest` is 64 lowercase hex digits.
pub fn is_sha256(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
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

    use timber_fakes::form::run as statement;

    use super::super::tests::read;
    use super::*;

    const KEY: &str = "4863a9af";

    /// A result of `check` on `key` that ran and passed and names each of
    /// `files` with its digest.
    fn built(check: &str, key: &str, files: &[(&str, &str)]) -> Value {
        let files: BTreeMap<_, _> = files.iter().copied().collect();
        json!({ "check": check, "key": key, "outcome": "pass", "files": files })
    }

    /// The answer to a run of `results` that says `pushed`, where it says,
    /// its subjects those of its results and their files.
    fn answered(results: &[Value], pushed: Option<bool>) -> Result<Run, String> {
        let mut statement = statement("c0ffee", "linux-x64", results);
        if let Some(pushed) = pushed {
            statement["predicate"]["pushed"] = json!(pushed);
        }
        read(&statement)
    }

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

    #[test]
    fn a_file_named_in_another_form_is_unreadable() {
        let digest = "a1".repeat(32);
        let lint = built("app:lint", "6de6b709", &[]);
        for file in [KEY.to_string(), format!("{KEY}.tar.gz")] {
            let build = built("app:build", KEY, &[(&file, &digest)]);
            assert!(
                answered(&[build, lint.clone()], Some(true)).is_ok(),
                "{file}"
            );
        }
        for file in [
            "6de6b709.tar.gz".to_string(),
            format!("{KEY}/web.js"),
            format!("{KEY}."),
            format!("{KEY}-web"),
            format!("{KEY}.tar gz"),
        ] {
            let build = built("app:build", KEY, &[(&file, &digest)]);
            assert_eq!(
                answered(&[build, lint.clone()], Some(true)),
                Err(format!(
                    "app:build names the file {file}, which is not its key, alone or \
                     followed by a dot and an ending, in letters, digits, '.', '_' and '-'"
                ))
            );
        }
        let file = format!("{KEY}.tar.gz");
        for digest in [&digest[1..], &digest.to_uppercase()] {
            let build = built("app:build", KEY, &[(&file, digest)]);
            assert_eq!(
                answered(&[build, lint.clone()], Some(true)),
                Err(format!(
                    "app:build gives the file {file} the digest {digest}, which is not 64 \
                     lowercase hex digits"
                ))
            );
        }
    }

    #[test]
    fn only_a_check_that_ran_and_passed_names_a_file_and_once() {
        let file = format!("{KEY}.tar.gz");
        let digest = "a1".repeat(32);
        let named = |check: &str| built(check, KEY, &[(&file, &digest)]);

        let mut failed = named("cli:test");
        failed["outcome"] = json!("fail");
        assert_eq!(
            answered(&[failed], Some(true)),
            Err(format!("cli:test failed and names the file {file}"))
        );

        // A replay is told as one, whatever its outcome.
        for outcome in ["pass", "fail"] {
            let mut replayed = named("site:archive");
            replayed["replayed"] = json!(true);
            replayed["outcome"] = json!(outcome);
            assert_eq!(
                answered(&[replayed], Some(true)),
                Err(format!(
                    "site:archive was replayed and names the file {file}"
                ))
            );
        }

        assert_eq!(
            answered(&[named("app:build"), named("app:pack")], Some(true)),
            Err(format!("two results name the file {file}"))
        );
    }

    #[test]
    fn a_run_that_names_files_may_say_whether_it_pushed_them_and_no_other_does() {
        let named = [built("app:build", KEY, &[(KEY, &"a1".repeat(32))])];
        let digest = Digest::parse(&format!("sha256:{}", "a1".repeat(32))).unwrap();
        for (says, counts) in [(None, false), (Some(false), false), (Some(true), true)] {
            let run = answered(&named, says).unwrap();
            assert_eq!(run.pushed, Pushed(says));
            let result = &run.results[0];
            assert_eq!(super::named(result), std::slice::from_ref(&digest));
            let under_a_ref = if counts { vec![digest.clone()] } else { vec![] };
            assert_eq!(super::pushed(&run, result), under_a_ref, "{says:?}");
            assert_eq!(says_of_its_push(&run).is_ok(), says.is_some());
        }
        for pushed in [true, false] {
            assert_eq!(
                answered(&[built("app:build", KEY, &[])], Some(pushed)),
                Err("the run names no file and says whether it pushed them".into())
            );
        }
    }
}
