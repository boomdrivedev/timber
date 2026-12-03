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

#[cfg(test)]
mod tests {
    use timber_seams::{BuildId, BuildTask, Outcome, Source};

    use super::*;
    use crate::{Fault, Times};

    fn report(outcome: Outcome) -> Report {
        Report {
            build: BuildId::new("b7e1"),
            outcome,
            files: vec!["dist/out".into()],
        }
    }

    fn outputs(names: &[&str]) -> Vec<OutputName> {
        names.iter().map(|n| OutputName::new(*n)).collect()
    }

    /// Each of `names` handed with no task.
    fn handed(names: &[&str]) -> Vec<OutputTask> {
        names.iter().map(|n| task(n, None)).collect()
    }

    fn task(name: &str, task: Option<&str>) -> OutputTask {
        OutputTask {
            output: OutputName::new(name),
            task: task.map(BuildTask::new),
        }
    }

    #[test]
    fn outputs_that_could_not_be_made_are_named() {
        let build = FakeBuild::new();
        let rev = Revision::new("4f2a9c1");
        build.made(&rev, &OutputName::new("site"), report(Outcome::Pass));
        build.made(&rev, &OutputName::new("cli"), report(Outcome::Pass));
        assert_eq!(
            build.ensure(&rev, &handed(&["site", "cli", "docs"])),
            Err(SeamError::refused(
                &Source::new(Seam::Build, "fake"),
                Why::Unmade {
                    outputs: outputs(&["docs"])
                },
                None
            ))
        );
        assert_eq!(build.ensure(&rev, &handed(&["site", "cli"])), Ok(()));
        assert!(build
            .ensure(&Revision::new("other"), &handed(&["site"]))
            .is_err());
    }

    #[test]
    fn each_output_is_recorded_with_the_task_it_was_handed() {
        let build = FakeBuild::new();
        let rev = Revision::new("4f2a9c1");
        build.made(&rev, &OutputName::new("site"), report(Outcome::Pass));
        let site = task("site", Some("web:build"));
        build
            .ensure(&rev, &[site.clone(), task("docs", None)])
            .unwrap_err();
        build.report(&rev, &site).unwrap();
        let calls = build.calls();
        assert_eq!(
            calls[0].given["outputs"],
            json!([
                { "output": "site", "task": "web:build" },
                { "output": "docs", "task": null },
            ])
        );
        assert_eq!(
            calls[1].given["output"],
            json!({ "output": "site", "task": "web:build" })
        );
    }

    #[test]
    fn a_report_names_the_build_its_outcome_and_files() {
        let build = FakeBuild::new();
        let rev = Revision::new("4f2a9c1");
        build.made(&rev, &OutputName::new("site"), report(Outcome::Fail));
        assert_eq!(
            build.report(&rev, &task("site", None)),
            Ok(report(Outcome::Fail))
        );
        assert_eq!(
            build.report(&rev, &task("docs", None)),
            Err(SeamError::absent(
                &Source::new(Seam::Build, "fake"),
                "output docs at 4f2a9c1"
            ))
        );
    }

    fn left(build: &str, outcome: Outcome) -> Left {
        Left {
            build: BuildId::new(build),
            tasks: vec![format!("{build}:task")],
            outcome,
            files: vec![format!("/work/{build}/out")],
        }
    }

    #[test]
    fn a_checkout_scripted_with_two_builds() {
        let build = FakeBuild::new();
        let lefts = vec![left("b7e1", Outcome::Pass), left("c001", Outcome::Fail)];
        build.left_in("/work", lefts.clone());
        assert_eq!(build.left("/work"), Ok(lefts));
        let calls = build.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].op, BuildOp::Left);
        assert_eq!(calls[0].given, json!({ "at": "/work" }));
    }

    #[test]
    fn a_checkout_scripted_with_nothing() {
        let build = FakeBuild::new();
        build.left_in("/work", vec![left("b7e1", Outcome::Pass)]);
        assert_eq!(build.left("/elsewhere"), Ok(vec![]));
        assert_eq!(build.calls()[0].given, json!({ "at": "/elsewhere" }));
    }

    #[test]
    fn every_operation_can_be_faulted_and_is_recorded() {
        let build = FakeBuild::new();
        let rev = Revision::new("4f2a9c1");
        build.fault(
            BuildOp::Ensure,
            Fault::Unreadable("runner gone".into()),
            Times::Once,
        );
        build.fault(
            BuildOp::Report,
            Fault::Unreadable("runner gone".into()),
            Times::Once,
        );
        assert!(
            matches!(build.ensure(&rev, &[]), Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("runner gone"))
        );
        assert!(matches!(
            build.report(&rev, &task("site", None)),
            Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("runner gone")
        ));
        build.fault(
            BuildOp::Left,
            Fault::Unreadable("runner gone".into()),
            Times::Once,
        );
        assert!(matches!(
            build.left("/work"),
            Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("runner gone")
        ));
        assert_eq!(
            build.calls().iter().map(|c| c.op).collect::<Vec<_>>(),
            [BuildOp::Ensure, BuildOp::Report, BuildOp::Left]
        );
    }
}
