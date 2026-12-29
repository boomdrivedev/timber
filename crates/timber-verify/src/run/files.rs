//! The files that a signed run names and its word of whether it pushed
//! them: the one reader of the two.
//!
//! sluice owns this form. A result that ran and passed may name each file
//! that its check made, by the result's key, with the SHA-256 of the file's
//! bytes (a-pass-names-the-digest-of-each-file-its-check-made): each is a
//! subject of the run's statement, after its check's. A run that names a file
//! says whether it pushed its files
//! (a-run-ends-with-the-push-of-its-cache-entries).

use std::collections::{BTreeMap, BTreeSet};

use timber_seams::{Digest, Outcome};

use super::{Run, RunResult};

/// The files that a result names, each by its name with its digest, in
/// the byte order of their names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files(BTreeMap<String, String>);

impl Files {
    /// The file `name` of `digest`, which is named once.
    pub(super) fn add(&mut self, name: &str, digest: &str) -> Result<(), String> {
        match self.0.insert(name.into(), digest.into()) {
            None => Ok(()),
            Some(_) => Err(format!("two subjects are named {name}")),
        }
    }
}

/// The digest of each file that `result` names, where `run` pushed them:
/// what its cache entries are found by. The run was held to the form.
pub fn pushed(run: &Run, result: &RunResult) -> Vec<Digest> {
    if run.pushed != Some(true) {
        return Vec::new();
    }
    let files = result.files.0.values();
    files
        .filter_map(|hex| Digest::parse(&format!("sha256:{hex}")).ok())
        .collect()
}

/// The first point of sluice's form that the files of `run` break, where
/// they break one.
pub(super) fn held_to_the_form(run: &Run) -> Result<(), String> {
    run.results.iter().try_for_each(may_name)?;
    let mut named = BTreeSet::new();
    for file in run.results.iter().flat_map(|r| r.files.0.keys()) {
        if !named.insert(file) {
            return Err(format!("two results name the file {file}"));
        }
    }
    match (named.is_empty(), run.pushed) {
        (false, None) => Err("the run names files and does not say whether it pushed them".into()),
        (true, Some(_)) => Err("the run names no file and says whether it pushed them".into()),
        _ => Ok(()),
    }
}

/// Whether `result` may name the files that it does: it ran and passed,
/// and each file has a name of its key and a SHA-256; or why not.
fn may_name(result: &RunResult) -> Result<(), String> {
    let check = &result.check;
    if let Some(file) = result.files.0.keys().next() {
        match result.outcome {
            None => return Err(format!("{check} was replayed and names the file {file}")),
            Some(Outcome::Fail) => return Err(format!("{check} failed and names the file {file}")),
            Some(Outcome::Pass) => {}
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
fn is_sha256(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use timber_fakes::form::{run as statement, says_pushed};

    use super::super::tests::read;
    use super::*;

    const KEY: &str = "4863a9af";

    /// A result of `check` on `key` that ran and passed and names each of
    /// `files` with its digest.
    fn built(check: &str, key: &str, files: &[(&str, &str)]) -> Value {
        let files: BTreeMap<_, _> = files.iter().copied().collect();
        json!({ "check": check, "key": key, "outcome": "pass", "files": files })
    }

    /// The answer to a run of `results` that says `pushed`, where it says.
    fn answered(results: &[Value], pushed: Option<bool>) -> Result<Run, String> {
        let mut statement = statement("c0ffee", "linux-x64", results);
        if let Some(pushed) = pushed {
            says_pushed(&mut statement, pushed);
        }
        read(&statement)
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
    fn a_run_says_whether_it_pushed_exactly_where_it_names_files() {
        let named = [built("app:build", KEY, &[(KEY, &"a1".repeat(32))])];
        assert_eq!(
            answered(&named, None),
            Err("the run names files and does not say whether it pushed them".into())
        );
        for pushed in [true, false] {
            assert_eq!(
                answered(&named, Some(pushed)).map(|run| run.pushed),
                Ok(Some(pushed))
            );
            assert_eq!(
                answered(&[built("app:build", KEY, &[])], Some(pushed)),
                Err("the run names no file and says whether it pushed them".into())
            );
        }
    }
}
