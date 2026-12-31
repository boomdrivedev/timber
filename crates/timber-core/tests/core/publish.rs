//! One landed revision turned into a version of each component it
//! publishes, over the fakes and a shared history. The command's main
//! path and the rules every profile keeps are the conformance suite's
//! publish, version and naming scenarios; these tests hold what the
//! scenarios leave: what the core hands the build and each pack, the
//! refusals that keep an incomplete or unsigned version from being
//! offered, a name another index holds, a repeat that finishes a stopped
//! publish or a store with no record of it and signs nothing twice,
//! and the answer and records other programs read.

use crate::computer::{self, Computer};
use crate::world;

use crate::world::{eco, output, published_before_notes, version_of, World, HOST};
use serde_json::Value;
use timber_core::{
    answer_json, publish, Ask, Attached, Declares, Publish, Published, BOUND, NOTES,
};
use timber_fakes::{
    BuildOp, DriveStoreOp, FakeDriveStore, FakeProjection, Fault, LandingOp, PolicyOp, Recording,
    SignerOp, StoreOp, Times, NOW,
};
use timber_seams::DriveStore as _;
use timber_seams::{
    version_name, AgentRules, Approvers, ChannelId, ChannelName, Check, DeclaredInstallation,
    InstallationName, PolicyChannel, PolicyClaim, PolicyInstallation, PromotionPolicy,
    ReleaseBinding, StartedBy, Team,
};
use timber_seams::{
    Act, AppliedBy, Artifact, AskedOf, Audience, BuildId, Claim, ClaimKind, ComponentName,
    Contents, Digest, Envelope, Fetched, Held, IndexMeta, LandedResult, LandedResults, Layout,
    Link, Manifest, Miss, Name, NamedSigner, Output, PackAt, Packed, Pin, Pinned, Projection,
    Range, Record, Rendered, Request, Required, RequiredClaim, Requirement, Response, Revision,
    Seam, SeamError, SeamResult, SignedAs, SignerId, Source, Store, Upstream, Version, Why,
};
use timber_verify::profiles::signer::host_key::RESULT_NAMESPACE;

fn refused(answer: SeamResult<Published>) -> timber_seams::Refusal {
    match answer {
        Err(SeamError::Refused(r)) => r,
        other => panic!("not refused: {other:?}"),
    }
}

fn store_ops(world: &World) -> Vec<StoreOp> {
    world
        .fakes
        .store
        .calls()
        .into_iter()
        .map(|c| c.op)
        .collect()
}

fn puts(world: &World) -> Vec<StoreOp> {
    store_ops(world)
        .into_iter()
        .filter(|op| {
            matches!(
                op,
                StoreOp::PutBytes
                    | StoreOp::PutArtifact
                    | StoreOp::PutCopy
                    | StoreOp::Attach
                    | StoreOp::Name
            )
        })
        .collect()
}

fn indexes(world: &World) -> Vec<timber_seams::IndexMeta> {
    world
        .fakes
        .store
        .contents()
        .held
        .into_values()
        .filter_map(|h| match h {
            Held::Manifest(Manifest::Index(meta)) => Some(meta),
            _ => None,
        })
        .collect()
}

fn nothing_offered(world: &World) {
    assert_eq!(puts(world), [], "the store was offered something");
    assert!(world.fakes.store.contents().held.is_empty());
    assert!(world.fakes.store.contents().names.is_empty());
}

// Requirement: The build's contract

#[test]
fn each_output_is_handed_with_its_task() {
    let mut declared = world::two_components();
    declared.tasks = std::collections::BTreeMap::from([
        (output("lib-pack"), timber_seams::BuildTask::new("lib:pack")),
        (output("lib-docs"), timber_seams::BuildTask::new("lib:docs")),
    ]);
    let world = World::with_declared(world::POLICY, declared);
    world.publish_one(&world.ask_for("lib")).unwrap();

    let calls = world.fakes.build.calls();
    assert_eq!(
        calls.iter().map(|c| c.op).collect::<Vec<_>>(),
        [BuildOp::Ensure, BuildOp::Report, BuildOp::Report]
    );
    assert_eq!(
        calls[0].given["outputs"],
        serde_json::json!([
            { "output": "lib-pack", "task": "lib:pack" },
            { "output": "lib-docs", "task": "lib:docs" },
        ])
    );
    assert_eq!(
        calls[1].given["output"],
        serde_json::json!({ "output": "lib-pack", "task": "lib:pack" })
    );
    assert_eq!(
        calls[2].given["output"],
        serde_json::json!({ "output": "lib-docs", "task": "lib:docs" })
    );
}

// Requirement: A publish with verdicts asks the build to make nothing

/// `lib`'s two outputs, whose tasks are `<output>:make`.
const LIB: [&str; 2] = ["lib-pack", "lib-docs"];

/// The cache entry of `build` held in the store, as a check job's push
/// leaves it, and named by each pass of the build.
fn held_entry(world: &World, build: &BuildId) {
    let digest = world
        .fakes
        .store
        .put_bytes(format!("the archive of {build}").as_bytes())
        .unwrap()
        .digest;
    world
        .fakes
        .store
        .name(&timber_core::cache_name(build), &digest, None)
        .unwrap();
    world.fakes.landing.pushed(build, &digest);
}

/// The build identity the provenance claim on `artifact` names.
fn provenance_build(world: &World, artifact: &timber_core::PublishedArtifact) -> Option<BuildId> {
    world
        .fakes
        .store
        .claims_of(&artifact.digest)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .find(|claim| claim.kind == ClaimKind::Provenance)
        .and_then(|claim| claim.build)
}

/// What the store was offered since its `since`th call: none, where a
/// test's own pushes of cache entries come before.
fn none_offered_since(world: &World, since: usize) {
    let offered: Vec<StoreOp> = world.fakes.store.calls()[since..]
        .iter()
        .map(|c| c.op)
        .filter(|op| {
            matches!(
                op,
                StoreOp::PutBytes
                    | StoreOp::PutArtifact
                    | StoreOp::PutCopy
                    | StoreOp::Attach
                    | StoreOp::Name
            )
        })
        .collect();
    assert_eq!(offered, [], "the store was offered something");
    assert!(world
        .repo
        .tags(None)
        .iter()
        .all(|t| !t.starts_with("lib-v0.2")));
}

/// The cache names resolved since the store's `since`th call.
fn cache_names_resolved(world: &World, since: usize) -> Vec<String> {
    world::resolved_since(&world.fakes.store, since)
        .into_iter()
        .filter(|name| name.starts_with("cache/"))
        .collect()
}

#[test]
fn a_publish_with_verdicts_restores_each_output_and_asks_no_ensure_or_report() {
    let world = World::new();
    world.tasks_passed(&LIB);
    world.pushed(&LIB);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();

    let calls = world.fakes.build.calls();
    assert_eq!(
        calls.iter().map(|c| c.op).collect::<Vec<_>>(),
        [BuildOp::Restore; 4]
    );
    for (call, o) in calls.iter().zip([LIB, LIB].concat()) {
        assert_eq!(
            call.given,
            serde_json::json!({
                "revision": world.head.as_str(),
                "output": { "output": o, "task": format!("{o}:make") },
                "build": world::build_of(o, &world.head).as_str(),
                "digest": Digest::of(
                    format!("the archive of {}", world::build_of(o, &world.head)).as_bytes(),
                ),
            })
        );
    }
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    for (artifact, o) in artifacts.iter().zip(LIB) {
        let build = world::build_of(o, &world.head);
        assert_eq!(artifact.build, build);
        assert_eq!(provenance_build(&world, artifact), Some(build));
    }
}

/// The fake build, keeping at each restore the output and the build
/// identities the world's projections had rendered by then.
struct Restoring {
    inner: timber_fakes::FakeBuild,
    projections: Vec<FakeProjection>,
    seen: std::rc::Rc<std::cell::RefCell<Vec<(String, Vec<BuildId>)>>>,
}

impl timber_seams::Build for Restoring {
    fn ensure(
        &self,
        revision: &timber_seams::Revision,
        outputs: &[timber_seams::OutputTask],
    ) -> SeamResult<()> {
        self.inner.ensure(revision, outputs)
    }

    fn report(
        &self,
        revision: &timber_seams::Revision,
        output: &timber_seams::OutputTask,
    ) -> SeamResult<timber_seams::Report> {
        self.inner.report(revision, output)
    }

    fn left(&self, at: &str) -> SeamResult<Vec<timber_seams::Left>> {
        self.inner.left(at)
    }

    fn restore(
        &self,
        revision: &timber_seams::Revision,
        output: &timber_seams::OutputTask,
        entry: &timber_seams::CacheEntry,
    ) -> SeamResult<timber_seams::Report> {
        let rendered = self
            .projections
            .iter()
            .flat_map(|p| p.calls())
            .filter(|c| c.op == timber_fakes::ProjectionOp::Render)
            .flat_map(|c| {
                c.given["contents"]["cache_entries"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
            })
            .map(|entry| BuildId::new(entry["build"].as_str().unwrap()))
            .collect();
        self.seen
            .borrow_mut()
            .push((output.output.as_str().to_string(), rendered));
        self.inner.restore(revision, output, entry)
    }
}

#[test]
fn the_entry_of_each_outputs_build_is_rendered_before_its_restore() {
    let world = World::new();
    world.tasks_passed(&LIB);
    world.pushed(&LIB);
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut seams = world.fakes.seams();
    seams.build = Box::new(Restoring {
        inner: world.fakes.build.clone(),
        projections: world.fakes.projections.values().cloned().collect(),
        seen: seen.clone(),
    });
    publish(&seams, &world.history(), &world.ask_for("lib"))
        .unwrap()
        .components
        .remove(0)
        .1
        .unwrap();
    let seen = seen.borrow();
    assert_eq!(seen.len(), 4, "{seen:?}");
    for ((output, rendered), o) in seen.iter().zip([LIB, LIB].concat()) {
        assert_eq!(output, o);
        assert!(
            rendered.contains(&world::build_of(o, &world.head)),
            "{o} was restored before its entry was rendered: {rendered:?}"
        );
    }
}

#[test]
fn only_the_entries_of_the_outputs_builds_are_resolved() {
    let world = World::new();
    let (linted, failed) = (BuildId::new("1a2b"), BuildId::new("3c4d"));
    world.verdict("test", &failed, timber_seams::Outcome::Fail, world::LANDING);
    world.tasks_passed(&LIB);
    world.verdict("lint", &linted, timber_seams::Outcome::Pass, world::LANDING);
    world.pushed(&LIB);
    held_entry(&world, &linted);
    held_entry(&world, &failed);
    let since = world.fakes.store.calls().len();
    world.publish_one(&world.ask_for("lib")).unwrap();
    let names = LIB.map(|o| {
        let build = world::build_of(o, &world.head);
        let file = Digest::of(format!("the archive of {build}").as_bytes());
        [
            timber_core::cache_name_at(&build, &file),
            timber_core::cache_name(&build),
        ]
    });
    let names: Vec<String> = names.concat().iter().map(ToString::to_string).collect();
    assert_eq!(cache_names_resolved(&world, since), names);
}

#[test]
fn an_output_whose_task_no_verdict_is_of_is_refused_naming_its_task_and_the_checks() {
    let world = World::new();
    for o in LIB {
        let build = world::build_of(o, &world.head);
        world.verdict("test", &build, timber_seams::Outcome::Pass, world::LANDING);
        world.verdict("lint", &build, timber_seams::Outcome::Pass, world::LANDING);
    }
    world.pushed(&LIB);
    let since = world.fakes.store.calls().len();
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::Unchecked {
            output: output("lib-pack"),
            task: Some(timber_seams::BuildTask::new("lib-pack:make")),
            checks: vec![Check::new("test"), Check::new("lint")],
        }
    );
    assert_eq!(world.fakes.build.calls(), []);
    none_offered_since(&world, since);
    assert!(world
        .repo
        .tags(None)
        .iter()
        .all(|t| !t.starts_with("lib-v0.2")));
}

#[test]
fn an_output_with_no_task_is_refused_where_the_landing_carries_verdicts() {
    let world = declaring(|d| {
        d.tasks.remove(&output("lib-pack"));
    });
    world.tasks_passed(&LIB);
    world.pushed(&LIB);
    let since = world.fakes.store.calls().len();
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::Unchecked {
            output: output("lib-pack"),
            task: None,
            checks: vec![Check::new("lib-pack:make"), Check::new("lib-docs:make")],
        }
    );
    assert_eq!(world.fakes.build.calls(), []);
    none_offered_since(&world, since);
}

#[test]
fn only_a_failing_verdict_of_an_outputs_task_refuses_it() {
    let world = World::new();
    let docs = world::build_of("lib-docs", &world.head);
    world.verdict(
        "lib-docs:make",
        &docs,
        timber_seams::Outcome::Fail,
        world::LANDING,
    );
    world.tasks_passed(&LIB);
    world.pushed(&LIB);
    world.publish_one(&world.ask_for("lib")).unwrap();

    let world = World::new();
    let pack = world::build_of("lib-pack", &world.head);
    world.verdict(
        "lib-pack:make",
        &pack,
        timber_seams::Outcome::Fail,
        world::LANDING,
    );
    world.tasks_passed(&["lib-docs"]);
    world.pushed(&LIB);
    let since = world.fakes.store.calls().len();
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::NotPassed {
            output: output("lib-pack"),
            build: pack,
            outcome: timber_seams::Outcome::Fail,
        }
    );
    assert_eq!(r.source.seam, Seam::Landing);
    assert_eq!(world.fakes.build.calls(), []);
    none_offered_since(&world, since);
}

#[test]
fn two_passing_verdicts_of_one_task_take_the_first() {
    let world = World::new();
    let first = BuildId::new("f1f2");
    world.verdict(
        "lib-pack:make",
        &first,
        timber_seams::Outcome::Pass,
        world::MAKER,
    );
    world.tasks_passed(&LIB);
    world.pushed(&LIB);
    held_entry(&world, &first);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let restored: Vec<String> = world
        .fakes
        .build
        .calls()
        .iter()
        .map(|c| c.given["build"].as_str().unwrap().to_string())
        .collect();
    let taken = [first.clone(), world::build_of("lib-docs", &world.head)];
    let taken = taken.map(|build| build.to_string());
    assert_eq!(restored, [taken.clone(), taken].concat());
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    assert_eq!(artifacts[0].build, first);
    assert_eq!(provenance_build(&world, &artifacts[0]), Some(first));
}

#[test]
fn a_restore_that_answers_absent_is_the_publishs_answer_and_claims_nothing() {
    let mut world = World::new();
    world.fakes.build = timber_fakes::FakeBuild::new();
    world.fakes.build.made(
        &world.head,
        &output("lib-pack"),
        timber_seams::Report {
            build: world::build_of("lib-pack", &world.head),
            outcome: timber_seams::Outcome::Pass,
            files: vec!["dist/lib-pack.tar".into()],
        },
    );
    world.tasks_passed(&LIB);
    world.pushed(&LIB);
    let since = world.fakes.store.calls().len();
    match world.publish_one(&world.ask_for("lib")) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.what, format!("output lib-docs at {}", world.head));
        }
        other => panic!("answered {other:?}"),
    }
    none_offered_since(&world, since);
}

// Requirement: A release takes each result that its landing names by its hash

/// The questions asked of the world's landing about what it recorded for a
/// revision.
fn asked_of_the_landing(world: &World) -> Vec<LandingOp> {
    world
        .fakes
        .landing
        .calls()
        .into_iter()
        .map(|c| c.op)
        .filter(|op| matches!(op, LandingOp::VerdictsOf | LandingOp::ResultsOf))
        .collect()
}

/// The digest that each cache entry was rendered at by a projection.
fn rendered(world: &World) -> std::collections::BTreeSet<(String, String)> {
    let renders = world.fakes.projections.values().flat_map(|p| p.calls());
    renders
        .filter(|c| c.op == timber_fakes::ProjectionOp::Render)
        .flat_map(|c| {
            let entries = c.given["contents"]["cache_entries"].as_array().cloned();
            entries.unwrap_or_default()
        })
        .map(|e| {
            let of = |key: &str| e[key].as_str().unwrap().to_string();
            (of("build"), of("digest"))
        })
        .collect()
}

/// The names of signed results resolved since the store's `since`th call.
fn results_resolved(world: &World, since: usize) -> Vec<String> {
    let mut names = cache_names_resolved(world, since);
    names.retain(|name| name.starts_with("cache/runs/"));
    names
}

#[test]
fn a_version_is_made_from_the_results_its_landing_names() {
    let world = World::new();
    let lines = world.results_in(&world.fakes.store, &LIB);
    world.names(&lines);
    let mut files = std::collections::BTreeSet::new();
    for o in LIB {
        let build = world::build_of(o, &world.head);
        // Another run's bytes are under the build's own name.
        world::file_in(&world.fakes.store, &build, "another run's bytes");
        let other = Digest::of(b"another run's bytes");
        let name = timber_core::cache_name(&build);
        world.fakes.store.name(&name, &other, None).unwrap();
        let file = Digest::of(format!("the archive of {build}").as_bytes());
        files.insert((build.to_string(), file.to_string()));
    }
    let since = world.fakes.store.calls().len();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();

    let ops: Vec<BuildOp> = world.fakes.build.calls().iter().map(|c| c.op).collect();
    assert_eq!(ops, [BuildOp::Restore; 4]);
    assert_eq!(rendered(&world), files);
    assert_eq!(asked_of_the_landing(&world), [LandingOp::ResultsOf]);
    let hashes: Vec<String> = lines
        .iter()
        .map(|line| timber_seams::result_name(&line.digest).to_string())
        .collect();
    assert_eq!(results_resolved(&world, since), hashes);
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    for (artifact, o) in artifacts.iter().zip(LIB) {
        assert_eq!(artifact.build, world::build_of(o, &world.head));
    }
}

#[test]
fn a_result_of_another_combination_is_taken() {
    let mut world = World::new();
    let lines = world.results_in(&world.fakes.store, &LIB);
    world.names(&lines);
    world.publish_one(&world.ask_for("lib")).unwrap();

    // The next landing's checks were not run again.
    let earlier = world.head.clone();
    world.head = world.next("feat: lib grows again");
    for o in LIB {
        let report = timber_seams::Report {
            build: world::build_of(o, &earlier),
            outcome: timber_seams::Outcome::Pass,
            files: vec![format!("dist/{o}.tar")],
        };
        world.fakes.build.made(&world.head, &output(o), report);
    }
    world.names(&lines);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    for (artifact, o) in artifacts.iter().zip(LIB) {
        assert_eq!(artifact.build, world::build_of(o, &earlier));
    }
}

#[test]
fn a_check_no_line_names_has_no_verdict() {
    let world = World::new();
    let store = &world.fakes.store;
    let ran = LIB.map(|o| {
        let build = world::build_of(o, &world.head);
        let file = world::file_in(store, &build, &format!("the archive of {build}"));
        world::passed(&format!("{o}:make"), &build, &[file])
    });
    let run = world::result_in(store, &world::signed_run(&ran, world::LANDING));
    world.names(&[world::line("lib-pack:make", &run)]);
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(r.why, unchecked("lib-docs", &["lib-pack:make"]));
}

/// Why `lib`'s output `o` is refused where only `checks` have a verdict.
fn unchecked(o: &str, checks: &[&str]) -> Why {
    Why::Unchecked {
        output: output(o),
        task: Some(timber_seams::BuildTask::new(format!("{o}:make"))),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
    }
}

// Requirement: A lost result refuses the release with its repair

#[test]
fn a_lost_result_claims_nothing_for_the_component_that_takes_it() {
    let mut world = World::new();
    world.head = world.next_touching("feat: both grow", &["crates/lib", "site"]);
    let mut lines = world.results_in(&world.fakes.store, &["lib-pack", "lib-docs", "site"]);
    let gone = Digest::of(b"a result that is gone");
    lines[0].digest = gone.clone();
    world.names(&lines);
    let answer = world.publish(&world.ask()).unwrap();
    let mut components = answer.components.into_iter().map(|(_, answer)| answer);
    let (lib, web) = (components.next().unwrap(), components.next().unwrap());
    assert_eq!(
        refused(lib).why,
        Why::ResultNotStored {
            check: Check::new("lib-pack:make"),
            result: gone,
            file: None,
            again: format!("fake again main {} lib-pack:make", world.head),
        }
    );
    // `web` takes no file of that check.
    assert!(matches!(web, Ok(Published::Version { .. })), "{web:?}");
    assert_eq!(
        world
            .fakes
            .build
            .calls()
            .iter()
            .filter(|c| c.op == BuildOp::Ensure)
            .count(),
        0
    );
    let tags = world.repo.tags(None);
    assert!(!tags.iter().any(|t| t.starts_with("lib-v0.2")), "{tags:?}");
}

// Requirement: A release reads the results of its own checks alone

/// The results named for `lib`'s own outputs, with `other` beside them.
fn beside(world: &World, other: LandedResult) {
    let mut lines = world.results_in(&world.fakes.store, &LIB);
    lines.push(other);
    world.names(&lines);
}

#[test]
fn a_lost_result_of_a_check_that_the_release_does_not_take_stops_nothing() {
    let world = World::new();
    beside(&world, world::line("web:docs", &Digest::of(b"gone")));
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&published);
    let claims = world.fakes.store.claims_of(index).unwrap();
    let mut links = claims.iter().filter_map(Claim::from_envelope);
    let link = links.find_map(|claim| Link::of(&claim)).expect("a link");
    assert_eq!(link.verdicts.len(), LIB.len());
}

/// The policy requires the check's verdict of each version, or of one that a
/// channel takes, so the version carries it or is not made.
#[test]
fn a_lost_result_of_a_check_that_the_policy_requires_refuses_the_release() {
    let stable = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("stable"));
    let claims = vec![RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new("web:docs")),
        installation: None,
        suite: None,
        soak_time: None,
        signers: Vec::new(),
        asked_of: AskedOf::Version,
    }];
    let of_a_channel = Required::Channel {
        claims: claims.clone(),
        promotes_from: None,
        promoted_by: Vec::new(),
        approvers: Approvers::NoneNamed(Vec::new()),
    };
    for (audience, required) in [
        (Audience::Acceptance, Required::Acceptance { claims }),
        (Audience::Channel(stable), of_a_channel),
    ] {
        let world = World::new();
        let gone = Digest::of(b"gone");
        beside(&world, world::line("web:docs", &gone));
        world.fakes.policy.require(audience.clone(), required);
        let r = refused(world.publish_one(&world.ask_for("lib")));
        let Why::ResultNotStored { check, result, .. } = r.why else {
            panic!("{audience:?}: {r:?}")
        };
        assert_eq!((check, result), (Check::new("web:docs"), gone));
    }
}

#[test]
fn an_output_whose_check_no_line_names_is_refused_and_not_built() {
    let world = World::new();
    world.names(&[world::line("web:docs", &Digest::of(b"gone"))]);
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(r.why, unchecked("lib-pack", &[]));
    assert_eq!(world.fakes.build.calls(), []);
}

// Requirement: A landing before the last of its push is refused

#[test]
fn an_entry_before_the_last_of_its_push_is_refused_naming_the_last() {
    for world in [World::new(), lib_with_no_outputs()] {
        world.tasks_passed(&LIB);
        world.pushed(&LIB);
        for later in [Some(Revision::new("1a57")), None] {
            world.fakes.landing.results(
                &world.head,
                LandedResults::LaterEntry {
                    later: later.clone(),
                },
            );
            let since = world.fakes.store.calls().len();
            let r = refused(world.publish_one(&world.ask_for("lib")));
            assert_eq!(
                r.why,
                Why::LaterEntry {
                    landing: world.head.clone(),
                    later,
                }
            );
            assert_eq!(world.fakes.build.calls(), []);
            none_offered_since(&world, since);
        }
        assert_eq!(asked_of_the_landing(&world), [LandingOp::ResultsOf; 2]);
    }
}

// Requirement: A lost file refuses the release with its repair

#[test]
fn a_lost_file_is_refused_with_the_command_and_another_checks_is_not() {
    for another in [false, true] {
        let world = World::new();
        let store = &world.fakes.store;
        let gone = Digest::of(b"a file that is gone");
        let mut lines = world.results_in(store, &LIB);
        let build = world::build_of("lib-pack", &world.head);
        // The run of `lib-pack` is one that names the lost file, for its own
        // check or for one that no output is of.
        let ran = if another {
            let file = world::file_in(store, &build, "the archive");
            let docs = BuildId::new("the docs' build");
            vec![
                world::passed("lib-pack:make", &build, &[file]),
                world::passed("web:docs", &docs, std::slice::from_ref(&gone)),
            ]
        } else {
            vec![world::passed(
                "lib-pack:make",
                &build,
                std::slice::from_ref(&gone),
            )]
        };
        let run = world::result_in(store, &world::signed_run(&ran, world::LANDING));
        lines[0].digest = run.clone();
        lines.push(world::line(&ran.last().unwrap().check.to_string(), &run));
        world.names(&lines);
        let since = store.calls().len();
        let answer = world.publish_one(&world.ask_for("lib"));
        if another {
            answer.unwrap();
            continue;
        }
        assert_eq!(
            refused(answer).why,
            Why::ResultNotStored {
                check: Check::new("lib-pack:make"),
                result: run,
                file: Some(gone),
                again: format!("fake again main {} lib-pack:make", world.head),
            }
        );
        assert_eq!(world.fakes.build.calls(), []);
        none_offered_since(&world, since);
    }
}

// Requirement: A landing that says nothing of its results is refused after one that does

#[test]
fn a_landing_that_says_nothing_after_one_that_does_is_refused_naming_both() {
    for world in [World::new(), lib_with_no_outputs()] {
        world.tasks_passed(&LIB);
        world.pushed(&LIB);
        let earlier = world.start.clone();
        world.fakes.landing.results(
            &world.head,
            LandedResults::Silent {
                earlier: earlier.clone(),
            },
        );
        let since = world.fakes.store.calls().len();
        let r = refused(world.publish_one(&world.ask_for("lib")));
        assert_eq!(
            r.why,
            Why::NoResults {
                landing: world.head.clone(),
                earlier,
            }
        );
        assert_eq!(world.fakes.build.calls(), []);
        assert_eq!(asked_of_the_landing(&world), [LandingOp::ResultsOf]);
        none_offered_since(&world, since);
    }
}

#[test]
fn a_check_that_the_landing_does_not_name_has_no_verdict_whatever_an_earlier_one_names() {
    let world = World::new();
    let lines = world.results_in(&world.fakes.store, &LIB);
    let earlier = LandedResults::Named(lines.clone());
    world.fakes.landing.results(&world.start, earlier);
    world.names(&lines[..1]);
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(r.why, unchecked("lib-docs", &["lib-pack:make"]));
}

// Requirement: An output that no line of the landing names

/// The one signer of a merge queue's results that a policy lists.
fn a_signer_of_results() -> [NamedSigner; 1] {
    [world::verdicts_by(world::LANDING, Vec::new())]
}

/// `lib` with its two outputs at a landing that says that it has no result.
fn at_none() -> World {
    let world = World::new();
    world.tasks_passed(&LIB);
    let none = LandedResults::Named(Vec::new());
    world.fakes.landing.results(&world.head, none);
    world
}

/// The build's operations, in order.
fn asked_of_the_build(world: &World) -> Vec<BuildOp> {
    world.fakes.build.calls().iter().map(|c| c.op).collect()
}

const BUILT: [BuildOp; 3] = [BuildOp::Ensure, BuildOp::Report, BuildOp::Report];

#[test]
fn an_output_with_no_result_is_unchecked_where_the_policy_lists_a_signer_of_results() {
    let world = at_none();
    world.fakes.policy.signers(&a_signer_of_results());
    let (since, tags) = (world.fakes.store.calls().len(), world.repo.tags(None));
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(r.why, unchecked("lib-pack", &[]));
    assert_eq!(asked_of_the_landing(&world), [LandingOp::ResultsOf]);
    assert_eq!(asked_of_the_build(&world), []);
    assert_eq!(world.repo.tags(None), tags, "a tag was claimed");
    none_offered_since(&world, since);
}

/// The landing says that it has no result, that its results are of other
/// checks, or nothing at all, and recorded nothing: nothing is built.
#[test]
fn a_publish_builds_nothing_where_the_policy_lists_a_signer_of_results() {
    let none = LandedResults::Named(Vec::new());
    for said in [Some(none), Some(LandedResults::OfOthers), None] {
        let world = World::new();
        world.fakes.policy.signers(&a_signer_of_results());
        if let Some(said) = said.clone() {
            world.fakes.landing.results(&world.head, said);
        }
        let (since, tags) = (world.fakes.store.calls().len(), world.repo.tags(None));
        let r = refused(world.publish_one(&world.ask_for("lib")));
        assert_eq!(r.why, unchecked("lib-pack", &[]), "{said:?}");
        assert_eq!(asked_of_the_build(&world), [], "{said:?}");
        assert_eq!(world.repo.tags(None), tags, "a tag was claimed");
        none_offered_since(&world, since);
    }
}

/// The sluice to take is named beside the refusal where results are signed,
/// and beside the build's own failure where none are.
#[test]
fn a_publish_of_an_older_sluices_landing_says_which_sluice_it_needs() {
    let needs = "timber needs a sluice later than 0.150.1";
    let world = World::new();
    world.fakes.landing.older(&world.head);
    world.fakes.policy.signers(&a_signer_of_results());
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(r.why, unchecked("lib-pack", &[]));
    let said = r.said.unwrap();
    assert!(said.contains(needs), "{said}");

    let world = World::new();
    world.fakes.landing.older(&world.head);
    let fault = Fault::Unreadable("no moon".into());
    let build = &world.fakes.build;
    build.fault(BuildOp::Ensure, fault, Times::UntilHealed);
    let Err(SeamError::Unreadable(u)) = world.publish_one(&world.ask_for("lib")) else {
        panic!("a build that cannot be asked made the outputs")
    };
    let said = u.said.unwrap();
    assert!(said.starts_with("no moon; "), "{said}");
    assert!(said.contains(needs), "{said}");
}

/// The landing's own policy says the other thing each time.
#[test]
fn an_output_with_no_result_is_judged_by_the_policy_before_the_landing() {
    for listed_before in [true, false] {
        let world = at_none();
        judged_at_the_start(&world);
        let policy = &world.fakes.policy;
        let (with, without) = if listed_before {
            (&world.start, &world.head)
        } else {
            (&world.head, &world.start)
        };
        policy.signers_at(with, &a_signer_of_results());
        policy.signers_at(without, &[]);
        policy.makers(&[]);
        let answer = world.publish_one(&world.ask_for("lib"));
        if listed_before {
            assert_eq!(refused(answer).why, unchecked("lib-pack", &[]));
            assert_eq!(asked_of_the_build(&world), []);
        } else {
            answer.unwrap();
            assert_eq!(asked_of_the_build(&world), BUILT);
        }
    }
}

/// Every output is judged before one is restored, whichever the component
/// declares first.
#[test]
fn a_named_output_that_the_store_lacks_has_nothing_restored_beside_it() {
    for named in LIB {
        let world = at_none();
        let build = world::build_of(named, &world.head);
        let task = format!("{named}:make");
        let lost = world::passed(&task, &build, &[Digest::of(b"never pushed")]);
        let run = world::signed_run(&[lost], world::LANDING);
        let result = world::result_in(&world.fakes.store, &run);
        let mut lines = world.results_in(&world.fakes.store, &LIB);
        for line in &mut lines {
            if line.check.as_str() == task {
                *line = world::line(&task, &result);
            }
        }
        world.names(&lines);
        let (since, tags) = (world.fakes.store.calls().len(), world.repo.tags(None));
        let r = refused(world.publish_one(&world.ask_for("lib")));
        assert!(matches!(r.why, Why::ResultNotStored { .. }), "{r:?}");
        assert_eq!(asked_of_the_build(&world), []);
        assert_eq!(world.repo.tags(None), tags, "a tag was claimed");
        none_offered_since(&world, since);
    }
}

/// The files of the checkout that a restore and the packs share, each path's
/// words.
type Files = std::rc::Rc<std::cell::RefCell<std::collections::BTreeMap<String, String>>>;

/// The fake build over `files`, into which a restore writes the checked file.
/// After each restore before the version's name is claimed, the file holds
/// other words, as a command of the repository can leave there until the notes
/// are rendered. It keeps whether the name was claimed at each restore.
struct Overwriting {
    world: std::rc::Rc<World>,
    files: Files,
    claimed: std::rc::Rc<std::cell::RefCell<Vec<bool>>>,
}

impl timber_seams::Build for Overwriting {
    fn ensure(&self, at: &Revision, outputs: &[timber_seams::OutputTask]) -> SeamResult<()> {
        self.world.fakes.build.ensure(at, outputs)
    }

    fn report(
        &self,
        at: &Revision,
        output: &timber_seams::OutputTask,
    ) -> SeamResult<timber_seams::Report> {
        self.world.fakes.build.report(at, output)
    }

    fn left(&self, at: &str) -> SeamResult<Vec<timber_seams::Left>> {
        self.world.fakes.build.left(at)
    }

    fn restore(
        &self,
        at: &Revision,
        output: &timber_seams::OutputTask,
        entry: &timber_seams::CacheEntry,
    ) -> SeamResult<timber_seams::Report> {
        let report = self.world.fakes.build.restore(at, output, entry)?;
        let tags = self.world.repo.tags(None);
        let claimed = tags.iter().any(|tag| tag == "lib-v0.2.0");
        let words = if claimed { "checked" } else { "overwritten" };
        for file in &report.files {
            self.files.borrow_mut().insert(file.clone(), words.into());
        }
        self.claimed.borrow_mut().push(claimed);
        Ok(report)
    }
}

/// The projection, whose artifact's bytes are the words of the output's one
/// file as the pack finds them in `files`.
struct Reading {
    inner: FakeProjection,
    files: Files,
}

impl Projection for Reading {
    fn pack(
        &self,
        output: &Output,
        at: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        let bytes = self.files.borrow()[&output.files[0]].clone().into_bytes();
        let packed = self.inner.pack(output, at, version)?;
        Ok(Packed { bytes, ..packed })
    }

    fn render(&self, contents: Contents<'_>, at: &str) -> SeamResult<Rendered> {
        self.inner.render(contents, at)
    }

    fn serve(&self, layout: &Layout, request: &Request, miss: Miss<'_>) -> SeamResult<Response> {
        self.inner.serve(layout, request, miss)
    }

    fn pinned(&self, checkout: &str) -> SeamResult<Vec<Pin>> {
        self.inner.pinned(checkout)
    }

    fn requires(&self, held: &Artifact) -> SeamResult<Vec<Requirement>> {
        self.inner.requires(held)
    }

    fn satisfying(&self, range: &Range, versions: &[Version]) -> SeamResult<Vec<Version>> {
        self.inner.satisfying(range, versions)
    }

    fn fetch(&self, upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
        self.inner.fetch(upstream, pin)
    }
}

#[test]
fn a_checked_outputs_own_bytes_ship_whatever_is_written_before_the_last_restore() {
    let world = std::rc::Rc::new(World::new());
    world.names(&world.results_in(&world.fakes.store, &LIB));
    let (files, claimed) = (Files::default(), std::rc::Rc::default());
    let mut seams = world.fakes.seams();
    seams.build = Box::new(Overwriting {
        world: std::rc::Rc::clone(&world),
        files: files.clone(),
        claimed: std::rc::Rc::clone(&claimed),
    });
    for (ecosystem, inner) in &world.fakes.projections {
        let reading = Reading {
            inner: inner.clone(),
            files: files.clone(),
        };
        seams
            .projections
            .insert(ecosystem.clone(), Box::new(reading));
    }
    let mut answer = publish(&seams, &world.history(), &world.ask_for("lib")).unwrap();
    let published = answer.components.remove(0).1.unwrap();
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    for (artifact, o) in artifacts.iter().zip(LIB) {
        assert_eq!(artifact.output, output(o));
        assert_eq!(artifact.bytes, Digest::of(b"checked"), "{o}");
    }
    // Each once before the name is claimed, and again after the notes, whose
    // template can run a command of the repository.
    assert_eq!(*claimed.borrow(), [false, false, true, true]);
}

#[test]
fn a_landing_that_says_it_has_no_result_reads_no_ref_and_builds_with_no_signer_of_results() {
    let world = at_none();
    world.fakes.policy.makers(&[]);
    let since = world.fakes.store.calls().len();
    world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(asked_of_the_landing(&world), [LandingOp::ResultsOf]);
    assert_eq!(cache_names_resolved(&world, since), Vec::<String>::new());
    assert_eq!(asked_of_the_build(&world), BUILT);
}

// Requirement: A landing from before the first line is read the old way

#[test]
fn a_landing_from_before_the_first_line_gives_the_same_version() {
    let world = World::new();
    let recorded = world.tasks_passed(&LIB);
    world.pushed(&LIB);
    let since = world.fakes.store.calls().len();
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let again = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&first), version_of(&again));
    assert_eq!(results_resolved(&world, since), Vec::<String>::new());

    let (_, index) = version_of(&first);
    let link = world.fakes.store.claims_of(index).unwrap();
    let link = link
        .iter()
        .filter_map(Claim::from_envelope)
        .find_map(|claim| Link::of(&claim))
        .expect("a link");
    let named: Vec<Digest> = recorded.iter().map(|v| v.envelope.digest()).collect();
    assert_eq!(link.verdicts, named);
}

// Requirement: A publish refused for an entry names the pass that did not
// count

/// The refusal of a publish of `lib` whose `lib-pack` was made by `studio`:
/// its pass names a file, of the digest `named`, and the policy lists
/// `listed`.
fn refused_for_studios_entry(
    world: &World,
    studio: &Computer,
    named: Digest,
    listed: &[NamedSigner],
) -> timber_seams::Refusal {
    world.tasks_passed(&["lib-docs"]);
    world.pushed(&["lib-docs"]);
    let build = world::build_of("lib-pack", &world.head);
    let mut pass = studio.pass(
        RESULT_NAMESPACE,
        &world.head,
        "lib-pack:make",
        build.as_str(),
    );
    pass.files = vec![named];
    world.fakes.landing.verdict(&world.head, pass);
    world.fakes.policy.signers(listed);
    if listed.is_empty() {
        // The policy lists no signer of results at all, the outputs' makers
        // included, so the build is that of the first pass.
        world.fakes.policy.makers(&[]);
    }
    let seams = computer::seams(&world.fakes);
    let answer = publish(&seams, &world.history(), &world.ask_for("lib")).unwrap();
    let refusal = refused(answer.components.into_iter().next().unwrap().1);
    let output = output("lib-pack");
    assert_eq!(refusal.why, Why::NotInStore { output, build });
    refusal
}

/// The store holds the entry only under the digest that the pass names. No
/// pass that counts names one, so the store is asked for none, and the refusal
/// says nothing of the store.
#[test]
fn uncounted_files_of_a_key_not_listed_name_it_with_its_lines() {
    let (world, studio) = (World::new(), Computer::new());
    let store = &world.fakes.store;
    let named = store.put_bytes(b"studio's own").unwrap().digest;
    let build = world::build_of("lib-pack", &world.head);
    let name = timber_core::cache_name_at(&build, &named);
    store.name(&name, &named, None).unwrap();
    let refusal = refused_for_studios_entry(&world, &studio, named, &[]);
    let expected = format!(
        "a result recorded under the name studio does not count: the policy at {} lists no key \
         that made it. It was made with {}: compare it on that computer first. \
         To name it, write under [signers.studio]: ssh = \"{}\", kinds = [\"verdict\"], \
         checks = [\"lib-pack:make\"]. It counts for the landings after the one that writes it",
        world.head,
        studio.fingerprint(),
        studio.ssh()
    );
    assert_eq!(refusal.said, Some(expected));
    let asked = cache_names_resolved(&world, 0);
    assert!(
        !asked.iter().any(|name| name.contains(build.as_str())),
        "{asked:?}"
    );
}

#[test]
fn uncounted_files_are_none_where_every_pass_counts() {
    let (world, studio) = (World::new(), Computer::new());
    let listed = studio.listed(&[ClaimKind::Verdict], &["lib-pack:make"]);
    let named = Digest::of(b"never pushed");
    let refusal = refused_for_studios_entry(&world, &studio, named, &[listed]);
    assert_eq!(refusal.said.as_deref(), Some(ASKED));
}

// Requirement: A pushed file is read only at the digest its pass names

/// Another run left its bytes under the build's own name first, and the pass
/// that the landing recorded names no file: the publish takes none, and says
/// in one line what a repository sets so that a pass names one.
#[test]
fn bytes_under_a_builds_own_name_that_no_pass_names_are_never_published() {
    let world = World::new();
    world.tasks_passed(&LIB);
    for o in LIB {
        let build = world::build_of(o, &world.head);
        let theirs = world.fakes.store.put_bytes(b"another run's").unwrap();
        let name = timber_core::cache_name(&build);
        let store = &world.fakes.store;
        store.name(&name, &theirs.digest, None).unwrap();
    }
    let since = world.fakes.store.calls().len();
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!((r.source.seam, &r.why), (Seam::Landing, &Why::Said));
    let said = r.said.unwrap();
    for words in [
        "no trusted result of lib-pack:make names the file that it made",
        "push = \"timber push {folder}\" under [cache] in .config/sluice.toml",
        "kinds = [\"verdict\"] and checks = [\"lib-pack:make\"]",
        "a sluice later than 0.150.1",
        "the next landing that changes lib is published",
    ] {
        assert!(said.contains(words), "{said}");
    }
    assert!(!said.contains('\n'), "{said}");
    assert_eq!(cache_names_resolved(&world, since), Vec::<String>::new());
    assert_eq!(world.fakes.build.calls(), []);
    none_offered_since(&world, since);
}

// Requirement: A publish refused for what its store lacks names the store

/// What a refusal says of the world's store, which lacks an entry or a result.
const ASKED: &str = "timber asked the store layout /srv/timber/layout. The run of the checks \
                     pushed to another store, or did not push: publish on a computer that binds \
                     the store it pushed to";

#[test]
fn store_asked_is_named_where_it_lacks_an_entry_and_nothing_is_built() {
    let world = World::new();
    world.tasks_passed(&LIB);
    for o in LIB {
        let file = Digest::of(b"pushed elsewhere");
        let build = world::build_of(o, &world.head);
        world.fakes.landing.pushed(&build, &file);
    }
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert!(matches!(r.why, Why::NotInStore { .. }), "{r:?}");
    assert_eq!(r.said.as_deref(), Some(ASKED));
    assert_eq!(world.fakes.build.calls(), []);
    nothing_offered(&world);
}

#[test]
fn store_asked_is_named_where_it_lacks_a_result_or_a_file_of_one() {
    for lacks_the_result in [true, false] {
        let world = World::new();
        let store = &world.fakes.store;
        let mut lines = world.results_in(store, &LIB);
        lines[0].digest = if lacks_the_result {
            Digest::of(b"pushed elsewhere")
        } else {
            let build = world::build_of("lib-pack", &world.head);
            let file = Digest::of(b"pushed elsewhere");
            let passed = world::passed("lib-pack:make", &build, &[file]);
            world::result_in(store, &world::signed_run(&[passed], world::LANDING))
        };
        world.names(&lines);
        let since = store.calls().len();
        let r = refused(world.publish_one(&world.ask_for("lib")));
        let Why::ResultNotStored { file, .. } = &r.why else {
            panic!("{r:?}")
        };
        assert_eq!(file.is_none(), lacks_the_result, "{r:?}");
        assert_eq!(r.said.as_deref(), Some(ASKED));
        assert_eq!(world.fakes.build.calls(), []);
        none_offered_since(&world, since);
    }
}

/// Another refusal of a component says nothing of the store.
#[test]
fn store_asked_is_not_named_where_a_check_failed() {
    let world = World::new();
    world.pushed(&LIB);
    let build = world::build_of("lib-pack", &world.head);
    let failed = timber_seams::Outcome::Fail;
    world.verdict("lib-pack:make", &build, failed, world::MAKER);
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert!(!r.said.unwrap_or_default().contains("asked the store"));
}

// Requirement: A component that declares no outputs asks the build nothing

/// The world whose `lib` declares no outputs.
fn lib_with_no_outputs() -> World {
    declaring(|d| {
        d.components[0].outputs.clear();
        lib_projections(d).clear();
    })
}

#[test]
fn a_component_with_no_outputs_and_no_verdicts_asks_the_build_nothing() {
    let world = lib_with_no_outputs();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&published).0.as_str(), "0.2.0");
    assert_eq!(world.fakes.build.calls(), []);
}

#[test]
fn a_component_with_no_outputs_and_verdicts_asks_the_build_nothing_and_resolves_no_entry() {
    let world = lib_with_no_outputs();
    world.tasks_passed(&LIB);
    world.pushed(&LIB);
    let since = world.fakes.store.calls().len();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&published).0.as_str(), "0.2.0");
    assert_eq!(world.fakes.build.calls(), []);
    assert_eq!(cache_names_resolved(&world, since), Vec::<String>::new());
}

// Requirement: Each output names the projection that packs it, before the build

/// [`world::two_components`] with `edit` made to it, the world's policy
/// file as committed.
fn declaring(edit: impl FnOnce(&mut timber_seams::Declarations)) -> World {
    let mut declared = world::two_components();
    edit(&mut declared);
    World::with_declared(world::POLICY, declared)
}

fn lib_projections(
    declared: &mut timber_seams::Declarations,
) -> &mut std::collections::BTreeMap<timber_seams::OutputName, timber_seams::Ecosystem> {
    declared
        .projections
        .get_mut(&ComponentName::new("lib"))
        .unwrap()
}

#[test]
fn an_output_with_no_projection_is_refused_naming_it_before_the_build() {
    let world = declaring(|d| {
        lib_projections(d).remove(&output("lib-docs"));
    });
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::NoProjection {
            component: ComponentName::new("lib"),
            output: output("lib-docs"),
        }
    );
    assert_eq!(world.fakes.build.calls(), []);
    nothing_offered(&world);
}

#[test]
fn a_projection_not_bound_is_absent_naming_the_ecosystem() {
    let world = declaring(|d| {
        lib_projections(d).insert(output("lib-docs"), eco("eco-c"));
    });
    let Err(SeamError::Absent(a)) = world.publish_one(&world.ask_for("lib")) else {
        panic!("an unbound projection was packed")
    };
    assert!(a.what.contains("eco-c"), "{}", a.what);
    assert_eq!(a.source, Source::new(Seam::Host, BOUND));
    assert_eq!(world.fakes.build.calls(), []);
    nothing_offered(&world);
}

// Requirement: Pack is given the output's component

#[test]
fn each_pack_is_given_its_component_its_outputs_as_built_and_its_paths_match() {
    let world = World::new();
    world.fakes.projections[&eco("eco-a")].probe(&[
        "crates/lib/Cargo.toml",
        "crates/lib/src/lib.rs",
        "crates/library/Cargo.toml",
        "site/index.html",
    ]);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let packs: Vec<_> = world.fakes.projections[&eco("eco-a")]
        .calls()
        .into_iter()
        .filter(|c| c.op == timber_fakes::ProjectionOp::Pack)
        .collect();
    let [pack] = packs.as_slice() else {
        panic!("eco-a was asked {} packs", packs.len());
    };
    assert_eq!(pack.given["version"], "0.2.0");
    assert_eq!(
        pack.given["component"],
        serde_json::json!({
            "name": "lib",
            "outputs": ["lib-pack", "lib-docs"],
            "paths": ["crates/lib/**"],
            "prefix": "lib-v",
        })
    );
    assert_eq!(
        pack.given["outputs"],
        serde_json::json!([
            { "name": "lib-pack", "files": ["dist/lib-pack.tar"] },
            { "name": "lib-docs", "files": ["dist/lib-docs.tar"] },
        ])
    );
    assert_eq!(
        pack.given["holds"],
        serde_json::json!({
            "crates/lib/Cargo.toml": true,
            "crates/lib/src/lib.rs": true,
            "crates/library/Cargo.toml": false,
            "site/index.html": false,
        })
    );
}

// Requirement: A refused publish is recorded

#[test]
fn a_components_refused_publish_is_recorded_naming_its_version_and_no_publish_is_kept() {
    let world = declaring(|d| {
        d.components[0].outputs.push(output("lib-cli"));
        lib_projections(d).insert(output("lib-cli"), eco("eco-b"));
    });
    let answer = world.publish_one(&world.ask_for("lib"));
    let words = answer.as_ref().unwrap_err().to_string();
    refused(answer);
    let recorded = world.fakes.drive_store.refusals_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].act, Act::Publish);
    assert_eq!(recorded[0].component, Some(ComponentName::new("lib")));
    assert_eq!(recorded[0].version, Some(Version::new("0.2.0")));
    assert_eq!(recorded[0].revision.as_ref(), Some(&world.head));
    assert_eq!(recorded[0].words, words);
    assert_eq!(recorded[0].at, NOW);
    assert!(matches!(
        world.fakes.drive_store.published(None),
        Err(SeamError::Absent(_))
    ));
}

// Requirement: A publish whose record is not kept says that its version is out

/// The version is named before its record is written, so where the drive
/// store cannot be had for the record, the answer says that the version is
/// out, that its record is not, and the command that records it; and that
/// command does.
#[test]
fn a_record_that_cannot_be_kept_says_the_version_is_out_and_the_command_that_records_it() {
    let world = World::new();
    let held = "another process holds the store";
    world.fakes.drive_store.fault_recording(
        Recording::Publish,
        Fault::Unreadable(held.into()),
        Times::UntilHealed,
    );
    for (drive, named) in [(None, ""), (Some("d1"), " --drive d1")] {
        let ask = Ask {
            drive: drive.map(String::from),
            ..world.ask_for("lib")
        };
        let Err(SeamError::Unreadable(u)) = world.publish_one(&ask) else {
            panic!("a publish with no record answered as recorded")
        };
        assert_eq!(u.source.seam, Seam::DriveStore);
        assert_eq!(u.said.as_deref(), Some(held));
        let command = format!(
            "`timber publish {} --branch main --component lib{named}`",
            world.head
        );
        for words in ["lib 0.2.0 is published", "its record is not kept", &command] {
            assert!(u.what.contains(words), "{words} is not in {}", u.what);
        }
    }
    let name = version_name(&ComponentName::new("lib"), "lib-v0.2.0");
    let index = world
        .fakes
        .store
        .resolve(&name)
        .expect("the version is out");
    assert_eq!(world.fakes.drive_store.publishes_recorded(), []);

    world.fakes.drive_store.heal_recording(Recording::Publish);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let recorded = world.fakes.drive_store.publishes_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].index, index);
}

// Requirement: A pack answers its artifact's metadata

/// A projection that packs as its fake does and names no metadata,
/// whatever it was given.
struct Metaless(FakeProjection);

impl Projection for Metaless {
    fn pack(
        &self,
        output: &Output,
        at: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        let packed = self.0.pack(output, at, version)?;
        Ok(Packed {
            meta: None,
            ..packed
        })
    }
    fn render(&self, contents: Contents<'_>, at: &str) -> SeamResult<Rendered> {
        self.0.render(contents, at)
    }
    fn serve(&self, layout: &Layout, request: &Request, miss: Miss<'_>) -> SeamResult<Response> {
        self.0.serve(layout, request, miss)
    }
    fn pinned(&self, checkout: &str) -> SeamResult<Vec<Pin>> {
        self.0.pinned(checkout)
    }
    fn requires(&self, _: &Artifact) -> SeamResult<Vec<Requirement>> {
        Ok(Vec::new())
    }
    fn satisfying(&self, _: &Range, _: &[Version]) -> SeamResult<Vec<Version>> {
        Ok(Vec::new())
    }

    fn fetch(&self, upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
        self.0.fetch(upstream, pin)
    }
}

#[test]
fn a_pack_given_a_version_that_names_no_metadata_is_refused_naming_the_output() {
    let mut world = World::new();
    let inner = world.fakes.projection(&eco("eco-a"));
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams
        .projections
        .insert(eco("eco-a"), Box::new(Metaless(inner)));
    let answer = publish(&seams, &history, &world.ask_for("lib")).unwrap();
    let r = refused(answer.components.into_iter().next().unwrap().1);
    assert_eq!(r.source, Source::new(Seam::Projection, "eco-a"));
    assert_eq!(r.why, Why::Said);
    assert_eq!(
        r.said.as_deref(),
        Some("lib-pack was packed at 0.2.0 and the answer names no metadata")
    );
    assert!(
        !store_ops(&world).contains(&StoreOp::PutArtifact),
        "an artifact was put: {:?}",
        store_ops(&world)
    );
    nothing_offered(&world);
}

// Requirement: Nothing is offered unsigned

#[test]
fn no_identity_at_hand_is_absent_and_offers_no_index() {
    let world = World::new();
    let history = world.history();
    let ask = Ask {
        signer: SignerId::new("nobody"),
        ..world.ask_for("lib")
    };
    let publish = publish(&world.fakes.seams(), &history, &ask).unwrap();
    let Err(SeamError::Absent(a)) = &publish.components[0].1 else {
        panic!("signed with no identity: {publish:?}")
    };
    assert!(a.what.contains("nobody"), "{}", a.what);
    assert_eq!(a.source.seam, Seam::Signer);
    assert!(indexes(&world).is_empty());
    assert!(world.fakes.store.contents().attached.is_empty());
    assert!(world.fakes.store.contents().names.is_empty());
}

// Requirement: Every artifact name is read before any is made

#[test]
fn a_name_another_index_holds_refuses_the_version_and_names_nothing() {
    let world = World::new();
    let elsewhere = world
        .fakes
        .store
        .put_bytes(b"another index")
        .unwrap()
        .digest;
    let taken = Name::new(LIB_NAMES[1]);
    world.fakes.store.name(&taken, &elsewhere, None).unwrap();
    let before = world.fakes.store.calls().len();
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::NameAt {
            at: Some(elsewhere.clone())
        }
    );
    let [index] = <[_; 1]>::try_from(
        world.fakes.store.calls()[before..]
            .iter()
            .filter(|c| c.given["manifest"].get("index").is_some())
            .map(|c| {
                c.answer.as_ref().unwrap()["digest"]
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let said = r.said.unwrap();
    assert!(
        said.contains(taken.as_str()) && said.contains(elsewhere.as_str()) && said.contains(&index),
        "{said}"
    );
    assert_eq!(names_made(&world, before), Vec::<String>::new());
    assert!(world.fakes.store.resolve(&Name::new(LIB_NAMES[2])).is_err());
}

#[test]
fn a_name_already_at_this_index_is_left_and_the_rest_are_made_then_the_version() {
    let world = World::new();
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&first);
    // As a publish stopped after making the first artifact's name left it.
    for name in &LIB_NAMES[1..] {
        world.fakes.store.forget(&Name::new(*name));
    }
    let before = world.fakes.store.calls().len();
    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(second, first);
    assert_eq!(names_made(&world, before), &LIB_NAMES[1..]);
    for call in world.fakes.store.calls()[before..]
        .iter()
        .filter(|c| c.op == StoreOp::Name)
    {
        assert_eq!(call.given["expected"], serde_json::Value::Null);
    }
    let names = world.fakes.store.contents().names;
    for name in LIB_NAMES {
        assert_eq!(names.get(&Name::new(name)), Some(index), "{name}");
    }
}

// Requirement: The index is offered last, then the version is named

/// The names `world`'s store was asked to move since its call `since`,
/// in the order asked.
fn names_made(world: &World, since: usize) -> Vec<String> {
    world.fakes.store.calls()[since..]
        .iter()
        .filter(|c| c.op == StoreOp::Name)
        .map(|c| c.given["name"].as_str().unwrap().to_string())
        .collect()
}

/// `lib`'s two artifacts' names at 0.2.0 and its version's, in the order
/// a publish makes them.
const LIB_NAMES: [&str; 3] = [
    "artifact/eco-a/lib-pack@0.2.0",
    "artifact/eco-b/lib-docs@0.2.0",
    "lib:lib-v0.2.0",
];

// Requirement: A declared component's version is named with its component

#[test]
fn a_version_held_under_its_bare_tag_is_named_the_new_way_at_the_same_index() {
    let world = World::new();
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&first);
    // As a publish before this change left it: the index under its bare
    // tag, and no artifact's name.
    for name in LIB_NAMES {
        world.fakes.store.forget(&Name::new(name));
    }
    let bare = Name::new("lib-v0.2.0");
    world.fakes.store.name(&bare, index, None).unwrap();
    let held = world.fakes.store.contents().held;
    let before = world.fakes.store.calls().len();

    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(second, first);
    let calls = world.fakes.store.calls()[before..].to_vec();
    assert!(
        !calls.iter().any(|c| matches!(
            c.op,
            StoreOp::PutBytes | StoreOp::PutArtifact | StoreOp::PutCopy
        )),
        "something was put: {calls:?}"
    );
    assert_eq!(
        names_made(&world, before),
        LIB_NAMES,
        "the version's name after the artifacts'"
    );
    for call in calls.iter().filter(|c| c.op == StoreOp::Name) {
        assert_eq!(call.given["expected"], serde_json::Value::Null);
    }
    let names = world.fakes.store.contents().names;
    assert_eq!(names.get(&Name::new(LIB_NAMES[2])), Some(index));
    assert_eq!(names.get(&bare), Some(index));
    assert_eq!(world.fakes.store.contents().held, held);
}

// Requirement: The index names its revision and its repository

/// The index `published` names, as the store holds it.
fn index_meta(world: &World, published: &Published) -> IndexMeta {
    let (_, index) = version_of(published);
    match world.fakes.store.contents().held.get(index) {
        Some(Held::Manifest(Manifest::Index(meta))) => meta.clone(),
        other => panic!("{index} holds {other:?}"),
    }
}

/// `world`'s remote addressed as `url`, which this host's git rewrites
/// to the shared history's path, so git reaches it while the address
/// reads as written.
fn addressed(world: &World, url: &str) {
    world.repo.remote_set_url("origin", url);
    let shared = format!("url.{}.insteadOf", world.shared.path.display());
    world.repo.config(&shared, url);
}

#[test]
fn a_repository_with_a_remote_names_its_owner_and_name_on_the_index() {
    let world = World::new();
    addressed(&world, "https://example.com/acme/site.git");
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let meta = index_meta(&world, &published);
    assert_eq!(meta.revision(), Some(&world.head));
    assert_eq!(
        meta.repository().map(ToString::to_string).as_deref(),
        Some("acme/site")
    );
    assert!(
        world.shared.tag_at("lib-v0.2.0").is_some(),
        "the tag was not shared"
    );
}

// Requirement: A version's index says whether the version breaks something

/// The version `lib`'s index at the head is of where the head's message is
/// `message`, after 0.1.0, and what that index says of a breaking change.
fn breaking_at(message: &str) -> (String, Option<bool>) {
    let world = World::with_head(world::POLICY, message);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let meta = index_meta(&world, &published);
    (meta.version().to_string(), meta.breaking())
}

/// A feature and a break take the same number below 1.0, and the index
/// tells them apart, by a footer too
/// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
#[test]
fn breaking_is_said_yes_or_no_where_the_number_is_the_same() {
    let break_ = breaking_at("feat!: drop the old flag");
    assert_eq!(break_, ("0.2.0".into(), Some(true)));
    let feature = breaking_at("feat: add a flag");
    assert_eq!(feature, ("0.2.0".into(), Some(false)));
    let footer = breaking_at("fix: read the new file\n\nBREAKING CHANGE: the file moved");
    assert_eq!(footer, ("0.2.0".into(), Some(true)));
}

#[test]
fn breaking_is_said_no_of_a_prerelease() {
    let answered = breaking_at("chore: lib's build");
    assert_eq!(answered, ("0.1.1-pre.1".into(), Some(false)));
}

/// A break under one component's paths is no break of another's version
/// published at the same landing.
#[test]
fn breaking_elsewhere_in_the_repository_is_not_said_of_a_component() {
    let world = World::with_head(world::POLICY, "fix: a bug of lib's");
    let site = world.next_touching("feat!: drop the old page", &["site"]);
    let said: Vec<(String, Option<bool>)> = answered_at(&world, &site)
        .into_iter()
        .map(|(component, answer)| {
            let meta = index_meta(&world, &answer.unwrap());
            (component, meta.breaking())
        })
        .collect();
    assert_eq!(
        said,
        [("lib".into(), Some(false)), ("web".into(), Some(true))]
    );
}

// Requirement: A repeat publish leaves what the index says of a break

/// A version whose index does not say it, whose revision holds a
/// break, is published again to the same index, which still says nothing.
#[test]
fn breaking_is_not_written_by_a_repeat_publish() {
    let world = World::with_head(world::POLICY, "feat!: drop the old flag");
    let first = published_before_notes(&world);
    assert_eq!(index_meta(&world, &first).breaking(), None);
    let held = world.fakes.store.contents().held;

    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&second), version_of(&first));
    assert_eq!(index_meta(&world, &second).breaking(), None);
    assert_eq!(world.fakes.store.contents().held, held);
}

/// A repeat of a publish that said yes answers the index that says it.
#[test]
fn breaking_said_once_is_the_same_on_a_repeat() {
    let world = World::with_head(world::POLICY, "feat!: drop the old flag");
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&second), version_of(&first));
    assert_eq!(index_meta(&world, &second).breaking(), Some(true));
}

// Requirement: A publish answers what a program reads

#[test]
fn the_answer_names_every_digest_the_store_holds() {
    let world = World::new();
    let publish = world.publish(&world.ask_for("lib"));
    let json = answer_json(&publish);
    assert_eq!(json["answer"], "ok");
    let lib = &json["value"]["components"][0];
    assert_eq!(lib["component"], "lib");
    assert_eq!(lib["answer"], "ok");
    let value = &lib["value"];
    assert_eq!(value["published"], "version");
    assert_eq!(value["version"], "0.2.0");
    assert_eq!(value["tag"], "lib-v0.2.0");
    assert_eq!(value["revision"], world.head.as_str());

    let contents = world.fakes.store.contents();
    let index: Digest = serde_json::from_value(value["index"].clone()).unwrap();
    assert_eq!(contents.names[&Name::new("lib:lib-v0.2.0")], index);
    let Held::Manifest(Manifest::Index(meta)) = &contents.held[&index] else {
        panic!("no index under {index}")
    };
    let artifacts = value["artifacts"].as_array().unwrap();
    assert_eq!(artifacts.len(), 2);
    for (artifact, held) in artifacts.iter().zip(meta.artifacts()) {
        assert_eq!(artifact["digest"], held.digest.as_str());
        assert_eq!(artifact["ecosystem"], held.meta.ecosystem().as_str());
        assert_eq!(artifact["name"], held.meta.name().as_str());
        let store_name = artifact["store_name"].as_str().unwrap();
        assert_eq!(
            store_name,
            format!(
                "artifact/{}/{}@0.2.0",
                held.meta.ecosystem(),
                held.meta.name()
            )
        );
        assert_eq!(contents.names[&Name::new(store_name)], index);
        assert_eq!(artifact["same_again"], true);
        let claims = artifact["claims"].as_array().unwrap();
        assert_eq!(claims.len(), 1);
        assert_eq!(claims[0]["kind"], "provenance");
        assert_eq!(claims[0]["signer"], HOST);
        assert_eq!(claims[0]["on"], held.digest.as_str());
        let attached = &contents.attached[&held.digest];
        assert_eq!(claims[0]["envelope"], attached[0].digest().as_str());
    }

    let notes = &value["notes"];
    let held = meta.artifacts().last().unwrap();
    assert_eq!(held.meta.ecosystem().as_str(), NOTES);
    assert_eq!(notes["digest"], held.digest.as_str());
    let Held::Manifest(Manifest::Artifact { layers, .. }) = &contents.held[&held.digest] else {
        panic!("no artifact under {}", held.digest)
    };
    assert_eq!(notes["bytes"], layers[0].as_str());
    let Held::Bytes(bytes) = &contents.held[&layers[0]] else {
        panic!("no bytes under {}", layers[0])
    };
    assert_eq!(notes["text"].as_str().unwrap().as_bytes(), bytes.as_slice());
    let claims = notes["claims"].as_array().unwrap();
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0]["kind"], "provenance");
    assert_eq!(claims[0]["signer"], HOST);
    assert_eq!(claims[0]["on"], held.digest.as_str());
    let attached = &contents.attached[&held.digest];
    assert_eq!(claims[0]["envelope"], attached[0].digest().as_str());
}

// Requirement: The index carries the publisher's layout policy

/// One claim of `kind` by `signer`, as a policy for layouts names it.
fn required(kind: ClaimKind, signer: &str) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![NamedSigner {
            id: SignerId::new(signer),
            verified_by: format!("{signer}'s key"),
            kinds: vec![kind],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }],
        asked_of: AskedOf::Every,
    }
}

/// The layout-policy claims attached to the index `published` names.
fn layout_policies(world: &World, published: &Published) -> Vec<(Envelope, Claim)> {
    let (_, index) = version_of(published);
    world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .into_iter()
        .filter_map(|e| {
            let claim = Claim::from_envelope(&e)?;
            (claim.kind == ClaimKind::LayoutPolicy).then_some((e, claim))
        })
        .collect()
}

/// `world`'s policy for layouts requiring `claims`: a layout line its
/// file writes, or the given its file answers where it writes none.
fn layout(world: &World, claims: Vec<RequiredClaim>, given: bool) {
    world.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims,
            given,
            signers: vec![],
        },
    );
}

#[test]
fn a_publish_with_no_layout_line_attaches_nothing_of_the_given() {
    let world = World::new();
    layout(&world, vec![required(ClaimKind::Test, "gate")], true);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(layout_policies(&world, &published), []);
    let (_, index) = version_of(&published);
    assert_eq!(kinds_on(&world, index), [ClaimKind::Link], "the link alone");
    let signed: Vec<_> = world
        .fakes
        .signer
        .calls()
        .into_iter()
        .filter(|c| c.op == SignerOp::Sign && c.given["claim"]["kind"] == "layout_policy")
        .collect();
    assert_eq!(signed, [], "the given was signed");
}

/// The kind of each claim the fake store holds beside `digest`, in the
/// order attached.
fn kinds_on(world: &World, digest: &Digest) -> Vec<ClaimKind> {
    world
        .fakes
        .store
        .claims_of(digest)
        .unwrap()
        .iter()
        .map(|e| Claim::from_envelope(e).unwrap().kind)
        .collect()
}

#[test]
fn an_index_put_again_carrying_the_policy_has_nothing_more_signed() {
    let world = World::new();
    layout(&world, vec![required(ClaimKind::Provenance, HOST)], false);
    world.fakes.store.fault(
        StoreOp::Name,
        Fault::Unreadable("connection refused".into()),
        Times::Once,
    );
    let stopped = world.publish_one(&world.ask_for("lib"));
    assert!(
        matches!(stopped, Err(SeamError::Unreadable(_))),
        "{stopped:?}"
    );
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(layout_policies(&world, &published).len(), 1);
    let again = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(again, published);
    assert_eq!(layout_policies(&world, &again).len(), 1);
    let signed: Vec<_> = world
        .fakes
        .signer
        .calls()
        .into_iter()
        .filter(|c| c.op == SignerOp::Sign && c.given["claim"]["kind"] == "layout_policy")
        .collect();
    assert_eq!(signed.len(), 1, "the layout policy was signed again");
}

// Requirement: Each publish signs a link to its landing

/// The links the fake store holds beside the index `published` names, in
/// the order attached.
fn links(world: &World, published: &Published) -> Vec<(Envelope, Link)> {
    let (_, index) = version_of(published);
    world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .into_iter()
        .filter_map(|e| {
            let link = Link::of(&Claim::from_envelope(&e)?)?;
            Some((e, link))
        })
        .collect()
}

// Requirement: Each reader of a signed result asks its repository

/// A task's pass that another repository's run made, and a pass of another
/// commit that only another repository's run answers with, publish nothing;
/// beside passes of this repository they are in no build record and no link.
#[test]
fn a_result_of_another_repository_publishes_nothing_and_is_carried_nowhere() {
    let world = World::new();
    let checks = LIB.map(|o| Check::new(format!("{o}:make"))).to_vec();
    let signers = [world::verdicts_by(world::MAKER, checks)];
    world.fakes.policy.signers(&signers);
    world.pushed(&LIB);
    let earlier = Revision::new("0a1b2c3");
    let mut foreign = Vec::new();
    for replayed in [false, true] {
        for output in LIB {
            let (task, build) = (
                format!("{output}:make"),
                world::build_of(output, &world.head),
            );
            let of = (task.as_str(), &build);
            foreign.push(if replayed {
                let replay = world::replayed_at(world::SITE, &world.head, of, world::MAKER);
                let mut pass = world::passed_at(world::APP, &earlier, of, world::MAKER);
                pass.replays = vec![replay];
                pass
            } else {
                world::passed_at(world::SITE, &world.head, of, world::MAKER)
            });
        }
    }
    for verdict in &foreign {
        world.fakes.landing.verdict(&world.head, verdict.clone());
    }
    let not = refused(world.publish_one(&world.ask_for("lib")));
    let said = SeamError::Refused(not).to_string();
    for address in [world::APP, world::SITE] {
        assert!(said.contains(address), "{said}");
    }

    let own = world.tasks_passed(&LIB);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    for (artifact, own) in artifacts.iter().zip(&own) {
        let claims = world.fakes.store.claims_of(&artifact.digest).unwrap();
        let mut records = claims
            .iter()
            .filter_map(Claim::from_envelope)
            .filter_map(|claim| timber_core::Provenance::of(&claim));
        let carried = records.next().expect("a build record").carried;
        let carried: Vec<_> = carried.into_iter().map(|c| c.envelope).collect();
        assert_eq!(carried, std::slice::from_ref(&own.envelope));
    }
    let [(_, link)] = &links(&world, &published)[..] else {
        panic!("one link")
    };
    let own: Vec<Digest> = own.iter().map(|v| v.envelope.digest()).collect();
    assert_eq!(link.verdicts, own);
}

/// A repository with a new address publishes nothing and syncs no build by a
/// result that names the address before it, though the store holds that the
/// repository had that one; the checks that ran once more count.
#[test]
fn a_result_of_an_earlier_address_publishes_nothing_and_gives_no_build() {
    let world = World::new();
    world.pushed(&LIB);
    world.tasks_passed(&LIB);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let roots = ["app", "site"].map(|name| timber_seams::RepositoryName {
        owner: "acme".into(),
        name: name.into(),
    });
    world.fakes.drive_store.across(&roots);
    world.is_at(Some(world::SITE));

    let not = refused(world.publish_one(&world.ask_for("lib")));
    let said = SeamError::Refused(not).to_string();
    let synced = || {
        let ask = timber_core::SyncAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            at: ".".into(),
        };
        timber_core::sync(&world.fakes.seams(), &world.history(), &ask).unwrap()
    };
    let answer = synced();
    assert!(answer.entries.is_empty(), "{answer:?}");
    assert_eq!(answer.not_taken.len(), LIB.len(), "{answer:?}");
    let words = answer.not_taken.iter().map(|(_, not)| not.to_string());
    for said in words.chain([said]) {
        for address in [world::APP, world::SITE] {
            assert!(said.contains(address), "{address} is not in: {said}");
        }
    }

    world.tasks_passed(&LIB);
    world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(synced().entries.len(), LIB.len());
}

/// The link `published` answers.
fn answered_link(published: &Published) -> &Attached {
    match published {
        Published::Version { link, .. } => link,
        Published::Unchanged { .. } | Published::Waiting { .. } => {
            panic!("no version: {published:?}")
        }
    }
}

/// The signer's signs of a claim of the kind `link`.
fn links_signed(world: &World) -> usize {
    world
        .fakes
        .signer
        .calls()
        .into_iter()
        .filter(|c| c.op == SignerOp::Sign && c.given["claim"]["kind"] == "link")
        .count()
}

/// A signer that signs as its fake does but answers a claim of the kind
/// `link` unreadable with the words `agent locked`.
struct LockedForLinks(timber_fakes::FakeSigner);

impl timber_seams::Signer for LockedForLinks {
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        if claim.kind == ClaimKind::Link {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Signer, "fake"),
                "the link's signature",
                Some("agent locked".into()),
            ));
        }
        self.0.sign(claim, identity)
    }
    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<timber_seams::Made> {
        self.0.verify(attestation, signers, signed_as)
    }
    fn reads(&self, listing: &NamedSigner) -> bool {
        self.0.reads(listing)
    }

    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        self.0.lists_a_key(listing)
    }

    fn public_half(
        &self,
        listing: &NamedSigner,
    ) -> SeamResult<Option<timber_seams::domain::KeyLine>> {
        self.0.public_half(listing)
    }
}

#[test]
fn a_link_the_signer_cannot_sign_stops_the_version_before_its_name() {
    let world = World::new();
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams.signers = vec![Box::new(LockedForLinks(world.fakes.signer.clone()))];
    let publish = publish(&seams, &history, &world.ask_for("lib")).unwrap();
    match &publish.components[0].1 {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.said.as_deref(), Some("agent locked"), "{u:?}")
        }
        other => panic!("a link not signed answered {other:?}"),
    }
    for name in LIB_NAMES {
        assert!(
            world.fakes.store.resolve(&Name::new(name)).is_err(),
            "{name} names something"
        );
    }
    assert!(
        matches!(
            world.fakes.drive_store.published(None),
            Err(SeamError::Absent(_))
        ),
        "the drive store holds a publish of a version with no link"
    );
}

#[test]
fn a_repeat_by_another_signer_attaches_its_own_link() {
    let world = World::new();
    world.fakes.signer.hold(&SignerId::new("laptop"));
    let laptops = Ask {
        signer: SignerId::new("laptop"),
        ..world.ask_for("lib")
    };
    let first = world.publish_one(&laptops).unwrap();
    world.fakes.signer.hold(&SignerId::new(HOST));
    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    let held = links(&world, &second);
    let signers: Vec<&str> = held
        .iter()
        .map(|(e, _)| e.sole().unwrap().signer.as_str())
        .collect();
    assert_eq!(signers, ["laptop", HOST], "each host's link, in order");
    assert_eq!(answered_link(&first).signer, SignerId::new("laptop"));
    assert_eq!(answered_link(&second).signer, SignerId::new(HOST));
    assert_eq!(answered_link(&second).envelope, held[1].0.digest());
    assert_eq!(links_signed(&world), 2);
}

#[test]
fn a_version_named_before_its_link_takes_one_on_a_repeat() {
    let world = World::new();
    let first = world::published_before_links(&world);
    assert_eq!(
        links(&world, &first),
        [],
        "the store with no link holds one"
    );
    let calls = world.fakes.store.calls().len();

    let again = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&again), version_of(&first));
    let writes: Vec<StoreOp> = world.fakes.store.calls()[calls..]
        .iter()
        .map(|c| c.op)
        .filter(|op| !matches!(op, StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf))
        .collect();
    assert_eq!(writes, [StoreOp::Attach], "the link alone, and nothing put");
    let [(envelope, link)] = <[_; 1]>::try_from(links(&world, &again)).unwrap();
    assert_eq!(link.index, *version_of(&again).1);
    assert_eq!(answered_link(&again).envelope, envelope.digest());
}

// Requirement: The notes are an artifact of the version named in its index

/// The notes `world`'s first publish of `lib` renders under the
/// repository's own template: its one feature since `lib-v0.1.0`.
fn lib_notes(world: &World) -> String {
    format!(
        "## lib-v0.2.0\n\nSince lib-v0.1.0.\n\n### Features\n\n- lib grows ({}) by A. Uthor\n",
        &world.head.as_str()[..7]
    )
}

/// The artifact of ecosystem `notes` the index `published` names.
fn notes_artifact(world: &World, published: &Published) -> timber_seams::Artifact {
    let (_, index) = version_of(published);
    let Held::Manifest(Manifest::Index(meta)) = &world.fakes.store.contents().held[index] else {
        panic!("no index under {index}")
    };
    let notes: Vec<_> = meta
        .artifacts()
        .iter()
        .filter(|a| a.meta.ecosystem() == &eco(NOTES))
        .cloned()
        .collect();
    let [notes] = <[_; 1]>::try_from(notes).unwrap();
    notes
}

// Requirement: Nothing writes a version's notes after it is offered

#[test]
fn notes_that_render_differently_are_refused_naming_both_digests() {
    let world = World::new();
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&first);
    let notes = notes_artifact(&world, &first);

    // The index's notes replaced by an artifact of other bytes, and the
    // name moved to the index naming it.
    let store = &world.fakes.store;
    let Held::Manifest(Manifest::Index(meta)) = store.read(index).unwrap() else {
        panic!("no index under {index}")
    };
    let other = store
        .put_bytes(b"## 0.2.0\n\nOther notes.\n")
        .unwrap()
        .digest;
    let replaced = store
        .put_artifact(&Manifest::Artifact {
            meta: notes.meta.clone(),
            layers: vec![other.clone()],
        })
        .unwrap()
        .digest;
    let artifacts = meta
        .artifacts()
        .iter()
        .map(|a| match a.digest == notes.digest {
            true => Artifact {
                digest: replaced.clone(),
                meta: a.meta.clone(),
            },
            false => a.clone(),
        })
        .collect();
    let elsewhere = IndexMeta::new(meta.component().clone(), meta.version().clone(), artifacts);
    let moved = store
        .put_artifact(&Manifest::Index(elsewhere.unwrap()))
        .unwrap()
        .digest;
    let name = Name::new("lib:lib-v0.2.0");
    store.name(&name, &moved, Some(index)).unwrap();
    let calls_before = store.calls().len();

    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::Differed {
            artifact: notes.meta.clone(),
            first: Some(other),
            now: Digest::of(lib_notes(&world).as_bytes()),
        }
    );
    let again = store.calls()[calls_before..].to_vec();
    assert!(
        again
            .iter()
            .all(|c| matches!(c.op, StoreOp::Resolve | StoreOp::Read)),
        "{again:?}"
    );
    assert_eq!(store.resolve(&name).unwrap(), moved);
}

#[test]
fn a_version_published_before_notes_is_published_again_with_none_added() {
    let world = World::new();
    let first = published_before_notes(&world);
    let ecosystems: Vec<String> = indexes(&world)
        .iter()
        .flat_map(|i| i.artifacts().iter().map(|a| a.meta.ecosystem().to_string()))
        .collect();
    assert_eq!(ecosystems, ["eco-a", "eco-b"]);
    let store = world.fakes.store.contents();
    let record = world
        .fakes
        .drive_store
        .published(Some(&ComponentName::new("lib")))
        .unwrap();
    assert_eq!(record.len(), 1);
    assert_eq!(record[0].notes, None);
    let calls_before = world.fakes.store.calls().len();

    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&second), version_of(&first));
    assert!(
        matches!(&second, Published::Version { notes: None, .. }),
        "{second:?}"
    );
    let json = serde_json::to_value(&second).unwrap();
    assert!(json.get("notes").is_none(), "{json}");
    let again = world.fakes.store.calls()[calls_before..].to_vec();
    assert!(
        again
            .iter()
            .all(|c| matches!(c.op, StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf)),
        "{again:?}"
    );
    assert_eq!(world.fakes.store.contents(), store);
    let now = world
        .fakes
        .drive_store
        .published(Some(&ComponentName::new("lib")))
        .unwrap();
    assert_eq!(now, record);
}

// Requirement: A publish records the policy its landing declares

/// The installation `name` of `component`, following its channel
/// `channel` and applied by `applied_by`.
pub(crate) fn installation(
    component: &str,
    name: &str,
    channel: &str,
    applied_by: Option<AppliedBy>,
) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        channel: ChannelId::new(
            Some(ComponentName::new(component)),
            ChannelName::new(channel),
        ),
        waits: false,
        approvers: vec![],
        target: None,
        applied_by,
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// `installation` as a declared policy names it.
fn named(installation: &DeclaredInstallation) -> PolicyInstallation {
    PolicyInstallation {
        component: installation.channel.component_name(),
        installation: installation.name.clone(),
        channel: installation.channel.name.clone(),
        applied_by: installation.applied_by.clone(),
        machine: None,
        address: None,
        agents: AgentRules::default(),
    }
}

#[test]
fn a_publish_of_one_component_records_the_whole_policy() {
    let world = World::new();
    let (srv, www) = (
        installation("lib", "srv", "beta", None),
        installation("web", "www", "stable", None),
    );
    world.fakes.policy.declares_at(&world.head, srv.clone());
    world.fakes.policy.declares_at(&world.head, www.clone());
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    let policy = publish.policy.expect("the policy was recorded");
    assert_eq!(policy.installations, [named(&srv), named(&www)]);
    assert_eq!(world.fakes.drive_store.policies_recorded(), [policy]);
}

/// The policy names what starts its publish: the record says it, and nothing
/// where the policy names nothing
/// (a-publish-names-what-runs-it-as-an-apply-does).
#[test]
fn the_policy_recorded_says_what_starts_a_publish() {
    for publish in [
        None,
        Some(StartedBy::Ci("github-actions".into())),
        Some(StartedBy::Kind("timber/publish".into())),
        Some(StartedBy::Schedule("launchd".into())),
    ] {
        let world = World::new();
        let srv = installation("lib", "srv", "beta", None);
        world.fakes.policy.declares_at(&world.head, srv);
        let release = ReleaseBinding {
            publish: publish.clone(),
            codebuild: None,
        };
        world.fakes.policy.releases_at(&world.head, release);
        let policy = world.publish(&world.ask_for("lib")).unwrap().policy;
        let policy = policy.expect("the policy was recorded");
        assert_eq!(policy.publish, publish);
        assert_eq!(world.fakes.drive_store.policies_recorded(), [policy]);
    }
}

/// The drive store refuses the landed policy: that is the publish's policy, `lib` is published and recorded
/// as it would be otherwise, and no refusal of an act is recorded.
#[test]
fn a_policy_the_store_refuses_stops_no_component() {
    let world = World::new();
    world.fakes.drive_store.fault_recording(
        Recording::Policy,
        Fault::Refused("the store takes no policy now".into()),
        Times::UntilHealed,
    );
    world.made_at(&world.head, &LIB);
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    let Err(SeamError::Refused(refusal)) = &publish.policy else {
        panic!("the policy answered {:?}", publish.policy)
    };
    assert_eq!(refusal.source.seam, Seam::DriveStore);
    let words = publish.policy.as_ref().unwrap_err().to_string();
    assert!(words.contains("the store takes no policy now"), "{words}");
    let [(component, Ok(published))] = publish.components.as_slice() else {
        panic!("{:?}", publish.components)
    };
    assert_eq!(component, &ComponentName::new("lib"));
    let (version, _) = version_of(published);
    assert_eq!(version, &Version::new("0.2.0"));
    let held = world.fakes.drive_store.published(None).unwrap();
    assert_eq!(held.len(), 1);
    assert_eq!(&held[0].version, version);
    assert_eq!(world.fakes.drive_store.policies_recorded(), []);
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
}

/// A signer listed by a key, which may make claims of `kind`.
fn keyed(id: &str, kind: ClaimKind) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("ssh-ed25519 {id}"),
        kinds: vec![kind],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

fn lib(name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new(name))
}

/// The claims each version requires, the channels in force and their
/// gates recorded by a publish, before the version's publish and with
/// it (a-stores-gate-records-use-the-gates-words, 65, 136).
#[test]
fn a_publish_records_each_channels_gate() {
    let world = World::new();
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Verdict,
                check: Some(Check::new("test")),
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![keyed(world::LANDING, ClaimKind::Verdict)],
                asked_of: AskedOf::Every,
            }],
        },
    );
    world.fakes.policy.require(
        Audience::Channel(lib("stable")),
        Required::Channel {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Review,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![keyed("qa", ClaimKind::Review)],
                asked_of: AskedOf::Every,
            }],
            promotes_from: Some(ChannelName::new("beta")),
            promoted_by: vec![],
            approvers: Approvers::Named(vec![Team::new("@release")]),
        },
    );
    world.made_at(&world.head, &LIB);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (version, _) = version_of(&published);
    assert_eq!(version, &Version::new("0.2.0"));

    let recorded: Vec<Value> = world
        .fakes
        .drive_store
        .calls()
        .into_iter()
        .filter(|c| c.op == DriveStoreOp::Record)
        .map(|c| c.given["record"].clone())
        .collect();
    let at = |kind: &str| recorded.iter().position(|r| r["record"] == kind);
    assert!(
        at("policy") < at("publish") && at("policy").is_some(),
        "the policy was not recorded before the publish of 0.2.0: {recorded:?}"
    );

    let policies = world.fakes.drive_store.policies_recorded();
    let [policy] = policies.as_slice() else {
        panic!("not one policy recorded: {policies:?}")
    };
    let verdict = PolicyClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new("test")),
        installation: None,
        signers: vec![SignerId::new(world::LANDING)],
        suite: None,
        soak_time: None,
    };
    assert_eq!(
        policy.channels,
        [PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new("stable"),
            promotes_from: Some(ChannelName::new("beta")),
            after: vec![],
            policy: Some(PromotionPolicy::Manual),
            require: vec![
                verdict,
                PolicyClaim {
                    kind: ClaimKind::Review,
                    check: None,
                    installation: None,
                    signers: vec![SignerId::new("qa")],
                    suite: None,
                    soak_time: None,
                },
            ],
            approvers: vec![Team::new("@release")],
            followers_see: vec![],
        }]
    );
}

/// A revision that declares no acceptance requires no claim of an auto
/// `beta` that names no approver: its gate is recorded auto, requiring
/// nothing and naming no one
/// (each-check-of-a-move-works-out-the-acceptance).
#[test]
fn a_publish_with_no_acceptance_records_beta_requiring_nothing() {
    let world = World::new();
    world.fakes.policy.require(
        Audience::Channel(lib("beta")),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    world.fakes.policy.auto(&lib("beta"), false);
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    let policy = publish.policy.expect("the policy was recorded");
    assert_eq!(
        policy.channels,
        [PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new("beta"),
            promotes_from: None,
            after: vec![],
            policy: Some(PromotionPolicy::Auto),
            require: vec![],
            approvers: vec![],
            followers_see: vec![],
        }]
    );
    assert_eq!(world.fakes.drive_store.policies_recorded(), [policy]);
}

// Requirement: A landing that leaves a component as its newest tag holds it makes no version

/// The world whose head is a housekeeping commit on `lib`, published as
/// `lib`'s prerelease `0.1.1-pre.1`, its name claimed at the head.
fn prereleased() -> World {
    let world = World::with_head(world::POLICY, "chore: lib's build");
    match world.publish_one(&world.ask()).unwrap() {
        Published::Version { tag, revision, .. } => {
            assert_eq!((tag.as_str(), &revision), ("lib-v0.1.1-pre.1", &world.head));
        }
        other => panic!("lib was not versioned: {other:?}"),
    }
    world
}

/// What a publish of `revision` answered, each component by its name.
fn answered_at(world: &World, revision: &Revision) -> Vec<(String, SeamResult<Published>)> {
    let ask = Ask {
        revision: revision.clone(),
        ..world.ask()
    };
    world
        .publish(&ask)
        .expect("the publish answered")
        .components
        .into_iter()
        .map(|(component, answer)| (component.to_string(), answer))
        .collect()
}

/// The tag a component's answer names as its version.
fn tag_of(answer: &SeamResult<Published>) -> &str {
    match answer {
        Ok(Published::Version { tag, .. }) => tag,
        other => panic!("not versioned: {other:?}"),
    }
}

/// A landing after `lib`'s prerelease that changes none of `lib`'s paths
/// makes no version of it, says it is unchanged since that prerelease,
/// claims no name, and goes on to version `web`, whose paths it changed;
/// before, it derived `lib-v0.1.1-pre.1` again and the history refused
/// the name (a-components-paths-hold-every-file-its-release-is-built-from).
#[test]
fn a_landing_that_leaves_a_component_as_its_newest_version_makes_none_of_it_and_goes_on() {
    let world = prereleased();
    let site = world.next_touching("docs: the site", &["site"]);
    let lib_tags = world.repo.tags(Some("lib-v*"));

    let answered = answered_at(&world, &site);
    let names: Vec<&str> = answered.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(names, ["lib", "web"]);
    assert_eq!(
        answered[0].1,
        Ok(Published::Unchanged {
            component: ComponentName::new("lib"),
            last: Some("lib-v0.1.1-pre.1".into()),
        })
    );
    assert_eq!(tag_of(&answered[1].1), "web-v0.1.1-pre.1");
    assert_eq!(
        world.repo.tags(Some("lib-v*")),
        lib_tags,
        "lib's tags moved"
    );
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);

    // The one component asked for is answered the same.
    let lib = world
        .publish_one(&Ask {
            revision: site.clone(),
            ..world.ask_for("lib")
        })
        .unwrap();
    assert_eq!(&Ok(lib), &answered[0].1);
}

/// A landing that changes none of `lib`'s paths since its newest tag,
/// whose version no record names and the bound store does not hold
/// because the publish at the tag stopped after its claim, refuses `lib` naming the tag and its
/// revision, records the refusal, claims no name, and goes on to version
/// `web` (a-gate-check-fails-what-it-cannot-read).
#[test]
fn a_newest_tag_whose_version_the_store_lacks_refuses_the_component_naming_it() {
    let world = World::with_head(world::POLICY, "chore: lib's build");
    world.repo.tag("lib-v0.1.1-pre.1", &world.head);
    let site = world.next_touching("docs: the site", &["site"]);
    let lib_tags = world.repo.tags(Some("lib-v*"));

    let answered = answered_at(&world, &site);
    let names: Vec<&str> = answered.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(names, ["lib", "web"]);
    let words = answered[0].1.as_ref().unwrap_err().to_string();
    let refusal = refused(answered[0].1.clone());
    assert_eq!(
        refusal.why,
        Why::Unpublished {
            name: "lib-v0.1.1-pre.1".into(),
            revision: world.head.clone(),
        }
    );
    assert!(words.contains("lib-v0.1.1-pre.1"), "{words}");
    assert!(words.contains(world.head.as_str()), "{words}");
    assert_eq!(tag_of(&answered[1].1), "web-v0.1.1-pre.1");
    assert_eq!(
        world.repo.tags(Some("lib-v*")),
        lib_tags,
        "lib's tags moved"
    );

    let recorded = world.fakes.drive_store.refusals_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].component, Some(ComponentName::new("lib")));
    assert_eq!(recorded[0].version, Some(Version::new("0.1.1-pre.1")));
    assert_eq!(recorded[0].revision.as_ref(), Some(&site));
    assert_eq!(recorded[0].words, words);

    // A publish of the tag's revision finishes the version, and the
    // landing after it is then unchanged since it.
    assert_eq!(tag_of(&world.publish_one(&world.ask())), "lib-v0.1.1-pre.1");
    let lib = world
        .publish_one(&Ask {
            revision: site.clone(),
            ..world.ask_for("lib")
        })
        .unwrap();
    assert!(matches!(lib, Published::Unchanged { .. }), "{lib:?}");
}

/// `lib`'s newest tag `lib-v0.1.1-pre.1` at the head, no version of it
/// held anywhere, and a landing after it that changes only `web`'s paths.
fn claimed() -> (World, Revision) {
    let world = World::with_head(world::POLICY, "chore: lib's build");
    world.repo.tag("lib-v0.1.1-pre.1", &world.head);
    let site = world.next_touching("docs: the site", &["site"]);
    (world, site)
}

/// The publish record of `lib`'s `0.1.1-pre.1` at `revision`, naming a
/// store no binding opens.
fn record_elsewhere(world: &World, revision: &Revision) {
    world
        .fakes
        .drive_store
        .record(&Record::Publish(timber_seams::Publish {
            component: ComponentName::new("lib"),
            version: Version::new("0.1.1-pre.1"),
            tag: "lib-v0.1.1-pre.1".into(),
            revision: revision.clone(),
            branch: world.main.clone(),
            index: Digest::of(b"the index of 0.1.1-pre.1"),
            store: Source::new(Seam::Store, "registry ghcr.io/acme/before"),
            notes: None,
            link: None,
            outputs: vec![],
        }))
        .unwrap();
}

/// What a publish of `lib` alone at `revision` answers.
fn lib_at(world: &World, revision: &Revision) -> SeamResult<Published> {
    world.publish_one(&Ask {
        revision: revision.clone(),
        ..world.ask_for("lib")
    })
}

fn unchanged_since_the_tag() -> SeamResult<Published> {
    Ok(Published::Unchanged {
        component: ComponentName::new("lib"),
        last: Some("lib-v0.1.1-pre.1".into()),
    })
}

/// A version published before the drive's registry changed is known by
/// its record, and no store is asked for its name
/// (a-published-version-stays-where-it-was-published).
#[test]
fn a_component_whose_newest_version_is_recorded_in_another_registry_is_unchanged() {
    let (world, site) = claimed();
    record_elsewhere(&world, &world.head);
    assert_eq!(lib_at(&world, &site), unchanged_since_the_tag());
    assert_eq!(world.fakes.store.calls(), [], "the bound store was asked");
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
}

/// A record of the tag's name at another revision is no record of the
/// tag: the bound store is asked, and lacks it.
#[test]
fn a_record_of_the_newest_tags_name_at_another_revision_is_none_of_it() {
    let (world, site) = claimed();
    record_elsewhere(&world, &site);
    assert_eq!(
        refused(lib_at(&world, &site)).why,
        Why::Unpublished {
            name: "lib-v0.1.1-pre.1".into(),
            revision: world.head.clone(),
        }
    );
    assert_eq!(
        world::resolved_since(&world.fakes.store, 0),
        ["lib:lib-v0.1.1-pre.1", "lib-v0.1.1-pre.1"]
    );
}

/// A tag with no record is published where the bound store holds its
/// version, under the component's name or under the bare tag.
#[test]
fn a_newest_tag_with_no_record_is_published_under_either_name_the_bound_store_holds() {
    for name in ["lib:lib-v0.1.1-pre.1", "lib-v0.1.1-pre.1"] {
        let (world, site) = claimed();
        let index = world.fakes.store.put_bytes(b"its index").unwrap().digest;
        world
            .fakes
            .store
            .name(&Name::new(name), &index, None)
            .unwrap();
        assert_eq!(lib_at(&world, &site), unchanged_since_the_tag(), "{name}");
        assert_eq!(world.fakes.drive_store.publishes_recorded(), []);
    }
}

/// A drive store that cannot be read is the component's answer, never a
/// tag with no record, though the bound store holds the version.
#[test]
fn a_drive_store_that_cannot_be_read_is_the_unchanged_components_answer() {
    let world = prereleased();
    let site = world.next_touching("docs: the site", &["site"]);
    // The first reading says whether the store moved, and answers.
    world.fakes.drive_store.fault(
        DriveStoreOp::Published,
        Fault::Unreadable("no route to the store".into()),
        Times::AfterNext,
    );
    let since = world.fakes.store.calls().len();
    match lib_at(&world, &site) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::DriveStore);
            assert_eq!(u.said.as_deref(), Some("no route to the store"));
        }
        other => panic!("not unreadable: {other:?}"),
    }
    assert_eq!(
        world::resolved_since(&world.fakes.store, since),
        [] as [&str; 0]
    );
}

/// A landing after `lib`'s prerelease that changes `lib`'s paths takes
/// the next name, numbered by every commit on them since the last
/// release.
#[test]
fn a_landing_that_changes_a_component_after_its_prerelease_takes_the_next_name() {
    let world = prereleased();
    let again = world.next("chore: lib again");
    let answered = answered_at(&world, &again);
    let names: Vec<&str> = answered.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(names, ["lib"]);
    assert_eq!(tag_of(&answered[0].1), "lib-v0.1.1-pre.2");
}

// Requirement: A publish reads its declarations after its policy, at the
// revision whose gate judged its landing

/// `world`'s head landed, its landing naming the start as the revision
/// whose gate judged it.
fn judged_at_the_start(world: &World) {
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
}

/// Each revision the policy's declarations were asked at, in order.
fn declarations_asked(world: &World) -> Vec<String> {
    world
        .fakes
        .policy
        .calls()
        .iter()
        .filter(|c| c.op == PolicyOp::Declarations)
        .map(|c| c.given["revision"].as_str().unwrap().to_string())
        .collect()
}

/// The outputs of the one version `publish` offers, each once.
fn outputs_of(publish: &Publish) -> Vec<&str> {
    match &publish.components[..] {
        [(_, Ok(Published::Version { artifacts, .. }))] => {
            artifacts.iter().map(|a| a.output.as_str()).collect()
        }
        other => panic!("not one version: {other:?}"),
    }
}

/// `lib` with the output `lib-pack` alone, and `web` as the world has it.
fn lib_packed_alone() -> timber_seams::Declarations {
    let mut declared = world::two_components();
    declared.components[0].outputs = vec![output("lib-pack")];
    declared
}

#[test]
fn the_policy_is_recorded_before_the_declarations_are_read_at_the_judging_revision() {
    let world = World::new();
    judged_at_the_start(&world);
    let publish = world.publish(&world.ask()).unwrap();

    let asked = world.fakes.policy.calls();
    let at = asked
        .iter()
        .position(|c| c.op == PolicyOp::Declarations)
        .expect("the declarations were asked");
    let before: Vec<PolicyOp> = asked[..at].iter().map(|c| c.op).collect();
    assert!(before.contains(&PolicyOp::Channels), "{before:?}");
    assert!(before.contains(&PolicyOp::Installations), "{before:?}");
    assert!(
        asked[..at]
            .iter()
            .all(|c| c.given["revision"] == world.head.as_str()),
        "{asked:?}"
    );
    assert_eq!(declarations_asked(&world), [world.start.as_str()]);

    let recorded: Vec<Value> = world
        .fakes
        .drive_store
        .calls()
        .into_iter()
        .filter(|c| c.op == DriveStoreOp::Record)
        .map(|c| c.given["record"]["record"].clone())
        .collect();
    assert_eq!(recorded, ["policy", "publish"]);
    let declarations = publish.declarations.unwrap();
    assert_eq!(
        (
            &declarations.revision,
            declarations.named,
            &declarations.landed
        ),
        (&world.start, true, &world.head)
    );
}

#[test]
fn the_policy_recorded_is_the_landings_own_and_not_its_judging_revisions() {
    let world = World::new();
    judged_at_the_start(&world);
    let srv = installation("lib", "srv", "beta", None);
    world.fakes.policy.declares_at(&world.head, srv.clone());
    let policy = world.publish(&world.ask()).unwrap().policy.unwrap();
    assert_eq!(policy.revision, world.head);
    assert_eq!(policy.installations, [named(&srv)]);
    assert_eq!(world.fakes.drive_store.policies_recorded(), [policy]);
}

// Requirement: A version needs only the tables that it uses

/// `stable` of `lib` is in force at the judging revision alone, where its
/// policy cannot be read however often it is asked.
#[test]
fn a_landing_that_mends_a_channels_table_is_published() {
    let world = World::new();
    judged_at_the_start(&world);
    let stable = Audience::Channel(lib("stable"));
    let required = Required::Channel {
        claims: vec![required(ClaimKind::Review, "qa")],
        promotes_from: None,
        promoted_by: vec![],
        approvers: Approvers::NoneNamed(vec![]),
    };
    let policy = &world.fakes.policy;
    policy.require_at(&world.start, stable.clone(), required);
    policy.cannot_read(stable, "bad table");
    let publish = world.publish(&world.ask()).unwrap();
    assert!(!outputs_of(&publish).is_empty());
    assert_eq!(publish.policy.unwrap().revision, world.head);
}

#[test]
fn what_each_version_requires_that_cannot_be_read_is_the_components_answer() {
    let world = World::new();
    world
        .fakes
        .policy
        .cannot_read(Audience::Acceptance, "bad table");
    let before = world.repo.tags(None);
    let Err(SeamError::Unreadable(not)) = world.publish_one(&world.ask_for("lib")) else {
        panic!("a version was published")
    };
    assert_eq!(not.said.as_deref(), Some("bad table"));
    assert_eq!(world.repo.tags(None), before);
}

#[test]
fn a_bolts_opening_landing_is_published_under_the_revision_of_main_it_was_cut_from() {
    let world = World::new();
    let bolt = timber_seams::Branch::new("bolt/grow");
    world
        .fakes
        .landing
        .land_judged(&bolt, &world.head, &world.start);
    let publish = world
        .publish(&Ask {
            branch: bolt,
            ..world.ask()
        })
        .expect("the publish was refused");
    assert_eq!(declarations_asked(&world), [world.start.as_str()]);
    assert_eq!(publish.declarations.unwrap().revision, world.start);
}

/// `release/1.x` landed the head, and makes no version: the publish reads no
/// policy and makes no tag, and nothing is built, packed or put.
#[test]
fn a_publish_of_a_branch_that_is_neither_the_default_one_nor_a_bolt_makes_nothing() {
    let world = World::new();
    let release = timber_seams::Branch::new("release/1.x");
    world.fakes.landing.land(&release, &world.head);
    let (tags, held) = (world.repo.tags(None), world.fakes.store.contents());
    let builds = world.fakes.build.calls().len();
    let answer = world.publish(&Ask {
        branch: release,
        ..world.ask()
    });
    let Err(SeamError::Refused(not)) = answer else {
        panic!("answered {answer:?}")
    };
    assert_eq!(
        not.said.as_deref(),
        Some("Timber makes versions of main and of bolts. release/1.x is neither.")
    );
    assert_eq!(declarations_asked(&world), Vec::<String>::new());
    assert_eq!(world.repo.tags(None), tags);
    assert_eq!(world.fakes.store.contents(), held);
    assert_eq!(world.fakes.build.calls().len(), builds);
}

/// A bolt's version holds the bolt's whole name, so one that the store cannot
/// hold is refused before a tag, a build or a write.
#[test]
fn a_bolts_version_longer_than_the_store_holds_claims_no_tag() {
    let world = World::new();
    let long = timber_seams::Branch::new(format!("bolt/{}", "grow-".repeat(24)));
    let short = timber_seams::Branch::new("bolt/grow");
    for bolt in [&long, &short] {
        world.fakes.landing.land(bolt, &world.start);
        world.fakes.landing.land(bolt, &world.head);
    }
    world.fakes.store.longest_name(110);
    let ask = |bolt: &timber_seams::Branch| Ask {
        branch: bolt.clone(),
        ..world.ask_for("lib")
    };
    let (tags, held) = (world.repo.tags(None), world.fakes.store.contents());
    let builds = world.fakes.build.calls().len();
    let Err(SeamError::Refused(not)) = world.publish_one(&ask(&long)) else {
        panic!("a version that the store cannot hold was published")
    };
    let said = not.said.unwrap();
    assert!(said.contains("past the 110 a name holds"), "{said}");
    let way_out = format!("holds the name of {long}: land its work on a bolt with a shorter name");
    assert!(said.contains(&way_out), "{said}");
    assert_eq!(world.repo.tags(None), tags);
    assert_eq!(world.fakes.store.contents(), held);
    assert_eq!(world.fakes.build.calls().len(), builds);

    assert!(world.publish_one(&ask(&short)).is_ok());
}

#[test]
fn a_landing_that_names_no_judging_revision_is_published_under_its_own() {
    let world = World::new();
    let publish = world.publish(&world.ask()).unwrap();
    assert_eq!(declarations_asked(&world), [world.head.as_str()]);
    let declarations = publish.declarations.unwrap();
    assert_eq!(declarations.revision, world.head);
    assert!(!declarations.named);
}

#[test]
fn an_output_that_a_landing_adds_is_first_carried_by_the_next_landings_version() {
    let world = World::new();
    judged_at_the_start(&world);
    world
        .fakes
        .policy
        .declares_at_revision(&world.start, lib_packed_alone());
    let publish = world.publish(&world.ask()).unwrap();
    assert_eq!(outputs_of(&publish), ["lib-pack"]);

    let next = world.next("feat: lib grows again");
    world
        .fakes
        .landing
        .land_judged(&world.main, &next, &world.head);
    let publish = world
        .publish(&Ask {
            revision: next,
            ..world.ask()
        })
        .unwrap();
    assert_eq!(outputs_of(&publish), LIB);
}

#[test]
fn the_second_entry_of_one_push_is_published_under_the_pushs_base() {
    let world = World::new();
    let base = world.head.clone();
    let first = world.next_touching("feat: the policy moves lib", &["site"]);
    let second = world.next("feat: lib grows again");
    let mut moved = world::two_components();
    moved.components[0].paths = vec!["elsewhere/**".into()];
    world.fakes.policy.declares_at_revision(&first, moved);
    for landed in [&first, &second] {
        world.fakes.landing.land_judged(&world.main, landed, &base);
    }
    let publish = world
        .publish(&Ask {
            revision: second,
            ..world.ask_for("lib")
        })
        .unwrap();
    assert_eq!(declarations_asked(&world), [base.as_str()]);
    assert_eq!(outputs_of(&publish), LIB);
}

#[test]
fn a_component_the_judging_revision_does_not_declare_is_absent_naming_that_revision() {
    let world = World::new();
    judged_at_the_start(&world);
    let mut web_alone = world::two_components();
    web_alone.components.remove(0);
    world
        .fakes
        .policy
        .declares_at_revision(&world.start, web_alone);
    match world.publish_one(&world.ask_for("lib")) {
        Err(SeamError::Absent(a)) => assert_eq!(
            a.what,
            format!("component lib in the policy at {}", world.start)
        ),
        other => panic!("not absent: {other:?}"),
    }
    nothing_offered(&world);
}

// Requirement: A judging revision with no policy file declares no component

#[test]
fn a_landing_that_adds_the_policy_file_publishes_no_component_and_records_its_policy() {
    let world = World::new();
    judged_at_the_start(&world);
    let srv = installation("lib", "srv", "beta", None);
    world.fakes.policy.declares_at(&world.head, srv);
    world.fakes.policy.declares_at_revision(
        &world.start,
        timber_seams::Declarations {
            lacks: Some(".config/timber.toml".into()),
            ..timber_seams::Declarations::one_component()
        },
    );
    let publish = world.publish(&world.ask()).unwrap();
    assert_eq!(publish.components, []);
    let declarations = publish.declarations.unwrap();
    assert_eq!(declarations.revision, world.start);
    assert_eq!(
        declarations.declares,
        Declares::Lacks(".config/timber.toml".into())
    );
    let policy = publish.policy.unwrap();
    assert_eq!(policy.revision, world.head);
    assert_eq!(world.fakes.drive_store.policies_recorded(), [policy]);
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
    nothing_offered(&world);
}

#[test]
fn a_landed_revision_with_no_policy_file_and_no_judging_revision_is_one_component() {
    let world = World::with_declared(
        world::UNDECLARED,
        timber_seams::Declarations {
            lacks: Some(".config/timber.toml".into()),
            ..world::undeclared()
        },
    );
    let publish = world.publish(&world.ask()).unwrap();
    assert_eq!(outputs_of(&publish), ["site"]);
    assert_eq!(publish.components[0].0.as_str(), "repository");
}

// Requirement: A publish answers its declarations, and its exit counts them

#[test]
fn declarations_that_cannot_be_read_publish_no_component_and_the_policy_stands() {
    let world = World::new();
    judged_at_the_start(&world);
    world.fakes.policy.fault(
        PolicyOp::Declarations,
        Fault::Unreadable("bad file".into()),
        Times::UntilHealed,
    );
    let publish = world.publish(&world.ask()).unwrap();
    match &publish.declarations {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some("bad file")),
        other => panic!("not unreadable: {other:?}"),
    }
    assert_eq!(publish.components, []);
    assert_eq!(publish.policy.unwrap().revision, world.head);
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
    nothing_offered(&world);
}

#[test]
fn declarations_refused_are_recorded_as_one_refusal_of_the_publish() {
    let world = World::new();
    judged_at_the_start(&world);
    world.fakes.policy.fault(
        PolicyOp::Declarations,
        Fault::Refused("the components lib and web declare one prefix".into()),
        Times::UntilHealed,
    );
    let publish = world.publish(&world.ask()).unwrap();
    assert!(
        matches!(&publish.declarations, Err(SeamError::Refused(_))),
        "{publish:?}"
    );
    assert_eq!(publish.components, []);
    assert_eq!(publish.policy.unwrap().revision, world.head);
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    let refusal = &refusals[0];
    assert_eq!(refusal.act, Act::Publish);
    assert_eq!(refusal.branch.as_ref(), Some(&world.main));
    assert_eq!(refusal.revision.as_ref(), Some(&world.head));
    assert!(refusal.words.contains("lib and web"), "{refusal:?}");
    nothing_offered(&world);
}

// Requirement: The index carries the publisher's layout policy

/// The layout line requiring the host's provenance, written at `at`
/// alone, where a publish of the head judged at the start reads or does
/// not read it.
fn layout_at(world: &World, at: &Revision) {
    judged_at_the_start(world);
    layout(world, vec![required(ClaimKind::Test, "gate")], true);
    world.fakes.policy.require_at(
        at,
        Audience::Layout,
        Required::Layout {
            claims: vec![required(ClaimKind::Provenance, HOST)],
            given: false,
            signers: vec![],
        },
    );
}

#[test]
fn a_layout_line_that_the_landing_adds_is_not_carried() {
    let world = World::new();
    layout_at(&world, &world.head);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(layout_policies(&world, &published), []);
}

#[test]
fn a_layout_line_of_the_judging_revision_is_carried_naming_the_landed_one() {
    let world = World::new();
    layout_at(&world, &world.start);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let carried = layout_policies(&world, &published);
    assert_eq!(carried.len(), 1, "{carried:?}");
    assert_eq!(carried[0].1.revision, world.head);
}

// Requirement: An older policy is read without the keys that timber does
// not know

/// The head's policy holds a key that timber does not know, and its landing
/// names no judging revision: the policy and the declarations are each
/// unreadable naming it, and nothing is claimed, offered or recorded.
#[test]
fn unknown_key_at_the_head_refuses_the_publish_and_claims_nothing() {
    let world = World::new();
    world::misspelled(&world.fakes.policy, &world.head);
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    names_aprovers(publish.policy.as_ref().map(drop));
    names_aprovers(publish.declarations.as_ref().map(drop));
    assert_eq!(publish.components, []);
    nothing_offered(&world);
    assert!(world.fakes.build.calls().is_empty(), "the build was asked");
    assert!(world.fakes.drive_store.published(None).is_err());
}

fn names_aprovers(answer: Result<(), &SeamError>) {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.said.as_ref().is_some_and(|s| s.contains("aprovers")))
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// The landing that adds such a key is published under its judging
/// revision, which holds none, and its own policy is answered unreadable
/// and recorded nowhere
/// (a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
#[test]
fn unknown_key_that_a_landing_adds_stops_its_policy_and_no_component() {
    let world = World::new();
    judged_at_the_start(&world);
    world::misspelled(&world.fakes.policy, &world.head);
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    names_aprovers(publish.policy.as_ref().map(drop));
    assert_eq!(outputs_of(&publish), LIB);
    assert_eq!(publish.unknown_keys, []);
    assert_eq!(world.fakes.drive_store.policies_recorded(), []);
}

/// The head published under a judging revision whose policy holds such a
/// key, its layout line too: the version carries the line, and the answer
/// names the key.
#[test]
fn unknown_key_at_the_judging_revision_is_left_out_and_named() {
    let world = World::new();
    layout_at(&world, &world.start);
    let keys = world::misspelled(&world.fakes.policy, &world.start);
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    assert_eq!(publish.unknown_keys, keys);
    assert_eq!(publish.policy.as_ref().unwrap().revision, world.head);
    let [(_, Ok(published))] = &publish.components[..] else {
        panic!("not one version: {publish:?}")
    };
    assert_eq!(layout_policies(&world, published).len(), 1);
}

/// An older revision whose policy holds such a key is published, and the
/// answer names the key; a publish of a clean policy names none.
#[test]
fn unknown_key_in_an_older_policy_is_named_beside_its_publish() {
    let world = World::new();
    let keys = world::misspelled(&world.fakes.policy, &world.head);
    let mended = world.next("fix: the key");
    let older = world.publish(&world.ask_for("lib")).unwrap();
    assert!(
        matches!(older.components[..], [(_, Ok(Published::Version { .. }))]),
        "{older:?}"
    );
    assert_eq!(older.unknown_keys, keys);
    let json = serde_json::to_value(&older).unwrap();
    assert_eq!(json["unknown_keys"][0]["key"], "aprovers", "{json}");
    assert_eq!(json["unknown_keys"][0]["revision"], world.head.as_str());

    let clean = world
        .publish(&Ask {
            revision: mended,
            ..world.ask_for("lib")
        })
        .unwrap();
    assert_eq!(clean.unknown_keys, []);
    let json = serde_json::to_value(&clean).unwrap();
    assert_eq!(json.get("unknown_keys"), None, "{json}");
}

// Requirement: A repeat publish takes a claim already made

/// `lib` published with the landing's verdicts on each output's build and a
/// layout line.
fn published_for_repeats() -> (World, Published) {
    let world = World::new();
    for o in ["lib-pack", "lib-docs"] {
        let build = world::build_of(o, &world.head);
        for check in ["test", "lint"] {
            world.verdict(check, &build, timber_seams::Outcome::Pass, world::LANDING);
        }
    }
    world.tasks_passed(&["lib-pack", "lib-docs"]);
    world.pushed(&["lib-pack", "lib-docs"]);
    layout(&world, vec![required(ClaimKind::Provenance, HOST)], false);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    (world, published)
}

/// A version published again carries one link and one layout policy, and the
/// answer names that link.
#[test]
fn claim_form_repeat_publish_signs_neither_the_link_nor_the_layout_policy_again() {
    let (world, published) = published_for_repeats();
    let (_, index) = version_of(&published);
    let held = world.fakes.store.claims_of(index).unwrap();
    let before = signs(&world);

    let again = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(signs(&world), before);
    assert_eq!(world.fakes.store.claims_of(index).unwrap(), held);
    assert_eq!(layout_policies(&world, &again).len(), 1);
    let [(envelope, link)] = <[_; 1]>::try_from(links(&world, &again)).unwrap();
    assert!(!link.verdicts.is_empty(), "the link names no verdict");
    assert_eq!(answered_link(&again).envelope, envelope.digest());
    assert_eq!(answered_link(&again), answered_link(&published));
}

/// A layout policy that requires other claims is no such policy: the
/// repeat signs its own.
#[test]
fn claim_form_repeat_publish_signs_a_layout_policy_of_other_claims() {
    let (world, _) = published_for_repeats();
    layout(&world, vec![required(ClaimKind::Review, "desk")], false);
    let again = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(layout_policies(&world, &again).len(), 2);
}

/// The drive's record rebuilt from the store takes the link that it holds.
#[test]
fn claim_form_repeat_record_takes_the_link_held() {
    let (world, published) = published_for_repeats();
    let anew = FakeDriveStore::new();
    let mut seams = world.fakes.seams();
    seams.drive_store = Box::new(anew.clone());
    timber_core::rebuild(
        &seams,
        &world.history(),
        &timber_core::RebuildAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            store: world::store(),
        },
    )
    .unwrap();
    let [(envelope, _)] = <[_; 1]>::try_from(links(&world, &published)).unwrap();
    let recorded = anew.published(Some(&ComponentName::new("lib"))).unwrap();
    let version = recorded.last().expect("the version is recorded");
    assert_eq!(version.link.as_ref(), Some(&envelope));
}

// Requirement: Each claim that timber signs names its repository

/// Each claim held on the version that `published` is, on its index and on
/// each artifact it names.
fn claims_held(world: &World, published: &Published) -> Vec<(Envelope, Claim)> {
    let (_, index) = version_of(published);
    let meta = index_meta(world, published);
    let mut on = vec![index.clone()];
    on.extend(meta.artifacts().iter().map(|a| a.digest.clone()));
    on.sort_unstable();
    on.dedup();
    on.iter()
        .flat_map(|digest| world.fakes.store.claims_of(digest).unwrap())
        .map(|envelope| {
            let claim = Claim::from_envelope(&envelope).unwrap();
            (envelope, claim)
        })
        .collect()
}

/// The claims signed so far.
fn signs(world: &World) -> usize {
    let calls = world.fakes.signer.calls();
    calls.iter().filter(|c| c.op == SignerOp::Sign).count()
}

fn at(address: &str) -> timber_seams::NamedRepository {
    timber_seams::NamedRepository::At(timber_seams::Address::parse(address).unwrap())
}

/// `lib` and `web` published of one landing: each build record, link and
/// layout policy names the repository and its own component, the build records
/// and the links the branch too.
#[test]
fn names_signed_for_two_components_of_one_landing_tell_them_apart() {
    let world = World::new();
    layout(&world, vec![required(ClaimKind::Provenance, HOST)], false);
    let revision = world.next_touching("feat: both grow", &["crates/lib", "site"]);
    for component in ["lib", "web"] {
        let ask = Ask {
            revision: revision.clone(),
            ..world.ask_for(component)
        };
        let published = world.publish_one(&ask).unwrap();
        let claims = claims_held(&world, &published);
        for kind in [
            ClaimKind::Provenance,
            ClaimKind::Link,
            ClaimKind::LayoutPolicy,
        ] {
            assert!(claims.iter().any(|(_, c)| c.kind == kind), "no {kind:?}");
        }
        for (_, claim) in &claims {
            assert_eq!(claim.names(), at(world::APP), "{claim:?}");
            assert_eq!(
                claim.names_component(),
                Some(ComponentName::new(component)),
                "{claim:?}"
            );
            if claim.kind != ClaimKind::LayoutPolicy {
                let source = format!("git+{}@refs/heads/main", world::APP);
                assert!(claim.body.to_string().contains(&source), "{claim:?}");
            }
        }
    }
}

/// A repository with no remote publishes, and each claim says that it has no
/// address.
#[test]
fn names_signed_with_no_address_say_that_there_is_none() {
    let world = World::new();
    world.is_at(None);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let claims = claims_held(&world, &published);
    assert!(!claims.is_empty());
    for (_, claim) in claims {
        let none = timber_seams::NamedRepository::NoAddress;
        assert_eq!(claim.names(), none, "{claim:?}");
        assert_eq!(claim.names_component(), Some(ComponentName::new("lib")));
    }
}

// Requirement: Each provenance names the policy that judged the version

/// The policy file at `revision` holds `text`; its digest.
fn policy_file(world: &World, revision: &Revision, text: &str) -> Digest {
    let policy = Digest::of(text.as_bytes());
    let over = timber_seams::SignedOver {
        policy: policy.clone(),
        ..timber_seams::SignedOver::nothing()
    };
    world.fakes.policy.signs_over(revision, over);
    policy
}

/// A landing that names its judging revision, or names none: every build
/// record of the version, the notes' among them, is in SLSA's layout and names
/// one policy, the file at the revision that the publish read its declarations
/// at, asked for once.
#[test]
fn names_lasting_policy_that_judged_the_version_is_in_every_build_record() {
    for judged in [true, false] {
        let world = World::new();
        let start = policy_file(&world, &world.start, "the judging revision's policy");
        let head = policy_file(&world, &world.head, "the version's own policy");
        if judged {
            judged_at_the_start(&world);
        }
        let published = world.publish_one(&world.ask_for("lib")).unwrap();
        let policy = if judged { start } else { head };
        let held = claims_held(&world, &published);
        let records = held.iter().filter(|(_, c)| c.kind == ClaimKind::Provenance);
        let mut read = 0;
        for (envelope, claim) in records {
            let statement: Value = serde_json::from_slice(&envelope.payload).unwrap();
            assert_eq!(statement["predicateType"], "https://slsa.dev/provenance/v1");
            assert_eq!(claim.revision, world.head);
            let named = timber_verify::provenance::policies(claim);
            assert_eq!(named, [Some(policy.clone())], "judged elsewhere: {judged}");
            read += 1;
        }
        assert_eq!(read, 3, "the two outputs' and the notes'");
        let asked = world.fakes.policy.calls();
        let asked = asked.iter().filter(|c| c.op == PolicyOp::SignedOver);
        assert_eq!(asked.count(), 1);
    }
}

/// A policy whose digest cannot be read stops the version before its name
/// is claimed and before anything is offered.
#[test]
fn names_lasting_policy_that_cannot_be_read_claims_no_version() {
    let world = World::new();
    world.fakes.policy.fault(
        PolicyOp::SignedOver,
        Fault::Unreadable("the file is locked".into()),
        Times::Once,
    );
    let not = world.publish_one(&world.ask_for("lib")).unwrap_err();
    assert!(not.to_string().contains("the file is locked"), "{not}");
    nothing_offered(&world);
}

// Requirement: A repeat publish signs again what does not count

/// A version published with no address and then with a remote has each claim
/// signed again beside the one that counts for nothing, and once.
#[test]
fn names_repeat_with_a_remote_signs_each_claim_again_once() {
    let world = World::new();
    layout(&world, vec![required(ClaimKind::Provenance, HOST)], false);
    world.is_at(None);
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let held = claims_held(&world, &first);

    world.is_at(Some(world::APP));
    let again = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&again), version_of(&first));
    let both = claims_held(&world, &again);
    assert_eq!(both.len(), 2 * held.len());
    let named = both.iter().filter(|(_, c)| c.names() == at(world::APP));
    let named: Vec<Digest> = named.map(|(envelope, _)| envelope.digest()).collect();
    assert_eq!(named.len(), held.len());
    assert!(named.contains(&answered_link(&again).envelope));

    let before = signs(&world);
    let third = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(signs(&world), before, "a third publish signed again");
    assert_eq!(answered_link(&third), answered_link(&again));
}
