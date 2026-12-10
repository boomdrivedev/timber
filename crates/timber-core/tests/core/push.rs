//! The step after a landing that writes the cache entries of the build
//! identities its passing verdicts name, over the fakes: only those the
//! checkout's own run left
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks). The push's
//! main paths, after and before a landing, are the conformance suite's
//! cache scenarios.

use crate::world::{eco, World, LANDING};
use timber_core::{push, PushAsk};
use timber_fakes::ProjectionOp;
use timber_seams::{BuildId, Left, Outcome, Seam, SeamError};

/// The checkout a check job's run is pushed from.
const CHECKOUT: &str = "/runner/work/repo";

/// One build identity a run left: its one task, its outcome, and a file.
fn left(b: &str, task: &str, outcome: Outcome) -> Left {
    Left {
        build: BuildId::new(b),
        tasks: vec![task.into()],
        outcome,
        files: vec![format!("{CHECKOUT}/{task}/dist/out")],
    }
}

#[test]
fn a_build_the_checkouts_run_did_not_leave_is_absent_naming_the_checkout() {
    let world = World::new();
    for b in ["b7e1", "d5f6"] {
        world.verdict("test", &BuildId::new(b), Outcome::Pass, LANDING);
    }
    world
        .fakes
        .build
        .left_in(CHECKOUT, vec![left("b7e1", "test", Outcome::Pass)]);
    let answer = push(
        &world.fakes.seams(),
        &PushAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            at: CHECKOUT.into(),
        },
    )
    .unwrap_or_else(|not| panic!("the push answered {not:?}"));
    let (b, written) = &answer.entries[0];
    assert_eq!(*b, BuildId::new("b7e1"));
    assert!(written.is_ok(), "{written:?}");
    match &answer.entries[1] {
        (b, Err(SeamError::Absent(a))) => {
            assert_eq!(*b, BuildId::new("d5f6"));
            assert_eq!(a.source.seam, Seam::Build);
            assert!(
                a.what.contains("d5f6") && a.what.contains(CHECKOUT),
                "{}",
                a.what
            );
        }
        other => panic!("the build not left answered {other:?}"),
    }
    let packed: Vec<String> = world.fakes.projections[&eco("eco-a")]
        .calls()
        .into_iter()
        .filter(|c| c.op == ProjectionOp::Pack)
        .map(|c| c.given["build"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(packed, ["b7e1"], "d5f6 was packed");
}
