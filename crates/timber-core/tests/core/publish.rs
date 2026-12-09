//! One landed revision turned into a version of each component it
//! publishes, over the fakes and a shared history.

use crate::world;
use std::cell::RefCell;
use std::rc::Rc;

use crate::world::{
    build_of, build_ops, by_host, eco, output, published_before_notes, version_of, Watched, World,
    HOST, LANDING,
};
use timber_core::carry::{Rooted, VersionCarried};
use timber_core::{
    answer_json, layout_policy_body, publish, Ask, Attached, Provenance, Published, BOUND, NOTES,
};
use timber_fakes::{
    BuildOp, FakeProjection, FakeStore, Fault, LandingOp, LedgerOp, PolicyOp, ProjectionOp,
    Recording, SignerOp, StoreOp, Times, NOW,
};
use timber_seams::Ledger as _;
use timber_seams::{
    moved_name, ChannelId, ChannelName, DeclaredEnvironment, DeclaredPolicy, EnvironmentName,
    MovedTo, PolicyEnvironment,
};
use timber_seams::{
    Act, AppliedBy, Artifact, AskedOf, Audience, Branch, BuildId, Claim, ClaimKind, ComponentName,
    Contents, Digest, EcosystemName, Envelope, Held, IndexMeta, Landing, Layout, Link, Manifest,
    Miss, Name, NamedSigner, Outcome, Output, PackAt, Packed, Pin, Pinned, Projection, Put, Range,
    Rendered, Request, Required, RequiredClaim, Requirement, Response, Seam, SeamError, SeamResult,
    SignerId, Source, Store, TargetProfile, Version, Why,
};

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
                StoreOp::PutBytes | StoreOp::PutArtifact | StoreOp::Attach | StoreOp::Name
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

fn no_pack(world: &World) {
    for (e, p) in &world.fakes.projections {
        assert_eq!(p.calls(), [], "the projection for {e} was asked");
    }
}

// Requirement: A publish refuses a revision not landed, before anything else

#[test]
fn a_revision_the_branch_has_not_landed_is_refused_and_nothing_is_read() {
    let world = World::new();
    let ask = Ask {
        branch: Branch::new("release"),
        ..world.ask()
    };
    let Err(SeamError::Refused(r)) = world.publish(&ask) else {
        panic!("a revision not landed was published")
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: Branch::new("release"),
            revision: world.head.clone(),
        }
    );
    assert_eq!(r.source.seam, Seam::Landing);
    assert_eq!(world.fakes.build.calls(), []);
    assert_eq!(world.fakes.signer.calls(), []);
    assert_eq!(world.fakes.store.calls(), []);
    no_pack(&world);
    let refusals = world.fakes.ledger.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    let refusal = &refusals[0];
    assert_eq!(refusal.act, timber_seams::Act::Publish);
    assert_eq!(refusal.branch, Some(Branch::new("release")));
    assert_eq!(refusal.revision, Some(world.head.clone()));
    assert_eq!(refusal.source.seam, Seam::Landing);
    assert_eq!(
        refusal.words,
        SeamError::Refused(r).to_string(),
        "the refusal's words are not the answer's"
    );
}

#[test]
fn a_landing_that_cannot_be_read_answers_its_own_words() {
    let world = World::new();
    world.fakes.landing.fault(
        LandingOp::Landed,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    let Err(SeamError::Unreadable(u)) = world.publish(&world.ask()) else {
        panic!("an unreadable landing was published past")
    };
    assert_eq!(u.said.as_deref(), Some("connection refused"));
    assert_eq!(u.source, Source::new(Seam::Landing, "fake"));
    assert_eq!(world.fakes.build.calls(), []);
    nothing_offered(&world);
}

#[test]
fn a_revision_not_landed_as_last_fetched_is_refused_saying_when_and_nothing_else_is_asked() {
    const WORDS: &str = "fatal: unable to access 'https://forge.example/repo.git/': \
                         Could not resolve host: forge.example\n";
    let world = World::new();
    let later = world.repo.touch("feat: lib again", &["crates/lib"]);
    world.fakes.landing.landed(&world.main, &later).unwrap();
    world.fakes.landing.land(&world.main, &later);
    world.fakes.landing.unreachable(WORDS);

    let ask = Ask {
        revision: later.clone(),
        ..world.ask()
    };
    let Err(SeamError::Refused(r)) = world.publish(&ask) else {
        panic!("a revision not landed as last fetched was published")
    };
    let Why::NotLandedAsFetched {
        branch,
        revision,
        fetched,
    } = &r.why
    else {
        panic!("{} is not a refusal as last fetched", r.why)
    };
    assert_eq!((branch, revision), (&world.main, &later));
    assert_eq!(*fetched, NOW, "{fetched}");
    assert_eq!(r.said.as_deref(), Some(WORDS));
    assert_eq!(r.source, Source::new(Seam::Landing, BOUND));
    let text = SeamError::Refused(r.clone()).to_string();
    assert!(
        text.contains("ask again once the landing's remote answers"),
        "{text}"
    );
    assert!(text.contains(WORDS), "{text}");

    assert_eq!(world.fakes.build.calls(), []);
    assert_eq!(world.fakes.signer.calls(), []);
    assert_eq!(world.fakes.store.calls(), []);
    assert_eq!(world.fakes.policy.calls(), []);
    let recorded = world.fakes.ledger.refusals_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].act, Act::Publish);
    assert_eq!(recorded[0].revision.as_ref(), Some(&later));
    assert_eq!(recorded[0].source, Source::new(Seam::Landing, BOUND));
    assert!(recorded[0].words.contains(WORDS), "{:?}", recorded[0].words);
    assert!(
        !world
            .fakes
            .ledger
            .calls()
            .iter()
            .any(|c| c.op != LedgerOp::Record),
        "a refused publish asked the keeper more than its record"
    );
    no_pack(&world);
}

#[test]
fn a_revision_landed_as_last_fetched_is_published_as_one_landed_on_the_remote() {
    let mut world = World::new();
    world.verdicts_for_every_output("test");
    world
        .fakes
        .landing
        .landed(&world.main, &world.head)
        .unwrap();
    world.fakes.landing.unreachable("fatal: remote hung up");
    let from_copy = world.publish(&world.ask()).unwrap();
    let read: Vec<serde_json::Value> = world
        .fakes
        .landing
        .calls()
        .into_iter()
        .skip(1)
        .map(|c| c.answer.unwrap()["read"].clone())
        .collect();
    assert!(
        !read.is_empty()
            && read
                .iter()
                .all(|r| r["kept"]["said"] == "fatal: remote hung up"),
        "the publish was not answered from the copy: {read:?}"
    );
    let held = world.fakes.store.contents();

    world.fakes = world.fakes_alike();
    world.verdicts_for_every_output("test");
    let from_remote = world.publish(&world.ask()).unwrap();
    assert!(world
        .fakes
        .landing
        .calls()
        .iter()
        .all(|c| c.answer.as_ref().unwrap()["read"] == "source"));
    assert_eq!(from_copy, from_remote);
    assert_eq!(world.fakes.store.contents(), held);
}

// Requirement: The core takes the declarations from the policy seam

/// A policy file declaring `web` alone, as the history holds it.
const WEB_ALONE: &str = "[[component]]\nname = \"web\"\noutputs = [\"site\"]\n\
                         paths = [\"site/**\"]\nprefix = \"web-v\"\n\
                         projections = { site = \"eco-a\" }\n";

#[test]
fn the_policys_declarations_are_used_over_the_historys_file() {
    let mut lib_alone = world::two_components();
    lib_alone.components.retain(|c| c.name.as_str() == "lib");
    lib_alone.projections.remove(&ComponentName::new("web"));
    let world = World::with_declared(WEB_ALONE, lib_alone);

    let publish = world.publish(&world.ask()).unwrap();
    let names: Vec<&str> = publish.components.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(names, ["lib"], "{publish:?}");
    let (version, _) = version_of(publish.components[0].1.as_ref().unwrap());
    assert_eq!(version, &Version::new("0.2.0"));
    let packed: Vec<String> = world.fakes.projections[&eco("eco-a")]
        .calls()
        .into_iter()
        .filter(|c| c.op == ProjectionOp::Pack)
        .map(|c| c.given["output"]["name"].as_str().unwrap().to_string())
        .collect();
    assert!(!packed.iter().any(|o| o == "site"), "web's site was packed");
    assert!(!world
        .fakes
        .store
        .contents()
        .names
        .keys()
        .any(|n| n.as_str().starts_with("web:")));
}

#[test]
fn the_declarations_are_asked_only_at_a_landed_revision() {
    let world = World::new();
    let ask = Ask {
        branch: Branch::new("release"),
        ..world.ask()
    };
    refused(
        world
            .publish(&ask)
            .map(|mut p| p.components.remove(0).1)
            .and_then(|a| a),
    );
    let declarations = |world: &World| -> Vec<String> {
        world
            .fakes
            .policy
            .calls()
            .into_iter()
            .filter(|c| c.op == PolicyOp::Declarations)
            .map(|c| c.given["revision"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(
        declarations(&world),
        Vec::<String>::new(),
        "the declarations were asked before the landing"
    );

    world.publish_one(&world.ask_for("lib")).unwrap();
    let asked = declarations(&world);
    assert!(!asked.is_empty(), "the declarations were never asked");
    assert!(
        asked.iter().all(|r| r == world.head.as_str()),
        "the declarations were asked at another revision: {asked:?}"
    );
}

#[test]
fn declarations_that_cannot_be_read_are_the_whole_answer() {
    let world = World::new();
    world.fakes.policy.fault(
        PolicyOp::Declarations,
        Fault::Unreadable("the policy is not well formed".into()),
        Times::UntilHealed,
    );
    let Err(SeamError::Unreadable(u)) = world.publish(&world.ask()) else {
        panic!("a publish went on past declarations that cannot be read")
    };
    assert_eq!(u.said.as_deref(), Some("the policy is not well formed"));
    assert_eq!(u.source, Source::new(Seam::Policy, "fake"));
    assert_eq!(world.fakes.build.calls(), []);
    assert_eq!(world.repo.tag_at("lib-v0.2.0"), None);
    no_pack(&world);
    nothing_offered(&world);
}

#[test]
fn the_core_names_no_policy_file() {
    fn sources(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, found);
            } else {
                found.push(path);
            }
        }
    }
    let mut files = Vec::new();
    sources(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(!files.is_empty());
    let naming: Vec<String> = files
        .iter()
        .filter(|f| {
            std::fs::read_to_string(f)
                .unwrap()
                .contains(".config/timber.toml")
        })
        .map(|f| f.display().to_string())
        .collect();
    assert_eq!(
        naming,
        Vec::<String>::new(),
        "a source of the core names the policy file"
    );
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

// Requirement: A publish names its components

#[test]
fn of_two_components_only_the_touched_one_is_published() {
    let world = World::new();
    let publish = world.publish(&world.ask()).unwrap();
    let names: Vec<&str> = publish.components.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(names, ["lib"]);
    let (version, _) = version_of(publish.components[0].1.as_ref().unwrap());
    assert_eq!(version, &Version::new("0.2.0"));
    assert!(indexes(&world)
        .iter()
        .all(|i| i.component() == &ComponentName::new("lib")));
    assert!(!world
        .fakes
        .store
        .contents()
        .names
        .keys()
        .any(|n| n.as_str().starts_with("web:")));
}

#[test]
fn a_component_nothing_touched_is_unchanged_and_nothing_is_offered() {
    let world = World::new();
    let answer = world.publish_one(&world.ask_for("web")).unwrap();
    assert_eq!(
        answer,
        Published::Unchanged {
            component: ComponentName::new("web"),
            last: Some("web-v0.1.0".into()),
        }
    );
    assert_eq!(world.fakes.build.calls(), []);
    no_pack(&world);
    nothing_offered(&world);
}

// Requirement: Each output names the projection that packs it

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

// Requirement: No component's tag enters a reserved space

/// The policy file profile refuses a prefix in a reserved space, and
/// the core answers its refusal whole.
#[test]
fn a_policy_that_refuses_its_declarations_derives_claims_and_offers_nothing() {
    let world = World::new();
    world.fakes.policy.fault(
        PolicyOp::Declarations,
        Fault::Refused("component lib: prefix \"artifact/lib-v\" enters artifact/".into()),
        Times::UntilHealed,
    );
    let Err(SeamError::Refused(r)) = world.publish(&world.ask()) else {
        panic!("a publish went on past declarations the policy refused")
    };
    assert_eq!(r.source.seam, Seam::Policy);
    assert!(r.said.as_deref().is_some_and(|s| s.contains("artifact/")));
    assert_eq!(world.fakes.build.calls(), []);
    assert_eq!(world.repo.tag_at("lib-v0.2.0"), None);
    assert_eq!(world.shared.tag_at("lib-v0.2.0"), None);
    assert!(matches!(
        world.fakes.ledger.published(None),
        Err(SeamError::Absent(_))
    ));
    no_pack(&world);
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

// Requirement: Every output is ensured in one asking and its outcome read

#[test]
fn every_output_is_ensured_in_one_asking_then_reported_before_any_pack() {
    let mut world = World::new();
    let build = world.fakes.build.clone();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let inner = world.fakes.projection(&eco("eco-a"));
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams.projections.insert(
        eco("eco-a"),
        Box::new(Watched {
            inner,
            watch: move || build_ops(&build),
            seen: seen.clone(),
        }),
    );
    publish(&seams, &history, &world.ask()).unwrap().components[0]
        .1
        .as_ref()
        .unwrap();

    let calls = world.fakes.build.calls();
    assert_eq!(
        calls.iter().map(|c| c.op).collect::<Vec<_>>(),
        [BuildOp::Ensure, BuildOp::Report, BuildOp::Report]
    );
    assert_eq!(
        calls[0].given["outputs"],
        serde_json::json!([
            { "output": "lib-pack", "task": null },
            { "output": "lib-docs", "task": null },
        ])
    );
    assert_eq!(
        seen.borrow()[0],
        [BuildOp::Ensure, BuildOp::Report, BuildOp::Report],
        "the first pack came before every output was reported"
    );
}

/// A projection over a fake that, at each render of cache entries,
/// keeps what the build had been asked by then.
struct Filling {
    inner: FakeProjection,
    build: timber_fakes::FakeBuild,
    seen: Rc<RefCell<Vec<Vec<BuildOp>>>>,
}

impl Projection for Filling {
    fn pack(
        &self,
        output: &Output,
        at: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        self.inner.pack(output, at, version)
    }

    fn render(&self, contents: Contents<'_>, at: &str) -> SeamResult<Rendered> {
        if matches!(contents, Contents::CacheEntries(_)) {
            self.seen.borrow_mut().push(build_ops(&self.build));
        }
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
}

#[test]
fn the_landings_cache_entries_are_rendered_before_the_one_ensure() {
    let mut world = World::new();
    world.verdicts_for_every_output("test");
    world.pushed(&["lib-pack", "lib-docs"]);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let history = world.history();
    let mut seams = world.fakes.seams();
    for e in ["eco-a", "eco-b"] {
        seams.projections.insert(
            eco(e),
            Box::new(Filling {
                inner: world.fakes.projection(&eco(e)),
                build: world.fakes.build.clone(),
                seen: seen.clone(),
            }),
        );
    }
    publish(&seams, &history, &world.ask_for("lib"))
        .unwrap()
        .components[0]
        .1
        .as_ref()
        .unwrap();

    assert_eq!(seen.borrow().len(), 4, "each entry through each projection");
    for asked in seen.borrow().iter() {
        assert_eq!(
            asked,
            &[],
            "an entry was rendered after the build was asked"
        );
    }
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

#[test]
fn an_output_the_build_could_not_make_refuses_the_version() {
    let world = declaring(|d| {
        d.components[0].outputs.push(output("lib-cli"));
        lib_projections(d).insert(output("lib-cli"), eco("eco-b"));
    });
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::Unmade {
            outputs: vec![output("lib-cli")]
        }
    );
    no_pack(&world);
    nothing_offered(&world);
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
    let recorded = world.fakes.ledger.refusals_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].act, Act::Publish);
    assert_eq!(recorded[0].component, Some(ComponentName::new("lib")));
    assert_eq!(recorded[0].version, Some(Version::new("0.2.0")));
    assert_eq!(recorded[0].revision.as_ref(), Some(&world.head));
    assert_eq!(recorded[0].words, words);
    assert_eq!(recorded[0].at, NOW);
    assert!(matches!(
        world.fakes.ledger.published(None),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_refused_publish_the_keeper_cannot_record_keeps_its_answer_with_the_keepers_words() {
    let world = declaring(|d| {
        d.components[0].outputs.push(output("lib-cli"));
        lib_projections(d).insert(output("lib-cli"), eco("eco-b"));
    });
    world.fakes.ledger.fault(
        LedgerOp::Record,
        Fault::Unreadable("disk full".into()),
        Times::UntilHealed,
    );
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::Unmade {
            outputs: vec![output("lib-cli")]
        }
    );
    let beside = r.unrecorded.expect("the keeper's words beside the refusal");
    assert!(beside.contains("disk full"), "{beside}");
}

// Requirement: An output is a pass only by the build and the landing together

#[test]
fn a_build_that_reports_a_failure_refuses_naming_the_output_and_outcome() {
    let world = World::new();
    world.made("lib-docs", Outcome::Fail);
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::NotPassed {
            output: output("lib-docs"),
            build: build_of("lib-docs", &world.head),
            outcome: Outcome::Fail,
        }
    );
    assert_eq!(r.source.seam, Seam::Build);
    nothing_offered(&world);
}

#[test]
fn only_a_failing_verdict_naming_the_build_refuses_it() {
    let world = World::new();
    world.verdict(
        "test",
        &build_of("lib-pack", &world.head),
        Outcome::Pass,
        LANDING,
    );
    world.verdict(
        "test",
        &build_of("lib-docs", &world.head),
        Outcome::Fail,
        LANDING,
    );
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::NotPassed {
            output: output("lib-docs"),
            build: build_of("lib-docs", &world.head),
            outcome: Outcome::Fail,
        }
    );
    assert_eq!(r.source.seam, Seam::Landing);
    no_pack(&world);
    nothing_offered(&world);
}

#[test]
fn a_landing_with_no_verdicts_offers_on_the_builds_pass_alone() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    assert_eq!(artifacts.len(), 2);
    for artifact in artifacts {
        let envelopes = world.fakes.store.contents().attached[&artifact.digest].clone();
        let claim = Claim::from_envelope(&envelopes[0]).unwrap();
        assert!(Provenance::of(&claim).unwrap().carried.is_empty());
    }
}

// Requirement: An output no verdict names is refused naming both

#[test]
fn a_build_the_landing_never_checked_is_refused_naming_every_identity() {
    let world = World::new();
    let other = timber_seams::BuildId::new("elsewhere");
    world.verdict(
        "test",
        &build_of("lib-pack", &world.head),
        Outcome::Pass,
        LANDING,
    );
    world.verdict("lint", &other, Outcome::Pass, LANDING);
    world.verdict("test", &other, Outcome::Pass, LANDING);
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::Unnamed {
            output: output("lib-docs"),
            build: build_of("lib-docs", &world.head),
            carried: vec![build_of("lib-pack", &world.head), other],
        }
    );
    nothing_offered(&world);
}

// Requirement: Where the landing carries verdicts, the outputs come from the store

/// The names the store was asked to resolve, in order.
fn resolved(world: &World) -> Vec<String> {
    world
        .fakes
        .store
        .calls()
        .into_iter()
        .filter(|c| c.op == StoreOp::Resolve)
        .map(|c| c.given["name"].as_str().unwrap().to_string())
        .collect()
}

/// Each cache entry a projection was asked to render, by ecosystem, the
/// place it was rendered at and its build identity.
fn filled(world: &World) -> Vec<(String, String, String)> {
    let mut filled = Vec::new();
    for (e, p) in &world.fakes.projections {
        for call in p.calls() {
            if call.op != ProjectionOp::Render {
                continue;
            }
            let at = call.given["at"].as_str().unwrap();
            for entry in call.given["contents"]["cache_entries"]
                .as_array()
                .into_iter()
                .flatten()
            {
                let build = entry["build"].as_str().unwrap();
                filled.push((e.to_string(), at.to_string(), build.to_string()));
            }
        }
    }
    filled
}

#[test]
fn both_entries_are_resolved_and_rendered_into_the_checkout_and_nothing_is_written() {
    let world = World::new();
    let (pack, docs) = (
        build_of("lib-pack", &world.head),
        build_of("lib-docs", &world.head),
    );
    world.verdict("test", &pack, Outcome::Pass, LANDING);
    world.verdict("test", &docs, Outcome::Pass, LANDING);
    world.pushed(&["lib-pack", "lib-docs"]);
    let names = world.fakes.store.contents().names;
    let since = world.fakes.store.calls().len();
    world.publish_one(&world.ask_for("lib")).unwrap();

    let at = world.repo.path.display().to_string();
    let mut expected = Vec::new();
    for e in ["eco-a", "eco-b"] {
        for build in [&pack, &docs] {
            expected.push((e.to_string(), at.clone(), build.to_string()));
        }
    }
    assert_eq!(filled(&world), expected);
    let cache: Vec<String> = resolved(&world)
        .into_iter()
        .filter(|n| n.starts_with("cache/"))
        .collect();
    assert_eq!(cache, [format!("cache/{pack}"), format!("cache/{docs}")]);
    for call in &world.fakes.store.calls()[since..] {
        if let StoreOp::Name = call.op {
            assert!(
                !call.given["name"].as_str().unwrap().starts_with("cache/"),
                "a cache name was moved: {call:?}"
            );
        }
    }
    let now = world.fakes.store.contents().names;
    for (name, digest) in &names {
        assert_eq!(now.get(name), Some(digest), "{name} moved");
    }
}

#[test]
fn a_failed_verdicts_build_identity_is_not_resolved() {
    let world = World::new();
    let (pack, docs) = (
        build_of("lib-pack", &world.head),
        build_of("lib-docs", &world.head),
    );
    world.verdict("test", &pack, Outcome::Pass, LANDING);
    world.verdict("test", &docs, Outcome::Fail, LANDING);
    world.pushed(&["lib-pack", "lib-docs"]);
    refused(world.publish_one(&world.ask_for("lib")));
    let cache: Vec<String> = resolved(&world)
        .into_iter()
        .filter(|n| n.starts_with("cache/"))
        .collect();
    assert_eq!(cache, [format!("cache/{pack}")]);
}

#[test]
fn a_landing_with_no_verdicts_fills_nothing() {
    let world = World::new();
    world.publish_one(&world.ask_for("lib")).unwrap();
    assert!(
        resolved(&world).iter().all(|n| !n.starts_with("cache/")),
        "{:?}",
        resolved(&world)
    );
    assert_eq!(filled(&world), []);
}

// Requirement: An output whose entry the store lacks refuses the version

#[test]
fn one_outputs_entry_missing_refuses_naming_it_with_no_tag_and_no_put() {
    let world = World::new();
    world.verdicts_for_every_output("test");
    world.pushed(&["lib-pack"]);
    let since = world.fakes.store.calls().len();
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(
        r.why,
        Why::NotInStore {
            output: output("lib-docs"),
            build: build_of("lib-docs", &world.head),
        }
    );
    assert_eq!(r.source.seam, Seam::Store);
    let written: Vec<StoreOp> = world.fakes.store.calls()[since..]
        .iter()
        .map(|c| c.op)
        .filter(|op| {
            matches!(
                op,
                StoreOp::PutBytes | StoreOp::PutArtifact | StoreOp::Attach | StoreOp::Name
            )
        })
        .collect();
    assert_eq!(written, [], "the store was offered something");
    assert_eq!(world.repo.tag_at("lib-v0.2.0"), None);
    assert_eq!(world.shared.tag_at("lib-v0.2.0"), None);
    for (e, p) in &world.fakes.projections {
        assert!(
            p.calls().iter().all(|c| c.op != ProjectionOp::Pack),
            "{e} packed"
        );
    }
}

#[test]
fn a_plain_branch_builds_on_the_publishing_host_with_no_entry_held() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    assert_eq!(artifacts.len(), 2);
    assert!(world
        .fakes
        .store
        .contents()
        .names
        .keys()
        .all(|n| !n.as_str().starts_with("cache/")));
}

// Requirement: The name is claimed after the outputs are judged and before anything is packed

#[test]
fn a_refused_version_claims_no_name() {
    let world = World::new();
    world.made("lib-pack", Outcome::Fail);
    refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(world.repo.tag_at("lib-v0.2.0"), None);
    assert_eq!(world.shared.tag_at("lib-v0.2.0"), None);
}

#[test]
fn the_name_is_claimed_before_the_first_pack_and_the_build_never_sees_it() {
    let mut world = World::new();
    let repo = world.repo.clone();
    let shared = world.shared.clone();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let inner = world.fakes.projection(&eco("eco-a"));
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams.projections.insert(
        eco("eco-a"),
        Box::new(Watched {
            inner,
            watch: move || (repo.tag_at("lib-v0.2.0"), shared.tag_at("lib-v0.2.0")),
            seen: seen.clone(),
        }),
    );
    publish(&seams, &history, &world.ask()).unwrap().components[0]
        .1
        .as_ref()
        .unwrap();
    let head = Some(world.head.to_string());
    assert_eq!(seen.borrow()[0], (head.clone(), head));
    for call in world.fakes.build.calls() {
        let given = call.given.to_string();
        assert!(
            !given.contains("0.2.0"),
            "the build was given the version: {given}"
        );
    }
}

// Requirement: Each artifact is packed, put and checked by its digest

#[test]
fn two_artifacts_are_put_each_under_its_own_digest() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { artifacts, .. } = published else {
        unreachable!()
    };
    let held = world.fakes.store.contents().held;
    let mut ecosystems = Vec::new();
    for artifact in &artifacts {
        let Held::Bytes(bytes) = &held[&artifact.bytes] else {
            panic!("no bytes under {}", artifact.bytes)
        };
        assert_eq!(Digest::of(bytes), artifact.bytes);
        let Held::Manifest(Manifest::Artifact { meta, layers }) = &held[&artifact.digest] else {
            panic!("no artifact under {}", artifact.digest)
        };
        assert_eq!(layers, std::slice::from_ref(&artifact.bytes));
        assert_eq!(meta.version(), &Version::new("0.2.0"));
        assert_eq!(meta.name(), &EcosystemName::new(artifact.output.as_str()));
        ecosystems.push(meta.ecosystem().clone());
    }
    assert_eq!(ecosystems, [eco("eco-a"), eco("eco-b")]);
}

/// A store that names every bytes it is given by another digest.
struct Misnaming(FakeStore);

impl Store for Misnaming {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        let mut put = self.0.put_bytes(bytes)?;
        put.digest = Digest::of(b"not these bytes");
        Ok(put)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.0.put_artifact(manifest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.0.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.0.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.0.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.0.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.0.read(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.0.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.0.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        at: &timber_seams::Digest,
    ) -> SeamResult<()> {
        self.0.remove_cache_entry(build, at)
    }
}

#[test]
fn a_store_that_names_bytes_wrongly_is_refused_naming_both() {
    let world = World::new();
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams.store = Box::new(Misnaming(world.fakes.store.clone()));
    let publish = publish(&seams, &history, &world.ask_for("lib")).unwrap();
    let r = refused(publish.components.into_iter().next().unwrap().1);
    let packed = world
        .fakes
        .store
        .calls()
        .into_iter()
        .find(|c| c.op == StoreOp::PutBytes)
        .unwrap()
        .given["bytes"]
        .clone();
    let bytes: Vec<u8> = serde_json::from_value(packed).unwrap();
    assert_eq!(
        r.why,
        Why::OtherBytes {
            expected: Digest::of(&bytes),
            answered: Digest::of(b"not these bytes"),
        }
    );
    assert_eq!(r.source, world::store());
    assert!(indexes(&world).is_empty());
    assert!(world.fakes.store.contents().names.is_empty());
}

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

// Requirement: Each artifact carries one provenance claim in the host's identity

#[test]
fn each_artifact_carries_one_provenance_signed_by_the_host() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { artifacts, .. } = published else {
        unreachable!()
    };
    for artifact in &artifacts {
        let envelopes = world.fakes.store.claims_of(&artifact.digest).unwrap();
        assert_eq!(envelopes.len(), 1);
        assert_eq!(envelopes[0].sole().unwrap().signer.as_str(), HOST);
        let claim = Claim::from_envelope(&envelopes[0]).unwrap();
        assert_eq!(claim.kind, ClaimKind::Provenance);
        assert_eq!(claim.subject, artifact.digest);
        assert_eq!(claim.revision, world.head);
        assert_eq!(
            claim.build,
            Some(build_of(artifact.output.as_str(), &world.head))
        );
        let provenance = Provenance::of(&claim).unwrap();
        assert_eq!(provenance.output, artifact.output);
        assert_eq!(provenance.outcome, Outcome::Pass);
    }
}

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
    assert_eq!(
        world
            .fakes
            .store
            .resolve(&Name::new("lib:lib-v0.2.0"))
            .unwrap_err(),
        SeamError::absent(&Source::new(Seam::Store, "fake"), "name lib:lib-v0.2.0")
    );
}

// Requirement: The landing's verdicts are carried as made

#[test]
fn the_verdicts_naming_a_build_are_carried_byte_for_byte() {
    let world = World::new();
    let pack = build_of("lib-pack", &world.head);
    let test = world.verdict("test", &pack, Outcome::Pass, LANDING);
    let lint = world.verdict("lint", &pack, Outcome::Pass, LANDING);
    world.verdict(
        "test",
        &build_of("lib-docs", &world.head),
        Outcome::Pass,
        LANDING,
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { artifacts, .. } = published else {
        unreachable!()
    };
    let envelope = &world.fakes.store.claims_of(&artifacts[0].digest).unwrap()[0];
    let provenance = Provenance::of(&Claim::from_envelope(envelope).unwrap()).unwrap();
    assert_eq!(provenance.carried.len(), 2);
    for (carried, verdict) in provenance.carried.iter().zip([&test, &lint]) {
        assert_eq!(carried.envelope, verdict.envelope);
        assert_eq!(carried.envelope.payload, verdict.envelope.payload);
        assert_eq!(carried.envelope.signatures, verdict.envelope.signatures);
        assert_eq!(carried.found.seam, Seam::Landing);
        assert_eq!(carried.found.revision, world.head);
        assert_eq!(carried.check, verdict.check);
    }
    let verdict_payloads = [&test.envelope.payload, &lint.envelope.payload];
    for envelopes in world.fakes.store.contents().attached.values() {
        for held in by_host(envelopes) {
            assert!(
                !verdict_payloads.contains(&&held.payload),
                "the host signed a verdict"
            );
        }
    }
    for call in world.fakes.signer.calls() {
        let kind = &call.given["claim"]["kind"];
        assert!(
            kind == "provenance" || kind == "link",
            "the host signed a claim of another kind: {kind}"
        );
    }
}

// Requirement: Attestations are held beside their digest

#[test]
fn every_envelope_signed_is_held_beside_its_subject_and_nowhere_else() {
    let world = World::new();
    world.verdicts_for_every_output("test");
    world.pushed(&["lib-pack", "lib-docs"]);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let signed: Vec<Envelope> = world
        .fakes
        .signer
        .calls()
        .into_iter()
        .filter(|c| c.op == SignerOp::Sign)
        .map(|c| serde_json::from_value(c.answer.unwrap()).unwrap())
        .collect();
    assert_eq!(
        signed.len(),
        4,
        "two outputs' provenance, the notes' claim and the link"
    );
    for envelope in &signed {
        let subject = Claim::from_envelope(envelope).unwrap().subject;
        assert!(world
            .fakes
            .store
            .claims_of(&subject)
            .unwrap()
            .contains(envelope));
    }
    // The record holds no envelope but the link, byte for byte the one
    // beside the index.
    let [held] = <[_; 1]>::try_from(world.fakes.ledger.published(None).unwrap()).unwrap();
    let link = held.link.clone().expect("the publish holds its link");
    assert!(world
        .fakes
        .store
        .claims_of(&held.index)
        .unwrap()
        .contains(&link));
    assert_eq!(
        Claim::from_envelope(&link).unwrap().kind,
        ClaimKind::Link,
        "the record's envelope is no link"
    );
    let text = serde_json::to_string(&timber_seams::Publish { link: None, ..held }).unwrap();
    assert!(!text.contains("payload"), "{text}");
    assert!(!text.contains("signature"), "{text}");
    for envelope in &signed {
        assert!(!text.contains(envelope.digest().as_str()), "{text}");
    }
}

// Requirement: Each artifact is named by its ecosystem, its name and its version

#[test]
fn each_artifact_is_named_at_the_index_beside_the_versions_name() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&published);
    let names = world.fakes.store.contents().names;
    for name in LIB_NAMES {
        assert_eq!(names.get(&Name::new(name)), Some(index), "{name}");
    }
}

#[test]
fn a_consumer_finds_the_artifact_by_its_name_and_version_alone() {
    let world = World::new();
    layout(&world, vec![required(ClaimKind::Provenance, HOST)], false);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&published);
    let pin = Pinned {
        name: EcosystemName::new("lib-pack"),
        version: Version::new("0.2.0"),
    };
    let found = timber_core::locate(&world.fakes.store, &eco("eco-a"), &pin)
        .unwrap()
        .unwrap();
    assert_eq!(&found.index, index);
    assert_eq!(found.artifact.meta.name(), &pin.name);
    assert_eq!(found.artifact.meta.version(), &pin.version);
    assert_eq!(layout_policies(&world, &published).len(), 1);
}

#[test]
fn every_publisher_names_the_artifact_alike() {
    let world = World::new();
    world.publish_one(&world.ask_for("lib")).unwrap();
    let elsewhere = world.fakes_alike();
    let history = world.history();
    let ask = Ask {
        store: Source::new(Seam::Store, "registry registry.example/acme/timber"),
        ..world.ask_for("lib")
    };
    publish(&elsewhere.seams(), &history, &ask).unwrap();
    let artifact_names = |store: &FakeStore| -> Vec<Name> {
        store
            .contents()
            .names
            .into_keys()
            .filter(|n| n.as_artifact().is_some())
            .collect()
    };
    let (here, there) = (
        artifact_names(&world.fakes.store),
        artifact_names(&elsewhere.store),
    );
    assert_eq!(here, there);
    assert_eq!(here.len(), 2);
    for name in &here {
        let text = name.as_str();
        for foreign in ["lib-v", "lib:", "layout", "registry", "acme"] {
            assert!(!text.contains(foreign), "{text} names {foreign}");
        }
    }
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

#[test]
fn a_make_the_store_refuses_is_answered_in_its_words_and_never_asked_again() {
    let world = World::new();
    let at = Digest::of(b"somewhere");
    let words = format!("{} is at {at}", LIB_NAMES[0]);
    world
        .fakes
        .store
        .fault(StoreOp::Name, Fault::Refused(words.clone()), Times::Once);
    let before = world.fakes.store.calls().len();
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert_eq!(r.said.as_deref(), Some(words.as_str()));
    assert_eq!(r.source, Source::new(Seam::Store, "fake"));
    assert_eq!(names_made(&world, before), [LIB_NAMES[0]]);
    assert!(world.fakes.store.resolve(&Name::new(LIB_NAMES[2])).is_err());
}

// Requirement: The index is offered last, then the version is named

/// What a store call put: the ecosystem of an artifact's manifest,
/// `index` for an index's, and nothing for any other call.
fn manifest_of(call: &timber_fakes::Call<StoreOp>) -> Option<String> {
    let manifest = call.given.get("manifest")?;
    match manifest.get("artifact") {
        Some(artifact) => artifact["meta"]["ecosystem"].as_str().map(str::to_string),
        None => Some("index".into()),
    }
}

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

#[test]
fn the_artifacts_and_their_attachments_come_before_the_index_and_the_names_after() {
    let world = World::new();
    world.publish_one(&world.ask_for("lib")).unwrap();
    let calls = world.fakes.store.calls();
    let order: Vec<(StoreOp, Option<String>)> = calls
        .iter()
        .filter(|c| c.op != StoreOp::Resolve)
        .map(|c| (c.op, manifest_of(c)))
        .collect();
    let put = |ecosystem: &str| (StoreOp::PutArtifact, Some(ecosystem.to_string()));
    assert_eq!(
        order,
        [
            (StoreOp::PutBytes, None),
            put("eco-a"),
            (StoreOp::PutBytes, None),
            put("eco-b"),
            (StoreOp::PutBytes, None),
            put("notes"),
            (StoreOp::Attach, None),
            (StoreOp::Attach, None),
            (StoreOp::Attach, None),
            put("index"),
            (StoreOp::ClaimsOf, None),
            (StoreOp::Attach, None),
            (StoreOp::Name, None),
            (StoreOp::Name, None),
            (StoreOp::Name, None),
        ]
    );
    assert_eq!(names_made(&world, 0), LIB_NAMES);
}

#[test]
fn a_publish_stopped_after_one_artifact_has_published_nothing() {
    let world = World::new();
    let history = world.history();
    let mut seams = world.fakes.seams();
    // The first output's bytes and artifact are put, then the second's
    // put fails.
    struct SecondFails(FakeStore, RefCell<u32>);
    impl Store for SecondFails {
        fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
            *self.1.borrow_mut() += 1;
            if *self.1.borrow() == 2 {
                return Err(SeamError::unreadable(
                    &Source::new(Seam::Store, "fake"),
                    "the put",
                    Some("connection refused".into()),
                ));
            }
            self.0.put_bytes(bytes)
        }
        fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
            self.0.put_artifact(manifest)
        }
        fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
            self.0.attach(subject, attestation)
        }
        fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
            self.0.claims_of(digest)
        }
        fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
            self.0.name(name, to, expected)
        }
        fn resolve(&self, name: &Name) -> SeamResult<Digest> {
            self.0.resolve(name)
        }
        fn read(&self, digest: &Digest) -> SeamResult<Held> {
            self.0.read(digest)
        }
        fn versions(
            &self,
            ecosystem: &timber_seams::Ecosystem,
            name: &timber_seams::EcosystemName,
        ) -> SeamResult<Vec<timber_seams::Version>> {
            self.0.versions(ecosystem, name)
        }
        fn cache_entries(
            &self,
        ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
            self.0.cache_entries()
        }
        fn remove_cache_entry(
            &self,
            build: &timber_seams::BuildId,
            at: &timber_seams::Digest,
        ) -> SeamResult<()> {
            self.0.remove_cache_entry(build, at)
        }
    }
    seams.store = Box::new(SecondFails(world.fakes.store.clone(), RefCell::new(0)));
    let publish = publish(&seams, &history, &world.ask_for("lib")).unwrap();
    let Err(SeamError::Unreadable(u)) = &publish.components[0].1 else {
        panic!("{publish:?}")
    };
    assert_eq!(u.said.as_deref(), Some("connection refused"));
    assert_eq!(
        world.fakes.store.contents().held.len(),
        2,
        "one artifact was put"
    );
    assert!(indexes(&world).is_empty());
    for name in LIB_NAMES {
        assert!(
            matches!(
                world.fakes.store.resolve(&Name::new(name)),
                Err(SeamError::Absent(_))
            ),
            "{name} names something"
        );
    }
    assert!(matches!(
        world.fakes.ledger.published(None),
        Err(SeamError::Absent(_))
    ));
}

// Requirement: A declared component's version is named with its component

#[test]
fn a_declared_components_version_is_named_with_its_component_and_no_bare_tag() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&published);
    let names = world.fakes.store.contents().names;
    assert_eq!(names.get(&Name::new("lib:lib-v0.2.0")), Some(index));
    assert!(!names.contains_key(&Name::new("lib-v0.2.0")), "{names:?}");

    let undeclared = World::with_policy(world::UNDECLARED);
    let published = undeclared.publish_one(&undeclared.ask()).unwrap();
    let (_, index) = version_of(&published);
    let names = undeclared.fakes.store.contents().names;
    assert_eq!(names.get(&Name::new("v0.1.0")), Some(index));
    assert!(!names.keys().any(|n| n.as_str().contains(':')), "{names:?}");
}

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
        !calls
            .iter()
            .any(|c| matches!(c.op, StoreOp::PutBytes | StoreOp::PutArtifact)),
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

#[test]
fn a_repository_with_no_remote_names_the_revision_and_no_repository() {
    let world = World::new();
    world.repo.config_unset("branch.main.remote");
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    assert!(matches!(published, Published::Version { .. }));
    let meta = index_meta(&world, &published);
    assert_eq!(meta.revision(), Some(&world.head));
    assert_eq!(meta.repository(), None);

    let local = World::new();
    let published = local.publish_one(&local.ask_for("lib")).unwrap();
    let meta = index_meta(&local, &published);
    assert_eq!(meta.revision(), Some(&local.head));
    assert_eq!(meta.repository(), None, "a local path names no owner");
}

#[test]
fn a_remotes_address_that_cannot_be_read_offers_nothing() {
    let world = World::new();
    addressed(&world, "https://example.com/acme/HERE.git");
    let config = world.repo.path.join(".git/config");
    let bytes = std::fs::read(&config).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    let mut unreadable = Vec::new();
    for (i, part) in text.split("HERE").enumerate() {
        if i > 0 {
            unreadable.push(0xff);
        }
        unreadable.extend_from_slice(part.as_bytes());
    }
    std::fs::write(&config, unreadable).unwrap();

    let Err(SeamError::Unreadable(u)) = world.publish_one(&world.ask_for("lib")) else {
        panic!("a remote's address that cannot be read was published past")
    };
    assert_eq!(u.what, "remote.origin.url");
    assert_eq!(world.repo.tag_at("lib-v0.2.0"), None);
    no_pack(&world);
    nothing_offered(&world);
}

// Requirement: A second publish of a revision ends at the same index

#[test]
fn the_same_revision_published_again_ends_at_the_same_index_and_writes_nothing() {
    let world = World::new();
    world.verdicts_for_every_output("test");
    world.pushed(&["lib-pack", "lib-docs"]);
    let first = world.publish(&world.ask()).unwrap();
    let store = world.fakes.store.contents();
    let tags = (world.repo.tags(None), world.shared.tags(None));
    let record = world.fakes.ledger.published(None).unwrap();
    let calls_before = world.fakes.store.calls().len();

    let second = world.publish(&world.ask()).unwrap();
    assert_eq!(second, first);
    assert_eq!(world.fakes.store.contents(), store);
    let again = world.fakes.store.calls()[calls_before..].to_vec();
    assert!(again
        .iter()
        .all(|c| matches!(c.op, StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf)));
    assert_eq!((world.repo.tags(None), world.shared.tags(None)), tags);
    assert_eq!(world.fakes.ledger.published(None).unwrap(), record);
}

#[test]
fn a_version_named_before_its_artifacts_were_gets_its_policy_then_its_names() {
    let world = World::new();
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&first);
    // As a publish before artifacts were named left it: the index and the
    // version's name, no artifact's name and no layout policy.
    for name in &LIB_NAMES[..2] {
        world.fakes.store.forget(&Name::new(*name));
    }
    let claims = vec![required(ClaimKind::Provenance, HOST)];
    layout(&world, claims.clone(), false);
    let before = world.fakes.store.calls().len();

    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(second, first);
    let writes: Vec<StoreOp> = world.fakes.store.calls()[before..]
        .iter()
        .map(|c| c.op)
        .filter(|op| !matches!(op, StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf))
        .collect();
    assert_eq!(
        writes,
        [StoreOp::Attach, StoreOp::Name, StoreOp::Name],
        "the layout policy, then each artifact's name, and nothing put"
    );
    assert_eq!(names_made(&world, before), &LIB_NAMES[..2]);
    let [(_, claim)] = <[_; 1]>::try_from(layout_policies(&world, &second)).unwrap();
    assert_eq!(claim.body, layout_policy_body(&claims));
    let names = world.fakes.store.contents().names;
    for name in LIB_NAMES {
        assert_eq!(names.get(&Name::new(name)), Some(index), "{name}");
    }
}

#[test]
fn a_projection_that_packs_differently_is_refused_and_the_name_stays() {
    let mut world = World::new();
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&first);
    let Published::Version { artifacts, .. } = &first else {
        unreachable!()
    };
    world.fakes.projection(&eco("eco-a")).unsteady();
    let calls_before = world.fakes.store.calls().len();

    let r = refused(world.publish_one(&world.ask_for("lib")));
    let Why::Differed {
        artifact,
        first: held,
        now,
    } = &r.why
    else {
        panic!("{r:?}")
    };
    assert_eq!(artifact.ecosystem(), &eco("eco-a"));
    assert_eq!(artifact.name(), &EcosystemName::new("lib-pack"));
    assert_eq!(held.as_ref(), Some(&artifacts[0].bytes));
    assert_ne!(now, &artifacts[0].bytes);
    let again = world.fakes.store.calls()[calls_before..].to_vec();
    assert!(
        again
            .iter()
            .all(|c| matches!(c.op, StoreOp::Resolve | StoreOp::Read)),
        "{again:?}"
    );
    assert_eq!(names_made(&world, calls_before), Vec::<String>::new());
    assert_eq!(
        world
            .fakes
            .store
            .resolve(&Name::new("lib:lib-v0.2.0"))
            .unwrap(),
        *index
    );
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

#[test]
fn the_entry_and_the_answer_name_the_store_as_the_ask_names_it() {
    let world = World::new();
    let store = Source::new(Seam::Store, "layout /srv/elsewhere/layout");
    let ask = Ask {
        store: store.clone(),
        ..world.ask_for("lib")
    };
    let Ok(Published::Version {
        store: answered, ..
    }) = world.publish_one(&ask)
    else {
        panic!("lib was not published")
    };
    assert_eq!(answered, store);
    let entries = world.fakes.ledger.published(None).unwrap();
    let kept: Vec<&Source> = entries.iter().map(|e| &e.store).collect();
    assert_eq!(kept, [&store]);
}

// Requirement: A publish offers and does nothing more

#[test]
fn a_publish_moves_no_channel_and_reaches_no_target() {
    let mut world = World::new();
    let target = world.fakes.target(&TargetProfile::new("fake"));
    world.publish_one(&world.ask_for("lib")).unwrap();
    let asked: Vec<LedgerOp> = world.fakes.ledger.calls().iter().map(|c| c.op).collect();
    assert_eq!(
        asked,
        [LedgerOp::Record, LedgerOp::Record],
        "a publish asked the keeper more than its policy's record and its publish's"
    );
    assert_eq!(records(&world), ["policy", "publish"]);
    assert_eq!(target.calls(), []);
    let signed: Vec<_> = world
        .fakes
        .signer
        .calls()
        .into_iter()
        .filter(|c| c.op == SignerOp::Sign)
        .map(|c| c.given["claim"]["kind"].clone())
        .collect();
    assert_eq!(
        signed,
        ["provenance", "provenance", "provenance", "link"],
        "a publish signed more than its provenance and its link"
    );
    let named: Vec<_> = world
        .fakes
        .store
        .calls()
        .into_iter()
        .filter(|c| c.op == StoreOp::Name)
        .collect();
    assert_eq!(named.len(), 3, "the two artifacts' names and the version's");
    assert_eq!(names_made(&world, 0), LIB_NAMES);
}

#[test]
fn a_publish_applies_no_environment_whatever_runs_it() {
    let mut world = World::new();
    let target = world.fakes.target(&TargetProfile::new("fake"));
    world.fakes.policy.declares_at(
        &world.head,
        timber_seams::DeclaredEnvironment {
            name: timber_seams::EnvironmentName::new("cache"),
            channel: timber_seams::ChannelId::new(
                Some(ComponentName::new("lib")),
                timber_seams::ChannelName::new("beta"),
            ),
            waits: false,
            approvers: vec![],
            target: Some(timber_seams::TargetTable {
                profile: TargetProfile::new("fake"),
                settings: serde_json::json!({}),
                definition: None,
            }),
            applied_by: Some(AppliedBy::Kind("timber/apply".into())),
        },
    );
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    assert!(
        matches!(published, Published::Version { .. }),
        "lib was not published: {published:?}"
    );
    assert_eq!(target.calls(), [], "the publish reached the target");
    let answered = serde_json::to_string(&published).unwrap();
    assert!(
        !answered.contains("\"cache\""),
        "the publish's answer names an apply of cache: {answered}"
    );
}

// Requirement: The index carries the publisher's layout policy

/// One claim of `kind` by `signer`, as a policy for layouts names it.
fn required(kind: ClaimKind, signer: &str) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        environment: None,
        signers: vec![NamedSigner {
            id: SignerId::new(signer),
            verified_by: format!("{signer}'s key"),
            kinds: vec![kind],
            checks: vec![],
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
fn a_publish_under_a_layout_line_attaches_its_policy_to_the_index_before_any_name() {
    let world = World::new();
    let claims = vec![required(ClaimKind::Provenance, HOST)];
    layout(&world, claims.clone(), false);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let [(envelope, claim)] = <[_; 1]>::try_from(layout_policies(&world, &published)).unwrap();
    let (_, index) = version_of(&published);
    assert_eq!(claim.subject, *index);
    assert_eq!(claim.revision, world.head);
    assert_eq!(claim.build, None);
    assert_eq!(claim.body, layout_policy_body(&claims));
    assert_eq!(envelope.sole().unwrap().signer, SignerId::new(HOST));

    let asked: Vec<_> = world
        .fakes
        .policy
        .calls()
        .into_iter()
        .filter(|c| c.given["audience"] == "layout")
        .collect();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].given["revision"], world.head.as_str());

    let order: Vec<(StoreOp, bool)> = world
        .fakes
        .store
        .calls()
        .iter()
        .filter(|c| !matches!(c.op, StoreOp::Resolve | StoreOp::ClaimsOf))
        .map(|c| (c.op, c.given["manifest"].get("index").is_some()))
        .collect();
    assert_eq!(
        order[order.len() - 6..],
        [
            (StoreOp::PutArtifact, true),
            (StoreOp::Attach, false),
            (StoreOp::Attach, false),
            (StoreOp::Name, false),
            (StoreOp::Name, false),
            (StoreOp::Name, false),
        ],
        "the layout policy and the link were not attached between the index and the first name"
    );
}

#[test]
fn a_publish_with_no_layout_line_attaches_nothing_of_the_given() {
    let world = World::new();
    layout(&world, vec![required(ClaimKind::Acceptance, "gate")], true);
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

#[test]
fn a_publish_with_no_policy_file_attaches_no_layout_policy() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(layout_policies(&world, &published), []);
    let (_, index) = version_of(&published);
    assert_eq!(kinds_on(&world, index), [ClaimKind::Link], "the link alone");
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

#[test]
fn a_policy_for_layouts_that_cannot_be_read_stops_the_publish_before_the_name() {
    let world = World::new();
    world.fakes.policy.fault(
        PolicyOp::PolicyFor,
        Fault::Unreadable("the policy file does not parse".into()),
        Times::UntilHealed,
    );
    let answer = world.publish_one(&world.ask_for("lib"));
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("the policy file does not parse")),
        "{answer:?}"
    );
    assert!(world
        .fakes
        .store
        .resolve(&Name::new("lib:lib-v0.2.0"))
        .is_err());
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

/// The link `published` answers.
fn answered_link(published: &Published) -> &Attached {
    match published {
        Published::Version { link, .. } => link,
        Published::Unchanged { .. } => panic!("unchanged: {published:?}"),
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

#[test]
fn a_publish_signs_one_link_naming_the_revision_and_every_verdict() {
    let world = World::new();
    let test = world.verdict(
        "test",
        &build_of("lib-pack", &world.head),
        Outcome::Pass,
        LANDING,
    );
    let docs = world.verdict(
        "test",
        &build_of("lib-docs", &world.head),
        Outcome::Pass,
        LANDING,
    );
    let lint = world.verdict(
        "lint",
        &build_of("site", &world.head),
        Outcome::Fail,
        LANDING,
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&published);
    let [(envelope, link)] = <[_; 1]>::try_from(links(&world, &published)).unwrap();
    assert_eq!(envelope.sole().unwrap().signer, SignerId::new(HOST));
    assert_eq!(link.index, *index);
    assert_eq!(link.revision, world.head);
    assert_eq!(
        link.verdicts,
        [
            test.envelope.digest(),
            docs.envelope.digest(),
            lint.envelope.digest()
        ],
        "the link names another verdict than each the landing recorded, in its order"
    );
    let claim = Claim::from_envelope(&envelope).unwrap();
    assert_eq!(claim.kind, ClaimKind::Link);
    assert_eq!(claim.build, None);
    assert_eq!(
        *answered_link(&published),
        Attached {
            kind: ClaimKind::Link,
            signer: SignerId::new(HOST),
            envelope: envelope.digest(),
            on: index.clone(),
        }
    );
    let json = answer_json(&Ok::<_, SeamError>(published.clone()));
    assert_eq!(json["value"]["link"]["kind"], "link", "{json}");
    assert_eq!(
        json["value"]["link"]["envelope"],
        envelope.digest().as_str(),
        "{json}"
    );
    assert_eq!(json["value"]["link"]["on"], index.as_str(), "{json}");
}

#[test]
fn a_landing_with_no_verdict_gives_a_link_naming_none() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let [(_, link)] = <[_; 1]>::try_from(links(&world, &published)).unwrap();
    assert_eq!(link.revision, world.head);
    assert_eq!(link.verdicts, Vec::<Digest>::new());
}

#[test]
fn the_link_is_attached_after_the_layout_policy_and_before_any_name() {
    let world = World::new();
    layout(&world, vec![required(ClaimKind::Provenance, HOST)], false);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let order: Vec<(StoreOp, Option<ClaimKind>)> = world
        .fakes
        .store
        .calls()
        .iter()
        .filter(|c| !matches!(c.op, StoreOp::Resolve | StoreOp::ClaimsOf))
        .map(|c| {
            let kind = (c.op == StoreOp::Attach).then(|| {
                let envelope: Envelope =
                    serde_json::from_value(c.given["attestation"].clone()).unwrap();
                Claim::from_envelope(&envelope).unwrap().kind
            });
            (c.op, kind)
        })
        .collect();
    let index = order
        .iter()
        .rposition(|(op, _)| *op == StoreOp::PutArtifact)
        .unwrap();
    assert_eq!(
        order[index..],
        [
            (StoreOp::PutArtifact, None),
            (StoreOp::Attach, Some(ClaimKind::LayoutPolicy)),
            (StoreOp::Attach, Some(ClaimKind::Link)),
            (StoreOp::Name, None),
            (StoreOp::Name, None),
            (StoreOp::Name, None),
        ],
        "the index put, the layout policy, the link, and only then the names"
    );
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
    ) -> SeamResult<timber_seams::Made> {
        self.0.verify(attestation, signers)
    }
    fn reads(&self, listing: &NamedSigner) -> bool {
        self.0.reads(listing)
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
            world.fakes.ledger.published(None),
            Err(SeamError::Absent(_))
        ),
        "the keeper holds a publish of a version with no link"
    );
}

#[test]
fn a_repeat_by_the_same_signer_signs_no_second_link() {
    let world = World::new();
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(
        links(&world, &second).len(),
        1,
        "the index carries two links"
    );
    assert_eq!(links_signed(&world), 1, "the link was signed again");
    assert_eq!(answered_link(&first), answered_link(&second));
    assert_eq!(
        answered_link(&second).envelope,
        links(&world, &second)[0].0.digest()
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

/// A store that holds as its fake does but drops each link attached to
/// it, as a store a publish before links left holds none.
struct Unlinked(FakeStore);

impl Store for Unlinked {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.0.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.0.put_artifact(manifest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        let link = Claim::from_envelope(attestation).is_some_and(|c| c.kind == ClaimKind::Link);
        if link {
            return Ok(Put {
                digest: attestation.digest(),
                held_already: false,
            });
        }
        self.0.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.0.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.0.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.0.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.0.read(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.0.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.0.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        at: &timber_seams::Digest,
    ) -> SeamResult<()> {
        self.0.remove_cache_entry(build, at)
    }
}

#[test]
fn a_version_named_before_its_link_takes_one_on_a_repeat() {
    let world = World::new();
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams.store = Box::new(Unlinked(world.fakes.store.clone()));
    let before = publish(&seams, &history, &world.ask_for("lib")).unwrap();
    let first = before.components.into_iter().next().unwrap().1.unwrap();
    assert_eq!(
        links(&world, &first),
        [],
        "the store before links holds one"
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

#[test]
fn the_keepers_publish_holds_the_link_byte_for_byte() {
    let world = World::new();
    world.verdicts_for_every_output("test");
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let [(envelope, _)] = <[_; 1]>::try_from(links(&world, &published)).unwrap();
    let [held] = <[_; 1]>::try_from(world.fakes.ledger.published(None).unwrap()).unwrap();
    let kept = held.link.expect("the keeper's publish holds no link");
    assert_eq!(kept, envelope);
    assert_eq!(kept.payload, envelope.payload);
    assert_eq!(kept.signatures, envelope.signatures);
    assert_eq!(kept.digest(), answered_link(&published).envelope);
    let host = NamedSigner {
        id: SignerId::new(HOST),
        verified_by: format!("{HOST}'s key"),
        kinds: vec![ClaimKind::Link],
        checks: vec![],
    };
    let made = timber_seams::Signer::verify(&world.fakes.signer, &kept, &[host]).unwrap();
    assert_eq!(made.signer, SignerId::new(HOST));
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

#[test]
fn the_index_names_the_two_outputs_and_the_notes_last() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&published);
    let held = world.fakes.store.contents().held;
    let Held::Manifest(Manifest::Index(meta)) = &held[index] else {
        panic!("no index under {index}")
    };
    let ecosystems: Vec<&str> = meta
        .artifacts()
        .iter()
        .map(|a| a.meta.ecosystem().as_str())
        .collect();
    assert_eq!(ecosystems, ["eco-a", "eco-b", "notes"]);

    let notes = notes_artifact(&world, &published);
    assert_eq!(notes.meta.name(), &EcosystemName::new("lib"));
    assert_eq!(notes.meta.version(), &Version::new("0.2.0"));
    let Held::Manifest(Manifest::Artifact { layers, .. }) = &held[&notes.digest] else {
        panic!("no artifact under {}", notes.digest)
    };
    let text = lib_notes(&world);
    assert_eq!(layers, &[Digest::of(text.as_bytes())]);
    assert_eq!(held[&layers[0]], Held::Bytes(text.into_bytes()));
}

#[test]
fn a_name_held_by_another_revision_puts_nothing_of_the_notes() {
    let world = World::new();
    // The name is held at a revision of another branch, which the head
    // does not reach.
    world.repo.branch("side", Some(&world.start));
    let side = world.repo.touch("fix: elsewhere", &["crates/lib"]);
    world.repo.checkout("main");
    world.repo.tag("lib-v0.2.0", &side);
    let r = refused(world.publish_one(&world.ask_for("lib")));
    assert!(matches!(r.why, Why::NameHeld { .. }), "{r:?}");
    assert_eq!(puts(&world), [], "the store was offered something");
    assert!(!world
        .fakes
        .store
        .calls()
        .iter()
        .any(|c| manifest_of(c).as_deref() == Some(NOTES)));
    nothing_offered(&world);
}

/// A store that puts as its fake does, and fails every index put.
struct NoIndex(FakeStore);

impl Store for NoIndex {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.0.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        if let Manifest::Index(_) = manifest {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Store, "fake"),
                "the put of the index",
                Some("connection refused".into()),
            ));
        }
        self.0.put_artifact(manifest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.0.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.0.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.0.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.0.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.0.read(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.0.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.0.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        at: &timber_seams::Digest,
    ) -> SeamResult<()> {
        self.0.remove_cache_entry(build, at)
    }
}

#[test]
fn a_publish_stopped_after_the_notes_keeps_no_notes_as_a_version() {
    let world = World::new();
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams.store = Box::new(NoIndex(world.fakes.store.clone()));
    let publish = publish(&seams, &history, &world.ask_for("lib")).unwrap();
    let Err(SeamError::Unreadable(u)) = &publish.components[0].1 else {
        panic!("{publish:?}")
    };
    assert_eq!(u.said.as_deref(), Some("connection refused"));
    let held = world.fakes.store.contents().held;
    assert!(held.values().any(|h| matches!(
        h,
        Held::Manifest(Manifest::Artifact { meta, .. }) if meta.ecosystem() == &eco(NOTES)
    )));
    assert!(indexes(&world).is_empty());
    assert!(matches!(
        world.fakes.store.resolve(&Name::new("lib:lib-v0.2.0")),
        Err(SeamError::Absent(_))
    ));
}

// Requirement: The notes carry the publisher's own claim

#[test]
fn the_notes_carry_one_provenance_of_the_hosts_naming_every_commit_and_no_build() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let notes = notes_artifact(&world, &published);
    let envelopes = world.fakes.store.claims_of(&notes.digest).unwrap();
    let [envelope] = <[_; 1]>::try_from(envelopes).unwrap();
    assert_eq!(envelope.sole().unwrap().signer.as_str(), HOST);
    let claim = Claim::from_envelope(&envelope).unwrap();
    assert_eq!(claim.kind, ClaimKind::Provenance);
    assert_eq!(claim.subject, notes.digest);
    assert_eq!(claim.revision, world.head);
    assert_eq!(claim.build, None);
    assert_eq!(
        claim.body,
        serde_json::json!({
            "notes": {
                "component": "lib",
                "version": "0.2.0",
                "last": "lib-v0.1.0",
                "commits": [world.head.as_str()],
            }
        })
    );
    assert_eq!(Provenance::of(&claim), None);
}

#[test]
fn no_identity_at_hand_puts_no_index_naming_the_notes() {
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
    assert_eq!(a.source.seam, Seam::Signer);
    assert!(a.what.contains("nobody"), "{}", a.what);
    assert!(indexes(&world).is_empty());
    assert!(world.fakes.store.contents().attached.is_empty());
    assert!(world.fakes.store.contents().names.is_empty());
}

// Requirement: Nothing writes a version's notes after it is offered

#[test]
fn the_same_notes_again_put_and_attach_nothing() {
    let world = World::new();
    let first = world.publish_one(&world.ask_for("lib")).unwrap();
    let notes = notes_artifact(&world, &first);
    let store = world.fakes.store.contents();
    let calls_before = world.fakes.store.calls().len();

    let second = world.publish_one(&world.ask_for("lib")).unwrap();
    assert_eq!(version_of(&second), version_of(&first));
    let again = world.fakes.store.calls()[calls_before..].to_vec();
    assert!(
        again
            .iter()
            .all(|c| matches!(c.op, StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf)),
        "{again:?}"
    );
    assert_eq!(world.fakes.store.contents(), store);
    assert_eq!(notes_artifact(&world, &second), notes);
    let notes_of = |p: &Published| match p {
        Published::Version { notes, .. } => notes.clone().unwrap(),
        Published::Unchanged { .. } => panic!("unchanged: {p:?}"),
    };
    assert_eq!(notes_of(&second), notes_of(&first));
    assert_eq!(notes_of(&second).digest, notes.digest);
}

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
        .ledger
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
        .ledger
        .published(Some(&ComponentName::new("lib")))
        .unwrap();
    assert_eq!(now, record);
}

// End to end: what a publish names is found by a pin of its name and
// version alone (an-artifacts-name-points-at-its-versions-index).

#[test]
fn each_artifact_a_publish_offers_is_found_by_its_name_and_version_alone() {
    let world = World::new();
    let claims = vec![required(ClaimKind::Provenance, HOST)];
    layout(&world, claims.clone(), false);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version {
        index, artifacts, ..
    } = &published
    else {
        unreachable!()
    };
    assert_eq!(artifacts.len(), 2);
    for artifact in artifacts {
        let pin = Pinned {
            name: artifact.name.clone(),
            version: Version::new("0.2.0"),
        };
        let found = timber_core::locate(&world.fakes.store, &artifact.ecosystem, &pin)
            .unwrap()
            .unwrap_or_else(|not| {
                panic!("{} {} was not found: {not:?}", artifact.ecosystem, pin.name)
            });
        assert_eq!(&found.index, index);
        assert_eq!(found.artifact.digest, artifact.digest);
        let listed = world
            .fakes
            .store
            .versions(&artifact.ecosystem, &artifact.name)
            .unwrap();
        assert_eq!(listed, [Version::new("0.2.0")]);
    }
    let [(_, claim)] = <[_; 1]>::try_from(layout_policies(&world, &published)).unwrap();
    assert_eq!(claim.subject, *index);
    assert_eq!(claim.body, layout_policy_body(&claims));
}

// Requirement: A moved repository's first publish carries its history

fn repository(owner: &str, name: &str) -> timber_seams::RepositoryName {
    timber_seams::RepositoryName {
        owner: owner.into(),
        name: name.into(),
    }
}

/// The record's roots at the world's head.
fn record(world: &World) -> Vec<timber_seams::RepositoryName> {
    let landed =
        timber_core::Landed::check(&world.fakes.landing, &world.main, &world.head).unwrap();
    world.history().roots(&landed).unwrap()
}

/// The world moved from `acme/app`, whose store holds the version each
/// component was tagged at, to `acme/site`, bound; the root left's store.
fn moved(world: &World) -> FakeStore {
    let landed =
        timber_core::Landed::check(&world.fakes.landing, &world.main, &world.head).unwrap();
    world
        .history()
        .record_root(&landed, &repository("acme", "app"))
        .unwrap();
    world.fakes.roots.bind(&repository("acme", "site"));
    let left = FakeStore::new();
    for (component, tag) in [("lib", "lib-v0.1.0"), ("web", "web-v0.1.0")] {
        let index = left
            .put_artifact(&Manifest::Index(
                IndexMeta::new(ComponentName::new(component), Version::new("0.1.0"), vec![])
                    .unwrap(),
            ))
            .unwrap()
            .digest;
        left.name(&Name::new(format!("{component}:{tag}")), &index, None)
            .unwrap();
    }
    world.fakes.roots.leave(
        &repository("acme", "app"),
        &left,
        &timber_fakes::FakeLedger::new(),
    );
    left
}

fn position(world: &World, op: StoreOp, name: &str) -> usize {
    world
        .fakes
        .store
        .calls()
        .iter()
        .position(|c| c.op == op && c.given["name"] == name)
        .unwrap_or_else(|| panic!("the store was asked no {op:?} of {name}"))
}

#[test]
fn a_moved_repositorys_publish_carries_before_it_claims() {
    let world = World::new();
    let left = moved(&world);
    let publish = world.publish(&world.ask()).unwrap();
    let Some(Rooted::Carried(carried)) = &publish.rooted else {
        panic!("the move was not carried: {publish:?}")
    };
    assert_eq!(
        carried
            .versions
            .iter()
            .map(|v| (v.name.as_str(), v.carried))
            .collect::<Vec<_>>(),
        [
            ("lib:lib-v0.1.0", VersionCarried::Copied),
            ("web:web-v0.1.0", VersionCarried::Copied)
        ]
    );
    assert!(
        position(&world, StoreOp::Name, "web:web-v0.1.0")
            < position(&world, StoreOp::Resolve, "lib:lib-v0.2.0"),
        "the version was claimed before the history was carried"
    );
    assert!(left
        .contents()
        .names
        .contains_key(&timber_seams::moved_name()));
    assert_eq!(
        record(&world),
        [repository("acme", "app"), repository("acme", "site")]
    );
    let (component, published) = &publish.components[0];
    assert_eq!(component.as_str(), "lib");
    assert!(
        matches!(published, Ok(Published::Version { .. })),
        "{published:?}"
    );
    let json = serde_json::to_value(&publish).unwrap();
    assert_eq!(json["rooted"]["rooted"], "carried", "{json}");
    assert_eq!(json["rooted"]["to"]["name"], "site", "{json}");
}

#[test]
fn a_publish_whose_carry_is_refused_claims_and_offers_nothing() {
    let world = World::new();
    let left = moved(&world);
    let web = left
        .put_bytes(
            &timber_seams::MovedTo {
                to: repository("acme", "web"),
            }
            .to_bytes(),
        )
        .unwrap()
        .digest;
    left.name(&timber_seams::moved_name(), &web, None).unwrap();

    let Err(SeamError::Refused(r)) = world.publish(&world.ask()) else {
        panic!("a publish whose carry was refused answered")
    };
    assert_eq!(
        r.why,
        Why::RootMoved {
            from: repository("acme", "app"),
            to: repository("acme", "web"),
        }
    );
    assert_eq!(world.fakes.build.calls(), []);
    assert_eq!(world.fakes.signer.calls(), []);
    no_pack(&world);
    assert_eq!(world.shared.tags(Some("lib-v0.2.*")), Vec::<String>::new());
    assert_eq!(world.repo.tags(Some("lib-v0.2.*")), Vec::<String>::new());
    assert!(world.fakes.store.contents().names.is_empty());
    assert_eq!(record(&world), [repository("acme", "app")]);
}

#[test]
fn a_publish_touching_no_component_still_records_its_root() {
    let world = World::new();
    world.fakes.roots.bind(&repository("acme", "site"));
    world.repo.tag("lib-v0.2.0", &world.head);
    let docs = world.repo.touch("docs: a readme", &["docs"]);
    world.fakes.landing.land(&world.main, &docs);
    let publish = world
        .publish(&Ask {
            revision: docs.clone(),
            ..world.ask()
        })
        .unwrap();
    assert_eq!(
        publish.rooted,
        Some(Rooted::Recorded {
            root: repository("acme", "site")
        })
    );
    assert!(
        publish
            .components
            .iter()
            .all(|(_, a)| matches!(a, Ok(Published::Unchanged { .. }))),
        "{publish:?}"
    );
    assert_eq!(world.fakes.build.calls(), []);
    let json = serde_json::to_value(&publish).unwrap();
    assert_eq!(json["rooted"]["rooted"], "recorded", "{json}");
    assert_eq!(json["rooted"]["root"]["owner"], "acme", "{json}");
}

#[test]
fn a_publish_to_a_store_with_no_roots_answers_nothing_of_a_root() {
    let world = World::new();
    let publish = world.publish(&world.ask()).unwrap();
    assert_eq!(publish.rooted, None);
    let json = serde_json::to_value(&publish).unwrap();
    assert!(json.get("rooted").is_none(), "{json}");
    assert!(
        !world
            .fakes
            .store
            .calls()
            .iter()
            .any(|c| c.given["name"] == "moved"),
        "the store was asked for a mark"
    );
    assert_eq!(record(&world), []);
}

// Requirement: A publish records the policy its landing declares

/// The kind of each record the keeper was asked, in order.
fn records(world: &World) -> Vec<String> {
    world
        .fakes
        .ledger
        .calls()
        .iter()
        .filter(|c| c.op == LedgerOp::Record)
        .map(|c| {
            c.given["record"]["record"]
                .as_str()
                .unwrap_or("")
                .to_string()
        })
        .collect()
}

/// The environment `name` of `component`, following its channel
/// `channel` and applied by `applied_by`.
fn environment(
    component: &str,
    name: &str,
    channel: &str,
    applied_by: Option<AppliedBy>,
) -> DeclaredEnvironment {
    DeclaredEnvironment {
        name: EnvironmentName::new(name),
        channel: ChannelId::new(
            Some(ComponentName::new(component)),
            ChannelName::new(channel),
        ),
        waits: false,
        approvers: vec![],
        target: None,
        applied_by,
    }
}

/// `environment` as a declared policy names it.
fn named(environment: &DeclaredEnvironment) -> PolicyEnvironment {
    PolicyEnvironment {
        component: environment.channel.component_name(),
        environment: environment.name.clone(),
        channel: environment.channel.name.clone(),
        applied_by: environment.applied_by.clone(),
    }
}

#[test]
fn a_publish_records_its_landings_policy_before_its_versions() {
    let mut world = World::new();
    let target = world.fakes.target(&TargetProfile::new("fake"));
    let srv = environment(
        "lib",
        "srv",
        "beta",
        Some(AppliedBy::Ci("github-actions".into())),
    );
    world.fakes.policy.declares_at(&world.head, srv.clone());
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    let policy = DeclaredPolicy {
        branch: world.main.clone(),
        revision: world.head.clone(),
        environments: vec![named(&srv)],
        channels: vec![],
    };
    assert_eq!(publish.policy, Ok(policy.clone()));
    assert_eq!(records(&world), ["policy", "publish"]);
    assert_eq!(world.fakes.ledger.policies_recorded(), [policy]);
    let (version, _) = version_of(publish.components[0].1.as_ref().unwrap());
    assert_eq!(version, &Version::new("0.2.0"));
    assert_eq!(target.calls(), [], "the publish reached the target");
    let json = serde_json::to_value(&publish).unwrap();
    assert_eq!(json["policy"]["answer"], "ok", "{json}");
    assert_eq!(
        json["policy"]["value"]["environments"][0]["applied_by"],
        serde_json::json!({ "ci": "github-actions" }),
        "{json}"
    );
}

#[test]
fn a_landing_that_touched_no_component_records_its_policy() {
    let world = World::new();
    world.repo.tag("lib-v0.2.0", &world.head);
    let docs = world.repo.touch("docs: a readme", &["docs"]);
    world.fakes.landing.land(&world.main, &docs);
    let srv = environment("lib", "srv", "beta", None);
    world.fakes.policy.declares_at(&docs, srv.clone());
    let publish = world
        .publish(&Ask {
            revision: docs.clone(),
            ..world.ask()
        })
        .unwrap();
    assert!(
        publish
            .components
            .iter()
            .all(|(_, a)| matches!(a, Ok(Published::Unchanged { .. }))),
        "{publish:?}"
    );
    let held = world.fakes.ledger.policies_recorded();
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(held[0].revision, docs);
    assert_eq!(held[0].environments, [named(&srv)]);
    assert_eq!(publish.policy, Ok(held[0].clone()));
}

#[test]
fn a_publish_of_one_component_records_the_whole_policy() {
    let world = World::new();
    let (srv, www) = (
        environment("lib", "srv", "beta", None),
        environment("web", "www", "stable", None),
    );
    world.fakes.policy.declares_at(&world.head, srv.clone());
    world.fakes.policy.declares_at(&world.head, www.clone());
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    let policy = publish.policy.expect("the policy was recorded");
    assert_eq!(policy.environments, [named(&srv), named(&www)]);
    assert_eq!(world.fakes.ledger.policies_recorded(), [policy]);
}

#[test]
fn environments_that_cannot_be_read_stop_no_component() {
    let world = World::new();
    world.fakes.policy.fault(
        PolicyOp::Environments,
        Fault::Unreadable("bad table".into()),
        Times::UntilHealed,
    );
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    let (version, _) = version_of(publish.components[0].1.as_ref().unwrap());
    assert_eq!(version, &Version::new("0.2.0"));
    match &publish.policy {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.said.as_deref(), Some("bad table"), "{u:?}");
            assert_eq!(u.source.seam, Seam::Policy);
        }
        other => panic!("a policy that cannot be read answered {other:?}"),
    }
    assert_eq!(world.fakes.ledger.policies_recorded(), []);
    assert_eq!(world.fakes.ledger.refusals_recorded(), []);
    assert_eq!(world.fakes.ledger.publishes_recorded().len(), 1);
    assert_eq!(records(&world), ["publish"]);
}

#[test]
fn a_policy_the_keeper_cannot_hold_stops_no_component() {
    let world = World::new();
    world.fakes.ledger.fault_recording(
        Recording::Policy,
        Fault::Unreadable("disk full".into()),
        Times::UntilHealed,
    );
    let publish = world.publish(&world.ask_for("lib")).unwrap();
    let (version, _) = version_of(publish.components[0].1.as_ref().unwrap());
    assert_eq!(version, &Version::new("0.2.0"));
    match &publish.policy {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.said.as_deref(), Some("disk full"), "{u:?}");
            assert_eq!(u.source.seam, Seam::Ledger);
        }
        other => panic!("a policy the keeper cannot hold answered {other:?}"),
    }
    let published = world.fakes.ledger.publishes_recorded();
    assert_eq!(published.len(), 1, "{published:?}");
    assert_eq!(published[0].version, Version::new("0.2.0"));
    assert_eq!(world.fakes.ledger.refusals_recorded(), []);
}

#[test]
fn a_revision_not_landed_records_no_policy() {
    let world = World::new();
    let ask = Ask {
        branch: Branch::new("release"),
        ..world.ask()
    };
    assert!(matches!(world.publish(&ask), Err(SeamError::Refused(_))));
    assert_eq!(world.fakes.policy.calls(), [], "the policy was asked");
    assert_eq!(world.fakes.ledger.policies_recorded(), []);
    assert_eq!(records(&world), ["refusal"]);
}

#[test]
fn a_publish_under_a_root_left_records_no_policy() {
    let world = World::new();
    world.fakes.roots.bind(&repository("acme", "site"));
    let store = &world.fakes.store;
    let mark = store
        .put_bytes(
            &MovedTo {
                to: repository("acme", "web"),
            }
            .to_bytes(),
        )
        .unwrap()
        .digest;
    store.name(&moved_name(), &mark, None).unwrap();
    match world.publish(&world.ask()) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::RootMoved {
                from: repository("acme", "site"),
                to: repository("acme", "web"),
            }
        ),
        other => panic!("a publish under a root left answered {other:?}"),
    }
    let asked: Vec<PolicyOp> = world.fakes.policy.calls().iter().map(|c| c.op).collect();
    assert!(
        !asked.contains(&PolicyOp::Channels) && !asked.contains(&PolicyOp::Environments),
        "the policy's channels or environments were asked: {asked:?}"
    );
    assert_eq!(world.fakes.ledger.policies_recorded(), []);
    assert_eq!(records(&world), ["refusal"]);
}
