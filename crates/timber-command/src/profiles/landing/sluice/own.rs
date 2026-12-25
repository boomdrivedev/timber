//! A run in sluice's own form, `https://agentplot.github.io/sluice/run/v1`,
//! read to the [`Run`](records::Run) that a Test Result reads to too.
//!
//! Records of this form stay on the signers' refs, and what one of them
//! says decides whether a version counts. So the whole payload is read in
//! one typed read, which refuses a member that stands twice, and a refusal
//! gives the parser's words with the place in the payload. The parser names
//! a struct here by its own name, so to rename one is to change those words.

use serde::Deserialize;
use timber_seams::catalogue::TEST_RESULT;
use timber_seams::Outcome;

use super::files::{self, Files, Pushed};
use super::records::{self, Subject};

/// The predicate type of a run in sluice's own form.
pub(super) const RUN: &str = "https://agentplot.github.io/sluice/run/v1";

#[derive(Deserialize)]
struct Statement {
    #[serde(rename = "_type")]
    statement: String,
    subject: Vec<Subject>,
    #[serde(rename = "predicateType")]
    predicate_type: String,
    predicate: Run,
}

/// The predicate, every field that this profile does not read left out.
#[derive(Deserialize)]
pub(super) struct Run {
    results: Vec<RunResult>,
    claims: Claims,
    combination: String,
    #[serde(default)]
    pushed: Pushed,
}

#[derive(Deserialize)]
struct RunResult {
    check: String,
    key: String,
    outcome: Outcome,
    #[serde(default)]
    replayed: bool,
    #[serde(default)]
    files: Files,
}

#[derive(Deserialize)]
struct Claims {
    system: String,
}

impl From<Run> for records::Run {
    fn from(own: Run) -> records::Run {
        let results = own.results.into_iter().map(|result| records::RunResult {
            check: result.check,
            key: result.key,
            observed: (!result.replayed).then_some(result.outcome),
            files: result.files,
        });
        records::Run {
            combination: own.combination,
            system: own.claims.system,
            results: results.collect(),
            pushed: own.pushed,
        }
    }
}

/// The run that `payload`, a statement in sluice's own form, holds; or why
/// it does not read.
pub(super) fn read(payload: &[u8]) -> Result<records::Run, String> {
    let statement: Statement = serde_json::from_slice(payload)
        .map_err(|e| format!("the envelope holds no run's statement: {e}"))?;
    records::is_in_totos(&statement.statement)?;
    // Another type comes here only from a statement that is a list, whose
    // type the caller does not read.
    match statement.predicate_type.as_str() {
        RUN => {}
        TEST_RESULT => {
            return Err(format!(
                "the statement of a {TEST_RESULT} is a list, and must be an object"
            ))
        }
        other => return Err(records::of_another_type(other)),
    }
    let run = statement.predicate.into();
    if files::subjects(&run)? != statement.subject {
        return Err("the statement's subjects are not its results and their files".into());
    }
    Ok(run)
}

#[cfg(test)]
mod tests {
    use super::super::records::tests::read_payload;
    use super::super::records::STATEMENT;
    use super::*;

    const SUBJECT: &str = r#"{"name":"a:t@x","digest":{"sha256":"k1"}}"#;
    const RESULTS: &str = r#"[{"check":"a:t","key":"k1","outcome":"pass"}]"#;

    /// The text of a statement of `subject` and `predicate`, whose `_type`
    /// is `statement`.
    fn payload(statement: &str, subject: &str, predicate: &str) -> String {
        format!(
            r#"{{"_type":"{statement}","subject":[{subject}],"predicateType":"{RUN}","predicate":{predicate}}}"#
        )
    }

    /// The text of a predicate of `results`, with `more` after its members.
    fn predicate(results: &str, more: &str) -> String {
        format!(r#"{{"results":{results},"claims":{{"system":"x"}},"combination":"c0"{more}}}"#)
    }

    /// The text of a predicate of one result, which ends in `members`.
    fn result(members: &str) -> String {
        predicate(&format!(r#"[{{"check":"a:t","key":"k1",{members}}}]"#), "")
    }

    /// Holds the refusal of `payload` to `why`, the words and the place that
    /// this form was refused in before in-toto's Test Result was read.
    fn refused(payload: &str, why: &str) {
        assert_eq!(
            read_payload(payload),
            Err(format!("the envelope holds no run's statement: {why}")),
            "{payload}"
        );
    }

    #[test]
    fn a_member_that_stands_twice_is_refused() {
        let good = predicate(RESULTS, "");
        let failed = r#"{"results":[{"check":"a:t","key":"k1","outcome":"fail"}],"#;
        for (predicate, why) in [
            (
                result(r#""outcome":"pass","replayed":true,"replayed":false"#),
                "duplicate field `replayed` at line 1 column 250",
            ),
            (
                result(r#""outcome":"fail","outcome":"pass""#),
                "duplicate field `outcome` at line 1 column 233",
            ),
            (
                good.replacen('{', failed, 1),
                "duplicate field `results` at line 1 column 235",
            ),
            (
                good.replacen('{', r#"{"combination":"d1","#, 1),
                "duplicate field `combination` at line 1 column 282",
            ),
        ] {
            refused(&payload(STATEMENT, SUBJECT, &predicate), why);
        }
        let typed = payload(STATEMENT, SUBJECT, &good);
        refused(
            &typed.replacen('{', &format!(r#"{{"predicateType":"{RUN}","#), 1),
            "duplicate field `predicateType` at line 1 column 172",
        );
    }

    #[test]
    fn a_fault_is_told_with_its_place() {
        for (predicate, why) in [
            (
                result(r#""replayed":false"#),
                "missing field `outcome` at line 1 column 224",
            ),
            (
                result(r#""outcome":"pass","replayed":"yes""#),
                "invalid type: string \"yes\", expected a boolean at line 1 column 240",
            ),
            (
                result(r#""outcome":"warned""#),
                "unknown variant `warned`, expected `pass` or `fail` at line 1 column 225",
            ),
            (
                format!(r#"{{"results":{RESULTS},"combination":"c0"}}"#),
                "missing field `claims` at line 1 column 245",
            ),
            (
                format!(r#"{{"results":{RESULTS},"claims":"x","combination":"c0"}}"#),
                "invalid type: string \"x\", expected struct Claims at line 1 column 238",
            ),
            (
                predicate(r#"["a:t"]"#, ""),
                "invalid type: string \"a:t\", expected struct RunResult at line 1 column 186",
            ),
            (
                r#""a:t""#.into(),
                "invalid type: string \"a:t\", expected struct Run at line 1 column 174",
            ),
        ] {
            refused(&payload(STATEMENT, SUBJECT, &predicate), why);
        }
        let good = predicate(RESULTS, "");
        for (subject, why) in [
            (
                r#"{"name":7,"digest":{"sha256":"k1"}}"#,
                "invalid type: integer `7`, expected a string at line 1 column 63",
            ),
            (
                r#"{"name":"a:t@x","digest":"k1"}"#,
                "invalid type: string \"k1\", expected a map at line 1 column 83",
            ),
            (
                r#""a:t@x""#,
                "invalid type: string \"a:t@x\", expected struct Subject at line 1 column 61",
            ),
        ] {
            refused(&payload(STATEMENT, subject, &good), why);
        }
        // The payload is read whole before its `_type` is judged.
        let before = "https://in-toto.io/Statement/v0.1";
        refused(
            &payload(before, SUBJECT, "{}"),
            "missing field `results` at line 1 column 173",
        );
        assert_eq!(
            read_payload(&payload(before, SUBJECT, &good)),
            Err(format!("the statement is {before}, not {STATEMENT}"))
        );
        refused(
            &format!(r#"{{"_type":"{STATEMENT}","subject":[{SUBJECT}],"predicate":{good}}}"#),
            "missing field `predicateType` at line 1 column 210",
        );
    }

    #[test]
    fn what_read_before_a_test_result_was_read_still_reads() {
        let good = predicate(RESULTS, "");
        let run = read_payload(&payload(STATEMENT, SUBJECT, &good)).unwrap();
        assert_eq!((run.combination.as_str(), run.system.as_str()), ("c0", "x"));
        let [one] = run.results.as_slice() else {
            panic!("{run:?}")
        };
        assert_eq!(
            (one.check.as_str(), one.key.as_str(), one.observed),
            ("a:t", "k1", Some(Outcome::Pass))
        );
        let deep = format!(r#","at":{}{}"#, "[".repeat(200), "]".repeat(200));
        let annotated =
            r#"{"name":"a:t@x","digest":{"sha256":"k1"},"annotations":{},"annotations":{}}"#;
        for payload in [
            payload(STATEMENT, SUBJECT, &predicate(RESULTS, r#","at":"\ud800""#)),
            payload(STATEMENT, SUBJECT, &predicate(RESULTS, &deep)),
            payload(STATEMENT, annotated, &good),
            payload(STATEMENT, r#"["a:t@x",{"sha256":"k1"}]"#, &good),
            format!(r#"["{STATEMENT}",[{SUBJECT}],"{RUN}",{good}]"#),
        ] {
            assert_eq!(read_payload(&payload), Ok(run.clone()), "{payload}");
        }
        let list =
            |kind: &str| read_payload(&format!(r#"["{STATEMENT}",[{SUBJECT}],"{kind}",{good}]"#));
        assert_eq!(
            list(TEST_RESULT),
            Err(format!(
                "the statement of a {TEST_RESULT} is a list, and must be an object"
            ))
        );
        assert_eq!(list("other"), Err(records::of_another_type("other")));
    }
}
