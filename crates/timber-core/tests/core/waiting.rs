//! The merges that wait for a component's next version, over the fakes and a
//! shared history: which of them a publish makes the version of, what it says
//! of the others, and that a merge that changed nothing of the component is
//! never the one that a file is missing from.

use timber_core::{publish, Ask, Publish};
use timber_seams::{Check, LandedResults, Revision};

use crate::world::{verdicts_by, World, LANDING, POLICY};

/// The two outputs of `lib`, each made by the task `<output>:make`.
const LIB: [&str; 2] = ["lib-pack", "lib-docs"];

/// `lib` and `web`, each at its version `0.1.0`, whose policy lists the
/// signer of a merge queue's results, so a publish builds nothing itself. The
/// head changes `lib` and its landing names no result.
fn signed() -> World {
    let world = World::with_policy(POLICY);
    let checks = ["lib-pack", "lib-docs", "site"].map(|o| Check::new(format!("{o}:make")));
    let signer = verdicts_by(LANDING, checks.to_vec());
    world.fakes.policy.signers(&[signer]);
    none_named(&world, &world.head);
    world
}

/// The landing of `revision` says that it has no signed result.
fn none_named(world: &World, revision: &Revision) {
    let none = LandedResults::Named(Vec::new());
    world.fakes.landing.results(revision, none);
}

/// One landing more that changes `paths` and has no signed result.
fn unbuilt(world: &World, subject: &str, paths: &[&str]) -> Revision {
    let revision = world.next_touching(subject, paths);
    none_named(world, &revision);
    revision
}

/// What a publish that the merge of `revision` started answers.
fn started_at(world: &World, revision: &Revision) -> Publish {
    let ask = Ask {
        revision: revision.clone(),
        ..world.ask()
    };
    publish(&world.fakes.seams(), &world.history(), &ask).expect("the publish answered")
}

/// The JSON of `component`'s answer.
fn of(publish: &Publish, component: &str) -> serde_json::Value {
    let json = serde_json::to_value(publish).unwrap();
    let components = json["components"].as_array().unwrap();
    let found = components.iter().find(|c| c["component"] == component);
    found
        .unwrap_or_else(|| panic!("no {component}: {json}"))
        .clone()
}

// Requirement: A publish makes the version of the newest merge that is built

/// Three merges changed `lib` and each one's publish failed, since its files
/// were never built. A page of documents merges after them: its publish makes
/// no version of `lib`, is no failure, and names the three that wait.
#[test]
fn a_merge_that_changed_nothing_of_a_component_names_the_merges_that_wait() {
    let world = signed();
    let second = unbuilt(&world, "fix: lib holds", &["crates/lib"]);
    let third = unbuilt(&world, "feat: lib grows again", &["crates/lib"]);
    for failed in [&world.head, &second, &third] {
        let lib = of(&started_at(&world, failed), "lib");
        assert_eq!(lib["error"]["kind"], "refused", "{lib}");
    }
    let page = unbuilt(&world, "docs: a page", &["docs"]);
    let tags = world.repo.tags(None);

    let lib = of(&started_at(&world, &page), "lib");
    assert_eq!(lib["answer"], "ok", "{lib}");
    assert_eq!(lib["value"]["published"], "waiting", "{lib}");
    assert_eq!(lib["waiting"]["by_this_merge"], false, "{lib}");
    let waits = [&third, &second, &world.head];
    assert_eq!(lib["waiting"]["merges"], serde_json::json!(waits), "{lib}");
    assert_eq!(world.repo.tags(None), tags, "a name was claimed");
}
