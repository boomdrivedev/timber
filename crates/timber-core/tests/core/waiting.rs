//! The merges that wait for a component's next version, over the fakes and a
//! shared history: which of them a publish makes the version of, what it says
//! of the others, and that a merge that changed nothing of the component is
//! never the one that a file is missing from.

use timber_core::{overview, publish, Ask, OverviewAsk, Publish, Published};
use timber_seams::{
    Branch, Check, Component, ComponentName, LandedResults, Outcome, OutputName, Revision, Runs,
    SeamError, SeamResult,
};

use crate::world::{eco, made_by, two_components, verdicts_by, World, LANDING, POLICY};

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

/// One landing more that changes `paths` and names a signed result of the task
/// of each of `outputs`, whose files the store holds. It is the world's head.
fn built(world: &mut World, subject: &str, paths: &[&str], outputs: &[&str]) -> Revision {
    let revision = world.next_touching(subject, paths);
    world.head = revision.clone();
    for output in outputs {
        world.made(output, Outcome::Pass);
    }
    let lines = world.results_in(&world.fakes.store, outputs);
    let named = LandedResults::Named(lines);
    world.fakes.landing.results(&revision, named);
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

/// `component`'s answer.
fn answer(publish: &Publish, component: &str) -> SeamResult<Published> {
    let mut components = publish.components.iter();
    let found = components.find(|(name, _)| name.as_str() == component);
    found.expect("the component is answered").1.clone()
}

/// The version and the revision that `publish` made of `component`.
fn version(publish: &Publish, component: &str) -> (String, Revision) {
    match answer(publish, component) {
        Ok(Published::Version {
            version, revision, ..
        }) => (version.to_string(), revision),
        other => panic!("{component} was not published: {other:?}"),
    }
}

/// A feature merged while an earlier publish ran, and a page's run took the
/// place of the feature's own: the page's run makes the feature's version, at
/// the feature's commit, and a start again makes nothing twice.
#[test]
fn a_page_after_a_feature_makes_the_features_version_at_its_commit_once() {
    let mut world = signed();
    let feature = built(&mut world, "feat: lib grows again", &["crates/lib"], &LIB);
    let page = unbuilt(&world, "docs: a page", &["docs"]);

    let first = started_at(&world, &page);
    assert_eq!(version(&first, "lib"), ("0.2.0".into(), feature.clone()));
    assert_eq!(first.waiting, []);
    let tagged = world.shared.tag_at("lib-v0.2.0");
    assert_eq!(tagged.as_deref(), Some(feature.as_str()));

    let tags = world.shared.tags(None);
    let again = started_at(&world, &page);
    assert_eq!(again.components, []);
    assert_eq!(world.shared.tags(None), tags);
    assert_eq!(world.fakes.drive_store.publishes_recorded().len(), 1);
}

/// Two merges land in one push, and the earlier changed `lib`. Its landing
/// says that a later one names the results, which are of the whole push: the
/// push is one merge, and has its version or its fault at its last landing.
#[test]
fn two_merges_of_one_push_are_one_merge() {
    for is_built in [true, false] {
        let mut world = signed();
        let first = world.next("feat: lib grows again");
        let last = if is_built {
            built(&mut world, "docs: a page", &["docs"], &LIB)
        } else {
            unbuilt(&world, "docs: a page", &["docs"])
        };
        let later = Some(last.clone());
        let said = LandedResults::LaterEntry { later };
        world.fakes.landing.results(&first, said);
        let publish = started_at(&world, &last);
        if is_built {
            assert_eq!(version(&publish, "lib"), ("0.2.0".into(), last));
            assert_eq!(publish.waiting, []);
            continue;
        }
        let refused = answer(&publish, "lib").unwrap_err();
        assert!(matches!(refused, SeamError::Refused(_)), "{refused:?}");
        assert!(publish.waiting[0].by_this_merge, "{publish:?}");
        assert_eq!(publish.waiting[0].fault(), Some(&refused));
    }
}

/// The newest merge lacks its file and the one before it has it: the earlier
/// one's version is made, and the run still says what is missing. A page after
/// them has no fault, and says that the newest waits.
#[test]
fn an_earlier_merge_that_is_built_is_published_and_the_newest_is_still_a_fault() {
    let mut world = signed();
    let earlier = built(&mut world, "feat: lib grows again", &["crates/lib"], &LIB);
    let newest = unbuilt(&world, "fix: lib holds", &["crates/lib"]);
    let publish = started_at(&world, &newest);
    assert_eq!(version(&publish, "lib"), ("0.2.0".into(), earlier));
    let [waits] = publish.waiting.as_slice() else {
        panic!("{publish:?}")
    };
    assert!(waits.fault().is_some(), "{waits:?}");
    assert_eq!(waits.merges, std::slice::from_ref(&newest));
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].revision, Some(newest.clone()));

    let page = unbuilt(&world, "docs: a page", &["docs"]);
    let publish = started_at(&world, &page);
    let last = Some("lib-v0.2.0".to_string());
    let lib = answer(&publish, "lib");
    assert!(
        matches!(&lib, Ok(Published::Waiting { last: of, .. }) if *of == last),
        "{lib:?}"
    );
    assert_eq!(publish.waiting[0].merges, [newest]);
    assert_eq!(publish.waiting[0].fault(), None);
}

/// A file is no fault where the branch's policy names no check that builds it,
/// or where that check runs after the merge and has not ended; it is one where
/// the check had to pass before the merge, or has ended.
#[test]
fn a_missing_file_is_a_fault_only_where_a_check_should_have_built_it() {
    let checks = LIB.map(|output| Check::new(format!("{output}:make")));
    for (runs, ended, why) in [
        (Runs::Never, false, Some("no_check")),
        (Runs::After, false, Some("not_ended")),
        (Runs::After, true, None),
        (Runs::Before, false, None),
    ] {
        let world = signed();
        for check in &checks {
            world.fakes.landing.runs_check(check, runs);
        }
        if ended {
            let docs = checks[1].as_str();
            world.checked(&world.head, docs, Outcome::Fail, LANDING);
        }
        let publish = started_at(&world, &world.head);
        let lib = of(&publish, "lib");
        let Some(why) = why else {
            assert_eq!(lib["error"]["kind"], "refused", "{runs:?}: {lib}");
            assert!(publish.waiting[0].fault().is_some(), "{runs:?}");
            continue;
        };
        assert_eq!(lib["value"]["published"], "waiting", "{runs:?}: {lib}");
        assert_eq!(lib["waiting"]["by_this_merge"], true, "{lib}");
        let not_built = lib["waiting"]["not_built"].as_array().unwrap();
        assert_eq!(not_built.len(), 2, "{lib}");
        assert_eq!(not_built[0]["why"], why, "{lib}");
        assert_eq!(not_built[0]["check"], "lib-pack:make", "{lib}");
        assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
    }
}

/// One output's check is named by no policy and the other's had to pass: the
/// second is the fault.
#[test]
fn a_file_that_no_check_builds_hides_no_other_that_one_should_have() {
    let world = signed();
    let check = Check::new("lib-pack:make");
    world.fakes.landing.runs_check(&check, Runs::Never);
    let publish = started_at(&world, &world.head);
    assert!(answer(&publish, "lib").is_err(), "{publish:?}");
}

/// Of two components, one changed: it is published, and the other waits.
#[test]
fn a_component_that_changed_is_published_beside_one_that_waits() {
    let mut world = signed();
    let waits = world.head.clone();
    let site = built(&mut world, "feat: the site grows", &["site"], &["site"]);
    let publish = started_at(&world, &site);
    assert_eq!(version(&publish, "web"), ("0.2.0".into(), site));
    let lib = answer(&publish, "lib");
    assert!(matches!(lib, Ok(Published::Waiting { .. })), "{lib:?}");
    let [waiting] = publish.waiting.as_slice() else {
        panic!("{publish:?}")
    };
    assert_eq!(waiting.component.as_str(), "lib");
    assert_eq!(waiting.merges, [waits]);
}

/// Plain commits say nothing of where their push began, so those since the
/// newest version are one push, and its missing file is its own.
#[test]
fn commits_with_no_landing_mark_since_the_newest_version_are_one_push() {
    let world = signed();
    world
        .fakes
        .landing
        .results(&world.head, LandedResults::Before);
    let page = world.next_touching("docs: a page", &["docs"]);
    let publish = started_at(&world, &page);
    assert!(answer(&publish, "lib").is_err(), "{publish:?}");
    assert!(publish.waiting[0].by_this_merge, "{publish:?}");
}

// Requirement: A component with no version takes its first at any merge that
// declares it

/// The one output of `late`, made by the task `late-pack:make`.
const LATE: [&str; 1] = ["late-pack"];

/// [`signed`]'s world with a third component, `late`, that has no version: its
/// files merged before any policy declared it, and the policy of each merge
/// after them does. The revision that merged its files.
fn declared_late() -> (World, Revision) {
    let world = signed();
    let mut declared = two_components();
    let late = ComponentName::new("late");
    let [pack] = LATE.map(OutputName::new);
    declared.components.push(Component {
        name: late.clone(),
        outputs: vec![pack.clone()],
        paths: vec!["crates/late/**".into()],
        prefix: "late-v".into(),
    });
    let eco = [(pack, eco("eco-a"))];
    declared.projections.insert(late, eco.into());
    declared.tasks.extend(made_by(&LATE));

    let policy = &world.fakes.policy;
    policy.declares(declared);
    let checks = [LATE[0], LIB[0], LIB[1], "site"].map(|o| Check::new(format!("{o}:make")));
    policy.signers(&[verdicts_by(LANDING, checks.to_vec())]);
    let files = unbuilt(&world, "feat: a late part", &["crates/late"]);
    for before in [&world.head, &files] {
        policy.declares_at_revision(before, two_components());
    }
    (world, files)
}

/// The tags of `late`.
fn late_tags(world: &World) -> Vec<String> {
    let mut tags = world.shared.tags(None);
    tags.retain(|tag| tag.starts_with("late-v"));
    tags
}

/// The merge that follows the declaration touches no file of `late` and has
/// its file built: the first version is of that merge. A merge after it that
/// touches nothing of `late` makes none, though it has the file too.
#[test]
fn a_component_declared_after_its_files_takes_its_first_version_and_no_second() {
    let (mut world, _) = declared_late();
    let page = built(&mut world, "docs: a page", &["docs"], &LATE);
    let publish = started_at(&world, &page);
    assert_eq!(version(&publish, "late").1, page);
    assert!(publish
        .waiting
        .iter()
        .all(|w| w.component.as_str() != "late"));
    let tags = late_tags(&world);
    assert_eq!(tags.len(), 1, "{tags:?}");

    let second = built(&mut world, "docs: a page more", &["docs"], &LATE);
    let publish = started_at(&world, &second);
    let answered = publish
        .components
        .iter()
        .find(|(name, _)| name.as_str() == "late");
    assert!(
        matches!(answered, None | Some((_, Ok(Published::Unchanged { .. })))),
        "{answered:?}"
    );
    assert_eq!(late_tags(&world), tags);
}

/// Its file is not built: no version, and the answer says that the first one
/// waits. The first merge whose policy declares it is the one that changed it,
/// whatever builds the file: the missing file is its fault where a check should
/// have built it, and the fault of no merge after it.
#[test]
fn a_component_declared_after_its_files_waits_for_a_file_that_is_not_built() {
    for (runs, is_fault) in [(Runs::Before, true), (Runs::Never, false)] {
        let (world, files) = declared_late();
        let check = Check::new("late-pack:make");
        world.fakes.landing.runs_check(&check, runs);
        let page = unbuilt(&world, "docs: a page", &["docs"]);
        let first = of(&started_at(&world, &page), "late");
        assert_eq!(first["error"]["kind"] == "refused", is_fault, "{first}");
        assert_eq!(first["answer"] == "ok", !is_fault, "{first}");
        assert_eq!(first["waiting"]["by_this_merge"], true, "{first}");
        assert_eq!(first["waiting"]["first"], true, "{first}");

        let next = unbuilt(&world, "docs: a page more", &["docs"]);
        let publish = started_at(&world, &next);
        let late = of(&publish, "late");
        assert_eq!(late["value"]["published"], "waiting", "{late}");
        assert_eq!(late["waiting"]["by_this_merge"], false, "{late}");
        assert_eq!(late["waiting"]["first"], true, "{late}");
        assert_eq!(late["waiting"]["merges"], serde_json::json!([files]));
        assert_eq!(late_tags(&world), Vec::<String>::new());
    }
}

/// Of the merges whose policy declares it, the newest that has its file is the
/// first version's, and never the older one that merged its files, though that
/// one has them built too.
#[test]
fn a_first_version_is_of_the_newest_merge_that_declares_it_and_is_built() {
    let (mut world, files) = declared_late();
    world.head = files.clone();
    world.made(LATE[0], Outcome::Pass);
    let lines = world.results_in(&world.fakes.store, &LATE);
    let named = LandedResults::Named(lines);
    world.fakes.landing.results(&files, named);
    let page = unbuilt(&world, "docs: a page", &["docs"]);
    let publish = started_at(&world, &page);
    assert!(answer(&publish, "late").is_err(), "{publish:?}");
    assert_eq!(late_tags(&world), Vec::<String>::new());

    built(&mut world, "docs: a page more", &["docs"], &LATE);
    let newest = built(&mut world, "docs: a page again", &["docs"], &LATE);
    let last = unbuilt(&world, "docs: the last page", &["docs"]);
    let publish = started_at(&world, &last);
    assert_eq!(version(&publish, "late").1, newest);
}

/// A component that has a version takes no other but for a change of its paths:
/// where the policy that judged the change declares it no longer, a page after
/// it makes none, and names the change.
#[test]
fn a_change_that_no_policy_declares_waits_where_the_component_has_a_version() {
    let world = World::new();
    let mut web_alone = two_components();
    web_alone.components.remove(0);
    let policy = &world.fakes.policy;
    policy.declares_at_revision(&world.head, web_alone);
    let page = world.next_touching("docs: a page", &["docs"]);
    let publish = started_at(&world, &page);
    let lib = answer(&publish, "lib");
    assert!(matches!(lib, Ok(Published::Waiting { .. })), "{lib:?}");
    assert_eq!(publish.waiting[0].merges, std::slice::from_ref(&world.head));
    assert!(!publish.waiting[0].first);
}

// Requirement: Status names the merges that wait for a version

#[test]
fn status_names_the_merges_that_wait_under_their_component() {
    let mut world = signed();
    let first = world.head.clone();
    let second = unbuilt(&world, "fix: lib holds", &["crates/lib"]);
    unbuilt(&world, "docs: a page", &["docs"]);
    let waiting = |world: &World| {
        let ask = OverviewAsk {
            branch: Branch::new("main"),
            component: None,
            revision: None,
            at: timber_fakes::NOW,
        };
        let answer = overview(&world.fakes.seams(), &world.history(), &ask);
        serde_json::to_value(answer).unwrap()["waiting"].clone()
    };
    assert_eq!(
        waiting(&world),
        serde_json::json!([{
            "component": "lib",
            "merges": { "answer": "ok", "value": [second, first] },
        }])
    );

    let feature = built(&mut world, "feat: lib grows again", &["crates/lib"], &LIB);
    started_at(&world, &feature);
    assert_eq!(waiting(&world), serde_json::Value::Null);
}
