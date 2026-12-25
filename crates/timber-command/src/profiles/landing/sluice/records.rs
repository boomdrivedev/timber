//! sluice's signed run records, as verdicts: a file in the tree of
//! `refs/sluice/runs/<signer>` at `<combination>/<system or any>/<16
//! hex>.json`, a DSSE envelope, bare from a host or in a Sigstore bundle
//! from a pool, whose payload is an in-toto statement of one run. Its
//! subjects are the run's results and their files: for each result, one
//! named `<check>@<system>` with the key as its sha256 digest, then one for
//! each file that the result names ([`files`]).
//!
//! The statement is of one of two types, and each reads to one [`Run`]:
//! in-toto's Test Result ([`test_result`]), or sluice's own form of before
//! ([`OwnRun`]), whose predicate holds each result, the signer's claims of
//! the run, and its combination. A signer's ref is only added to, and a
//! replay rests on a pass that was signed before, so the form of before
//! stays read.
//!
//! Each result of the combination that landed a revision is one verdict,
//! carrying the record's envelope whole. A result sluice marks replayed
//! is no one's observation: it is carried as every pass that ran on the
//! same key and system, under whichever signer's ref it was found, and
//! which of those counts is the policy's
//! (a-claim-counts-only-through-a-signer-the-policy-names,
//! a-replay-counts-only-through-a-trusted-pass-for-its-key).

use std::collections::BTreeMap;
use std::ffi::OsStr;

use serde::Deserialize;
use serde_json::Value;
use timber_seams::catalogue::TEST_RESULT;
use timber_seams::{
    BuildId, Check, Envelope, Outcome, SeamError, SeamResult, SignerId, Source, Verdict, IN_TOTO,
};

use super::files::{self, Files, Pushed};
use super::{dsse, test_result, Sluice};
use crate::profiles::run::GIT_REPOSITORY_ENV;

/// The type every in-toto statement names itself by.
const STATEMENT: &str = "https://in-toto.io/Statement/v1";

/// The predicate type of a run in sluice's own form.
const RUN: &str = "https://agentplot.github.io/sluice/run/v1";

/// Where each signer's records are, on the remote.
pub(super) const RUNS: &str = "refs/sluice/runs/";

#[derive(Deserialize)]
struct Statement {
    #[serde(rename = "_type")]
    statement: String,
    subject: Vec<Stated>,
    #[serde(rename = "predicateType")]
    predicate_type: String,
    predicate: Value,
}

/// A subject as a statement holds it, with the marks beside its name and
/// its digest, which a Test Result alone is read for.
#[derive(Deserialize)]
pub(super) struct Stated {
    #[serde(flatten)]
    pub subject: Subject,
    #[serde(default)]
    pub annotations: Value,
}

/// A subject of a run's statement: a result's check, or a file it names.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub(super) struct Subject {
    pub name: String,
    pub digest: BTreeMap<String, String>,
}

/// What this profile reads of a run: its combination, the repository's own
/// name for the system it ran on, its results, and whether it pushed the
/// files that its results name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Run {
    pub combination: String,
    pub system: String,
    pub results: Vec<RunResult>,
    pub pushed: Pushed,
}

/// A run's result for one check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RunResult {
    pub check: String,
    pub key: String,
    /// What the run observed; none for a replay, which is no observation.
    pub observed: Option<Outcome>,
    pub files: Files,
}

/// The predicate of a run in sluice's own form, every field that this
/// profile does not read left out.
#[derive(Deserialize)]
pub(super) struct OwnRun {
    results: Vec<OwnResult>,
    claims: OwnClaims,
    combination: String,
    #[serde(default)]
    pushed: Pushed,
}

#[derive(Deserialize)]
struct OwnResult {
    check: String,
    key: String,
    outcome: Outcome,
    #[serde(default)]
    replayed: bool,
    #[serde(default)]
    files: Files,
}

#[derive(Deserialize)]
struct OwnClaims {
    system: String,
}

impl From<OwnRun> for Run {
    fn from(own: OwnRun) -> Run {
        let results = own.results.into_iter().map(|result| RunResult {
            check: result.check,
            key: result.key,
            observed: (!result.replayed).then_some(result.outcome),
            files: result.files,
        });
        Run {
            combination: own.combination,
            system: own.claims.system,
            results: results.collect(),
            pushed: own.pushed,
        }
    }
}

/// A run record as read: its envelope whole, every signature found under
/// the signer whose ref holds it, and the run its statement holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Record {
    pub envelope: Envelope,
    pub run: Run,
}

/// A record and where it was found: the signer whose ref holds it and
/// its path in that ref's tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Held {
    pub signer: String,
    pub path: String,
    pub record: Record,
}

/// Where a record was found, in the landing's words.
pub(super) fn found(remote: &str, signer: &str, path: &str) -> String {
    format!("{remote} {RUNS}{signer}:{path}")
}

/// The record `bytes` hold, found under `signer`'s ref at `path` on
/// `remote`; unreadable naming the ref and the path, with the parser's
/// words, when they are neither a bare DSSE envelope nor a bundle of
/// [`dsse::BUNDLE`] holding one, the envelope holds no run's statement, the
/// statement is of neither type that a run is signed under, or the run
/// breaks its form ([`test_result`], [`files`]). sluice writes no such file, so one is a record changed by hand, which
/// is never answered as no verdict
/// (absent-refused-and-unreadable-are-three-answers).
pub(super) fn record(
    source: &Source,
    remote: &str,
    signer: &str,
    path: &str,
    bytes: &[u8],
) -> SeamResult<Record> {
    let read = || -> Result<Record, String> {
        let envelope = dsse::read(bytes, &SignerId::new(signer))?;
        if envelope.payload_type != IN_TOTO {
            return Err(format!(
                "the envelope holds {}, not an in-toto statement",
                envelope.payload_type
            ));
        }
        let mut statement: Statement = serde_json::from_slice(&envelope.payload)
            .map_err(|e| format!("the envelope holds no run's statement: {e}"))?;
        if statement.statement != STATEMENT {
            return Err(format!(
                "the statement is {}, not {STATEMENT}",
                statement.statement
            ));
        }
        let run = match statement.predicate_type.as_str() {
            TEST_RESULT => {
                // in-toto lets a subject have a digest of another algorithm
                // too, which no run is counted by.
                for stated in &mut statement.subject {
                    stated.subject.digest.retain(|named, _| named == "sha256");
                }
                test_result::run(statement.predicate, &statement.subject)?
            }
            RUN => serde_json::from_value::<OwnRun>(statement.predicate)
                .map_err(|e| format!("the envelope holds no run's statement: {e}"))?
                .into(),
            other => {
                return Err(format!(
                    "the statement's predicate is {other}, and must be {TEST_RESULT} or {RUN}"
                ))
            }
        };
        let stated = statement.subject.iter().map(|stated| &stated.subject);
        if files::subjects(&run)?.iter().ne(stated) {
            return Err("the statement's subjects are not its results and their files".into());
        }
        Ok(Record { envelope, run })
    };
    read().map_err(|why| SeamError::unreadable(source, found(remote, signer, path), Some(why)))
}

/// The verdict that `result` of the record `held` is, observed as `outcome`.
fn verdict(remote: &str, held: &Held, result: &RunResult, outcome: Outcome) -> Verdict {
    Verdict {
        check: Check::new(result.check.clone()),
        build: BuildId::new(result.key.clone()),
        outcome,
        signer: SignerId::new(held.signer.clone()),
        envelope: held.record.envelope.clone(),
        found: found(remote, &held.signer, &held.path),
    }
}

/// The verdicts of `combination`'s records among `under`, the records
/// under its path in every signer's ref: one per result of each whose
/// statement names it, a record whose statement names another left out.
/// A replayed result is carried as every pass recorded on its key and its
/// system by a result that was not replayed, among every record `all`
/// reads, which it reads only when a result was replayed; a replay with
/// no such pass gives no verdict, and its own envelope is never carried.
pub(super) fn verdicts(
    remote: &str,
    combination: &str,
    under: &[Held],
    all: impl FnOnce() -> SeamResult<Vec<Held>>,
) -> SeamResult<Vec<Verdict>> {
    let mut verdicts = Vec::new();
    let mut replayed = Vec::new();
    for held in under {
        let run = &held.record.run;
        if run.combination != combination {
            continue;
        }
        for result in &run.results {
            match result.observed {
                Some(outcome) => verdicts.push(verdict(remote, held, result, outcome)),
                None => replayed.push((result.key.as_str(), run.system.as_str())),
            }
        }
    }
    if replayed.is_empty() {
        return Ok(verdicts);
    }
    let all = all()?;
    for (key, system) in replayed {
        for held in &all {
            if held.record.run.system != system {
                continue;
            }
            for result in &held.record.run.results {
                let ran_and_passed = result.key == key && result.observed == Some(Outcome::Pass);
                let carried = verdict(remote, held, result, Outcome::Pass);
                if ran_and_passed && !verdicts.contains(&carried) {
                    verdicts.push(carried);
                }
            }
        }
    }
    Ok(verdicts)
}

impl Sluice {
    /// Every record in the tree of each signer's ref `runs` names, by the
    /// commit the remote's listing gave it, under `prefix` where one is
    /// given: each read once, by its blob, for the life of the handle.
    pub(super) fn held(
        &self,
        remote: &str,
        runs: &[(String, String)],
        prefix: Option<&str>,
    ) -> SeamResult<Vec<Held>> {
        let mut listed = Vec::new();
        for (signer, commit) in runs {
            let mut args = vec!["ls-tree", "-r", "-z", commit.as_str()];
            if let Some(prefix) = prefix {
                args.extend(["--", prefix]);
            }
            let ran = self.git(&args, &[0])?;
            for entry in String::from_utf8_lossy(&ran.stdout).split('\0') {
                let Some((meta, path)) = entry.split_once('\t') else {
                    continue;
                };
                let mut words = meta.split_whitespace();
                if let (Some(_), Some("blob"), Some(blob)) =
                    (words.next(), words.next(), words.next())
                {
                    listed.push((signer.clone(), path.to_string(), blob.to_string()));
                }
            }
        }
        let unread: Vec<&str> = {
            let read = self.records.borrow();
            listed
                .iter()
                .filter(|(signer, _, blob)| !read.contains_key(&(signer.clone(), blob.clone())))
                .map(|(_, _, blob)| blob.as_str())
                .collect()
        };
        let bytes = self.blobs(&unread)?;
        let mut held = Vec::new();
        for (signer, path, blob) in listed {
            let key = (signer.clone(), blob.clone());
            let cached = self.records.borrow().get(&key).cloned();
            let record = match cached {
                Some(record) => record,
                None => {
                    let file = bytes.get(&blob).map(Vec::as_slice).unwrap_or_default();
                    let record = record(self.source(), remote, &signer, &path, file)?;
                    self.records.borrow_mut().insert(key, record.clone());
                    record
                }
            };
            held.push(Held {
                signer,
                path,
                record,
            });
        }
        Ok(held)
    }

    /// The bytes of each of `blobs`, read in one `git cat-file --batch`.
    fn blobs(&self, blobs: &[&str]) -> SeamResult<BTreeMap<String, Vec<u8>>> {
        let mut read = BTreeMap::new();
        if blobs.is_empty() {
            return Ok(read);
        }
        let input: String = blobs.iter().map(|b| format!("{b}\n")).collect();
        let args = [
            OsStr::new("-C"),
            self.repository.as_os_str(),
            OsStr::new("cat-file"),
            OsStr::new("--batch"),
        ];
        let ran = self
            .git
            .fed(None, &args, GIT_REPOSITORY_ENV, &[], input.as_bytes())?;
        if ran.code != Some(0) {
            return Err(self.git.failed(&args, &ran));
        }
        let mut rest = ran.stdout.as_slice();
        while let Some(end) = rest.iter().position(|b| *b == b'\n') {
            let header = String::from_utf8_lossy(&rest[..end]).to_string();
            rest = &rest[end + 1..];
            let words: Vec<&str> = header.split_whitespace().collect();
            let [oid, _, size] = words.as_slice() else {
                return Err(self
                    .git
                    .unreadable(&args, format!("git cat-file printed {header}")));
            };
            let size: usize = size.parse().map_err(|_| {
                self.git
                    .unreadable(&args, format!("git cat-file printed {header}"))
            })?;
            if rest.len() < size + 1 {
                return Err(self
                    .git
                    .unreadable(&args, format!("git cat-file ended within {oid}")));
            }
            read.insert(oid.to_string(), rest[..size].to_vec());
            rest = &rest[size + 1..];
        }
        Ok(read)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use serde_json::{json, Value};
    use timber_seams::Seam;

    use super::super::fixtures::{NAMED, NAMED_STATEMENT, POOL, TEST_RESULT_STATEMENT};
    use super::*;

    const REMOTE: &str = "origin";

    fn source() -> Source {
        Source::new(Seam::Landing, "sluice")
    }

    /// A result as sluice records it.
    fn result(check: &str, key: &str, outcome: &str, replayed: bool) -> Value {
        let mut r = json!({ "check": check, "key": key, "outcome": outcome });
        if replayed {
            r["replayed"] = json!(true);
        }
        r
    }

    /// sluice's statement of a run of `results` on `system` for
    /// `combination`: the subject of each result's check, then one for each
    /// file that it names, in the byte order of their names.
    pub fn statement(combination: &str, system: &str, results: &[Value]) -> Value {
        let mut subject = Vec::new();
        for result in results {
            subject.push(json!({
                "name": format!("{}@{system}", result["check"].as_str().unwrap()),
                "digest": { "sha256": result["key"] },
            }));
            let files: BTreeMap<&String, &Value> =
                result["files"].as_object().into_iter().flatten().collect();
            for (file, digest) in files {
                subject.push(json!({ "name": file, "digest": { "sha256": digest } }));
            }
        }
        json!({
            "_type": STATEMENT,
            "subject": subject,
            "predicateType": RUN,
            "predicate": {
                "results": results,
                "claims": { "executor": "process", "confined": false, "system": system },
                "branch": "main",
                "combination": combination,
                "at": "2026-10-19T12:00:00Z",
            },
        })
    }

    /// `statement` in a host's envelope, signed with a key named `keyid`.
    pub fn signed(statement: &Value, keyid: &str) -> Vec<u8> {
        let payload = serde_json::to_vec(statement).unwrap();
        serde_json::to_vec(&json!({
            "payload": STANDARD.encode(payload),
            "payloadType": IN_TOTO,
            "signatures": [{ "keyid": keyid, "sig": STANDARD.encode(format!("signed by {keyid}")) }],
        }))
        .unwrap()
    }

    /// A run of `results` on `system` for `combination`, in sluice's
    /// statement, signed with a key named `keyid`.
    fn run(combination: &str, system: &str, results: &[Value], keyid: &str) -> Vec<u8> {
        signed(&statement(combination, system, results), keyid)
    }

    /// The run of [`run`] as in-toto's Test Result, for results that name no
    /// file.
    fn run_as_a_test_result(
        combination: &str,
        system: &str,
        results: &[Value],
        keyid: &str,
    ) -> Vec<u8> {
        let name = |r: &Value| format!("{}@{system}", r["check"].as_str().unwrap());
        let ran = |outcome: &str| -> Vec<String> {
            let ran = results.iter().filter(|r| r["replayed"] != true);
            ran.filter(|r| r["outcome"] == outcome).map(name).collect()
        };
        let mut statement = statement(combination, system, results);
        for (subject, result) in statement["subject"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .zip(results)
        {
            if result["replayed"] == true {
                subject["annotations"] = json!({ "replayed": true });
            }
        }
        let failed = ran("fail");
        statement["predicateType"] = json!(TEST_RESULT);
        statement["predicate"] = json!({
            "result": if failed.is_empty() { "PASSED" } else { "FAILED" },
            "configuration": [
                { "name": "combination", "digest": { "gitCommit": combination } },
                { "name": "executor", "content": "cHJvY2Vzcw==" },
            ],
            "passedTests": ran("pass"),
            "warnedTests": [],
            "failedTests": failed,
        });
        signed(&statement, keyid)
    }

    /// Why `statement`, signed, does not read, once the refusal is seen to
    /// name its record; or the run it holds.
    pub fn read(statement: &Value) -> Result<Run, String> {
        let path = "c0ffee/linux-x64/0123456789abcdef.json";
        match record(&source(), REMOTE, "box", path, &signed(statement, "k")) {
            Ok(record) => Ok(record.run),
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, source());
                assert_eq!(u.what, format!("origin refs/sluice/runs/box:{path}"));
                Err(u.said.unwrap())
            }
            Err(other) => panic!("answered {other:?}"),
        }
    }

    fn held(signer: &str, path: &str, bytes: &[u8]) -> Held {
        Held {
            signer: signer.into(),
            path: path.into(),
            record: record(&source(), REMOTE, signer, path, bytes).unwrap(),
        }
    }

    fn none() -> SeamResult<Vec<Held>> {
        panic!("no result was replayed, and every record was read")
    }

    #[test]
    fn each_result_is_a_verdict_by_the_signer_whose_ref_holds_it() {
        let bytes = run(
            "c0ffee",
            "linux-x64",
            &[
                result("app:test", "4863a9af", "pass", false),
                result("app:lint", "6de6b709", "fail", false),
            ],
            "SHA256:b0x",
        );
        let box_ = held("box", "c0ffee/linux-x64/0123456789abcdef.json", &bytes);
        let read = verdicts(REMOTE, "c0ffee", std::slice::from_ref(&box_), none).unwrap();
        let named: Vec<_> = read
            .iter()
            .map(|v| {
                (
                    v.check.as_str(),
                    v.build.as_str(),
                    v.outcome,
                    v.signer.as_str(),
                )
            })
            .collect();
        assert_eq!(
            named,
            [
                ("app:test", "4863a9af", Outcome::Pass, "box"),
                ("app:lint", "6de6b709", Outcome::Fail, "box"),
            ]
        );
        for verdict in &read {
            assert_eq!(dsse::write(&verdict.envelope), bytes);
            assert_eq!(verdict.envelope.signatures[0].keyid, "SHA256:b0x");
            assert_eq!(
                verdict.found,
                "origin refs/sluice/runs/box:c0ffee/linux-x64/0123456789abcdef.json"
            );
        }
    }

    #[test]
    fn a_statement_naming_another_combination_is_left_out() {
        let other = run(
            "beef00",
            "linux-x64",
            &[result("app:test", "4863a9af", "pass", false)],
            "SHA256:b0x",
        );
        let moved = held("box", "c0ffee/linux-x64/0123456789abcdef.json", &other);
        assert_eq!(verdicts(REMOTE, "c0ffee", &[moved], none), Ok(vec![]));
    }

    #[test]
    fn a_replay_is_carried_as_the_passes_that_ran_on_its_key_and_system() {
        let replay = held(
            "box",
            "c0ffee/linux-x64/1111111111111111.json",
            &run(
                "c0ffee",
                "linux-x64",
                &[
                    result("app:test", "4863a9af", "pass", true),
                    result("app:lint", "6de6b709", "pass", false),
                ],
                "SHA256:b0x",
            ),
        );
        let ran = held(
            "box",
            "beef00/linux-x64/2222222222222222.json",
            &run(
                "beef00",
                "linux-x64",
                &[result("app:test", "4863a9af", "pass", false)],
                "SHA256:b0x",
            ),
        );
        let elsewhere = held(
            "forge",
            "beef00/macos-arm64/3333333333333333.json",
            &run(
                "beef00",
                "macos-arm64",
                &[result("app:test", "4863a9af", "pass", false)],
                "SHA256:f0rge",
            ),
        );
        let failed = held(
            "forge",
            "beef00/linux-x64/4444444444444444.json",
            &run(
                "beef00",
                "linux-x64",
                &[result("app:test", "4863a9af", "fail", false)],
                "SHA256:f0rge",
            ),
        );
        let every = vec![replay.clone(), ran.clone(), elsewhere, failed];
        let read = verdicts(REMOTE, "c0ffee", std::slice::from_ref(&replay), || {
            Ok(every)
        })
        .unwrap();
        assert_eq!(read.len(), 2, "{read:?}");
        assert_eq!(read[0].check, Check::new("app:lint"));
        let carried = &read[1];
        assert_eq!(
            (
                carried.check.as_str(),
                carried.build.as_str(),
                carried.signer.as_str()
            ),
            ("app:test", "4863a9af", "box")
        );
        assert_eq!(carried.envelope, ran.record.envelope);
        assert_eq!(
            carried.found,
            "origin refs/sluice/runs/box:beef00/linux-x64/2222222222222222.json"
        );
        assert!(
            read.iter()
                .all(|v| v.check.as_str() != "app:test" || v.envelope != replay.record.envelope),
            "the replay's own envelope was carried as a pass"
        );
    }

    #[test]
    fn a_pass_on_another_system_does_not_stand_in() {
        let replay = held(
            "box",
            "c0ffee/linux-x64/1111111111111111.json",
            &run(
                "c0ffee",
                "linux-x64",
                &[result("app:test", "4863a9af", "pass", true)],
                "SHA256:b0x",
            ),
        );
        let elsewhere = held(
            "box",
            "beef00/macos-arm64/3333333333333333.json",
            &run(
                "beef00",
                "macos-arm64",
                &[result("app:test", "4863a9af", "pass", false)],
                "SHA256:b0x",
            ),
        );
        let every = vec![replay.clone(), elsewhere];
        assert_eq!(
            verdicts(REMOTE, "c0ffee", &[replay], || Ok(every)),
            Ok(vec![])
        );
    }

    /// A replay in either form is carried as the one pass on its key and its
    /// system, signed in the other form, with that pass's own envelope. A
    /// pass on another system, and a Test Result of another combination
    /// under the landing's path, give nothing.
    #[test]
    fn a_replay_rests_on_a_pass_in_either_form() {
        type Form = fn(&str, &str, &[Value], &str) -> Vec<u8>;
        let forms: [(Form, Form); 2] = [(run_as_a_test_result, run), (run, run_as_a_test_result)];
        let ran = [result("app:test", "4863a9af", "pass", false)];
        for (replays, passes) in forms {
            let replay = held(
                "box",
                "c0ffee/linux-x64/1111111111111111.json",
                &replays(
                    "c0ffee",
                    "linux-x64",
                    &[result("app:test", "4863a9af", "pass", true)],
                    "SHA256:b0x",
                ),
            );
            let pass = held(
                "forge",
                "beef00/linux-x64/2222222222222222.json",
                &passes("beef00", "linux-x64", &ran, "SHA256:f0rge"),
            );
            let elsewhere = held(
                "forge",
                "beef00/macos-arm64/3333333333333333.json",
                &passes("beef00", "macos-arm64", &ran, "SHA256:f0rge"),
            );
            let other = held(
                "box",
                "c0ffee/linux-x64/4444444444444444.json",
                &run_as_a_test_result(
                    "beef00",
                    "linux-x64",
                    &[result("app:lint", "6de6b709", "pass", false)],
                    "SHA256:b0x",
                ),
            );
            let every = vec![replay.clone(), pass.clone(), elsewhere, other.clone()];
            let read = verdicts(REMOTE, "c0ffee", &[replay, other], || Ok(every)).unwrap();
            let [carried] = <[Verdict; 1]>::try_from(read).expect("the one pass");
            assert_eq!(
                (
                    carried.check.as_str(),
                    carried.build.as_str(),
                    carried.outcome,
                    carried.signer.as_str(),
                    carried.found.as_str()
                ),
                (
                    "app:test",
                    "4863a9af",
                    Outcome::Pass,
                    "forge",
                    "origin refs/sluice/runs/forge:beef00/linux-x64/2222222222222222.json"
                )
            );
            assert_eq!(carried.envelope, pass.record.envelope);
        }
    }

    /// A pool's bundle and a host's bare envelope of the same statement
    /// and signature read to the same run and the same envelope, but for
    /// the bundle that the pool's signature carries.
    #[test]
    fn both_forms_read_to_the_same_statement() {
        let path = "7e96a39b4169f63c9da4733a544925a65a9270d1/linux-arm64/df32f393ebcd5fc4.json";
        let bundle: Value = serde_json::from_str(POOL).unwrap();
        let bare = serde_json::to_vec(&bundle["dsseEnvelope"]).unwrap();
        let pool = record(&source(), REMOTE, "forge", path, POOL.as_bytes()).unwrap();
        let host = record(&source(), REMOTE, "forge", path, &bare).unwrap();
        assert_eq!(pool.run, host.run);
        assert_eq!(
            pool.run.combination,
            "7e96a39b4169f63c9da4733a544925a65a9270d1"
        );
        let [result] = <[RunResult; 1]>::try_from(pool.run.results.clone()).unwrap();
        assert_eq!(
            (
                result.check.as_str(),
                result.observed,
                pool.run.system.as_str()
            ),
            ("cli:dist-aarch64-linux", Some(Outcome::Pass), "linux-arm64")
        );
        let mut unbundled = pool.envelope.clone();
        unbundled.signatures[0].material = None;
        assert_eq!(unbundled, host.envelope);
    }

    /// sluice's example of a run that names its files reads from a host's
    /// envelope and from a pool's bundle to one run, with the file on the
    /// check that made it and the word that the run pushed it.
    #[test]
    fn a_run_that_names_its_files_reads_in_both_forms() {
        let path = "f0b4e0048365b49a1ca11509b749ce04bbb4170e/linux-x64/0123456789abcdef.json";
        let bundle = in_a_pools_bundle(NAMED);
        let host = record(&source(), REMOTE, "box", path, NAMED.as_bytes()).unwrap();
        let pool = record(&source(), REMOTE, "box", path, &bundle).unwrap();
        assert_eq!(pool.run, host.run);
        assert_eq!(dsse::write(&pool.envelope), bundle);
        let mut unbundled = pool.envelope.clone();
        assert!(unbundled.signatures[0].material.take().is_some());
        assert_eq!(unbundled, host.envelope);

        let statement: Value = serde_json::from_str(NAMED_STATEMENT).unwrap();
        let file = &statement["subject"][1];
        let named = json!({ file["name"].as_str().unwrap(): file["digest"]["sha256"] });
        let read: Vec<_> = host
            .run
            .results
            .iter()
            .map(|r| (r.check.as_str(), r.observed, r.files.clone()))
            .collect();
        assert_eq!(
            read,
            [
                (
                    "cli:build",
                    Some(Outcome::Pass),
                    serde_json::from_value(named).unwrap()
                ),
                ("cli:lint", Some(Outcome::Pass), Files::default()),
                ("cli:test", Some(Outcome::Fail), Files::default()),
                ("site:archive", None, Files::default()),
            ]
        );
        assert_eq!(
            host.run.pushed,
            serde_json::from_value(json!(true)).unwrap()
        );
    }

    #[test]
    fn subjects_that_say_other_than_the_results_and_their_files_are_unreadable() {
        // An uppercase letter's byte is before a lowercase one's, so the
        // files' order here is neither the order given nor the alphabet's.
        let (first, second) = ("4863a9af.Zip", "4863a9af.tar.gz");
        let mut built = result("app:build", "4863a9af", "pass", false);
        built["files"] = json!({ second: "b".repeat(64), first: "a".repeat(64) });
        let lint = result("app:lint", "6de6b709", "pass", false);
        let mut agreed = statement("c0ffee", "linux-x64", &[built, lint]);
        agreed["predicate"]["pushed"] = json!(true);
        let named: Vec<&str> = agreed["subject"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            named,
            ["app:build@linux-x64", first, second, "app:lint@linux-x64"]
        );
        assert!(read(&agreed).is_ok());

        type Change = fn(&mut Vec<Value>);
        let cases: [(&str, Change); 5] = [
            ("a subject that no result names", |s| {
                s.push(json!({ "name": "4863a9af.txt", "digest": { "sha256": "c".repeat(64) } }));
            }),
            ("a file's subject with another digest", |s| {
                s[1]["digest"]["sha256"] = json!("c".repeat(64));
            }),
            ("no subject for a named file", |s| {
                s.remove(1);
            }),
            ("a file's subject before its check's", |s| s.swap(0, 1)),
            ("two files' subjects out of order", |s| s.swap(1, 2)),
        ];
        for (case, change) in cases {
            let mut other = agreed.clone();
            change(other["subject"].as_array_mut().unwrap());
            assert_eq!(
                read(&other),
                Err("the statement's subjects are not its results and their files".into()),
                "{case}"
            );
        }
    }

    /// `POOL` with `envelope` in place of its own. Its certificate and its
    /// log entry stay another run's, which no reader of a record reads.
    pub fn in_a_pools_bundle(envelope: &str) -> Vec<u8> {
        pool_changed(|b| b["dsseEnvelope"] = serde_json::from_str(envelope).unwrap())
    }

    /// `POOL` with `change` made to its bundle.
    fn pool_changed(change: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut bundle: Value = serde_json::from_str(POOL).unwrap();
        change(&mut bundle);
        serde_json::to_vec(&bundle).unwrap()
    }

    #[test]
    fn a_malformed_record_is_unreadable_naming_its_ref_and_path() {
        let path = "c0ffee/linux-x64/0123456789abcdef.json";
        let mut later: Value = serde_json::from_str(TEST_RESULT_STATEMENT).unwrap();
        later["predicateType"] = json!("https://in-toto.io/attestation/test-result/v0.2");
        let cases: Vec<(Vec<u8>, &str)> = vec![
            (b"changed by hand".to_vec(), "the record is not a DSSE envelope"),
            (
                br#"{"payload":"e30=","payloadType":"application/vnd.in-toto+json","signatures":[]}"#.to_vec(),
                "the envelope holds no run's statement",
            ),
            (
                br#"{"payload":"e30=","payloadType":"text/plain","signatures":[]}"#.to_vec(),
                "the envelope holds text/plain",
            ),
            (
                pool_changed(|b| {
                    b["mediaType"] = json!("application/vnd.dev.sigstore.bundle.v0.2+json");
                }),
                "the record is a bundle of application/vnd.dev.sigstore.bundle.v0.2+json, \
                 not application/vnd.dev.sigstore.bundle.v0.3+json",
            ),
            (
                pool_changed(|b| {
                    let envelope = b.as_object_mut().unwrap().remove("dsseEnvelope");
                    b["messageSignature"] = envelope.unwrap();
                }),
                "the bundle holds no DSSE envelope",
            ),
            (
                pool_changed(|b| {
                    let signature = b["dsseEnvelope"]["signatures"][0].clone();
                    b["dsseEnvelope"]["signatures"] = json!([signature.clone(), signature]);
                }),
                "the bundle's envelope holds 2 signatures, not one",
            ),
            (
                signed(&later, "k"),
                "the statement's predicate is https://in-toto.io/attestation/test-result/v0.2, \
                 and must be https://in-toto.io/attestation/test-result/v0.1 or \
                 https://agentplot.github.io/sluice/run/v1",
            ),
        ];
        for (bytes, why) in cases {
            match record(&source(), REMOTE, "box", path, &bytes) {
                Err(SeamError::Unreadable(u)) => {
                    assert_eq!(u.source, source());
                    assert_eq!(u.what, format!("origin refs/sluice/runs/box:{path}"));
                    let said = u.said.unwrap();
                    assert!(said.starts_with(why), "{said}");
                }
                other => panic!("answered {other:?}"),
            }
        }
        let mut statement: Value = serde_json::from_slice(
            &dsse::read(
                &run(
                    "c0ffee",
                    "linux-x64",
                    &[result("app:test", "4863a9af", "pass", false)],
                    "k",
                ),
                &SignerId::new("box"),
            )
            .unwrap()
            .payload,
        )
        .unwrap();
        statement["subject"][0]["digest"]["sha256"] = json!("beef");
        let forged = serde_json::to_vec(&json!({
            "payload": STANDARD.encode(serde_json::to_vec(&statement).unwrap()),
            "payloadType": IN_TOTO,
            "signatures": [],
        }))
        .unwrap();
        assert!(matches!(
            record(&source(), REMOTE, "box", path, &forged),
            Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("the statement's subjects are not its results and their files")
        ));
    }
}
