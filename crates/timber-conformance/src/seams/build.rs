//! The build's group: an output ensured and reported with its build
//! identity, the same on every host, what a checkout's run left
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks), and an output
//! restored from an entry another host made while the build's tool is out
//! of reach (a-publish-with-verdicts-asks-the-build-seam-for-nothing).
//! Each output is handed with the build task the rig makes it by, as the
//! core hands it from the policy's declarations
//! (`the-policy-seam-answers-the-repositorys-declarations`).

use timber_seams::{
    Build, BuildTask, CacheEntry, Outcome, OutputName, OutputTask, Revision, Seam, SeamError, Why,
};

use crate::seams::unreadable;
use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "build";

/// What a rig's build left of an output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    /// Made, by a build that passed.
    Pass,
    /// Made, by a build that failed.
    Fail,
    /// Not made.
    Unmade,
}

/// A build, made new for each scenario.
pub trait BuildRig: Rig {
    fn build(&self) -> &dyn Build;

    /// The same build as a second host asks it.
    fn second_host(&self) -> &dyn Build;

    /// A revision at which the build leaves each of `outputs` as its
    /// [`Made`] says.
    fn revision(&self, outputs: &[(OutputName, Made)]) -> Revision;

    /// The build task the rig's build makes `output` by, which the group
    /// hands with it.
    fn task(&self, output: &OutputName) -> Option<BuildTask>;

    /// The build's tool put out of reach, ensure answering unreadable,
    /// and the words it answers with.
    fn unreachable(&self) -> String;

    /// `output` made at `revision` on the second host, and its entry
    /// placed where the rig's host renders entries; the entry, of the
    /// build identity the second host reported.
    fn rendered(&self, revision: &Revision, output: &OutputName) -> CacheEntry;

    /// The checkout an ensure of `revision` ran in, as left is given it.
    fn ran_in(&self, revision: &Revision) -> String;

    /// A checkout in which nothing has run.
    fn fresh_checkout(&self) -> String;
}

pub fn scenarios() -> Vec<Scenario<dyn BuildRig>> {
    vec![
        Scenario {
            name: "outputs ensured and reported",
            plays: None,
            cites: &[74, 75],
            run: outputs_ensured_and_reported,
        },
        Scenario {
            name: "outputs the build could not make",
            plays: None,
            cites: &[74],
            run: outputs_the_build_could_not_make,
        },
        Scenario {
            name: "the same revision on a second host",
            plays: None,
            cites: &[76],
            run: the_same_revision_on_a_second_host,
        },
        Scenario {
            name: "a tool that cannot be reached",
            plays: None,
            cites: &[58, 59],
            run: a_tool_that_cannot_be_reached,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "what an ensure left",
            plays: None,
            cites: &[74, 75],
            run: what_an_ensure_left,
        },
        Scenario {
            name: "a checkout that ran nothing",
            plays: None,
            cites: &[74, 75],
            run: a_checkout_that_ran_nothing,
        },
        Scenario {
            name: "an output restored with no tool",
            plays: None,
            cites: &[74, 75],
            run: an_output_restored_with_no_tool,
        },
    ]
}

fn output(name: &str) -> OutputName {
    OutputName::new(name)
}

/// `output` with the task the rig makes it by.
fn handed(rig: &dyn BuildRig, output: &OutputName) -> OutputTask {
    OutputTask {
        output: output.clone(),
        task: rig.task(output),
    }
}

/// Each of `outputs` with the task the rig makes it by.
fn all_handed(rig: &dyn BuildRig, outputs: &[OutputName]) -> Vec<OutputTask> {
    outputs.iter().map(|o| handed(rig, o)).collect()
}

fn outputs_ensured_and_reported(rig: &dyn BuildRig) {
    let build = rig.build();
    let outputs = [output("site"), output("server"), output("checks")];
    let revision = rig.revision(&[
        (outputs[0].clone(), Made::Pass),
        (outputs[1].clone(), Made::Pass),
        (outputs[2].clone(), Made::Fail),
    ]);
    ok(
        build.ensure(&revision, &all_handed(rig, &outputs)),
        "ensure of three outputs made",
    );
    for (output, outcome) in outputs
        .iter()
        .zip([Outcome::Pass, Outcome::Pass, Outcome::Fail])
    {
        let report = ok(
            build.report(&revision, &handed(rig, output)),
            &format!("the report of {output}"),
        );
        assert!(
            !report.build.as_str().is_empty(),
            "the report of {output} names no build identity: {report:?}"
        );
        assert_eq!(
            report.outcome, outcome,
            "the report of {output} answered {report:?}"
        );
        assert!(
            outcome == Outcome::Fail || !report.files.is_empty(),
            "the report of {output} says nowhere its files are: {report:?}"
        );
    }
}

fn outputs_the_build_could_not_make(rig: &dyn BuildRig) {
    let outputs = [output("site"), output("server"), output("checks")];
    let revision = rig.revision(&[
        (outputs[0].clone(), Made::Pass),
        (outputs[1].clone(), Made::Unmade),
        (outputs[2].clone(), Made::Unmade),
    ]);
    match rig.build().ensure(&revision, &all_handed(rig, &outputs)) {
        Err(SeamError::Refused(r)) => match r.why {
            Why::Unmade {
                outputs: mut unmade,
            } => {
                unmade.sort();
                assert_eq!(
                    unmade,
                    [output("checks"), output("server")],
                    "ensure named other outputs unmade"
                );
            }
            why => panic!("ensure was refused for {why:?}, not the outputs unmade"),
        },
        other => panic!("ensure of two outputs unmade answered {other:?}"),
    }
}

fn the_same_revision_on_a_second_host(rig: &dyn BuildRig) {
    let site = output("site");
    let revision = rig.revision(&[(site.clone(), Made::Pass)]);
    let site = handed(rig, &site);
    let here = ok(rig.build().report(&revision, &site), "the report here");
    let there = ok(
        rig.second_host().report(&revision, &site),
        "the report on the second host",
    );
    assert_eq!(
        here.build, there.build,
        "one revision's output came from two build identities"
    );
}

fn a_tool_that_cannot_be_reached(rig: &dyn BuildRig) {
    let site = output("site");
    let revision = rig.revision(&[(site.clone(), Made::Pass)]);
    let site = handed(rig, &site);
    let words = rig.unreachable();
    let ensured = rig.build().ensure(&revision, std::slice::from_ref(&site));
    unreadable(ensured, Seam::Build, &words, "ensure");
}

fn what_an_ensure_left(rig: &dyn BuildRig) {
    let build = rig.build();
    let outputs = [output("site"), output("server")];
    let revision = rig.revision(&[
        (outputs[0].clone(), Made::Pass),
        (outputs[1].clone(), Made::Pass),
    ]);
    ok(
        build.ensure(&revision, &all_handed(rig, &outputs)),
        "ensure of two outputs made",
    );
    let left = ok(
        build.left(&rig.ran_in(&revision)),
        "what the ensure's checkout left",
    );
    for output in &outputs {
        let report = ok(
            build.report(&revision, &handed(rig, output)),
            &format!("the report of {output}"),
        );
        assert!(
            left.iter()
                .any(|l| l.build == report.build && l.outcome == Outcome::Pass),
            "left names no pass of {output}'s build identity {}: {left:?}",
            report.build
        );
    }
}

fn a_checkout_that_ran_nothing(rig: &dyn BuildRig) {
    let left = ok(
        rig.build().left(&rig.fresh_checkout()),
        "what a checkout that ran nothing left",
    );
    assert!(left.is_empty(), "a checkout that ran nothing left {left:?}");
}

fn an_output_restored_with_no_tool(rig: &dyn BuildRig) {
    let site = output("site");
    let revision = rig.revision(&[(site.clone(), Made::Pass)]);
    let entry = rig.rendered(&revision, &site);
    rig.unreachable();
    let report = ok(
        rig.build().restore(&revision, &handed(rig, &site), &entry),
        "the restore of site with no tool",
    );
    assert_eq!(
        (&report.build, report.outcome),
        (&entry.build, Outcome::Pass),
        "the restore of site answered {report:?}"
    );
    assert!(
        !report.files.is_empty(),
        "the restore of site says nowhere its files are: {report:?}"
    );
}
