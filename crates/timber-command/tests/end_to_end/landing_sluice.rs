//! The landing seam bound to sluice's landings, each test on a scratch
//! repository of its own: the suite's landing group over landing commits
//! as sluice writes them and run records signed as its signers sign; which
//! commits of a branch are landings, the revision whose gate judged each,
//! and that no record sluice keeps of the branch is read, which only
//! git's history proves; and a real landing by sluice itself. How the
//! profile reads a record, a replay and a commit's trailers is its unit
//! tests', and the host's copy of the remote, which it shares with the branch landing,
//! is `landing_branch.rs`'s. Needs ssh-keygen, moon and sluice, so it is
//! in the tools layer.

use crate::scratch;

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use scratch::gate::{Gate, SIGNER};
use scratch::recorder::{Ran, Recorder};
use scratch::{git_fails, moon_hash, moon_workspace, Scratch, Task, MAIN};
use timber_command::profiles::landing::sluice::Sluice;
use timber_conformance::seams::landing::{self, LandingRig, Recorded};
use timber_conformance::world::{history_at, FakeWorld};
use timber_conformance::{run, Rig};
use timber_core::{cache_name, prune, publish, Fate, MovedEntry, PruneAsk};
use timber_fakes::FakeStore;
use timber_seams::{
    AskedCheck, Branch, BuildId, Check, ComponentName, Digest, DriveStore, IsLanded, LandedResult,
    LandedResults, Landing, NewestLanding, Outcome, ProvenAt, RanCheck, Read, Record, Revision,
    Seam, SeamError, Seams, SignerId, Source, Store, UnreadLine, Verdict, Version,
};

const SYSTEM: &str = "linux-x64";

/// The stand-in for `sluice` that the rig's landing asks for checks, since
/// the machine's own may be older than `sluice check` and would run them.
const ASKED: &str = "sluice-asked";

/// A scratch repository whose `main` sluice lands on the remote, the
/// recorder of its landings, and the sluice landing over it.
struct SluiceRig {
    scratch: Scratch,
    recorder: Recorder,
    landing: Sluice,
}

impl SluiceRig {
    fn new() -> SluiceRig {
        let scratch = Scratch::new();
        let recorder = Recorder::new(&scratch.repo, true, &scratch.path().join("keys"));
        let landing = Sluice::new(&scratch.repo.path, Some("origin".into()))
            .sluice_program(scratch.path().join(ASKED));
        SluiceRig {
            scratch,
            recorder,
            landing,
        }
    }

    /// Each signer's `results` recorded in one run record of `combination`.
    fn record(&self, combination: &str, results: &[Recorded]) {
        let mut signers: Vec<&str> = results.iter().map(|v| v.signer.as_str()).collect();
        signers.sort_unstable();
        signers.dedup();
        for signer in signers {
            let ran: Vec<Ran> = results
                .iter()
                .filter(|v| v.signer.as_str() == signer)
                .map(|v| Ran::new(v.check.as_str(), v.build.as_str(), outcome(v.outcome)))
                .collect();
            self.recorder.record(signer, combination, SYSTEM, &ran);
        }
    }
}

fn outcome(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Pass => "pass",
        Outcome::Fail => "fail",
    }
}

impl Rig for SluiceRig {
    fn profile(&self) -> String {
        "sluice".into()
    }
}

impl LandingRig for SluiceRig {
    fn landing(&self) -> &dyn Landing {
        &self.landing
    }

    fn branch(&self) -> Branch {
        Branch::new(MAIN)
    }

    fn records_verdicts(&self) -> bool {
        true
    }

    /// `main` and sluice's run records are on the remote.
    fn reads_a_remote(&self) -> bool {
        true
    }

    /// One submission landed, and each signer's results recorded in one
    /// run record of the combination that landed it.
    fn landed(&self, verdicts: &[Recorded]) -> Revision {
        self.landed_on(&self.branch(), verdicts)
    }

    /// One submission landed on `branch` as on `main`, its head on the
    /// remote.
    fn landed_on(&self, branch: &Branch, verdicts: &[Recorded]) -> Revision {
        let landed = self.recorder.land_on(branch.as_str(), 1, true);
        self.record(&landed.combination, verdicts);
        Revision::new(&landed.commits[0])
    }

    /// The remote's `branch` deleted, as a bolt's branch is once it
    /// lands, and the repository's.
    fn delete(&self, branch: &Branch) {
        let repo = &self.scratch.repo;
        repo.git(&["push", "-q", "origin", &format!(":refs/heads/{branch}")]);
        repo.git(&["branch", "-q", "-D", branch.as_str()]);
    }

    /// One submission landed, its commit naming the revision before it.
    fn judged(&self) -> Result<(Revision, Revision), &'static str> {
        let judging = self.scratch.repo.head();
        let landed = self.recorder.land(1, true);
        Ok((Revision::new(&landed.commits[0]), Revision::new(judging)))
    }

    fn landed_at(
        &self,
        branch: &Branch,
        at: u64,
        results: &[LandedResult],
    ) -> Result<Revision, &'static str> {
        self.recorder.date(at);
        self.recorder
            .on(branch.as_str(), || self.landed_by(results))
    }

    /// `landed`, the branch's head, landed on `main` as a bolt lands.
    fn lands(&self, _: &Branch, landed: &Revision) {
        let judged_at = self.scratch.repo.head();
        self.recorder
            .land_entries(&[landed.as_str()], true, &[&judged_at]);
    }

    /// One submission landed, its commit with a line for each of `results`,
    /// or with `none`.
    fn landed_by(&self, results: &[LandedResult]) -> Result<Revision, &'static str> {
        let mut lines: Vec<String> = results
            .iter()
            .map(|r| format!("{}@{} {}", r.check, r.system, r.digest))
            .collect();
        if lines.is_empty() {
            lines.push("none".into());
        }
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        Ok(Revision::new(self.recorder.land_with(&lines)))
    }

    /// A run signed as sluice signs one before its push, and recorded
    /// nowhere.
    fn signed_result(&self, system: &str, checks: &[RanCheck]) -> Result<Vec<u8>, &'static str> {
        let results: Vec<Ran> = checks
            .iter()
            .map(|c| match c.files.first() {
                Some(file) => Ran::made(c.check.as_str(), c.build.as_str(), file),
                None => Ran::new(c.check.as_str(), c.build.as_str(), outcome(c.outcome)),
            })
            .collect();
        Ok(self.recorder.sign(SIGNER, "c0ffee", system, &results))
    }

    /// Each signer's results in one run record of the revision itself.
    fn checked(&self, revision: &Revision, results: &[Recorded]) {
        self.record(revision.as_str(), results);
    }

    fn runs_checks(&self) -> bool {
        true
    }

    /// The stand-in written to print sluice's document of `answer`.
    fn answers(&self, revision: &Revision, answer: &[AskedCheck]) {
        let document = serde_json::json!({
            "branch": MAIN,
            "revision": revision,
            "checks": answer,
        });
        let program = self.scratch.path().join(ASKED);
        fs::write(
            &program,
            format!("#!/bin/sh\ncat <<'END'\n{document}\nEND\n"),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// The stand-in removed, and the operating system's words for a program
    /// that is not there.
    fn cannot_be_asked(&self) -> String {
        fs::remove_file(self.scratch.path().join(ASKED)).unwrap();
        std::io::Error::from_raw_os_error(2).to_string()
    }

    /// A commit no landing made.
    fn not_landed(&self) -> Revision {
        Revision::new(self.scratch.repo.git(&[
            "commit-tree",
            "HEAD^{tree}",
            "-p",
            "HEAD",
            "-m",
            "never landed",
        ]))
    }

    /// The remote removed, and git's words for listing it.
    fn unreachable(&self) -> String {
        self.scratch.repo.forget_gits_copy();
        fs::remove_dir_all(&self.scratch.remote).unwrap();
        git_fails(
            &self.scratch.repo.path,
            &["ls-remote", "origin", "refs/sluice/runs/*"],
        )
    }
}

fn main_branch() -> Branch {
    Branch::new(MAIN)
}

/// Where a verdict was found: its path in the signer's ref.
fn path_of(verdict: &Verdict) -> &str {
    verdict.found.split_once(':').unwrap().1
}

#[test]
fn the_landing_group_over_sluice() {
    let report = run(landing::GROUP, &landing::scenarios(), &|| {
        Box::new(SluiceRig::new())
    });
    assert_eq!(report.profile, "sluice");
    assert!(report.not_applicable.is_empty(), "{report:?}");
    report.assert();
}

/// sluice itself lands a submission whose gate requires one moon task,
/// signing as `box`; its landing commit names the result that the run's push
/// got, and the landing reads both.
#[test]
#[ignore = "needs a sluice that holds b1af29aaf, whose landing names its signed results"]
fn a_real_landing() {
    let scratch = Scratch::new();
    moon_workspace(
        &scratch.repo,
        &[Task::new("app", "test", "app.txt", true, 0)],
    );
    scratch.repo.commit("feat: the app and its test");
    scratch.repo.push();
    let recorder = Recorder::new(&scratch.repo, true, &scratch.path().join("keys"));
    let run = scratch.path().join("run");
    let push = format!("cp -R {{folder}} '{}'", run.display());
    let gate = Gate::new(&scratch, &recorder, &["app:test"], &push);
    let landed = Revision::new(gate.land("x", &[("app/x.txt", "x")]));

    let landing = Sluice::new(&scratch.repo.path, Some("origin".into()));
    assert_eq!(
        landing.landed(&main_branch(), &landed).map(|l| l.landed),
        Ok(true)
    );
    let results = landing.results_of(&landed, None).unwrap();
    let LandedResults::Named(named) = results else {
        panic!("the landing names no signed result: {results:?}")
    };
    let [named] = named.as_slice() else {
        panic!("the landing names other than one result: {named:?}")
    };
    assert_eq!(named.check.as_str(), "app:test");
    let pushed = fs::read(run.join("signed-result.json")).unwrap();
    assert_eq!(named.digest, Digest::of(&pushed));
    let read = landing.read_result(&pushed).unwrap();
    assert_eq!(read.system, named.system);
    let [ran] = read.checks.as_slice() else {
        panic!("the run holds other than one check: {:?}", read.checks)
    };
    assert_eq!(ran.check.as_str(), "app:test");
    assert_eq!(ran.outcome, Outcome::Pass);
    let at = scratch.clone_as("at-the-landing");
    at.git(&["checkout", "-q", "--detach", landed.as_str()]);
    assert_eq!(ran.build.as_str(), moon_hash(&at.path, "app:test"));
    let file = fs::read(run.join(format!("{}.tar.gz", ran.build.as_str()))).unwrap();
    assert_eq!(ran.files, [Digest::of(&file)]);
    let by = read.envelope.sole().map(|signed| signed.signer.as_str());
    assert_eq!(by, Some(SIGNER));
    assert_eq!(read.envelope.signatures[0].keyid, recorder.key(SIGNER).1);
}

impl SluiceRig {
    /// Whether `branch` landed `revision`, and the judging revision its
    /// landing names, as the remote says.
    fn read(&self, branch: &str, revision: &str) -> (bool, Option<String>) {
        read(&self.landing, branch, revision)
    }

    /// The parts `landed` is unreadable with, of `revision` on `main`, each
    /// of `says` among them.
    fn unreadable(&self, revision: &str, says: &[&str]) {
        match self
            .landing
            .landed(&main_branch(), &Revision::new(revision))
        {
            Err(SeamError::Unreadable(u)) => {
                let words = format!("{} {}", u.what, u.said.unwrap_or_default());
                for part in [revision, "Sluice-Judged-At"].iter().chain(says) {
                    assert!(words.contains(part), "{words:?} does not say {part:?}");
                }
            }
            other => panic!("{revision} was answered {other:?}"),
        }
    }
}

/// Whether `branch` landed `revision`, and the judging revision its
/// landing names, as `landing` reads it from the source.
fn read(landing: &Sluice, branch: &str, revision: &str) -> (bool, Option<String>) {
    let IsLanded {
        landed,
        judging,
        read,
        ..
    } = landing
        .landed(&Branch::new(branch), &Revision::new(revision))
        .unwrap();
    assert_eq!(read, Read::Source);
    (landed, judging.map(|j| j.to_string()))
}

const NOT_LANDED: (bool, Option<String>) = (false, None);

/// Landed, `judging` named as the revision whose gate judged it.
fn judged_at(judging: &str) -> (bool, Option<String>) {
    (true, Some(judging.into()))
}

#[test]
fn each_commit_of_a_landing_of_two_entries_is_landed() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(2, true);
    assert_eq!(landed.commits.len(), 2);
    for commit in &landed.commits {
        assert!(rig.read(MAIN, commit).0, "{commit} is not landed");
    }
}

#[test]
fn a_commit_sluice_did_not_land_is_not_landed() {
    let rig = SluiceRig::new();
    let before = rig.scratch.repo.head();
    rig.recorder.land(1, true);
    assert_eq!(rig.read(MAIN, &before), NOT_LANDED);
}

#[test]
fn a_landing_begun_and_not_finished_is_not_landed() {
    let rig = SluiceRig::new();
    let begun = rig.recorder.land(1, false);
    assert_eq!(rig.read(MAIN, &begun.commits[0]), NOT_LANDED);
}

#[test]
fn a_push_outside_sluice_is_not_landed() {
    let rig = SluiceRig::new();
    let pushed = rig.recorder.owners_push();
    assert_eq!(rig.read(MAIN, &pushed), NOT_LANDED);
}

#[test]
fn an_entrys_own_commit_is_not_landed() {
    let rig = SluiceRig::new();
    let base = rig.scratch.repo.head();
    let entry = rig.recorder.entry("feat: an entry\n\nSluice-Submission: 7");
    let landed = rig.recorder.land_entries(&[&entry], true, &[&base]);
    assert_eq!(rig.read(MAIN, &landed.commits[0]), judged_at(&base));
    assert_eq!(rig.read(MAIN, &entry), NOT_LANDED);

    // A merge that names a submission, and that main holds only through a
    // landing's second parent, is no landing of main's.
    let from = rig.scratch.repo.head();
    let inner = rig.recorder.land(1, false).commits.remove(0);
    let outer = rig.recorder.land_entries(&[&inner], true, &[&from]);
    assert_eq!(rig.read(MAIN, &outer.commits[0]), judged_at(&from));
    assert_eq!(rig.read(MAIN, &inner), NOT_LANDED);
}

#[test]
fn a_landing_of_the_base_is_landed_on_a_bolt() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true).commits.remove(0);
    rig.recorder.bolt("bolt/x", &landed);
    assert!(rig.read("bolt/x", &landed).0);
}

#[test]
fn two_entries_of_one_push_name_the_pushs_base() {
    let rig = SluiceRig::new();
    let base = rig.scratch.repo.head();
    let landed = rig.recorder.land(2, true).commits;
    assert_eq!(
        rig.scratch
            .repo
            .git(&["rev-parse", &format!("{}^1", landed[1])]),
        landed[0]
    );
    for commit in &landed {
        assert_eq!(rig.read(MAIN, commit), judged_at(&base));
    }
}

#[test]
fn a_bolts_opening_landing_names_the_revision_of_main_it_was_cut_from() {
    let rig = SluiceRig::new();
    let main = rig.scratch.repo.head();
    rig.recorder.bolt("bolt/x", &main);
    let opening = rig.recorder.land(1, true).commits.remove(0);
    assert_eq!(rig.read("bolt/x", &opening), judged_at(&main));
    assert_eq!(rig.read("bolt/x", &main), NOT_LANDED);
    assert_eq!(rig.read(MAIN, &opening), NOT_LANDED);
}

#[test]
fn the_landing_after_a_push_outside_sluice_names_the_pushed_revision() {
    let rig = SluiceRig::new();
    rig.recorder.land(1, true);
    let pushed = rig.recorder.owners_push();
    let next = rig.recorder.land(1, true).commits.remove(0);
    assert_eq!(rig.read(MAIN, &pushed), NOT_LANDED);
    assert_eq!(rig.read(MAIN, &next), judged_at(&pushed));
}

#[test]
fn a_repositorys_opening_landing_names_the_revision_before_it() {
    let rig = SluiceRig::new();
    let before = rig.scratch.repo.head();
    let opening = rig.recorder.land(1, true).commits.remove(0);
    assert_eq!(rig.read(MAIN, &before), NOT_LANDED);
    assert_eq!(rig.read(MAIN, &opening), judged_at(&before));
}

#[test]
fn a_landing_commit_that_names_none_is_landed_with_none() {
    let rig = SluiceRig::new();
    let entry = rig.recorder.entry("feat: an entry");
    let landed = rig.recorder.land_entries(&[&entry], true, &[]);
    assert_eq!(rig.read(MAIN, &landed.commits[0]), (true, None));
}

/// A landing whose line of a signed result cannot be read is answered as
/// such, naming the commit, the trailer and the line, and never as one that
/// names no result.
#[test]
fn a_landing_whose_signed_result_cannot_be_read_is_unread() {
    let rig = SluiceRig::new();
    let short = "site:release@darwin-arm64 sha256:4be1";
    let landed = rig.recorder.land_with(&[short]);
    match rig.landing.results_of(&Revision::new(&landed), None) {
        Ok(LandedResults::Unread { why, named }) => {
            let words = why.to_string();
            for part in [&landed, "Sluice-Signed-Result", short] {
                assert!(words.contains(part), "{words:?} does not say {part:?}");
            }
            assert_eq!(named, []);
        }
        other => panic!("{landed} was answered {other:?}"),
    }
}

#[test]
fn a_judging_revision_off_the_line_is_unreadable() {
    let rig = SluiceRig::new();
    let entry = rig.recorder.entry("feat: an entry");
    let landed = rig.recorder.land_entries(&[&entry], true, &[&entry]);
    rig.unreadable(
        &landed.commits[0],
        &[&entry, "off the commit's first-parent line"],
    );
}

#[test]
fn a_judging_revision_the_repository_does_not_hold_is_unreadable() {
    let rig = SluiceRig::new();
    // A ref's name is no commit's id, though git resolves it.
    for named in ["4f2a9c14f2a9c14f2a9c14f2a9c14f2a9c14f2a9", MAIN] {
        let entry = rig.recorder.entry("feat: an entry");
        let landed = rig.recorder.land_entries(&[&entry], true, &[named]);
        rig.unreadable(
            &landed.commits[0],
            &[named, "no commit the repository holds"],
        );
    }
}

#[test]
fn two_judging_revisions_are_unreadable() {
    let rig = SluiceRig::new();
    let first = rig.scratch.repo.head();
    let second = rig.recorder.land(1, true).commits.remove(0);
    let entry = rig.recorder.entry("feat: an entry");
    let landed = rig
        .recorder
        .land_entries(&[&entry], true, &[&first, &second]);
    rig.unreadable(&landed.commits[0], &[&first, &second]);
}

#[test]
fn a_landing_commit_no_log_names_is_landed() {
    let rig = SluiceRig::new();
    let base = rig.scratch.repo.head();
    let landed = rig.recorder.land(1, true).commits.remove(0);
    rig.recorder.push_log("");
    assert_eq!(rig.read(MAIN, &landed), judged_at(&base));
}

#[test]
fn a_log_naming_a_landing_the_branch_does_not_hold_lands_nothing() {
    let rig = SluiceRig::new();
    let from = rig.scratch.repo.head();
    let begun = rig.recorder.land(1, false).commits.remove(0);
    rig.recorder.push_log(&format!(
        "{{\"schema\":\"sluice/log@1\",\"event\":\"landing\",\"ids\":[1],\"from\":\"{from}\",\"to\":\"{begun}\"}}\n\
         {{\"schema\":\"sluice/log@1\",\"event\":\"landed\",\"ids\":[1],\"to\":\"{begun}\"}}\n"
    ));
    assert_eq!(rig.read(MAIN, &begun), NOT_LANDED);
}

#[test]
fn a_copy_of_the_state_is_deleted_by_the_next_read() {
    const STATE: &str = "refs/timber/landing/sluice/state/";
    let rig = SluiceRig::new();
    let landed = rig.landed(&[]);
    rig.recorder.push_log("");
    let left_by_an_earlier_timber = || {
        rig.scratch
            .repo
            .git(&["update-ref", &format!("{STATE}{MAIN}"), "HEAD"])
    };
    let held = || rig.scratch.repo.git(&["for-each-ref", STATE]);

    left_by_an_earlier_timber();
    assert_ne!(held(), "");
    rig.landing.landed(&main_branch(), &landed).unwrap();
    assert_eq!(held(), "", "landed left a copy of the state");

    left_by_an_earlier_timber();
    rig.landing.verdicts_of(&landed).unwrap();
    assert_eq!(held(), "", "verdicts-of left a copy of the state");
}

/// With no remote bound the branch is the repository's own, and sluice's
/// files on the host are never opened: they hold no line of sluice's here.
#[test]
fn a_branch_on_one_host_is_read_from_its_own_branch() {
    let scratch = Scratch::new();
    let recorder = Recorder::new(&scratch.repo, false, &scratch.path().join("keys"));
    let base = scratch.repo.head();
    let landed = recorder.land(1, true).commits.remove(0);
    let records = scratch.repo.path.join(".git/sluice").join(MAIN);
    fs::create_dir_all(&records).unwrap();
    fs::write(records.join("log.jsonl"), "not a line of sluice's\n").unwrap();
    let landing = Sluice::new(&scratch.repo.path, None);
    assert_eq!(read(&landing, MAIN, &landed), judged_at(&base));
    assert_eq!(read(&landing, MAIN, &base), NOT_LANDED);
}

/// A bolt's branch that is deleted once timber listed it, as a bolt's is
/// when it merges, is read as it was listed.
#[test]
fn a_branch_deleted_while_timber_reads_is_read_as_listed() {
    let rig = SluiceRig::new();
    let base = rig.scratch.repo.head();
    rig.recorder.bolt("bolt/ends", &base);
    let landed = rig.recorder.land(1, true).commits.remove(0);
    let host = rig.scratch.checkout_of_main("host");
    git_fails(&host.path, &["cat-file", "-e", &landed]);
    let landing = Sluice::new(&host.path, Some("origin".into())).git_program(
        rig.scratch
            .git_before_a_fetch("git update-ref -d refs/heads/bolt/ends"),
    );
    assert_eq!(read(&landing, "bolt/ends", &landed), judged_at(&base));
    assert_eq!(
        host.git(&["rev-parse", "refs/timber/landing/heads/bolt/ends"]),
        landed
    );
    assert_eq!(rig.scratch.looks(), 1);

    // The next read is of the remote as it is by then.
    assert_eq!(read(&landing, "bolt/ends", &landed), NOT_LANDED);
    assert_eq!(host.git(&["for-each-ref", "refs/timber/landing/"]), "");
}

/// Each branch `landing` answers newest with, and its revision, read from
/// the source.
fn newest(landing: &Sluice) -> Vec<(String, String)> {
    let newest = landing.newest().unwrap();
    assert_eq!(newest.read, Read::Source);
    by_name(newest.landings)
}

fn by_name(landings: Vec<NewestLanding>) -> Vec<(String, String)> {
    landings
        .into_iter()
        .map(|l| (l.branch.to_string(), l.revision.to_string()))
        .collect()
}

fn at(branch: &str, revision: &str) -> (String, String) {
    (branch.into(), revision.into())
}

#[test]
fn newest_takes_the_last_landing_done() {
    let rig = SluiceRig::new();
    let done = rig.recorder.land_on("bolt/x", 1, true).commits.remove(0);
    rig.recorder.land_on("bolt/x", 1, false);
    // main holds no landing commit, so it is not answered.
    assert_eq!(newest(&rig.landing), [at("bolt/x", &done)]);

    let first = rig.recorder.land(1, true).commits.remove(0);
    let last = rig.recorder.land(2, true).commits.remove(1);
    assert_ne!(first, last);
    assert_eq!(newest(&rig.landing), [at("bolt/x", &done), at(MAIN, &last)]);
}

#[test]
fn newest_leaves_out_a_branch_the_remote_no_longer_holds() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true).commits.remove(0);
    rig.recorder.land_on("bolt/x", 1, true);
    assert_eq!(newest(&rig.landing).len(), 2);
    rig.delete(&Branch::new("bolt/x"));
    rig.recorder.push_log("");
    assert_eq!(newest(&rig.landing), [at(MAIN, &landed)]);
}

/// `bolt/x` gives way on the remote to `bolt/x/y` and that one to
/// `bolt/x`, names git cannot hold side by side: newest answers each as
/// the remote holds it, and as last fetched the last of them.
#[test]
fn newest_follows_a_branch_whose_name_becomes_a_folder() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true).commits.remove(0);
    for (branch, gone) in [
        ("bolt/x", None),
        ("bolt/x/y", Some("bolt/x")),
        ("bolt/x", Some("bolt/x/y")),
    ] {
        if let Some(gone) = gone {
            rig.delete(&Branch::new(gone));
        }
        let on_it = rig.recorder.land_on(branch, 1, true).commits.remove(0);
        let every = [at(branch, &on_it), at(MAIN, &landed)];
        assert_eq!(newest(&rig.landing), every);
    }
    let last = newest(&rig.landing);
    rig.unreachable();
    assert_eq!(by_name(rig.landing.newest().unwrap().landings), last);
}

#[test]
fn newest_is_the_landing_below_a_push_outside_sluice() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true).commits.remove(0);
    rig.recorder.owners_push();
    assert_eq!(newest(&rig.landing), [at(MAIN, &landed)]);
}

#[test]
fn newest_answers_a_bolt_with_no_landing_of_its_own_at_its_bases() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true).commits.remove(0);
    rig.recorder.bolt("bolt/x", &landed);
    assert_eq!(
        newest(&rig.landing),
        [at("bolt/x", &landed), at(MAIN, &landed)]
    );
}

/// Once the remote is gone newest answers what it last answered from it,
/// and never the branches alone that landed was asked of.
#[test]
fn newest_as_last_fetched_holds_every_branch_or_is_unreadable() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true).commits.remove(0);
    let on_the_bolt = rig.recorder.land_on("bolt/x", 1, true).commits.remove(0);
    let asked_of_main = rig.scratch.checkout_of_main("asked-of-main");
    let asked_of_main = Sluice::new(&asked_of_main.path, Some("origin".into()));
    assert!(read(&asked_of_main, MAIN, &landed).0);
    let every = newest(&rig.landing);
    assert_eq!(every, [at("bolt/x", &on_the_bolt), at(MAIN, &landed)]);

    let words = rig.unreachable();
    let kept = rig.landing.newest().unwrap();
    assert!(
        matches!(&kept.read, Read::Kept { said, .. } if !said.is_empty()),
        "{kept:?}, where git says {words}"
    );
    assert_eq!(by_name(kept.landings), every);
    let partial = asked_of_main.newest();
    assert!(
        matches!(partial, Err(SeamError::Unreadable(_))),
        "{partial:?}"
    );
}

/// The newest landing that the host read is on the newer of timber's copy and
/// git's own of the remote, below a push that is no landing.
#[test]
fn the_last_read_is_the_newest_landing_that_either_copy_holds() {
    let rig = SluiceRig::new();
    let first = rig.recorder.land(1, true).commits.remove(0);
    let host = rig.scratch.clone_as("host");
    let landing = Sluice::new(&host.path, Some("origin".into()));
    let main = Branch::new(MAIN);
    let last = || {
        let last = landing.last_read(&main).unwrap();
        let by_timber = matches!(last.when, ProvenAt::Read(_));
        (last.revision.to_string(), by_timber)
    };
    assert_eq!(last(), (first.clone(), false));
    landing.newest().unwrap();
    assert_eq!(last(), (first, true));

    let second = rig.recorder.land(1, true).commits.remove(0);
    rig.recorder.owners_push();
    host.git(&["pull", "-q", "origin", MAIN]);
    assert_eq!(last(), (second.clone(), false));
    rig.unreachable();
    let landed = landing.landed(&main, &Revision::new(&second)).unwrap();
    assert!(landed.landed, "{landed:?}");
    assert!(matches!(landed.read, Read::Merged { .. }), "{landed:?}");
}

/// `bolt/x` landed after timber last read the remote, which is then gone:
/// prune removes nothing, and the publish after a move of the store
/// carries and records nothing, each with git's words; once the remote is
/// back, the publish carries `bolt/x`'s entry with `main`'s, and prune
/// keeps it
/// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
#[test]
fn nothing_is_carried_or_pruned_by_landings_as_last_fetched() {
    const FIRST: &str = "first";
    let rig = SluiceRig::new();
    let passed = |build: &str| Recorded {
        check: Check::new("site:make"),
        build: BuildId::new(build),
        outcome: Outcome::Pass,
        signer: SignerId::new("box"),
    };
    let (mains, bolts) = ("a".repeat(64), "b".repeat(64));
    let landed = rig.landed(&[passed(&mains)]);
    let world = FakeWorld::new();
    let seams = || Seams {
        landing: Box::new(rig.landing.clone()),
        ..world.seams()
    };
    let history = history_at(&rig.scratch.repo.path).unwrap();
    let left = world.fakes.stores.add(FIRST);
    let entry = |store: &FakeStore, build: &str| {
        let bytes = store.put_bytes(build.as_bytes()).unwrap().digest;
        let name = cache_name(&BuildId::new(build));
        store.name(&name, &bytes, None).unwrap();
    };
    entry(&left, &mains);
    entry(&left, &bolts);
    let recorded = timber_seams::Publish {
        component: ComponentName::new("site"),
        version: Version::new("0.1.0"),
        tag: "v0.1.0".into(),
        revision: landed.clone(),
        branch: main_branch(),
        index: Digest::of(b"the index of 0.1.0"),
        store: Source::new(Seam::Store, FIRST),
        outputs: vec![],
        notes: None,
        link: None,
    };
    let drive_store = &world.fakes.drive_store;
    drive_store.record(&Record::Publish(recorded)).unwrap();
    let publishes = drive_store.published(None).unwrap();
    let publish = || publish(&seams(), &history, &world.ask(&landed));
    let prune = || {
        let ask = PruneAsk {
            branch: main_branch(),
            revision: landed.clone(),
            now: u64::MAX,
        };
        prune(&seams(), &history, &ask)
    };

    assert!(read(&rig.landing, MAIN, landed.as_str()).0);
    assert_eq!(newest(&rig.landing).len(), 1);
    // As each act asks before it goes on.
    assert_eq!(rig.landing.default_branch(), Ok(main_branch()));
    rig.landed_on(&Branch::new("bolt/x"), &[passed(&bolts)]);
    let gone = rig.scratch.path().join("gone.git");
    fs::rename(&rig.scratch.remote, &gone).unwrap();

    let refused = |not: Option<SeamError>| match not {
        Some(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Landing, "{u:?}");
            assert!(u.what.contains("as last fetched at"), "{u:?}");
            assert!(u.said.is_some_and(|said| !said.is_empty()));
        }
        other => panic!("landings as last fetched were acted on: {other:?}"),
    };
    let (held, asked) = (world.fakes.store.contents(), left.calls().len());
    refused(publish().err());
    refused(prune().err());
    assert_eq!(world.fakes.store.contents(), held);
    assert_eq!(left.calls().len(), asked, "the store left was asked");
    assert_eq!(drive_store.published(None).unwrap(), publishes);

    fs::rename(&gone, &rig.scratch.remote).unwrap();
    let moved = publish().unwrap().moved.expect("no move was read");
    let carried: Vec<&str> = moved
        .entries
        .iter()
        .filter(|(_, entry)| matches!(entry, MovedEntry::Carried { .. }))
        .map(|(build, _)| build.as_str())
        .collect();
    assert_eq!(carried, [mains.as_str(), bolts.as_str()]);
    let kept = prune().unwrap();
    assert!(
        kept.entries.len() == 2
            && kept
                .entries
                .iter()
                .all(|(_, fate)| matches!(fate, Ok(Fate::Named { .. }))),
        "{kept:?}"
    );
}

/// With no remote bound the branches are the repository's own.
#[test]
fn newest_with_no_remote_is_the_repositorys_own() {
    let scratch = Scratch::new();
    let recorder = Recorder::new(&scratch.repo, false, &scratch.path().join("keys"));
    let landed = recorder.land(1, true).commits.remove(0);
    let on_the_bolt = recorder.land_on("bolt/x", 1, true).commits.remove(0);
    assert_eq!(
        newest(&Sluice::new(&scratch.repo.path, None)),
        [at("bolt/x", &on_the_bolt), at(MAIN, &landed)]
    );
}

/// What verdicts-of answers a host that holds no record, where the shell
/// that `moves` makes runs in the remote between timber's listing and its
/// fetch: the one verdict of the record listed.
fn verdicts_as_listed(moves: impl Fn(&SluiceRig) -> String) {
    const RECORDS: &str = "refs/sluice/runs/box";
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true);
    let results = [Ran::new("app:test", &"a".repeat(64), "pass")];
    let (path, _) = rig
        .recorder
        .record("box", &landed.combination, SYSTEM, &results);
    let remote = |args: &[&str]| scratch::git(&rig.scratch.remote, args);
    let listed = remote(&["rev-parse", RECORDS]);
    let before = moves(&rig);
    remote(&["update-ref", RECORDS, &listed]);
    let host = rig.scratch.checkout_of_main("host");
    git_fails(&host.path, &["cat-file", "-e", &listed]);
    let landing = Sluice::new(&host.path, Some("origin".into()))
        .git_program(rig.scratch.git_before_a_fetch(&before));
    let answer = landing
        .verdicts_of(&Revision::new(&landed.commits[0]))
        .unwrap();
    assert_eq!(answer.read, Read::Source);
    let [verdict] = <[Verdict; 1]>::try_from(answer.verdicts).unwrap();
    assert_eq!(path_of(&verdict), path);
    assert_eq!(
        host.git(&["rev-parse", "refs/timber/landing/sluice/runs/box"]),
        listed
    );
    assert_eq!(rig.scratch.looks(), 1);
}

#[test]
fn a_record_added_while_timber_reads_leaves_the_records_as_listed() {
    verdicts_as_listed(|rig| {
        let results = [Ran::new("app:lint", &"b".repeat(64), "pass")];
        rig.recorder
            .record("box", &"c".repeat(40), SYSTEM, &results);
        let added = scratch::git(&rig.scratch.remote, &["rev-parse", "refs/sluice/runs/box"]);
        format!("git update-ref refs/sluice/runs/box {added}")
    });
}

#[test]
fn records_replaced_while_timber_reads_are_read_as_listed() {
    verdicts_as_listed(|_| format!("git update-ref refs/sluice/runs/box {MAIN}"));
}

#[test]
fn records_deleted_while_timber_reads_are_read_as_listed() {
    verdicts_as_listed(|_| "git update-ref -d refs/sluice/runs/box".into());
}

/// The value of a line that names a result of `check` on linux-x64.
fn line_of(check: &str) -> String {
    format!("{check}@linux-x64 {}", Digest::of(check.as_bytes()))
}

#[test]
fn the_results_a_landing_commit_names_are_answered_with_no_remote() {
    let rig = SluiceRig::new();
    let (cli, scoped) = (line_of("cli:build"), line_of("@acme/site:build"));
    let landed = Revision::new(rig.recorder.land_with(&[&scoped, &cli]));
    let other = rig
        .recorder
        .land_with(&["cli:build@linux-x64 sha256:c0ffee"]);
    rig.unreachable();
    let named = |check: &str| LandedResult {
        check: Check::new(check),
        system: SYSTEM.into(),
        digest: Digest::of(check.as_bytes()),
    };
    assert_eq!(
        rig.landing.results_of(&landed, None),
        Ok(LandedResults::Named(vec![
            named("@acme/site:build"),
            named("cli:build")
        ]))
    );
    match rig.landing.results_of(&Revision::new(&other), None) {
        Ok(LandedResults::Unread {
            why: SeamError::Unreadable(u),
            named,
        }) => {
            assert_eq!(named, []);
            assert!(u.what.contains(&other), "{u:?}");
            let said = u.said.unwrap();
            assert!(said.contains("cli:build@linux-x64 sha256:c0ffee"), "{said}");
        }
        answer => panic!("a line in another form answered {answer:?}"),
    }
    let held_nowhere = Revision::new("0".repeat(40));
    assert!(matches!(
        rig.landing.results_of(&held_nowhere, None),
        Err(SeamError::Absent(_))
    ));
}

/// The moment that the recent landings are asked for.
const SINCE: u64 = 1_790_000_000;

/// The revisions of the recent landings after [`SINCE`].
fn recent(landing: &Sluice) -> Vec<String> {
    let recent = landing
        .naming_since(&Branch::new("main"), SINCE)
        .unwrap()
        .into_iter();
    recent.map(|r| r.revision.to_string()).collect()
}

/// The words that the recent landings are refused with.
fn refused(landing: &Sluice) -> String {
    match landing.naming_since(&Branch::new("main"), SINCE) {
        Err(SeamError::Refused(r)) => r.said.unwrap(),
        answer => panic!("a clone that is not whole answered {answer:?}"),
    }
}

/// A landing on `branch`, `after` seconds after [`SINCE`], that names a
/// result.
fn landed_naming(rig: &SluiceRig, branch: &str, after: u64) -> String {
    let line = line_of("cli:build");
    rig.recorder.date(SINCE + after);
    rig.recorder.on(branch, || rig.recorder.land_with(&[&line]))
}

/// `main` and `bolt/x` each land by a line in a form that is not known beside
/// one that names a result: both are answered with the result and the line,
/// and `main` alone as the branch asked about. The newest landing of `bolt/x`
/// gives the result beside why it cannot be read.
#[test]
fn a_line_in_an_unknown_form_is_answered_with_the_branch_that_landed_it() {
    let rig = SluiceRig::new();
    let line = line_of("cli:build");
    let land = |branch: &str, after| {
        rig.recorder.date(SINCE + after);
        let lines = ["another", &line];
        let landed = rig.recorder.on(branch, || rig.recorder.land_with(&lines));
        Revision::new(landed)
    };
    let on_main = land("main", 1);
    let on_x = land("bolt/x", 2);
    let recent = rig.landing.naming_since(&Branch::new("main"), SINCE);
    let recent = recent.unwrap();
    let whose: Vec<_> = recent.iter().map(|r| (&r.revision, r.of_branch)).collect();
    assert_eq!(whose, [(&on_x, false), (&on_main, true)]);
    for landing in &recent {
        assert_eq!(landing.results.len(), 1, "{landing:?}");
        let another = UnreadLine {
            line: "another".into(),
            unknown_form: true,
        };
        assert_eq!(landing.unread, [another]);
    }
    let answer = rig.landing.results_of(&on_x, None);
    assert!(
        matches!(&answer, Ok(LandedResults::Unread { named, .. }) if *named == recent[0].results),
        "{answer:?}"
    );
}

/// `bolt/x` lands by a result, lands on `main` and is deleted: `main` reaches
/// its landing by the second parent. `bolt/y`'s last landing is reached by an
/// annotated tag alone.
#[test]
fn a_deleted_bolts_landing_is_recent_while_main_or_a_tag_reaches_it() {
    let rig = SluiceRig::new();
    let on_x = landed_naming(&rig, "bolt/x", 1);
    let judged_at = rig.scratch.repo.head();
    rig.recorder.land_entries(&[&on_x], true, &[&judged_at]);
    rig.delete(&Branch::new("bolt/x"));
    assert_eq!(recent(&rig.landing), std::slice::from_ref(&on_x));

    let on_y = landed_naming(&rig, "bolt/y", 2);
    let repo = &rig.scratch.repo;
    repo.git(&["tag", "-a", "-m", "a version", "v1", &on_y]);
    repo.git(&["push", "-q", "origin", "v1"]);
    rig.delete(&Branch::new("bolt/y"));
    let both = [on_y, on_x];
    assert_eq!(recent(&rig.landing), both);
    let own = Sluice::new(&repo.path, None);
    assert_eq!(recent(&own), both);
    assert_eq!(
        own.naming_since(&Branch::new("main"), SINCE + 2),
        Ok(vec![])
    );
}

#[test]
fn a_landing_that_nothing_reaches_is_not_recent() {
    let rig = SluiceRig::new();
    landed_naming(&rig, "bolt/y", 1);
    rig.delete(&Branch::new("bolt/y"));
    assert_eq!(recent(&rig.landing), Vec::<String>::new());
}

#[test]
fn a_clone_of_one_branch_reads_every_branch_of_its_bound_remote() {
    let rig = SluiceRig::new();
    let landed = landed_naming(&rig, "bolt/x", 1);
    let clone = rig.scratch.clone_with("one", &["--single-branch"]);
    git_fails(&clone.path, &["cat-file", "-e", &landed]);
    let landing = Sluice::new(&clone.path, Some("origin".into()));
    assert_eq!(recent(&landing), [landed]);

    fs::remove_dir_all(&rig.scratch.remote).unwrap();
    let words = git_fails(&clone.path, &["ls-remote", "origin", "refs/heads/*"]);
    match landing.naming_since(&Branch::new("main"), SINCE) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said, Some(words)),
        answer => panic!("a silent remote answered {answer:?}"),
    }
}

/// With no remote bound, `bolt/x` has to be there by its name and hold the
/// remote's head.
#[test]
fn a_clone_of_one_branch_with_no_remote_bound_is_refused_naming_the_branch() {
    let rig = SluiceRig::new();
    let first = landed_naming(&rig, "bolt/x", 1);
    let clone = rig.scratch.clone_with("one", &["--single-branch"]);
    let landing = Sluice::new(&clone.path, None);
    let says = |parts: &[&str]| {
        let words = refused(&landing);
        for part in parts {
            assert!(words.contains(part), "{words}");
        }
    };
    says(&["no branch bolt/x", "remote origin", "`[landing]` `remote`"]);

    let fetch = ["fetch", "-q", "origin", "bolt/x:bolt/x"];
    clone.git(&fetch);
    assert_eq!(recent(&landing), std::slice::from_ref(&first));

    let second = landed_naming(&rig, "bolt/x", 2);
    let behind = ["branch bolt/x does not hold", "remote origin"];
    says(&behind);
    // The commit alone is not enough: the branch has to hold it.
    clone.git(&["fetch", "-q", "origin", "refs/heads/bolt/x"]);
    says(&behind);
    clone.git(&fetch);
    assert_eq!(recent(&landing), [second, first]);
}

#[test]
fn a_shallow_and_a_partial_clone_are_refused_for_the_recent_landings_alone() {
    let rig = SluiceRig::new();
    let landed = Revision::new(landed_naming(&rig, MAIN, 1));
    for (name, arg, says) in [
        ("shallow", "--depth=1", "the clone is shallow"),
        ("partial", "--filter=blob:none", "the clone is partial"),
    ] {
        let clone = rig.scratch.clone_with(name, &[arg]);
        for remote in [Some("origin".to_string()), None] {
            let landing = Sluice::new(&clone.path, remote);
            assert!(landing.newest().is_ok(), "{name}");
            assert!(landing.results_of(&landed, None).is_ok(), "{name}");
            let words = refused(&landing);
            assert!(words.contains(says), "{words}");
            assert!(words.contains("fetch the whole history"), "{words}");
        }
    }
}

#[test]
fn a_tag_that_names_no_commit_is_passed_over() {
    let rig = SluiceRig::new();
    let landed = landed_naming(&rig, MAIN, 1);
    let repo = &rig.scratch.repo;
    let tree = repo.git(&["rev-parse", "HEAD^{tree}"]);
    let blob = repo.git(&["rev-parse", "HEAD:.gitignore"]);
    repo.git(&["tag", "a-tree", &tree]);
    repo.git(&["tag", "-a", "-m", "a file", "a-file", &blob]);
    repo.git(&["push", "-q", "origin", "a-tree", "a-file"]);
    assert_eq!(recent(&rig.landing), std::slice::from_ref(&landed));
    assert_eq!(recent(&Sluice::new(&repo.path, None)), [landed]);
}

#[test]
fn a_line_of_a_check_not_asked_about_is_no_part_of_the_answer() {
    let rig = SluiceRig::new();
    let lines = [&line_of("cli:build"), "site:build@linux-x64 sha256:c0ffee"];
    let landed = Revision::new(rig.recorder.land_with(&lines));
    let of = |check: &str| {
        let of = BTreeSet::from([Check::new(check)]);
        rig.landing.results_of(&landed, Some(&of))
    };
    let named = LandedResult {
        check: Check::new("cli:build"),
        system: SYSTEM.into(),
        digest: Digest::of(b"cli:build"),
    };
    assert_eq!(of("cli:build"), Ok(LandedResults::Named(vec![named])));
    assert_eq!(of("web:docs"), Ok(LandedResults::OfOthers));
    assert!(matches!(
        of("site:build"),
        Ok(LandedResults::Unread {
            why: SeamError::Unreadable(_),
            ..
        })
    ));
}

#[test]
fn an_entry_before_the_last_of_its_push_names_the_last_where_the_clone_has_it() {
    let rig = SluiceRig::new();
    let land = |line: &str| Revision::new(rig.recorder.land_with(&[line]));
    let entries = [land("later-entry"), land("later-entry")];
    let of = |entry| rig.landing.results_of(entry, None);
    for entry in &entries {
        assert_eq!(of(entry), Ok(LandedResults::LaterEntry { later: None }));
    }
    let last = land(&line_of("cli:build"));
    land("none");
    let repo = &rig.scratch.repo;
    for entry in &entries {
        let later = Some(last.clone());
        assert_eq!(of(entry), Ok(LandedResults::LaterEntry { later }));
    }
    // A branch that merged the line stands on it by another parent.
    repo.git(&["reset", "-q", "--hard", entries[0].as_str()]);
    repo.git(&["update-ref", "-d", "refs/remotes/origin/main"]);
    repo.git(&["checkout", "-q", "-b", "side", &format!("{}^", entries[0])]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "a merge", last.as_str()]);
    assert_eq!(
        of(&entries[0]),
        Ok(LandedResults::LaterEntry { later: None })
    );
}

#[test]
fn a_landing_with_no_line_names_the_earlier_one_that_has_one() {
    let rig = SluiceRig::new();
    let land = || Revision::new(&rig.recorder.land(1, true).commits[0]);
    let first = land();
    rig.recorder.land_with(&[&line_of("cli:build")]);
    let earlier = Revision::new(rig.recorder.land_with(&["none"]));
    // Its author writes this commit's message, so its line says nothing.
    let owners = rig
        .recorder
        .entry("fix: by hand\n\nSluice-Signed-Result: none");
    let repo = &rig.scratch.repo;
    repo.git(&["reset", "-q", "--hard", &owners]);
    repo.git(&["push", "-q", "origin", MAIN]);
    let silent = land();
    assert_eq!(
        rig.landing.results_of(&first, None),
        Ok(LandedResults::Before)
    );
    for revision in [Revision::new(owners), silent] {
        assert_eq!(
            rig.landing.results_of(&revision, None),
            Ok(LandedResults::Silent {
                earlier: earlier.clone()
            })
        );
    }
}

/// Only a landing commit with no line and no verdict is an older sluice's: one
/// with a verdict is read by it, one that says `none` has no result, and an
/// owner's commit is no landing.
#[test]
fn a_landing_with_no_line_and_no_verdict_is_an_older_sluices() {
    let rig = SluiceRig::new();
    let lacking = |revision: &Revision| {
        let answered = rig.landing.verdicts_of(revision).unwrap();
        answered.lacking.map(|not| not.to_string())
    };
    let old = rig.recorder.land(1, true);
    let revision = Revision::new(&old.commits[0]);
    let said = lacking(&revision).expect("the landing's sluice is older");
    assert!(said.contains(revision.as_str()), "{said}");
    assert!(said.contains("a sluice later than 0.150.1"), "{said}");

    let results = [Ran::new("app:test", &"a".repeat(64), "pass")];
    rig.recorder
        .record("box", &old.combination, SYSTEM, &results);
    assert_eq!(lacking(&revision), None);
    let none = rig.recorder.land_with(&["none"]);
    let owners = rig.recorder.owners_push();
    for revision in [none, owners] {
        assert_eq!(lacking(&Revision::new(revision)), None);
    }
}

#[test]
fn the_command_names_the_branch_unless_it_is_the_default_one() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land_with(&["none"]);
    let again = |branch: &str| {
        let (branch, check) = (Branch::new(branch), Check::new("cli:build"));
        let short = Revision::new(&landed[..12]);
        rig.landing.again(&branch, &short, &check).unwrap()
    };
    let repo = &rig.scratch.repo;
    let command = format!("sluice check {landed} --check cli:build --again");
    // The clone's copy of the remote does not say which is the default one.
    repo.git(&["remote", "set-head", "origin", "--delete"]);
    assert_eq!(again(MAIN), format!("{command} --branch {MAIN}"));
    repo.git(&["remote", "set-head", "origin", MAIN]);
    assert_eq!(again(MAIN), command);
    assert_eq!(again("bolt/x"), format!("{command} --branch bolt/x"));
}

/// A file under a signer's ref that is no record sluice writes is none of the
/// verdicts: one under the tested commit is answered beside them with its
/// signer, and one under another, where a replay has every record read, is
/// passed over. The landing names each once.
#[test]
fn a_record_that_cannot_be_read_is_passed_over_and_named() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true);
    let (key, replayed) = ("a".repeat(64), "b".repeat(64));
    let other = "0123456789".repeat(4);
    let earlier = [Ran::new("app:lint", &replayed, "pass")];
    rig.recorder.record("box", &other, SYSTEM, &earlier);
    let results = [
        Ran::new("app:test", &key, "pass"),
        Ran::replayed("app:lint", &replayed),
    ];
    rig.recorder
        .record("box", &landed.combination, SYSTEM, &results);
    let revision = Revision::new(&landed.commits[0]);
    let read = rig.landing.verdicts_of(&revision).unwrap();
    assert_eq!(read.verdicts.len(), 2);
    assert_eq!(rig.landing.passed_over(), []);

    let broken: Vec<String> = [&landed.combination, &other]
        .iter()
        .map(|at| format!("{at}/{SYSTEM}/ffffffffffffffff.json"))
        .collect();
    for path in &broken {
        rig.recorder.add("forge", path, b"no record");
    }
    let landing = Sluice::new(&rig.scratch.repo.path, Some("origin".into()));
    for _ in 0..2 {
        let answered = landing.verdicts_of(&revision).unwrap();
        assert_eq!(answered.verdicts, read.verdicts);
        let [unread] = answered.unread.as_slice() else {
            panic!("not the tested commit's alone: {:?}", answered.unread)
        };
        assert_eq!(unread.signer.as_str(), "forge");
        assert!(unread.of_revision, "{unread:?}");
        assert!(unread.why.to_string().contains(&broken[0]), "{unread:?}");
        let named = landing.passed_over();
        assert_eq!(named.len(), 2, "{named:?}");
        for path in &broken {
            let says = |not: &SeamError| not.to_string().contains(path.as_str());
            assert!(named.iter().any(says), "{path}: {named:?}");
        }
    }
}

/// A signer's ref that names a file, a tag of one or a folder holds no commit
/// of records: it is answered as that signer's record that cannot be read, and
/// every other signer's records are read. One that names a tag of a commit
/// holds that commit's, each signed by the ref's own signer.
#[test]
fn a_ref_that_points_at_no_commit_is_passed_over_and_named() {
    let rig = SluiceRig::new();
    let landed = rig.recorder.land(1, true);
    let results = [Ran::new("app:test", &"a".repeat(64), "pass")];
    for signer in ["box", "whole"] {
        rig.recorder
            .record(signer, &landed.combination, SYSTEM, &results);
    }
    let remote = |args: &[&str]| scratch::git(&rig.scratch.remote, args);
    let commit = remote(&["rev-parse", "refs/sluice/runs/box"]);
    let whole = remote(&["rev-parse", "refs/sluice/runs/whole"]);
    let tree = remote(&["rev-parse", &format!("{commit}^{{tree}}")]);
    let listed = remote(&["ls-tree", "-r", &commit]);
    let file = listed.split_whitespace().nth(2).unwrap().to_string();
    for (name, object) in [("of-a-file", &file), ("of-a-commit", &whole)] {
        remote(&["tag", "-a", "-m", "a tag", name, object]);
    }
    for (signer, object) in [
        ("file", file.as_str()),
        ("folder", tree.as_str()),
        ("tag", "refs/tags/of-a-file"),
        ("whole", "refs/tags/of-a-commit"),
    ] {
        let object = remote(&["rev-parse", object]);
        remote(&["update-ref", &format!("refs/sluice/runs/{signer}"), &object]);
    }
    let answered = rig
        .landing
        .verdicts_of(&Revision::new(&landed.commits[0]))
        .unwrap();
    assert_eq!(answered.read, Read::Source);
    let by: Vec<&str> = answered
        .verdicts
        .iter()
        .map(|v| v.signer.as_str())
        .collect();
    assert_eq!(by, ["box", "whole"]);
    let under_none = answered.unread.iter().all(|r| !r.of_revision);
    assert!(under_none, "{:?}", answered.unread);
    let unread: Vec<&str> = answered.unread.iter().map(|r| r.signer.as_str()).collect();
    assert_eq!(unread, ["file", "folder", "tag"]);
    let named = rig.landing.passed_over();
    assert_eq!(named.len(), 3, "{named:?}");
    for (not, signer) in named.iter().zip(unread) {
        let said = not.to_string();
        let whose = format!("could not read origin refs/sluice/runs/{signer}; ");
        assert!(said.contains(&whose), "{said}");
        assert!(said.ends_with("points at no commit"), "{said}");
    }
}

/// The results at a landed revision are those of the signed records under
/// it: a check recorded after the landing and no verdict of the merge; no
/// record there whose statement names another combination; those of a
/// combination that landed as the revision itself; a replay as the pass
/// that ran; as last fetched once the remote is gone; and none where no
/// remote is bound (58, 59, 78).
#[test]
fn the_results_at_a_landed_revision() {
    let scratch = Scratch::new();
    let recorder = Recorder::new(&scratch.repo, true, &scratch.path().join("keys"));
    let (built, tools, e2e) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));
    let named = |verdicts: &[Verdict]| -> Vec<(String, String, Outcome)> {
        verdicts
            .iter()
            .map(|v| (v.check.to_string(), v.signer.to_string(), v.outcome))
            .collect()
    };
    let passed = |check: &str, signer: &str| (check.to_string(), signer.to_string(), Outcome::Pass);
    let landing = Sluice::new(&scratch.repo.path, Some("origin".into()));

    let landed = recorder.land(1, true);
    let revision = Revision::new(&landed.commits[0]);
    let merge = [Ran::new("cli:test", &built, "pass")];
    recorder.record("box", &landed.combination, SYSTEM, &merge);
    assert_eq!(landing.checks_at(&revision).unwrap().verdicts, []);

    // A check that ran once the revision had landed.
    let ran = [Ran::new("cli:test-tools", &tools, "pass")];
    let (path, bytes) = recorder.record("forge", revision.as_str(), SYSTEM, &ran);
    let results = landing.checks_at(&revision).unwrap();
    assert_eq!(results.read, Read::Source);
    assert_eq!(
        named(&results.verdicts),
        [passed("cli:test-tools", "forge")],
        "the merge's verdict is none of them"
    );
    assert_eq!(results.verdicts[0].envelope.written(), bytes);
    assert_eq!(path_of(&results.verdicts[0]), path);
    assert_eq!(
        named(&landing.verdicts_of(&revision).unwrap().verdicts),
        [passed("cli:test", "box")]
    );

    // A record at the revision's path whose statement names another.
    let other = "0123456789".repeat(4);
    let (_, bytes) = recorder.record("forge", &other, SYSTEM, &merge);
    let moved = format!("{revision}/{SYSTEM}/0123456789abcdef.json");
    recorder.add("forge", &moved, &bytes);
    assert_eq!(landing.checks_at(&revision).unwrap(), results);

    // A replay is the pass that ran, of another combination, with its own
    // signer's envelope; one with no such pass answers nothing.
    let first = [Ran::new("cli:test-e2e", &e2e, "pass")];
    let (_, by_box) = recorder.record("box", &other, SYSTEM, &first);
    let replays = [
        Ran::replayed("cli:test-e2e", &e2e),
        Ran::replayed("cli:test-perf", &"d".repeat(64)),
    ];
    recorder.record("forge", revision.as_str(), SYSTEM, &replays);
    let replayed = landing.checks_at(&revision).unwrap().verdicts;
    assert_eq!(
        named(&replayed),
        [
            passed("cli:test-tools", "forge"),
            passed("cli:test-e2e", "box")
        ]
    );
    assert_eq!(replayed[1].envelope.written(), by_box);

    // A combination that landed as the revision itself.
    scratch.repo.write("itself.txt", "itself");
    scratch.repo.commit("feat: tested and landed as itself");
    scratch.repo.push();
    let itself = Revision::new(scratch.repo.head());
    recorder.record("box", itself.as_str(), SYSTEM, &merge);
    assert_eq!(
        named(&landing.checks_at(&itself).unwrap().verdicts),
        [passed("cli:test", "box")]
    );

    let unbound = Sluice::new(&scratch.repo.path, None);
    assert_eq!(unbound.checks_at(&revision).unwrap().verdicts, []);

    // The remote gone: the copy as last fetched, with git's words; and
    // unreadable with them where there is no copy.
    fs::remove_dir_all(&scratch.remote).unwrap();
    let words = git_fails(
        &scratch.repo.path,
        &["ls-remote", "origin", "refs/sluice/*"],
    );
    let kept = landing.checks_at(&revision).unwrap();
    assert_eq!(kept.verdicts, replayed);
    assert!(
        matches!(&kept.read, Read::Kept { said, .. } if *said == words),
        "{:?}",
        kept.read
    );
    let never = Scratch::new();
    let landed = Recorder::new(&never.repo, true, &never.path().join("keys")).land(1, true);
    fs::remove_dir_all(&never.remote).unwrap();
    let landing = Sluice::new(&never.repo.path, Some("origin".into()));
    let not = landing.checks_at(&Revision::new(&landed.commits[0]));
    assert!(matches!(not, Err(SeamError::Unreadable(_))), "{not:?}");
}
