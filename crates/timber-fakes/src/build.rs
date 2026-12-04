//! The fake build: what each revision left of each output, and what each
//! checkout's run left, as a test scripts it; an output it was not told
//! of is unmade, and a checkout it was not told of ran nothing. It
//! records each output with the build task it was handed, and runs none
//! (`the-policy-seam-answers-the-repositorys-declarations`).

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{
    Build, Left, OutputName, OutputTask, Report, Revision, Seam, SeamError, SeamResult, Why,
};

use crate::Fake;

/// The fake build's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildOp {
    Ensure,
    Report,
    Left,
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
}
