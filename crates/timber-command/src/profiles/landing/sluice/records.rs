//! sluice's signed run records, as verdicts: a file in the tree of
//! `refs/sluice/runs/<signer>` at `<combination>/<system or any>/<16
//! hex>.json`, a DSSE envelope, bare from a host or in a Sigstore bundle
//! from a pool, whose payload is an in-toto statement of one run. Its
//! subjects are the run's results and their files: for each result, one
//! named `<check>@<system>` with the key as its sha256 digest, then one for
//! each file that the result names ([`files`]). Its predicate holds each
//! result, the signer's claims of the run, and its combination.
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
use timber_verify::run::{files, Run, RunResult};

use super::{dsse, Sluice};
use crate::profiles::run::GIT_REPOSITORY_ENV;

/// Where each signer's records are, on the remote.
pub(super) const RUNS: &str = "refs/sluice/runs/";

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

/// Where a record was found, in the landing's words. Who writes a signer's ref
/// chooses the ref's name and the path, so they are told as [`printable`].
pub(super) fn found(remote: &str, signer: &str, path: &str) -> String {
    format!("{remote} {}", printable(&format!("{RUNS}{signer}:{path}")))
}

/// The answer over `signer`'s ref on `remote`, which points at no commit and so
/// holds no record that can be read.
fn no_commit(source: &Source, remote: &str, signer: &str) -> SeamError {
    SeamError::unreadable(
        source,
        format!("{remote} {}", printable(&format!("{RUNS}{signer}"))),
        Some("it points at no commit".into()),
    )
}

/// The record that `bytes` hold, each signature found under `signer`; or
/// why they hold none: they are neither a bare DSSE envelope nor a bundle of
/// [`dsse::BUNDLE`] holding one, the envelope holds no run's statement, or
/// the run breaks sluice's form of the files that it names ([`files`]).
fn read(bytes: &[u8], signer: &SignerId) -> Result<Record, String> {
    let envelope = dsse::read(bytes, signer)?;
    let run = Run::read(&envelope)?;
    Ok(Record { envelope, run })
}

/// The signed result that `bytes`, read from the store, hold: the run's
/// envelope with no signer named, its system, and each result that ran in
/// it with the digests of the files that it names, whatever the run says of
/// its push; a replayed result is no one's observation and is left out
/// (a-replay-counts-only-through-a-trusted-pass-for-its-key). Unreadable
/// naming the bytes' digest, with why.
pub(super) fn result(source: &Source, bytes: &[u8]) -> SeamResult<SignedResult> {
    let Record { envelope, run } = read(bytes, &SignerId::new("")).map_err(|why| {
        let what = format!("the signed result {}", Digest::of(bytes));
        SeamError::unreadable(source, what, Some(why))
    })?;
    let ran = run.results.iter().filter(|result| !result.replayed);
    Ok(SignedResult {
        checks: ran
            .map(|result| RanCheck {
                check: Check::new(result.check.clone()),
                build: BuildId::new(result.key.clone()),
                outcome: result.outcome,
                files: files::named(result),
            })
            .collect(),
        envelope,
        system: run.claims.system,
    })
}

/// The record `bytes` hold, found under `signer`'s ref at `path` on
/// `remote`; unreadable naming the ref and the path, with the parser's
/// words, when they are neither a bare DSSE envelope nor a bundle of
/// [`dsse::BUNDLE`] holding one, the envelope holds no run's statement, or
/// the run breaks sluice's form of the files that it names ([`files`]) or
/// names one and does not say whether it pushed them.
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
    let read = read(bytes, &SignerId::new(signer)).and_then(|record| {
        files::says_of_its_push(&record.run)?;
        Ok(record)
    });
    read.map_err(|why| {
        // The parser's words hold what the file itself says.
        SeamError::unreadable(source, found(remote, signer, path), Some(printable(&why)))
    })
}

/// The verdict `result` of the record `held` is.
fn verdict(remote: &str, held: &Held, result: &RunResult) -> Verdict {
    Verdict {
        check: Check::new(result.check.clone()),
        build: BuildId::new(result.key.clone()),
        outcome: result.outcome,
        signer: SignerId::new(held.signer.clone()),
        envelope: held.record.envelope.clone(),
        found: found(remote, &held.signer, &held.path),
        files: files::pushed(&held.record.run, result),
        replays: Vec::new(),
    }
}

/// The verdicts of `combination`'s records among `under`, the records
/// under its path in every signer's ref: one per result of each whose
/// statement names it, a record whose statement names another left out.
/// A passing result that was replayed is carried as every pass of its check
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
            if !result.replayed {
                verdicts.push(verdict(remote, held, result));
            } else if result.outcome == Outcome::Pass {
                replayed.push((result, held));
            }
        }
    }
    if replayed.is_empty() {
        return Ok(verdicts);
    }
    let all = all()?;
    let mut answered: Vec<Verdict> = Vec::new();
    for (replay, by) in replayed {
        let system = &by.record.run.claims.system;
        for held in &all {
            if held.record.run.claims.system != *system {
                continue;
            }
            for result in &held.record.run.results {
                if result.replayed
                    || result.outcome != Outcome::Pass
                    || (&result.check, &result.key) != (&replay.check, &replay.key)
                {
                    continue;
                }
                let pass = verdict(remote, held, result);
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
    /// record that cannot be read, and a ref that points at no commit, is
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
    use timber_verify::run::files::Files;

    use super::super::fixtures::{NAMED, NAMED_STATEMENT, POOL};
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
        let of_another_check = held(
            "forge",
            "beef00/linux-x64/5555555555555555.json",
            &run(
                "beef00",
                "linux-x64",
                &[result("app:lint", "4863a9af", "pass", false)],
                "SHA256:f0rge",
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
                result.outcome,
                pool.run.claims.system.as_str()
            ),
            ("cli:dist-aarch64-linux", Outcome::Pass, "linux-arm64")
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
            .map(|r| (r.check.as_str(), r.outcome, r.replayed, r.files.clone()))
            .collect();
        assert_eq!(
            read,
            [
                (
                    "cli:build",
                    Outcome::Pass,
                    false,
                    serde_json::from_value(named).unwrap()
                ),
                ("cli:lint", Outcome::Pass, false, Files::default()),
                ("cli:test", Outcome::Fail, false, Files::default()),
                ("site:archive", Outcome::Pass, true, Files::default()),
            ]
        );
        assert_eq!(
            host.run.pushed,
            serde_json::from_value(json!(true)).unwrap()
        );
    }

    /// sluice's example of a run that names its files, as a run signed
    /// before its push writes it: with no word of a push.
    pub fn signed_before_its_push() -> String {
        let mut statement: Value = serde_json::from_str(NAMED_STATEMENT).unwrap();
        let run = statement["predicate"].as_object_mut().unwrap();
        assert!(run.remove("pushed").is_some());
        String::from_utf8(signed(&statement, "SHA256:b0x")).unwrap()
    }

    #[test]
    fn a_stored_result_reads_in_both_forms_with_its_files_and_no_replay() {
        let bare = signed_before_its_push();
        let bundle = in_a_pools_bundle(&bare);
        let host = super::result(&source(), bare.as_bytes()).unwrap();
        let pool = super::result(&source(), &bundle).unwrap();
        assert_eq!((&pool.checks, &pool.system), (&host.checks, &host.system));
        assert_eq!(dsse::write(&pool.envelope), bundle);
        assert_eq!(dsse::write(&host.envelope), bare.as_bytes());
        assert_eq!(host.envelope.signatures[0].signer, SignerId::new(""));

        assert_eq!(host.system, "linux-x64");
        let statement: Value = serde_json::from_str(NAMED_STATEMENT).unwrap();
        let hex = |n: usize| {
            let digest = &statement["subject"][n]["digest"]["sha256"];
            digest.as_str().unwrap().to_string()
        };
        let build = &host.checks[0];
        assert_eq!(
            (build.check.as_str(), build.build.as_str(), build.outcome),
            ("cli:build", hex(0).as_str(), Outcome::Pass)
        );
        let file = Digest::parse(&format!("sha256:{}", hex(1))).unwrap();
        assert_eq!(build.files, [file]);
        // `site:archive` was replayed.
        let checks: Vec<&str> = host.checks.iter().map(|c| c.check.as_str()).collect();
        assert_eq!(checks, ["cli:build", "cli:lint", "cli:test"]);
    }

    #[test]
    fn a_record_under_a_ref_that_names_files_and_no_word_of_a_push_is_unreadable() {
        let path = "c0ffee/linux-x64/0123456789abcdef.json";
        let bare = signed_before_its_push();
        for bytes in [bare.clone().into_bytes(), in_a_pools_bundle(&bare)] {
            match record(&source(), REMOTE, "box", path, &bytes) {
                Err(SeamError::Unreadable(u)) => assert_eq!(
                    u.said.as_deref(),
                    Some("the run names files and does not say whether it pushed them")
                ),
                answer => panic!("answered {answer:?}"),
            }
        }
    }

    #[test]
    fn a_stored_result_of_another_statement_is_unreadable_naming_its_type() {
        let mut other: Value = serde_json::from_str(NAMED_STATEMENT).unwrap();
        other["predicateType"] = json!("https://slsa.dev/provenance/v1");
        let bytes = signed(&other, "k");
        match super::result(&source(), &bytes) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains(Digest::of(&bytes).as_str()), "{u:?}");
                assert_eq!(
                    u.said.as_deref(),
                    Some("the statement's predicate is https://slsa.dev/provenance/v1, not a run")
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
             :\\u{3a}warning:\\u{3a}y\\u{1b}[2J.json; it said: the envelope holds a\\n\
             :\\u{3a}error:\\u{3a}b, not an in-toto statement"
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
