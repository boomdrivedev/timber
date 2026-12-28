//! The merge queue's signed statement of one run, the one reader of it: an
//! in-toto statement whose predicate holds each result, the system it ran
//! on and the commit it is for. Its subjects are the run's results and their
//! files: for each result, one named `<check>@<system>` with the key as its
//! sha256 digest, then one for each file that the result names ([`files`]).
//!
//! What a check came to is what this says and nothing written beside it: a
//! landing reads its verdicts from it, and whoever counts a result holds the
//! words around the envelope to it
//! (a-claim-counts-only-through-a-signer-the-policy-names).

use std::collections::BTreeMap;

use serde::Deserialize;
use timber_seams::{BuildId, Check, Envelope, Outcome, IN_TOTO};

use self::files::{Files, Pushed};

pub mod files;
mod written;

pub use self::written::{digest, written, Dsse, DsseSignature};

/// The type every in-toto statement names itself by.
const STATEMENT: &str = "https://in-toto.io/Statement/v1";

/// The predicate type of a sluice run.
pub const RUN: &str = "https://agentplot.github.io/sluice/run/v1";

#[derive(Deserialize)]
struct Statement {
    #[serde(rename = "_type")]
    statement: String,
    subject: Vec<Subject>,
    #[serde(rename = "predicateType")]
    predicate_type: String,
    predicate: Run,
}

/// A subject of a run's statement: a result's check, or a file it names.
#[derive(Debug, Deserialize, PartialEq, Eq)]
struct Subject {
    name: String,
    digest: BTreeMap<String, String>,
}

/// What timber reads of a run: its results, the system it ran on, the
/// commit it is for, whether it pushed the files that its results name, and
/// when it ran; every other field is sluice's own.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Run {
    pub results: Vec<RunResult>,
    pub claims: Claims,
    pub combination: String,
    #[serde(default)]
    pub pushed: Pushed,
    /// When the run says it ended, in RFC 3339, for a person to read.
    #[serde(default)]
    pub at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct RunResult {
    pub check: String,
    pub key: String,
    pub outcome: Outcome,
    #[serde(default)]
    pub replayed: bool,
    #[serde(default)]
    pub files: Files,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Claims {
    pub system: String,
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
        if statement.predicate_type != RUN {
            return Err(format!(
                "the statement's predicate is {}, not a run",
                statement.predicate_type
            ));
        }
        let run = statement.predicate;
        if files::subjects(&run)? != statement.subject {
            return Err("the statement's subjects are not its results and their files".into());
        }
        Ok(run)
    }

    /// What `check` came to on the key `build` in this run, where it ran
    /// there: failed where any result of the two says so. None where it did
    /// not run, a result answered from an earlier run being none.
    pub fn ran(&self, check: &Check, build: &BuildId) -> Option<Outcome> {
        self.came_to(check, build, false)
    }

    /// What this run answered for `check` on the key `build` from an earlier
    /// run, where it answered it so.
    pub fn replayed(&self, check: &Check, build: &BuildId) -> Option<Outcome> {
        self.came_to(check, build, true)
    }

    fn came_to(&self, check: &Check, build: &BuildId, replayed: bool) -> Option<Outcome> {
        let mut of_it = self
            .results
            .iter()
            .filter(|r| {
                r.replayed == replayed && r.check == check.as_str() && r.key == build.as_str()
            })
            .map(|r| r.outcome)
            .peekable();
        of_it.peek()?;
        let failed = of_it.any(|outcome| outcome == Outcome::Fail);
        Some(if failed { Outcome::Fail } else { Outcome::Pass })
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

    #[test]
    fn what_a_check_came_to_is_what_its_own_results_say() {
        let of = |check: &str, key: &str, outcome: &str, replayed: bool| json!({ "check": check, "key": key, "outcome": outcome, "replayed": replayed });
        let read = read(&run(
            "c0ffee",
            "linux-x64",
            &[
                of("test", "a1", "pass", false),
                of("lint", "a1", "fail", false),
                of("both", "a1", "pass", false),
                of("both", "a1", "fail", false),
                of("old", "a1", "pass", true),
            ],
        ))
        .unwrap();
        let ran = |check: &str, key: &str| read.ran(&Check::new(check), &BuildId::new(key));
        let replayed = |check: &str| read.replayed(&Check::new(check), &BuildId::new("a1"));
        assert_eq!(ran("test", "a1"), Some(Outcome::Pass));
        assert_eq!(ran("test", "b2"), None);
        assert_eq!(ran("lint", "a1"), Some(Outcome::Fail));
        assert_eq!(ran("both", "a1"), Some(Outcome::Fail));
        assert_eq!(
            (ran("old", "a1"), replayed("old")),
            (None, Some(Outcome::Pass))
        );
        assert_eq!(replayed("test"), None);
    }
}
