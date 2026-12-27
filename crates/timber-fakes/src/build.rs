//! The fake build: what each revision left of each output, and what each
//! checkout's run left, as a test scripts it; an output it was not told
//! of is unmade, and a checkout it was not told of ran nothing. It
//! records each output with the build task it was handed, and runs none
//! (`the-policy-seam-answers-the-repositorys-declarations`). Restore
//! answers the build identity it is given, a pass and the files the test
//! scripted the output as leaving at the revision, absent where it
//! scripted none, and records the revision, the output with its task, and
//! the build identity and the digest of the entry
//! (a-publish-with-verdicts-asks-the-build-seam-for-nothing).

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{
    Build, CacheEntry, Left, Outcome, OutputName, OutputTask, Report, Revision, Seam, SeamError,
    SeamResult, Why,
};

use crate::Fake;

/// The fake build's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildOp {
    Ensure,
    Report,
    Left,
    Restore,
}

/// What each revision left of each output, and what each checkout's run
/// left.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildState {
    made: BTreeMap<(Revision, OutputName), Report>,
    left: BTreeMap<String, Vec<Left>>,
}

/// A build in memory, which builds nothing.
pub type FakeBuild = Fake<BuildState, BuildOp>;

impl Default for FakeBuild {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeBuild {
    pub fn new() -> Self {
        Fake::with(Seam::Build, BuildState::default())
    }

    /// `output` left at `revision` as `report` says: its build identity,
    /// its outcome, a failed one among them
    /// (every-outputs-outcome-is-read-before-anything-is-offered), and
    /// its files.
    pub fn made(&self, revision: &Revision, output: &OutputName, report: Report) {
        self.state()
            .made
            .insert((revision.clone(), output.clone()), report);
    }

    /// The checkout at `at` holding `lefts`, in the order given: each
    /// build identity its run left, with its tasks, its outcome, a failed
    /// one among them, and its files
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
    pub fn left_in(&self, at: &str, lefts: Vec<Left>) {
        self.state().left.insert(at.to_string(), lefts);
    }
}

impl Build for FakeBuild {
    fn ensure(&self, revision: &Revision, outputs: &[OutputTask]) -> SeamResult<()> {
        let given = json!({ "revision": revision, "outputs": outputs });
        self.ask(
            BuildOp::Ensure,
            given,
            format!("the build of {revision}"),
            |s, source| {
                let unmade: Vec<OutputName> = outputs
                    .iter()
                    .map(|o| &o.output)
                    .filter(|o| !s.made.contains_key(&(revision.clone(), (*o).clone())))
                    .cloned()
                    .collect();
                if unmade.is_empty() {
                    Ok(())
                } else {
                    Err(SeamError::refused(
                        source,
                        Why::Unmade { outputs: unmade },
                        None,
                    ))
                }
            },
        )
    }

    fn report(&self, revision: &Revision, output: &OutputTask) -> SeamResult<Report> {
        let given = json!({ "revision": revision, "output": output });
        let what = format!("output {} at {revision}", output.output);
        self.ask(BuildOp::Report, given, what.clone(), |s, source| {
            s.made
                .get(&(revision.clone(), output.output.clone()))
                .cloned()
                .ok_or_else(|| SeamError::absent(source, what))
        })
    }

    fn left(&self, at: &str) -> SeamResult<Vec<Left>> {
        let given = json!({ "at": at });
        self.ask(BuildOp::Left, given, format!("what {at} left"), |s, _| {
            Ok(s.left.get(at).cloned().unwrap_or_default())
        })
    }

    fn restore(
        &self,
        revision: &Revision,
        output: &OutputTask,
        entry: &CacheEntry,
    ) -> SeamResult<Report> {
        let CacheEntry { build, digest } = entry;
        let given = json!({
            "revision": revision,
            "output": output,
            "build": build,
            "digest": digest,
        });
        let what = format!("output {} at {revision}", output.output);
        self.ask(BuildOp::Restore, given, what.clone(), |s, source| {
            s.made
                .get(&(revision.clone(), output.output.clone()))
                .map(|made| Report {
                    build: build.clone(),
                    outcome: Outcome::Pass,
                    files: made.files.clone(),
                })
                .ok_or_else(|| SeamError::absent(source, what))
        })
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{BuildId, BuildTask, Digest};

    use super::*;

    fn site() -> OutputTask {
        OutputTask {
            output: OutputName::new("site"),
            task: Some(BuildTask::new("site:make")),
        }
    }

    fn b7e1() -> CacheEntry {
        CacheEntry {
            build: BuildId::new("b7e1"),
            digest: Digest::of(b"its archive"),
        }
    }

    /// An output a test scripted at a revision is restored with the build
    /// identity given, a pass and its files, and the asking is kept.
    #[test]
    fn restore_answers_what_a_test_scripted() {
        let build = FakeBuild::new();
        let landed = Revision::new("a1");
        build.made(
            &landed,
            &OutputName::new("site"),
            Report {
                build: BuildId::new("c3d4"),
                outcome: Outcome::Fail,
                files: vec!["dist/site".into()],
            },
        );
        assert_eq!(
            build.restore(&landed, &site(), &b7e1()),
            Ok(Report {
                build: BuildId::new("b7e1"),
                outcome: Outcome::Pass,
                files: vec!["dist/site".into()],
            })
        );
        let calls = build.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].op, BuildOp::Restore);
        assert_eq!(
            calls[0].given,
            json!({
                "revision": "a1",
                "output": { "output": "site", "task": "site:make" },
                "build": "b7e1",
                "digest": Digest::of(b"its archive"),
            })
        );
    }

    /// An output no test scripted at the revision is absent, naming it.
    #[test]
    fn restore_of_an_output_not_scripted_is_absent() {
        let build = FakeBuild::new();
        let landed = Revision::new("a1");
        build.made(
            &Revision::new("b2"),
            &OutputName::new("site"),
            Report {
                build: BuildId::new("b7e1"),
                outcome: Outcome::Pass,
                files: vec!["dist/site".into()],
            },
        );
        match build.restore(&landed, &site(), &b7e1()) {
            Err(SeamError::Absent(a)) => assert_eq!(a.what, "output site at a1"),
            other => panic!("answered {other:?}"),
        }
    }
}
