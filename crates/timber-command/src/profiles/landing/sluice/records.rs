//! sluice's signed run records, as verdicts: a file in the tree of
//! `refs/sluice/runs/<signer>` at `<combination>/<system or any>/<16
//! hex>.json`, a DSSE envelope in the one form that a host's key and a
//! pool's workflow both write ([`Envelope`]), whose payload is an in-toto
//! statement of one run ([`timber_verify::run`]).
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

use timber_seams::{
    printable, BuildId, Check, Digest, Envelope, Outcome, RanCheck, Replay, SeamError, SeamResult,
    SignedResult, SignerId, Source, UnreadRecord, Verdict,
};
use timber_verify::run::{Run, RunResult};

use super::Sluice;
use crate::profiles::run::GIT_REPOSITORY_ENV;

/// Where each signer's records are, on the remote.
pub(super) const RUNS: &str = "refs/sluice/runs/";

/// A run record as read: its envelope whole, every signature naming the
/// signer whose ref holds it, and the run its statement holds.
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

/// Where a record was found, in the landing's words. Who writes a signer's ref
/// chooses the ref's name and the path, so they are told as [`printable`].
pub(super) fn found(remote: &str, signer: &str, path: &str) -> String {
    format!("{remote} {}", printable(&format!("{RUNS}{signer}:{path}")))
}

/// The answer over `signer`'s ref on `remote`, which points at no commit and so
/// holds no record that can be read.
pub(super) fn no_commit(source: &Source, remote: &str, signer: &str) -> SeamError {
    SeamError::unreadable(
        source,
        format!("{remote} {}", printable(&format!("{RUNS}{signer}"))),
        Some("it points at no commit".into()),
    )
}

/// The system that a landing commit's line names where the run was on none that
/// the policy names. The run's own statement then says none: its subjects end
/// with their `@`.
const ANY_SYSTEM: &str = "any";

/// The signed result that `bytes`, read from the store, hold: the run's
/// envelope as it was written, its system as a landing commit's line says it
/// ([`ANY_SYSTEM`] where the run says none), and each result that ran in it
/// with the digests of the files that it names; a replayed result is no
/// one's observation and is left out
/// (a-replay-counts-only-through-a-trusted-pass-for-its-key). Unreadable
/// naming the bytes' digest, with why.
pub(super) fn result(source: &Source, bytes: &[u8]) -> SeamResult<SignedResult> {
    let Record { envelope, run } = read(bytes).map_err(|why| {
        let what = format!("the signed result {}", Digest::of(bytes));
        SeamError::unreadable(source, what, Some(printable(&why)))
    })?;
    let ran = |result: &RunResult| {
        Some(RanCheck {
            check: Check::new(result.check.clone()),
            build: BuildId::new(result.key.clone()),
            outcome: result.outcome?,
            files: result.files.digests(),
        })
    };
    Ok(SignedResult {
        checks: run.results.iter().filter_map(ran).collect(),
        envelope,
        system: match run.system.as_str() {
            "" => ANY_SYSTEM.into(),
            _ => run.system,
        },
    })
}

/// The run that `bytes` hold, or why they hold none: they are no DSSE
/// envelope, it holds no run's statement, or the run breaks sluice's form of
/// the files that it names.
fn read(bytes: &[u8]) -> Result<Record, String> {
    let envelope =
        Envelope::read(bytes).map_err(|e| format!("the record is not a DSSE envelope: {e}"))?;
    let run = Run::read(&envelope)?;
    Ok(Record { envelope, run })
}

/// The record `bytes` hold, found under `signer`'s ref at `path` on
/// `remote`; unreadable naming the ref and the path, with the parser's
/// words, when they are no DSSE envelope, a signature names another signer
/// than the ref's, the envelope holds no run's statement, or the run breaks
/// sluice's form of the files that it names.
/// sluice writes no such file, so one is a record that something else wrote:
/// it counts for nothing, and [`Sluice::held`] answers it beside the records
/// (absent-refused-and-unreadable-are-three-answers).
pub(super) fn record(
    source: &Source,
    remote: &str,
    signer: &str,
    path: &str,
    bytes: &[u8],
) -> SeamResult<Record> {
    let read = read(bytes).and_then(|record| {
        for (n, signature) in record.envelope.signatures.iter().enumerate() {
            let named = signature.signer.as_str();
            if named != signer {
                return Err(format!(
                    "signature {} names the signer {named:?}, and the ref is {signer:?}'s",
                    n + 1
                ));
            }
        }
        Ok(record)
    });
    read.map_err(|why| {
        // The parser's words hold what the file itself says.
        SeamError::unreadable(source, found(remote, signer, path), Some(printable(&why)))
    })
}

/// The verdict `result` of the record `held` is, which ran and came to
/// `outcome`.
fn verdict(remote: &str, held: &Held, result: &RunResult, outcome: Outcome) -> Verdict {
    Verdict {
        check: Check::new(result.check.clone()),
        build: BuildId::new(result.key.clone()),
        outcome,
        signer: SignerId::new(held.signer.clone()),
        envelope: held.record.envelope.clone(),
        found: found(remote, &held.signer, &held.path),
        files: result.files.digests(),
        replays: Vec::new(),
    }
}

/// The verdicts of `combination`'s records among `under`, the records
/// under its path in every signer's ref: one per result of each whose
/// statement names it, a record whose statement names another left out.
/// A result that was replayed is carried as every pass of its check
/// recorded on its key and its system by a result that was not replayed,
/// among every record `all` reads, which it reads only when a result was
/// replayed. Such a pass of another commit carries each replay that answers
/// it, so whoever counts it asks who signed them too; a replay with no such
/// pass gives no verdict.
pub(super) fn verdicts(
    remote: &str,
    combination: &str,
    under: &[Held],
    all: impl FnOnce() -> SeamResult<Vec<Held>>,
) -> SeamResult<Vec<Verdict>> {
    let mut verdicts = Vec::new();
    let mut replayed: Vec<(&RunResult, &Held)> = Vec::new();
    for held in under {
        if held.record.run.combination != combination {
            continue;
        }
        for result in &held.record.run.results {
            match result.outcome {
                Some(outcome) => verdicts.push(verdict(remote, held, result, outcome)),
                None => replayed.push((result, held)),
            }
        }
    }
    if replayed.is_empty() {
        return Ok(verdicts);
    }
    let all = all()?;
    let mut answered: Vec<Verdict> = Vec::new();
    for (replay, by) in replayed {
        let system = &by.record.run.system;
        for held in &all {
            if held.record.run.system != *system {
                continue;
            }
            for result in &held.record.run.results {
                if result.outcome != Some(Outcome::Pass)
                    || (&result.check, &result.key) != (&replay.check, &replay.key)
                {
                    continue;
                }
                let pass = verdict(remote, held, result, Outcome::Pass);
                // One of the revision's own stands for it already.
                if verdicts.contains(&pass) {
                    continue;
                }
                let same = |held: &Verdict| {
                    let bare = Verdict {
                        replays: Vec::new(),
                        ..held.clone()
                    };
                    bare == pass
                };
                let at = answered.iter().position(same).unwrap_or_else(|| {
                    answered.push(pass);
                    answered.len() - 1
                });
                let replay = Replay {
                    signer: SignerId::new(by.signer.clone()),
                    envelope: by.record.envelope.clone(),
                    found: found(remote, &by.signer, &by.path),
                };
                if !answered[at].replays.contains(&replay) {
                    answered[at].replays.push(replay);
                }
            }
        }
    }
    verdicts.extend(answered);
    Ok(verdicts)
}

impl Sluice {
    /// Every record in the tree of each signer's ref `runs` names, by the
    /// commit the remote's listing gave it, under `prefix` where one is
    /// given: each read once, by its blob, for the life of the handle. A
    /// record that cannot be read, found under the revision asked for, and a
    /// ref that points at no commit, which holds nothing under any, is
    /// answered beside them as the signer's, stops no other record, and is kept to be
    /// named ([`Landing::passed_over`](timber_seams::Landing::passed_over)).
    pub(super) fn held(
        &self,
        remote: &str,
        runs: &[(String, String)],
        prefix: Option<&str>,
    ) -> SeamResult<(Vec<Held>, Vec<UnreadRecord>)> {
        let mut listed = Vec::new();
        let (mut held, mut unread) = (Vec::new(), Vec::new());
        for (signer, object) in runs {
            let Some(commit) = self.commit(object)? else {
                let not = no_commit(self.source(), remote, signer);
                self.pass_over((signer, ""), &not);
                unread.push(UnreadRecord {
                    signer: SignerId::new(signer.clone()),
                    of_revision: false,
                    why: not,
                });
                continue;
            };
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
        let unasked: Vec<&str> = {
            let read = self.records.borrow();
            listed
                .iter()
                .filter(|(signer, _, blob)| !read.contains_key(&(signer.clone(), blob.clone())))
                .map(|(_, _, blob)| blob.as_str())
                .collect()
        };
        let bytes = self.blobs(&unasked)?;
        for (signer, path, blob) in listed {
            let key = (signer.clone(), blob.clone());
            let cached = self.records.borrow().get(&key).cloned();
            let record = match cached {
                Some(record) => record,
                None => {
                    let file = bytes.get(&blob).map(Vec::as_slice).unwrap_or_default();
                    match record(self.source(), remote, &signer, &path, file) {
                        Ok(record) => {
                            self.records.borrow_mut().insert(key, record.clone());
                            record
                        }
                        Err(not) => {
                            self.pass_over((&signer, &path), &not);
                            unread.push(UnreadRecord {
                                signer: SignerId::new(signer),
                                of_revision: true,
                                why: not,
                            });
                            continue;
                        }
                    }
                }
            };
            held.push(Held {
                signer,
                path,
                record,
            });
        }
        Ok((held, unread))
    }

    /// `not`, the answer over what `signer`'s ref holds at `path`, or over the
    /// ref itself where the path is empty, kept to be named once.
    fn pass_over(&self, (signer, path): (&str, &str), not: &SeamError) {
        let at = (signer.to_string(), path.to_string());
        self.passed_over.borrow_mut().insert(at, not.clone());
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
            // One that the repository does not hold is read as no bytes.
            if let [_, "missing"] = words.as_slice() {
                continue;
            }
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
    pub use timber_fakes::form::run as statement;
    use timber_seams::{Seam, IN_TOTO};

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

    /// `statement` in the envelope that `signer` writes, naming the signer and
    /// its key.
    pub fn signed(statement: &Value, signer: &str) -> Vec<u8> {
        let payload = serde_json::to_vec(statement).unwrap();
        serde_json::to_vec(&json!({
            "payload": STANDARD.encode(payload),
            "payloadType": IN_TOTO,
            "signatures": [{
                "keyid": format!("SHA256:{signer}"),
                "sig": STANDARD.encode(format!("signed by {signer}")),
                "signer": signer,
            }],
        }))
        .unwrap()
    }

    /// A run of `results` on `system` for `combination`, in sluice's
    /// statement, signed by `signer`.
    fn run(combination: &str, system: &str, results: &[Value], signer: &str) -> Vec<u8> {
        signed(&statement(combination, system, results), signer)
    }

    /// Why `statement`, signed, does not read, once the refusal is seen to
    /// name its record; or the run it holds.
    fn read(statement: &Value) -> Result<Run, String> {
        let path = "c0ffee/linux-x64/0123456789abcdef.json";
        match record(&source(), REMOTE, "box", path, &signed(statement, "box")) {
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
            "box",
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
            assert_eq!(verdict.envelope.written(), bytes);
            assert_eq!(verdict.envelope.signatures[0].keyid, "SHA256:box");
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
            "box",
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
                "box",
            ),
        );
        assert_eq!(replay.record.run.results[0].outcome, None);
        let ran = held(
            "box",
            "beef00/linux-x64/2222222222222222.json",
            &run(
                "beef00",
                "linux-x64",
                &[result("app:test", "4863a9af", "pass", false)],
                "box",
            ),
        );
        let elsewhere = held(
            "forge",
            "beef00/macos-arm64/3333333333333333.json",
            &run(
                "beef00",
                "macos-arm64",
                &[result("app:test", "4863a9af", "pass", false)],
                "forge",
            ),
        );
        let failed = held(
            "forge",
            "beef00/linux-x64/4444444444444444.json",
            &run(
                "beef00",
                "linux-x64",
                &[result("app:test", "4863a9af", "fail", false)],
                "forge",
            ),
        );
        let of_another_check = held(
            "forge",
            "beef00/linux-x64/5555555555555555.json",
            &run(
                "beef00",
                "linux-x64",
                &[result("app:lint", "4863a9af", "pass", false)],
                "forge",
            ),
        );
        let every = vec![
            replay.clone(),
            ran.clone(),
            elsewhere,
            failed,
            of_another_check,
        ];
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
                "box",
            ),
        );
        let elsewhere = held(
            "box",
            "beef00/macos-arm64/3333333333333333.json",
            &run(
                "beef00",
                "macos-arm64",
                &[result("app:test", "4863a9af", "pass", false)],
                "box",
            ),
        );
        let every = vec![replay.clone(), elsewhere];
        assert_eq!(
            verdicts(REMOTE, "c0ffee", &[replay], || Ok(every)),
            Ok(vec![])
        );
    }

    /// Whoever writes a signer's ref writes what it holds, so a record that
    /// names another signer is none of that ref's.
    #[test]
    fn a_record_that_names_another_signer_than_its_ref_is_unreadable_naming_both() {
        let path = "c0ffee/linux-x64/0123456789abcdef.json";
        let passed = [result("app:test", "4863a9af", "pass", false)];
        let by_box = run("c0ffee", "linux-x64", &passed, "box");
        assert!(record(&source(), REMOTE, "box", path, &by_box).is_ok());
        match record(&source(), REMOTE, "forge", path, &by_box) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, source());
                assert_eq!(u.what, format!("origin refs/sluice/runs/forge:{path}"));
                assert_eq!(
                    u.said.as_deref(),
                    Some("signature 1 names the signer \"box\", and the ref is \"forge\"'s")
                );
            }
            other => panic!("answered {other:?}"),
        }
    }

    #[test]
    fn a_stored_result_reads_with_its_files_and_no_replay() {
        let (key, digest) = ("4".repeat(64), "b".repeat(64));
        let mut built = result("cli:build", &key, "pass", false);
        built["files"] = json!({ format!("{key}.tar.gz"): digest });
        let results = [
            built,
            result("cli:test", "4863a9af", "fail", false),
            result("site:archive", "6de6b709", "pass", true),
        ];
        let bytes = run("c0ffee", "linux-x64", &results, "box");
        let read = super::result(&source(), &bytes).unwrap();
        assert_eq!(read.envelope.written(), bytes);
        assert_eq!(read.envelope.digest(), Digest::of(&bytes));
        assert_eq!(read.system, "linux-x64");
        let ran = |check: &str, build: &str, outcome, files| RanCheck {
            check: Check::new(check),
            build: BuildId::new(build),
            outcome,
            files,
        };
        let file = Digest::parse(&format!("sha256:{digest}")).unwrap();
        assert_eq!(
            read.checks,
            [
                ran("cli:build", &key, Outcome::Pass, vec![file]),
                ran("cli:test", "4863a9af", Outcome::Fail, vec![]),
            ]
        );
    }

    /// The two forms are sluice's: `check@any` in the landing commit, and
    /// `check@` with no system of the executor's in what the host signed.
    #[test]
    fn a_stored_result_on_no_system_reads_on_the_one_that_its_line_names() {
        let results = [result("cli:build", "4863a9af", "pass", false)];
        let mut on_none = statement("c0ffee", "", &results);
        let executor = &mut on_none["predicate"]["configuration"][1]["annotations"];
        executor.as_object_mut().unwrap().remove("system");
        assert_eq!(on_none["subject"][0]["name"], "cli:build@");
        let read = super::result(&source(), &signed(&on_none, "box")).unwrap();
        assert_eq!(read.system, "any");
        assert_eq!(read.checks[0].check.as_str(), "cli:build");
        assert_eq!(read.checks[0].outcome, Outcome::Pass);
    }

    #[test]
    fn a_stored_result_of_another_statement_is_unreadable_naming_its_type() {
        let mut other = statement("c0ffee", "linux-x64", &[]);
        other["predicateType"] = json!("https://slsa.dev/provenance/v1");
        let bytes = signed(&other, "k");
        match super::result(&source(), &bytes) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains(Digest::of(&bytes).as_str()), "{u:?}");
                assert_eq!(
                    u.said.as_deref(),
                    Some(
                        "the statement's predicate is https://slsa.dev/provenance/v1, and a \
                         run's must be https://in-toto.io/attestation/test-result/v0.1"
                    )
                );
            }
            answer => panic!("another statement answered {answer:?}"),
        }
    }

    #[test]
    fn subjects_that_say_other_than_the_results_and_their_files_are_unreadable() {
        // An uppercase letter's byte is before a lowercase one's, so the
        // files' order here is neither the order given nor the alphabet's.
        let (first, second) = ("4863a9af.Zip", "4863a9af.tar.gz");
        let mut built = result("app:build", "4863a9af", "pass", false);
        built["files"] = json!({ second: "b".repeat(64), first: "a".repeat(64) });
        let lint = result("app:lint", "6de6b709", "pass", false);
        let agreed = statement("c0ffee", "linux-x64", &[built, lint]);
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
            (
                "app:pack@linux-x64 has no outcome, and must be in passedTests or failedTests",
                |s| s[0]["name"] = json!("app:pack@linux-x64"),
            ),
            (
                "passedTests names app:lint@linux-x64, which is no check's subject",
                |s| {
                    s.pop();
                },
            ),
            ("the file 4863a9af.Zip comes before any check", |s| {
                s.swap(0, 1);
            }),
            ("two subjects are named 4863a9af.Zip", |s| {
                s.insert(2, s[1].clone());
            }),
            (
                "app:lint names the file 4863a9af.tar.gz, which is not its key",
                |s| s.swap(2, 3),
            ),
        ];
        for (why, change) in cases {
            let mut other = agreed.clone();
            change(other["subject"].as_array_mut().unwrap());
            let said = read(&other).unwrap_err();
            assert!(said.starts_with(why), "{said}");
        }
    }

    /// The name of a record's file, and the words that its bytes put into why
    /// it cannot be read, are told on one line with nothing in them that a CI
    /// job reads as a command.
    #[test]
    fn a_records_path_and_its_words_are_told_with_no_control_character() {
        let path = "c0ffee/x\n::warning::y\u{1b}[2J.json";
        let bytes = br#"{"payload":"e30=","payloadType":"a\n::error::b","signatures":[]}"#;
        let not = record(&source(), REMOTE, "box", path, bytes).unwrap_err();
        assert_eq!(
            not.to_string(),
            "the landing (sluice) could not read origin refs/sluice/runs/box:c0ffee/x\\n\
             ::warning::y\\u{1b}[2J.json; it said: the envelope holds a\\n\
             ::error::b, not an in-toto statement"
        );
    }

    #[test]
    fn a_malformed_record_is_unreadable_naming_its_ref_and_path() {
        let path = "c0ffee/linux-x64/0123456789abcdef.json";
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
                serde_json::to_vec(&json!({
                    "mediaType": "application/vnd.dev.sigstore.bundle.v0.3+json",
                    "dsseEnvelope": { "payload": "e30=", "payloadType": IN_TOTO, "signatures": [] },
                }))
                .unwrap(),
                "the record is not a DSSE envelope",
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
    }
}
