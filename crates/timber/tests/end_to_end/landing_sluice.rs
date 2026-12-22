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
use timber_seams::{Branch, Landing, Outcome, Read, Revision, SeamError, Verdict};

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

    /// sluice's records of `main` are on the remote.
    fn reads_a_remote(&self) -> bool {
        true
    }

    /// One submission landed, and each signer's results recorded in one
    /// run record of the combination that landed it.
    fn landed(&self, verdicts: &[Recorded]) -> Revision {
        let landed = self.recorder.land(1, true);
        self.record(&landed.combination, verdicts);
        Revision::new(&landed.commits[0])
    }

    /// Each signer's results in one run record of the revision itself.
    fn checked(&self, revision: &Revision, results: &[Recorded]) {
        self.record(revision.as_str(), results);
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
    assert_eq!(as_written(&results.verdicts[0].envelope), bytes);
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
    assert_eq!(as_written(&replayed[1].envelope), by_box);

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
