//! The landing seam bound to sluice's records, each test on a scratch
//! repository of its own with a bare remote: the suite's landing group
//! over records written as sluice v0.37.0 writes them and signed as its
//! signers sign, and a real landing by sluice itself. How the profile
//! reads a record, a replay and sluice's log is its unit tests', and the
//! host's copy of the remote, which it shares with the branch landing,
//! is `landing_branch.rs`'s. Needs ssh-keygen, moon and sluice, so it is
//! in the tools layer.

use crate::scratch;

use std::fs;

use scratch::gate::{Gate, SIGNER};
use scratch::recorder::{remote_file, Ran, Recorder};
use scratch::{git_fails, moon_hash, moon_workspace, Scratch, Task, MAIN};
use timber::profiles::landing::sluice::{as_written, Sluice};
use timber_conformance::seams::landing::{self, LandingRig, Recorded};
use timber_conformance::{run, Rig};
use timber_seams::{Branch, Landing, Outcome, Revision, Verdict};

const SYSTEM: &str = "linux-x64";

/// A scratch repository whose `main` sluice keeps on the remote, the
/// recorder of its records, and the sluice landing over it.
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

    /// sluice's records of `main` are on the remote.
    fn reads_a_remote(&self) -> bool {
        true
    }

    /// One submission landed, and each signer's results recorded in one
    /// run record of the combination that landed it.
    fn landed(&self, verdicts: &[Recorded]) -> Revision {
        self.landed_on(&self.branch(), verdicts)
    }

    /// One submission landed on `branch` as on `main`, its log and its
    /// head on the remote.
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
    /// lands, and the repository's; sluice's log of it left.
    fn delete(&self, branch: &Branch) {
        let repo = &self.scratch.repo;
        repo.git(&["push", "-q", "origin", &format!(":refs/heads/{branch}")]);
        repo.git(&["branch", "-q", "-D", branch.as_str()]);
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
            &["ls-remote", "origin", "refs/sluice/*"],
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
