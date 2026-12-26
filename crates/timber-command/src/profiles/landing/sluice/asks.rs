//! An ask for checks at a landed revision, made by one run of `sluice
//! check`, which answers without waiting for them
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version). Its
//! answer is read from the document that sluice prints: a key that timber
//! does not know is passed over, and a document that does not answer the
//! ask is unreadable, naming what is wrong. A refusal is told from a
//! failure by its own document alone, so a sluice too old to have the
//! command is unreadable with its words, and never a refusal
//! (absent-refused-and-unreadable-are-three-answers).

use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use timber_seams::{
    AskState, AskedCheck, AsksAnswered, Branch, Check, NoAsk, Revision, SeamError, SeamResult, Why,
};

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

/// The exit of a sluice that refused.
const REFUSED: i32 = 2;

/// What `sluice check --json` prints of an ask it took.
#[derive(Deserialize)]
struct Document {
    revision: String,
    checks: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    check: String,
    state: String,
    why: Option<String>,
}

/// What a command of sluice prints under `--json` where it answers no
/// document of its own.
#[derive(Deserialize)]
struct Failure {
    error: Said,
}

#[derive(Deserialize)]
struct Said {
    kind: String,
    message: String,
}

/// An ask for `checks` at `commit`, the whole id of `revision`, a revision
/// of `branch`.
pub(super) struct Ask<'a> {
    pub branch: &'a Branch,
    pub revision: &'a Revision,
    pub commit: &'a str,
    pub checks: &'a [Check],
}

/// An ask for `checks` at `revision` not taken, for `because`.
pub(super) fn not_taken(revision: &Revision, checks: &[Check], because: NoAsk) -> Why {
    Why::NotAsked {
        revision: revision.clone(),
        checks: checks.to_vec(),
        because,
    }
}

impl Ask<'_> {
    fn args(&self) -> Vec<&str> {
        let mut args = vec!["check", self.commit];
        for check in self.checks {
            args.extend(["--check", check.as_str()]);
        }
        args.extend(["--branch", self.branch.as_str(), "--json"]);
        args
    }

    /// The ask made of `sluice`, run in `repository`.
    pub fn made(&self, sluice: &Tool, repository: &Path) -> SeamResult<AsksAnswered> {
        let args = self.args();
        let ran = sluice.ran(Some(repository), &args, GIT_REPOSITORY_ENV, &[])?;
        match ran.code {
            Some(0) => {}
            Some(REFUSED) => {
                return Err(match printed::<Failure>(&ran) {
                    Ok(Failure { error }) if error.kind == "refused" => SeamError::refused(
                        sluice.source(),
                        not_taken(self.revision, self.checks, NoAsk::Refused),
                        Some(error.message),
                    ),
                    _ => failed(sluice, &args, &ran),
                });
            }
            _ => return Err(failed(sluice, &args, &ran)),
        }
        let checks = printed(&ran)
            .map_err(|e| format!("its answer is no document of an ask: {e}"))
            .and_then(|document| self.stands(&document))
            .map_err(|wrong| sluice.unreadable(&args, wrong))?;
        Ok(AsksAnswered {
            by: sluice.source().clone(),
            checks,
        })
    }

    /// Where `document` says each check stands, in the order asked; or what
    /// is wrong with it as an answer to this ask.
    fn stands(&self, document: &Document) -> Result<Vec<AskedCheck>, String> {
        if document.revision != self.commit {
            return Err(format!(
                "it answered for {}, and was asked for {}",
                document.revision, self.commit
            ));
        }
        self.checks
            .iter()
            .map(|check| {
                let row = document
                    .checks
                    .iter()
                    .find(|row| row.check == check.as_str())
                    .ok_or_else(|| format!("its answer leaves out {check}"))?;
                Ok(AskedCheck {
                    check: check.clone(),
                    state: state(row)?,
                })
            })
            .collect()
    }
}

/// `row`'s state, or that timber knows none of its name.
fn state(row: &Row) -> Result<AskState, String> {
    let why = row.why.clone();
    match row.state.as_str() {
        "running" => Ok(AskState::Running),
        "waiting" => Ok(AskState::Waiting { why }),
        "passed" => Ok(AskState::Passed),
        "failed" => Ok(AskState::Failed { why }),
        other => Err(format!(
            "it says that {} is {other}, a state that this timber does not know",
            row.check
        )),
    }
}

/// The document that `ran` printed.
fn printed<T: DeserializeOwned>(ran: &Ran) -> serde_json::Result<T> {
    serde_json::from_slice(&ran.stdout)
}

/// Unreadable with sluice's words: its error document's message where it
/// printed one, and otherwise what it said on its standard error.
fn failed(sluice: &Tool, args: &[&str], ran: &Ran) -> SeamError {
    match printed::<Failure>(ran) {
        Ok(Failure { error }) => sluice.unreadable(args, error.message),
        Err(_) => sluice.failed(args, ran),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use timber_seams::{Landing, Seam, Source};

    use super::super::Sluice;
    use super::*;
    use crate::profiles::run::stand_in::StandIn;

    /// The commit of sluice's example documents.
    const COMMIT: &str = "4f1c9ae2b7d05c3e8a61f94d20b8e7c3a5d6f018";
    const REMOTE: &str = "https://git.example/shop.git";

    /// sluice's own examples of an answer, one for each state of an ask,
    /// byte for byte from `crates/sluice/tests/docs/check/` of its main.
    const PASSED: &str = include_str!("fixtures/check/passed.json");
    const FAILED: &str = include_str!("fixtures/check/failed.json");
    const RUNNING: &str = include_str!("fixtures/check/running.json");
    const WAITING: &str = include_str!("fixtures/check/waiting.json");

    /// A git whose repository holds [`COMMIT`] alone, by its short id too.
    fn git() -> StandIn {
        StandIn::new("git", |call| {
            let named = call.args_text().pop().unwrap_or_default();
            let held = [COMMIT, "4f1c9ae"].map(|id| format!("{id}^{{commit}}"));
            Ok(match held.contains(&named) {
                true => Ran::exited(0, format!("{COMMIT}\n"), ""),
                false => Ran::exited(1, "", ""),
            })
        })
    }

    /// A sluice whose every run exits with `code`, having printed `stdout`
    /// and said `stderr`.
    fn sluice(code: i32, stdout: impl ToString, stderr: &str) -> StandIn {
        let (stdout, stderr) = (stdout.to_string(), stderr.to_string());
        StandIn::new("sluice", move |_| {
            Ok(Ran::exited(code, stdout.clone(), stderr.clone()))
        })
    }

    fn checks(names: &[&str]) -> Vec<Check> {
        names.iter().map(|name| Check::new(*name)).collect()
    }

    fn landing(remote: Option<&str>) -> Sluice {
        Sluice::new("/shop", remote.map(Into::into))
    }

    /// `names` asked for at `4f1c9ae` of `main`.
    fn ask(names: &[&str]) -> SeamResult<AsksAnswered> {
        let revision = Revision::new("4f1c9ae");
        landing(Some(REMOTE)).ask_checks(&Branch::new("main"), &revision, &checks(names))
    }

    /// The answer of a sluice that printed `document` to an ask for `name`.
    fn answered(document: impl ToString, name: &str) -> SeamResult<AskState> {
        let _git = git();
        let _sluice = sluice(0, document, "");
        ask(&[name]).map(|mut answered| answered.checks.remove(0).state)
    }

    fn source() -> Source {
        Source::new(Seam::Landing, "sluice")
    }

    /// The words of an ask that is unreadable from sluice's landing.
    fn unreadable<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, source());
                assert!(u.what.starts_with("sluice check "), "{}", u.what);
                u.said.expect("sluice's words")
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    fn document(checks: Value) -> Value {
        json!({ "branch": "main", "revision": COMMIT, "checks": checks })
    }

    #[test]
    fn sluice_check_is_run_once_for_two_checks_in_the_repository() {
        let _git = git();
        let sluice = sluice(
            0,
            document(json!([
                { "check": "shop:accessibility", "state": "waiting", "why": "no machine may run it" },
                { "check": "shop:load-test", "state": "running" },
            ])),
            "",
        );
        let answered = ask(&["shop:load-test", "shop:accessibility"]).unwrap();
        assert_eq!(
            serde_json::to_value(&answered).unwrap()["checks"],
            json!([
                { "check": "shop:load-test", "state": "running" },
                { "check": "shop:accessibility", "state": "waiting", "why": "no machine may run it" },
            ])
        );
        assert_eq!(answered.by, source());
        let calls = sluice.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(
            calls[0].args_text().join(" "),
            format!(
                "check {COMMIT} --check shop:load-test --check shop:accessibility --branch main --json"
            )
        );
        assert_eq!(calls[0].dir.as_deref(), Some(Path::new("/shop")));
        for name in GIT_REPOSITORY_ENV {
            assert_eq!(calls[0].var(name), None, "{name}");
        }
    }

    #[test]
    fn sluice_check_answers_each_state_of_its_examples() {
        assert_eq!(answered(PASSED, "#check-tools"), Ok(AskState::Passed));
        assert_eq!(answered(RUNNING, "#check-e2e"), Ok(AskState::Running));
        assert_eq!(
            answered(FAILED, "#check-e2e"),
            Ok(AskState::Failed {
                why: Some("cli:e2e failed".into())
            })
        );
        let why = "no machine may run it now: it may run only in the pool forge, which has no runner for linux-arm64";
        assert_eq!(
            answered(WAITING, "#check-e2e"),
            Ok(AskState::Waiting {
                why: Some(why.into())
            })
        );
    }

    #[test]
    fn sluice_check_passes_over_a_key_it_does_not_know() {
        let mut document = document(json!([
            { "check": "shop:load-test", "state": "running", "priority": 3 },
        ]));
        document["queued_behind"] = json!({ "count": 2 });
        assert_eq!(answered(document, "shop:load-test"), Ok(AskState::Running));
    }

    #[test]
    fn sluice_check_with_a_state_it_does_not_know_is_unreadable() {
        let document = document(json!([{ "check": "shop:load-test", "state": "paused" }]));
        let said = unreadable(answered(document, "shop:load-test"));
        assert!(said.contains("shop:load-test is paused"), "{said}");
    }

    #[test]
    fn sluice_check_that_leaves_a_check_out_is_unreadable() {
        let document = document(json!([{ "check": "shop:load-test", "state": "running" }]));
        let said = unreadable(answered(document, "shop:accessibility"));
        assert!(said.contains("leaves out shop:accessibility"), "{said}");
        let said = unreadable(answered("asked", "shop:accessibility"));
        assert!(said.contains("no document of an ask"), "{said}");
    }

    #[test]
    fn sluice_check_of_another_revision_is_unreadable() {
        let other = "9".repeat(40);
        let mut document = document(json!([{ "check": "shop:load-test", "state": "passed" }]));
        document["revision"] = json!(other);
        let said = unreadable(answered(document, "shop:load-test"));
        assert!(said.contains(&other) && said.contains(COMMIT), "{said}");
    }

    #[test]
    fn sluice_check_refused_names_each_check_and_carries_its_words() {
        let _git = git();
        let words = "no task of 4f1c9ae has shop:scan";
        let refusal = json!({ "error": { "kind": "refused", "message": words, "next": [] } });
        let _sluice = sluice(2, refusal, "");
        let why = Why::NotAsked {
            revision: Revision::new("4f1c9ae"),
            checks: checks(&["shop:scan"]),
            because: NoAsk::Refused,
        };
        assert_eq!(
            ask(&["shop:scan"]),
            Err(SeamError::refused(&source(), why, Some(words.into())))
        );
    }

    /// A failure is told from a refusal by its document's kind, and by
    /// there being one at all.
    #[test]
    fn sluice_check_that_fails_is_unreadable_and_not_refused() {
        let _git = git();
        let older = "error: unrecognized subcommand 'check'";
        let _older = sluice(2, "", &format!("{older}\n"));
        assert_eq!(unreadable(ask(&["shop:load-test"])), older);

        let internal = json!({ "error": { "kind": "internal", "message": "the host is gone" } });
        for code in [1, 2] {
            let _failed = sluice(code, &internal, "");
            assert_eq!(unreadable(ask(&["shop:load-test"])), "the host is gone");
        }
    }

    #[test]
    fn sluice_check_with_no_sluice_is_unreadable_naming_it() {
        let _git = git();
        let _none = StandIn::missing("sluice");
        let said = unreadable(ask(&["shop:load-test"]));
        assert!(said.contains("No such file"), "{said}");
    }

    /// No stand-in answers `sluice` here, so a run of it would panic.
    #[test]
    fn sluice_check_is_not_run_at_a_revision_not_held() {
        let _git = git();
        let revision = Revision::new("0000000");
        let not = landing(Some(REMOTE)).ask_checks(
            &Branch::new("main"),
            &revision,
            &checks(&["shop:load-test"]),
        );
        assert_eq!(
            not,
            Err(SeamError::absent(&source(), "revision 0000000".to_string()))
        );
    }

    /// Neither git nor sluice has a stand-in here, so a run would panic.
    #[test]
    fn sluice_check_is_not_run_with_no_remote_bound() {
        let revision = Revision::new("4f1c9ae");
        let checks = checks(&["shop:accessibility"]);
        let not = landing(None).ask_checks(&Branch::new("main"), &revision, &checks);
        let why = Why::NotAsked {
            revision,
            checks,
            because: NoAsk::Unsigned,
        };
        assert_eq!(not, Err(SeamError::refused(&source(), why, None)));
    }
}
