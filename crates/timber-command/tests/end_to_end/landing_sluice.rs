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

use std::fs;

use scratch::gate::{Gate, SIGNER};
use scratch::recorder::{remote_file, Ran, Recorder};
use scratch::{git_fails, moon_hash, moon_workspace, Scratch, Task, MAIN};
use timber_command::profiles::landing::sluice::{as_written, Sluice};
use timber_conformance::seams::landing::{self, LandingRig, Recorded};
use timber_conformance::world::{history_at, FakeWorld};
use timber_conformance::{run, Rig};
use timber_core::{cache_name, prune, publish, Fate, MovedEntry, PruneAsk};
use timber_fakes::FakeStore;
use timber_seams::{
    Branch, BuildId, Check, ComponentName, Digest, DriveStore, IsLanded, LandedResult,
    LandedResults, Landing, NewestLanding, Outcome, RanCheck, Read, Record, Revision, Seam,
    SeamError, Seams, SignerId, Source, Store, Verdict, Version,
};

const SYSTEM: &str = "linux-x64";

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
        let landing = Sluice::new(&scratch.repo.path, Some("origin".into()));
        SluiceRig {
            scratch,
            recorder,
            landing,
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
        let mut signers: Vec<&str> = verdicts.iter().map(|v| v.signer.as_str()).collect();
        signers.sort_unstable();
        signers.dedup();
        for signer in signers {
            let results: Vec<Ran> = verdicts
                .iter()
                .filter(|v| v.signer.as_str() == signer)
                .map(|v| Ran::new(v.check.as_str(), v.build.as_str(), outcome(v.outcome)))
                .collect();
            self.recorder
                .record(signer, &landed.combination, SYSTEM, &results);
        }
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
/// signing as `box`; the landing reads it.
#[test]
fn a_real_landing() {
    let scratch = Scratch::new();
    moon_workspace(
        &scratch.repo,
        &[Task::new("app", "test", "app.txt", true, 0)],
    );
    scratch.repo.commit("feat: the app and its test");
    scratch.repo.push();
    let recorder = Recorder::new(&scratch.repo, true, &scratch.path().join("keys"));
    let gate = Gate::new(&scratch, &recorder, &["app:test"]);
    let landed = Revision::new(gate.land("x", &[("app/x.txt", "x")]));

    let landing = Sluice::new(&scratch.repo.path, Some("origin".into()));
    assert_eq!(
        landing.landed(&main_branch(), &landed).map(|l| l.landed),
        Ok(true)
    );
    let [verdict] =
        <[Verdict; 1]>::try_from(landing.verdicts_of(&landed).unwrap().verdicts).unwrap();
    assert_eq!(verdict.check.as_str(), "app:test");
    assert_eq!(verdict.signer.as_str(), SIGNER);
    assert_eq!(verdict.outcome, Outcome::Pass);
    let at = scratch.clone_as("at-the-landing");
    at.git(&["checkout", "-q", "--detach", landed.as_str()]);
    assert_eq!(verdict.build.as_str(), moon_hash(&at.path, "app:test"));
    assert!(verdict.found.starts_with("origin refs/sluice/runs/box:"));
    let held = remote_file(&scratch.remote, "refs/sluice/runs/box", path_of(&verdict));
    assert_eq!(as_written(&verdict.envelope), held);
    assert_eq!(verdict.envelope.signatures[0].keyid, recorder.key(SIGNER).1);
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
        rig.landing.results_of(&landed),
        Ok(LandedResults::Named(vec![
            named("@acme/site:build"),
            named("cli:build")
        ]))
    );
    match rig.landing.results_of(&Revision::new(&other)) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains(&other), "{u:?}");
            let said = u.said.unwrap();
            assert!(said.contains("cli:build@linux-x64 sha256:c0ffee"), "{said}");
        }
        answer => panic!("a line in another form answered {answer:?}"),
    }
    let held_nowhere = Revision::new("0".repeat(40));
    assert!(matches!(
        rig.landing.results_of(&held_nowhere),
        Err(SeamError::Absent(_))
    ));
}

/// The moment that the recent landings are asked for.
const SINCE: u64 = 1_790_000_000;

/// The revisions of the recent landings after [`SINCE`].
fn recent(landing: &Sluice) -> Vec<String> {
    let recent = landing.naming_since(SINCE).unwrap().into_iter();
    recent.map(|r| r.revision.to_string()).collect()
}

/// The words that the recent landings are refused with.
fn refused(landing: &Sluice) -> String {
    match landing.naming_since(SINCE) {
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
    assert_eq!(own.naming_since(SINCE + 2), Ok(vec![]));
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
    match landing.naming_since(SINCE) {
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
            assert!(landing.results_of(&landed).is_ok(), "{name}");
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
    assert_eq!(rig.landing.results_of(&first), Ok(LandedResults::Before));
    for revision in [Revision::new(owners), silent] {
        assert_eq!(
            rig.landing.results_of(&revision),
            Ok(LandedResults::Silent {
                earlier: earlier.clone()
            })
        );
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
