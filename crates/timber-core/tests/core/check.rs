//! The one check of a move over the fakes: a version of `lib` published
//! in the test, judged against the claims each version requires, at its
//! judging revision, and then a channel's own, at the branch's landed
//! head.

use crate::computer::{self, Computer, STUDIO};
use crate::world::{
    at_home, build_of, chuck, misnamed, of_site, read_for, required_check, seams_keyed, verdict_at,
    version_of, World, APP, CHUCK, E2E, FORGE, HOST, LANDING, MAKER, MEMBER, SITE, TOOLS,
};
use proptest::prelude::*;
use serde_json::json;
use timber_core::check::{self, Asked, Count, Judging, Subject, WhyWanting};
use timber_core::provenance::{Carried, FromResult, MadeBy, Provenance};
use timber_core::{run, Because, Landed, Published, Uncounted};
use timber_fakes::form::{self, signed_in};
use timber_fakes::{
    DriveStoreOp, FakeSigner, Fakes, Fault, Form, PolicyOp, SignerOp, StoreOp, TargetOp, Times,
};
use timber_seams::{
    catalogue, Act, ActRefused, Approvers, AskedOf, Asker, Audience, Branch, BuildId, BuildTask,
    Cause, ChannelId, ChannelName, Check, CheckWanting, Claim, ClaimKind, Component, ComponentName,
    DeclaredChannel, DeclaredInstallation, Digest, DriveStore, Executor, InstallationName,
    InstallationReport, Moved, NamedResult, NamedSigner, Outcome, OutputName, Promotion,
    PromotionPolicy, Ran, Record, Required, RequiredClaim, Revision, Seam, SeamError, SeamResult,
    SignedAs, Signer, SignerId, SoakTime, Source, Standing, Store, Suite, Team, TestOutcome,
    TestResult, Unbuilt, Unmet, Verdict, Version, Why,
};
use timber_verify::profiles::signer::host_key::{NAMESPACE, RESULT_NAMESPACE};

pub(crate) fn named(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

pub(crate) fn wanted(kind: ClaimKind, signer: NamedSigner, asked_of: AskedOf) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![signer],
        asked_of,
    }
}

pub(crate) fn provenance() -> RequiredClaim {
    wanted(
        ClaimKind::Provenance,
        named(HOST, &[ClaimKind::Provenance], &[]),
        AskedOf::Every,
    )
}

/// A verdict of `test` from the landing, asked of built artifacts alone.
fn tested() -> RequiredClaim {
    RequiredClaim {
        check: Some(Check::new("test")),
        ..wanted(
            ClaimKind::Verdict,
            named(LANDING, &[ClaimKind::Verdict], &["test"]),
            AskedOf::Built,
        )
    }
}

/// A channel's policy requiring `claims`, promoted by `main`.
pub(crate) fn channel(claims: Vec<RequiredClaim>) -> Required {
    let main = named("main", &[ClaimKind::Promotion], &[]);
    Required::Channel {
        claims,
        bound_to: None,
        promoted_by: vec![main.clone()],
        approvers: Approvers::NoneNamed(vec![main]),
    }
}

/// A world whose `lib` was published at its head, each output's build
/// carrying the landing's passing `test` and its task's passing verdict,
/// the claims each version requires being `each_version`.
pub(crate) fn published(each_version: Vec<RequiredClaim>) -> (World, Published) {
    published_after(each_version, |_| {})
}

/// [`published`], `before` changing the world ahead of the publish.
fn published_after(
    each_version: Vec<RequiredClaim>,
    before: impl FnOnce(&World),
) -> (World, Published) {
    let world = World::new();
    before(&world);
    for o in ["lib-pack", "lib-docs"] {
        world.verdict("test", &build_of(o, &world.head), Outcome::Pass, LANDING);
    }
    world.tasks_passed(&["lib-pack", "lib-docs"]);
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: each_version,
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    (world, published)
}

fn lib(world: &World) -> Component {
    world
        .declared
        .components
        .iter()
        .find(|c| c.name == ComponentName::new("lib"))
        .cloned()
        .unwrap()
}

/// `subject` judged under `required` at the branch's landed head, the
/// claims of `counted` counted at a move before.
fn judged_counting(
    world: &World,
    subject: &Subject,
    required: &Required,
    counted: &[Digest],
) -> SeamResult<(Judging, Count)> {
    judged_as_of(world, subject, required, counted, timber_fakes::NOW, false)
}

/// `subject` judged under `required` as [`judged_counting`] judges it, as
/// of `at`, by the policy's move where `acted`.
fn judged_as_of(
    world: &World,
    subject: &Subject,
    required: &Required,
    counted: &[Digest],
    at: u64,
    acted: bool,
) -> SeamResult<(Judging, Count)> {
    judged_in(
        world,
        &world.fakes.seams(),
        subject,
        required,
        counted,
        at,
        acted,
    )
}

/// [`judged_as_of`] over `seams`.
fn judged_in(
    world: &World,
    seams: &timber_seams::Seams,
    subject: &Subject,
    required: &Required,
    counted: &[Digest],
    at: u64,
    acted: bool,
) -> SeamResult<(Judging, Count)> {
    let satisfied = timber_seams::Satisfied {
        revision: world.history().head(&world.main)?,
        claims: counted.to_vec(),
    };
    let counted = (!counted.is_empty()).then_some(&satisfied);
    judged_after(world, seams, subject, required, counted, at, acted)
}

/// [`judged_in`], `counted` being what a move before counted and the
/// revision whose policy it counted under.
fn judged_after(
    world: &World,
    seams: &timber_seams::Seams,
    subject: &Subject,
    required: &Required,
    counted: Option<&timber_seams::Satisfied>,
    at: u64,
    acted: bool,
) -> SeamResult<(Judging, Count)> {
    let history = world.history();
    let head = history.head(&world.main)?;
    let at_head = Landed::check(seams.landing.as_ref(), &world.main, &head)?;
    let component = lib(world);
    check::judge(
        seams,
        &history,
        &Asked {
            branch: &world.main,
            at_head: &at_head,
            component: &component,
            subject,
            counted,
            at,
            acted,
        },
        (&stable(), required),
    )
}

fn judged(world: &World, subject: &Subject, required: &Required) -> SeamResult<(Judging, Count)> {
    judged_counting(world, subject, required, &[])
}

fn named_version(version: &str) -> Subject {
    Subject::Named(Version::new(version))
}

pub(crate) fn count(world: &World, required: &Required) -> Count {
    judged(world, &named_version("0.2.0"), required)
        .expect("the check answered")
        .1
}

pub(crate) fn wanting(count: Count) -> (Digest, RequiredClaim, WhyWanting) {
    match count.clone() {
        Count::Wanting {
            artifact,
            wanting,
            why,
            ..
        } => (artifact, wanting, why),
        Count::Counted { .. } => panic!("the version was counted"),
        Count::ChecksWanting { .. } => panic!("a check was not met: {count:?}"),
    }
}

fn artifacts(published: &Published) -> Vec<Digest> {
    match published {
        Published::Version { artifacts, .. } => {
            artifacts.iter().map(|a| a.digest.clone()).collect()
        }
        Published::Unchanged { .. } => panic!("unchanged: {published:?}"),
    }
}

fn notes(published: &Published) -> (Digest, Digest) {
    match published {
        Published::Version {
            notes: Some(notes), ..
        } => (notes.digest.clone(), notes.claims[0].envelope.clone()),
        other => panic!("no notes: {other:?}"),
    }
}

/// Every write and signature the fakes were asked since `before`.
fn writes_since(world: &World, before: (usize, usize, usize)) -> Vec<String> {
    let mut writes: Vec<String> = world.fakes.store.calls()[before.0..]
        .iter()
        .filter(|c| {
            matches!(
                c.op,
                StoreOp::PutBytes
                    | StoreOp::PutArtifact
                    | StoreOp::PutCopy
                    | StoreOp::Attach
                    | StoreOp::Name
            )
        })
        .map(|c| format!("store {:?}", c.op))
        .collect();
    writes.extend(
        world.fakes.drive_store.calls()[before.1..]
            .iter()
            .filter(|c| !matches!(c.op, DriveStoreOp::Chain | DriveStoreOp::Published))
            .map(|c| format!("drive store {:?}", c.op)),
    );
    writes.extend(
        world.fakes.signer.calls()[before.2..]
            .iter()
            .filter(|c| c.op == SignerOp::Sign)
            .map(|c| format!("signer {:?}", c.op)),
    );
    writes
}

fn counts(world: &World) -> (usize, usize, usize) {
    (
        world.fakes.store.calls().len(),
        world.fakes.drive_store.calls().len(),
        world.fakes.signer.calls().len(),
    )
}

/// A claim of `kind` about `subject` for the head, signed by `signer`
/// and attached.
pub(crate) fn attach(
    world: &World,
    subject: &Digest,
    kind: ClaimKind,
    signer: &str,
    body: serde_json::Value,
) {
    let theirs = FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let claim = Claim {
        subject: subject.clone(),
        kind,
        revision: world.head.clone(),
        build: None,
        body,
    };
    let envelope = theirs.sign(&claim, &SignerId::new(signer)).unwrap();
    world.fakes.store.attach(subject, &envelope).unwrap();
}

// Requirement: A check resolves the version's name to its index first

#[test]
fn a_version_never_offered_is_absent_naming_its_tag_and_nothing_is_written() {
    let (world, _) = published(vec![provenance()]);
    let before = counts(&world);
    let Err(SeamError::Absent(a)) = judged(&world, &named_version("9.9.9"), &channel(vec![]))
    else {
        panic!("a version never offered was judged")
    };
    assert!(a.what.contains("lib-v9.9.9"), "{}", a.what);
    assert_eq!(a.source.seam, Seam::Store);
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn an_index_a_chain_moved_to_is_judged_with_no_name_resolved() {
    let (world, published) = published(vec![provenance()]);
    let (_, index) = version_of(&published);
    let before = world.fakes.store.calls().len();
    let at = Subject::At(Moved {
        version: Version::new("0.2.0"),
        index: index.clone(),
    });
    let (judging, count) = judged(&world, &at, &channel(vec![])).unwrap();
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
    assert_eq!(&judging.index, index);
    assert!(
        !world.fakes.store.calls()[before..]
            .iter()
            .any(|c| c.op == StoreOp::Resolve),
        "the check resolved a name"
    );
}

// Requirement: The claims each version requires are read at the version's
// judging revision

/// `lib`'s next version published at `at`, landed after `lib`'s last.
fn published_next(world: &World, at: &Revision) -> Version {
    let next = timber_core::Ask {
        revision: at.clone(),
        ..world.ask_for("lib")
    };
    version_of(&world.publish_one(&next).unwrap()).0.clone()
}

/// The policy of every version at `at` made to require `claims`.
fn accepts_at(world: &World, at: &Revision, claims: Vec<RequiredClaim>) {
    world
        .fakes
        .policy
        .require_at(at, Audience::Acceptance, Required::Acceptance { claims });
}

/// The landing's verdict of `lint`, which no version here carries.
fn linted() -> RequiredClaim {
    task_verdict("lint")
}

/// An `[acceptance]` that lands after `0.2.0` and adds a verdict it lacks
/// does not bind it, and the check names both revisions it read.
#[test]
fn an_acceptance_landed_after_the_version_does_not_bind_it() {
    let (world, _) = published(vec![provenance()]);
    let later = world.next("chore: ask lint");
    accepts_at(&world, &later, vec![provenance(), linted()]);
    let (judging, count) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
    assert_eq!(judging.acceptance_at, world.head);
    assert_eq!(judging.policy_at, later);
}

/// The landing that adds a verdict to `[acceptance]` is judged by the
/// revision before it, so its own version is not asked the verdict, and the
/// next landing's, which it judges, is.
#[test]
fn a_landing_that_adds_to_acceptance_binds_the_next_version() {
    let (world, _) = published(vec![provenance()]);
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &world.head, &world.start);
    accepts_at(&world, &world.head, vec![provenance(), linted()]);
    let next = world.next("feat: lib grows more");
    landing.land_judged(&world.main, &next, &world.head);
    accepts_at(&world, &next, vec![provenance(), linted()]);

    let (judging, count) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
    assert_eq!(judging.acceptance_at, world.start);

    let version = published_next(&world, &next);
    let (judging, count) = judged(&world, &Subject::Named(version), &channel(vec![])).unwrap();
    assert_eq!(wanting(count).1, linted());
    assert_eq!(judging.acceptance_at, world.head);
}

/// A landing that names no judging revision is judged at its own: its
/// `[acceptance]` requires a verdict the version lacks, whatever the
/// head's requires.
#[test]
fn a_landing_that_names_no_judging_revision_is_judged_at_its_own() {
    let (world, _) = published(vec![provenance()]);
    accepts_at(&world, &world.head, vec![provenance(), linted()]);
    let landing = named(LANDING, &[ClaimKind::Verdict], &["lint"]);
    let later = listing_after(&world, &[host(), landing]);
    accepts_at(&world, &later, vec![]);
    let (_, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(claim, linted());
    assert_eq!(why, WhyWanting::Missing);
}

/// A judging revision with no `[acceptance]` requires nothing of each
/// version, though the head's does, and the channel's own claims are
/// asked.
#[test]
fn a_judging_revision_with_no_acceptance_requires_none() {
    let world = World::new();
    world.pushed(&["lib-pack", "lib-docs"]);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &world.head, &world.start);
    accepts_at(&world, &world.head, vec![provenance(), tested()]);
    assert_eq!(
        count(&world, &channel(vec![])),
        Count::Counted { claims: vec![] }
    );
    let (_, claim, _) = wanting(count(&world, &channel(vec![linted()])));
    assert_eq!(claim, linted());
}

/// The judging revision's policy cannot be read, and the head's can: the
/// check is unreadable naming the judging revision, and nothing is signed
/// or appended.
#[test]
fn an_unreadable_judging_revision_ends_the_check() {
    let (world, _) = published(vec![provenance()]);
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &world.head, &world.start);
    world.fakes.policy.fault(
        PolicyOp::PolicyFor,
        Fault::Unreadable("not well formed".into()),
        Times::Once,
    );
    let before = counts(&world);
    let answer = judged(&world, &named_version("0.2.0"), &channel(vec![]));
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("answered {answer:?}, not unreadable")
    };
    assert!(u.what.contains(world.start.as_str()), "{u:?}");
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert!(judged(&world, &named_version("0.2.0"), &channel(vec![])).is_ok());
}

// Requirement: Each claim is asked by the declarations read with it

/// `0.2.0`'s judging revision names `lib-pack:make` as `lib-pack`'s task
/// and requires its verdict, and the head names `lib-pack:build` in its
/// place: the verdict is asked of `lib-pack`'s artifact alone still, so
/// `lib-docs`'s, which lacks it, refuses nothing.
#[test]
fn a_task_renamed_after_the_version_is_asked_as_its_judging_revision_names_it() {
    let (world, _) = published(vec![
        provenance(),
        task_verdict("lib-pack:make"),
        task_verdict("lib-docs:make"),
    ]);
    let later = world.next("chore: rename a task");
    redeclared(
        &world,
        &later,
        &["lib-pack", "lib-docs"],
        &[("lib-pack", "lib-pack:build")],
    );
    let counted = count(&world, &channel(vec![]));
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
}

/// The channel's own verdict is asked as the head's declarations say, which
/// alone name `lib-pack:make` as `lib-pack`'s task.
#[test]
fn a_channels_verdict_is_asked_by_the_heads_declarations() {
    let (world, _) = published(vec![provenance()]);
    redeclared(
        &world,
        &world.head,
        &["lib-pack", "lib-docs"],
        &[("lib-pack", "lib-pack:old")],
    );
    let asked = channel(vec![task_verdict("lib-pack:make")]);
    let (_, claim, _) = wanting(count(&world, &asked));
    assert_eq!(claim, task_verdict("lib-pack:make"));
    world.next("chore: rename a task");
    let counted = count(&world, &asked);
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
}

// Requirement: A check reads the channel's policy at the governed branch's
// landed head

#[test]
fn no_claims_each_version_requires_declared_asks_the_channels_alone() {
    let world = World::new();
    world.pushed(&["lib-pack", "lib-docs"]);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let count = count(&world, &channel(vec![]));
    assert_eq!(count, Count::Counted { claims: vec![] });
}

// Requirement: Each artifact is judged against the claims each version
// requires, then the channel's

/// Who a required claim in the property names: the landing, which made
/// the verdicts, `a`, which made a review and an acceptance, `b`, which
/// made a test and an acceptance, and `c`, which made none.
const CLAIMANTS: [&str; 4] = [LANDING, "a", "b", "c"];

const KINDS: [ClaimKind; 4] = [
    ClaimKind::Verdict,
    ClaimKind::Review,
    ClaimKind::Test,
    ClaimKind::Acceptance,
];

/// The checks a verdict may be required of: the landing's verdicts of
/// `test` and `lint` are carried, and none of `fmt`.
const CHECKS: [&str; 3] = ["test", "lint", "fmt"];

fn picked<T: Clone>(all: &[T], mask: u8) -> Vec<T> {
    all.iter()
        .enumerate()
        .filter(|(place, _)| mask & (1 << place) != 0)
        .map(|(_, t)| t.clone())
        .collect()
}

/// A claim a channel requires of built artifacts: its kind, its check
/// where it is a verdict, and the claimants a mask names, each with the
/// kinds and checks its own masks name.
fn required_claim() -> impl Strategy<Value = RequiredClaim> {
    let kind = prop_oneof![
        2 => Just(ClaimKind::Verdict),
        1 => Just(ClaimKind::Review),
        1 => Just(ClaimKind::Test),
        1 => Just(ClaimKind::Acceptance),
    ];
    (
        kind,
        prop::sample::select(CHECKS.to_vec()),
        prop::collection::vec((0..16u8, 0..8u8), CLAIMANTS.len()),
        0..16u8,
    )
        .prop_map(|(kind, check, reach, mask)| RequiredClaim {
            kind,
            check: (kind == ClaimKind::Verdict).then(|| Check::new(check)),
            installation: None,
            suite: None,
            soak_time: None,
            signers: CLAIMANTS
                .iter()
                .zip(reach)
                .enumerate()
                .filter(|(place, _)| mask & (1 << place) != 0)
                .map(|(_, (id, (kinds, checks)))| NamedSigner {
                    kinds: picked(&KINDS, kinds),
                    ..named(id, &[], &picked(&CHECKS, checks))
                })
                .collect(),
            asked_of: AskedOf::Built,
        })
}

/// A claim counts for a version only through a signer the policy names
/// for it that made it, for a kind that signer may claim, and a verdict
/// only for a check it may claim; an acceptance counts for nothing
/// (a-claim-counts-only-through-a-signer-the-policy-names,
/// timber-signs-under-the-public-catalogue-of-claim-kinds).
#[test]
fn a_claim_counts_only_through_a_signer_named_for_it() {
    // The version is published and read once, and each case judges it
    // under another channel's policy.
    let world = World::new();
    for o in ["lib-pack", "lib-docs"] {
        let build = build_of(o, &world.head);
        world.verdict("test", &build, Outcome::Pass, LANDING);
        world.verdict("lint", &build, Outcome::Pass, LANDING);
    }
    world.tasks_passed(&["lib-pack", "lib-docs"]);
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance()],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let outputs = artifacts(&world.publish_one(&world.ask_for("lib")).unwrap());
    for artifact in &outputs {
        for (kind, signer) in [
            (ClaimKind::Review, "a"),
            (ClaimKind::Test, "b"),
            (ClaimKind::Acceptance, "a"),
            (ClaimKind::Acceptance, "b"),
        ] {
            // A test that passed, as every test counts only passed.
            let body = match kind {
                ClaimKind::Test => json!({ "result": "PASSED" }),
                _ => json!({}),
            };
            attach(&world, artifact, kind, signer, body);
        }
    }
    let subject = named_version("0.2.0");
    let (judging, _) = judged(&world, &subject, &channel(vec![])).unwrap();
    let history = world.history();
    let head = history.head(&world.main).unwrap();
    let at_head = Landed::check(world.fakes.seams().landing.as_ref(), &world.main, &head).unwrap();
    let component = lib(&world);

    proptest!(|(wanted in required_claim())| {
        // A signer of the case's own, so no case keeps the calls of those
        // before it.
        let mut seams = world.fakes.seams();
        seams.signers = vec![Box::new(FakeSigner::new())];
        let made_it = |signer: &NamedSigner| match wanted.kind {
            ClaimKind::Verdict => {
                signer.id.as_str() == LANDING
                    && wanted
                        .check
                        .as_ref()
                        .is_some_and(|c| c.as_str() != "fmt" && signer.checks.contains(c))
            }
            ClaimKind::Review => signer.id.as_str() == "a",
            ClaimKind::Test => signer.id.as_str() == "b",
            _ => false,
        };
        let counts = wanted
            .signers
            .iter()
            .any(|s| s.kinds.contains(&wanted.kind) && made_it(s));
        let gathered = check::Gathered::of(
            &seams,
            &history,
            &Asked {
                branch: &world.main,
                at_head: &at_head,
                component: &component,
                subject: &subject,
                counted: None,
                at: timber_fakes::NOW,
                acted: false,
            },
        );
        let count = judging
            .judge(&gathered.checking(), (&stable(), &channel(vec![wanted.clone()])))
            .unwrap();
        if counts {
            prop_assert!(matches!(count, Count::Counted { .. }), "{:?}", count);
        } else {
            let (artifact, lacking, why) = wanting(count);
            prop_assert_eq!(&artifact, &outputs[0]);
            prop_assert_eq!(&lacking, &wanted);
            // A pass of `test` and one of `lint` are carried.
            let carried = wanted.kind == ClaimKind::Verdict
                && wanted.check.as_ref().is_some_and(|c| c.as_str() != "fmt");
            if carried {
                prop_assert!(matches!(why, WhyWanting::Uncounted(_)), "{:?}", why);
            } else {
                prop_assert_eq!(why, WhyWanting::Missing);
            }
        }
    });
}

#[test]
fn a_provenance_naming_another_revision_does_not_count() {
    let (world, published) = published(vec![provenance()]);
    let builder = FakeSigner::new();
    builder.hold(&SignerId::new("builder"));
    for artifact in artifacts(&published)
        .into_iter()
        .chain([notes(&published).0])
    {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let claim = form::at_revision(
            Claim::from_envelope(&held[0]).unwrap(),
            Revision::new("0".repeat(40)),
        );
        let other = builder.sign(&claim, &SignerId::new("builder")).unwrap();
        world.fakes.store.attach(&artifact, &other).unwrap();
    }
    let required = wanted(
        ClaimKind::Provenance,
        named("builder", &[ClaimKind::Provenance], &[]),
        AskedOf::Every,
    );
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![required.clone()])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, required);
    assert_eq!(why, WhyWanting::Missing);
}

#[test]
fn a_report_counts_only_of_the_installation_required() {
    let (world, published) = published(vec![provenance()]);
    let (_, index) = version_of(&published);
    let report = |installation: &str| RequiredClaim {
        installation: Some(timber_seams::InstallationName::new(installation)),
        ..wanted(
            ClaimKind::Report,
            named("deployer", &[ClaimKind::Report], &[]),
            AskedOf::Every,
        )
    };
    attach(
        &world,
        index,
        ClaimKind::Report,
        "deployer",
        json!({
            "installation": "first",
            "component": "lib",
            "channel": "stable",
            "version": "0.2.0",
            "index": index,
            "runs": index,
            "converged_at": "2026-01-01T00:00:00Z",
            "at": 0,
        }),
    );
    let (_, claim, _) = wanting(count(&world, &channel(vec![report("second")])));
    assert_eq!(claim, report("second"));
    let counted = count(&world, &channel(vec![report("first")]));
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
}

// Requirement: An artifact's making is told by its publisher's provenance

#[test]
fn a_policy_that_asks_no_provenance_judges_the_notes_as_built() {
    let (world, published) = published(vec![tested()]);
    let (artifact, claim, _) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, notes(&published).0);
    assert_eq!(claim, tested());
}

#[test]
fn a_build_less_provenance_from_a_signer_named_for_no_provenance_makes_nothing_rendered() {
    let (world, published) = published(vec![tested()]);
    let (notes, _) = notes(&published);
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![
                wanted(
                    ClaimKind::Provenance,
                    named("builder", &[ClaimKind::Provenance], &[]),
                    AskedOf::Every,
                ),
                tested(),
            ],
        },
    );
    let (artifact, claim, _) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim.kind, ClaimKind::Provenance);
    assert_ne!(artifact, notes);
}

// Requirement: An expired signer's claim does not count

#[test]
fn a_provenance_from_an_expired_signer_refuses_naming_it() {
    let (world, published) = published(vec![provenance(), tested()]);
    world.fakes.signer.expire(&SignerId::new(HOST));
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, provenance());
    assert_eq!(
        why,
        WhyWanting::Expired {
            signer: SignerId::new(HOST)
        }
    );
}

#[test]
fn an_expired_signers_claim_a_move_counted_keeps_counting() {
    let (world, _) = published(vec![provenance(), tested()]);
    let Count::Counted { claims } = count(&world, &channel(vec![])) else {
        panic!("the version was not counted before the signer expired")
    };
    world.fakes.signer.expire(&SignerId::new(HOST));
    let (_, now) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    assert!(
        matches!(
            now,
            Count::Wanting {
                why: WhyWanting::Expired { .. },
                ..
            }
        ),
        "{now:?}"
    );
    let (_, counted) =
        judged_counting(&world, &named_version("0.2.0"), &channel(vec![]), &claims).unwrap();
    assert_eq!(counted, Count::Counted { claims });
}

// Requirement: A new move counts each claim through its signer's entry at
// the landed head

/// `listing` under `key`.
fn keyed(listing: NamedSigner, key: &str) -> NamedSigner {
    NamedSigner {
        verified_by: key.into(),
        ..listing
    }
}

fn host() -> NamedSigner {
    named(HOST, &[ClaimKind::Provenance], &[])
}

/// A policy landed after `0.2.0` that lists `signers` alone; its revision.
fn listing_after(world: &World, signers: &[NamedSigner]) -> Revision {
    let later = world.next("chore: change the signers");
    world.fakes.policy.signers_at(&later, signers);
    later
}

/// Every artifact of `published`, its notes' last.
fn every_artifact(published: &Published) -> Vec<Digest> {
    let mut all = artifacts(published);
    all.push(notes(published).0);
    all
}

/// The envelopes of the provenances on each artifact of `published`.
fn provenances_of(world: &World, published: &Published) -> Vec<Digest> {
    every_artifact(published)
        .iter()
        .flat_map(|artifact| world.fakes.store.claims_of(artifact).unwrap())
        .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Provenance))
        .map(|e| e.digest())
        .collect()
}

/// The head lists the version's publisher no more, so its provenance counts
/// for no new move.
#[test]
fn a_signer_the_head_dropped_counts_for_no_new_move() {
    let (world, published) = published(vec![provenance()]);
    listing_after(&world, &[]);
    let (artifact, claim, _) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, provenance());
}

/// The head lists the publisher under a new key: its provenance signed by
/// the older one counts for no new move, and one signed by the newer does.
#[test]
fn a_new_move_reads_a_signers_new_key() {
    let (world, published) = published(vec![provenance()]);
    listing_after(&world, &[keyed(host(), "host's new key")]);
    let mut under: Vec<(Digest, &str)> = provenances_of(&world, &published)
        .into_iter()
        .map(|envelope| (envelope, "host's key"))
        .collect();
    let judged = |under: &[(Digest, &str)]| {
        let seams = seams_keyed(&world, under);
        let (subject, asks) = (named_version("0.2.0"), channel(vec![]));
        judged_in(
            &world,
            &seams,
            &subject,
            &asks,
            &[],
            timber_fakes::NOW,
            false,
        )
        .unwrap()
        .1
    };
    assert_eq!(wanting(judged(&under)).1, provenance());

    let signer = FakeSigner::new();
    signer.hold(&SignerId::new(HOST));
    for artifact in every_artifact(&published) {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let mut claim = Claim::from_envelope(&held[0]).unwrap();
        claim.body["again"] = json!(true);
        let again = signer.sign(&claim, &SignerId::new(HOST)).unwrap();
        world.fakes.store.attach(&artifact, &again).unwrap();
        under.push((again.digest(), "host's new key"));
    }
    let count = judged(&under);
    let Count::Counted { claims } = &count else {
        panic!("the newer key's provenance did not count: {count:?}")
    };
    assert!(under[3..].iter().all(|(again, _)| claims.contains(again)));
}

/// The head lets the landing's signer claim no verdict of `test`, so the
/// one it signed counts for no new move.
#[test]
fn a_signer_that_may_claim_less_at_the_head_counts_for_less() {
    let (world, _) = published(vec![provenance(), tested()]);
    let less = named(LANDING, &[ClaimKind::Verdict], &["lint"]);
    listing_after(&world, &[host(), less]);
    let (_, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(claim, tested());
    let why = uncounted(why);
    assert_eq!(
        (why.signer.as_str(), why.because),
        (LANDING, Because::Check)
    );
}

/// `beta` holds `0.2.0`, its move having counted the publisher's
/// provenance, and the head lists the publisher no more: a move of `stable`
/// to `0.2.0` is refused naming the provenance and the publisher.
#[test]
fn a_version_beta_holds_is_judged_again_for_stable() {
    let (world, published) = published(vec![provenance()]);
    let Count::Counted { claims } = count(&world, &channel(vec![])) else {
        panic!("0.2.0 did not count while its publisher was listed")
    };
    let (version, index) = version_of(&published);
    let promotion = Promotion {
        policy: timber_seams::Satisfied {
            revision: world.head.clone(),
            claims,
        },
        to: Moved {
            version: version.clone(),
            index: index.clone(),
        },
        channel: lib_beta().name,
        ..a_move(None, "0.2.0")
    };
    let moved = world
        .fakes
        .signer
        .sign(&promotion.claim(world.head.clone()), &SignerId::new(HOST))
        .unwrap();
    let drive_store = &world.fakes.drive_store;
    drive_store.append(&lib_beta(), &moved, None).unwrap();
    let head = listing_after(&world, &[]);
    let lib_stable = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("stable"));
    world.fakes.policy.require(
        Audience::Channel(lib_stable.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: Some(lib_beta().name),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
    let answer = world.chuck_moves(&timber_core::PromoteAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        channel: lib_stable.name,
        to: timber_core::To::Version(version.clone()),
        from: None,
        at: timber_fakes::NOW,
    });
    let Err(SeamError::Refused(refused)) = answer else {
        panic!("stable moved: {answer:?}")
    };
    assert!(
        matches!(
            &refused.why,
            Why::Wanting { kind: ClaimKind::Provenance, signers, .. }
                if *signers == [SignerId::new(HOST)]
        ),
        "{refused:?}"
    );
    assert!(refused.said.as_deref().unwrap().contains(head.as_str()));
}

// Requirement: A change cannot name the key that its own results count by

/// `studio`, a computer listed under `key` for a verdict of `test`.
fn studio(key: &str) -> NamedSigner {
    keyed(named(STUDIO, &[ClaimKind::Verdict], &["test"]), key)
}

/// A verdict of `test` from any of `signers`.
fn tested_by(signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        signers,
        ..tested()
    }
}

/// `lib` published at `at`, each output's build carrying `studio`'s pass of
/// `test` and the landing's of its task: its version, and the envelope of
/// each of `studio`'s passes under `key`.
fn published_by_studio<'a>(
    world: &World,
    at: &Revision,
    key: &'a str,
) -> (Version, Vec<(Digest, &'a str)>) {
    let mut under = Vec::new();
    let version = published_passing(world, at, |build| {
        let pass = verdict_at(at, &[("test", Outcome::Pass)], build, STUDIO).remove(0);
        under.push((pass.envelope.digest(), key));
        Some(pass)
    });
    (version, under)
}

/// `lib` published at `at`, each output's build carrying what `pass` gives
/// it and the maker's pass of its task.
fn published_passing(
    world: &World,
    at: &Revision,
    mut pass: impl FnMut(&BuildId) -> Option<Verdict>,
) -> Version {
    for o in ["lib-pack", "lib-docs"] {
        let build = build_of(o, at);
        let task = format!("{o}:make");
        let made = verdict_at(at, &[(&task, Outcome::Pass)], &build, MAKER).remove(0);
        if let Some(pass) = pass(&build) {
            world.fakes.landing.verdict(at, pass);
        }
        world.fakes.landing.verdict(at, made);
        let store = &world.fakes.store;
        let archive = format!("the archive of {build}");
        let digest = store.put_bytes(archive.as_bytes()).unwrap().digest;
        store
            .name(&timber_core::cache_name(&build), &digest, None)
            .unwrap();
    }
    published_next(world, at)
}

/// `version` judged for a new move, each envelope of `under` verifying
/// under the key beside it alone.
fn judged_keyed(world: &World, version: &Version, under: &[(Digest, &str)]) -> Count {
    let (subject, asks) = (Subject::Named(version.clone()), channel(vec![]));
    let seams = seams_keyed(world, under);
    judged_after(
        world,
        &seams,
        &subject,
        &asks,
        None,
        timber_fakes::NOW,
        false,
    )
    .unwrap()
    .1
}

/// A world whose head was judged by the policy at its start, which requires
/// a verdict of `test` from `before`, and whose own policy requires it from
/// `after`.
fn studio_changed(before: &[NamedSigner], after: &[NamedSigner]) -> World {
    let world = World::new();
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &world.head, &world.start);
    for (at, signers) in [(&world.start, before), (&world.head, after)] {
        accepts_at(&world, at, vec![provenance(), tested_by(signers.to_vec())]);
        let listed = [&[host()], signers].concat();
        world.fakes.policy.signers_at(at, &listed);
    }
    world
}

/// The landing that lists `studio` is not released on `studio`'s result,
/// and the next one is.
#[test]
fn own_key_listed_by_the_landing_counts_from_the_next_one() {
    let landing = named(LANDING, &[ClaimKind::Verdict], &["test"]);
    let both = [landing.clone(), studio("k1")];
    let world = studio_changed(&[landing], &both);
    let (version, under) = published_by_studio(&world, &world.head, "k1");
    let (_, claim, _) = wanting(judged_keyed(&world, &version, &under));
    assert_eq!(claim.check, tested().check);

    let next = world.next("feat: lib grows more");
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &next, &world.head);
    accepts_at(&world, &next, vec![provenance(), tested_by(both.to_vec())]);
    let listed = [&[host()], &both[..]].concat();
    world.fakes.policy.signers_at(&next, &listed);
    let (version, under) = published_by_studio(&world, &next, "k1");
    let count = judged_keyed(&world, &version, &under);
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
}

/// A landing that lists another key for `studio` is released neither on a
/// result by the new key nor on one by the older.
#[test]
fn own_key_swapped_by_the_landing_does_not_count() {
    for signed_by in ["k2", "k1"] {
        let world = studio_changed(&[studio("k1")], &[studio("k2")]);
        let (version, under) = published_by_studio(&world, &world.head, signed_by);
        let (_, claim, why) = wanting(judged_keyed(&world, &version, &under));
        assert_eq!(claim, tested_by(vec![studio("k1")]), "{signed_by}");
        // The judging revision's policy is asked first, and the head's where
        // that one counts it.
        let lacks_it = if signed_by == "k2" {
            &world.start
        } else {
            &world.head
        };
        let why = uncounted(why);
        assert_eq!(why.signer, SignerId::new(STUDIO));
        assert_eq!((&why.revision, why.because), (lacks_it, Because::OtherKey));
        assert_eq!(lines(&why), [] as [String; 0]);
    }
}

/// The landing adds a comment after `studio`'s key, which stays the same.
#[test]
fn own_key_written_another_way_counts() {
    let world = studio_changed(&[studio("k1")], &[studio("k1 studio@acme")]);
    let (version, under) = published_by_studio(&world, &world.head, "k1");
    let count = judged_keyed(&world, &version, &under);
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
}

/// A move counted `studio`'s result, and the head lists `studio` under
/// another key since: an apply of that move counts it, and a new move does
/// not.
#[test]
fn own_key_changed_after_a_move_keeps_what_it_counted() {
    let world = studio_changed(&[studio("k1")], &[studio("k1")]);
    let (version, under) = published_by_studio(&world, &world.head, "k1");
    let Count::Counted { claims } = judged_keyed(&world, &version, &under) else {
        panic!("studio's result did not count while its key was listed")
    };
    let moved_at = timber_seams::Satisfied {
        revision: world.head.clone(),
        claims,
    };
    listing_after(&world, &[host(), studio("k2")]);
    wanting(judged_keyed(&world, &version, &under));
    let (_, count) = judged_after(
        &world,
        &seams_keyed(&world, &under),
        &Subject::Named(version),
        &channel(vec![]),
        Some(&moved_at),
        timber_fakes::NOW,
        false,
    )
    .unwrap();
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
}

// Requirement: A refusal over a result that does not count names its signer
// and why

/// Why a pass that is carried does not count.
fn uncounted(why: WhyWanting) -> Uncounted {
    match why {
        WhyWanting::Uncounted(uncounted) => uncounted,
        other => panic!("{other:?}"),
    }
}

/// Each line to write, after its table.
fn lines(uncounted: &Uncounted) -> Vec<String> {
    let lines = uncounted.lines.iter();
    lines.map(|l| format!("{} {}", l.table, l.line)).collect()
}

/// The landing's signer, listed for a verdict of `test`.
fn landing() -> NamedSigner {
    named(LANDING, &[ClaimKind::Verdict], &["test"])
}

/// What a version that carries `pass` for each build lacks, and why, where
/// the policy that judges it lists `listed` and requires a verdict of `test`
/// from `asked`.
fn refused_over(
    listed: &[NamedSigner],
    asked: &[NamedSigner],
    pass: impl Fn(&World, &BuildId) -> Option<Verdict>,
) -> (World, WhyWanting) {
    let world = studio_changed(asked, asked);
    let listed = [&[host()], listed].concat();
    for at in [&world.start, &world.head] {
        world.fakes.policy.signers_at(at, &listed);
    }
    let version = published_passing(&world, &world.head, |build| pass(&world, build));
    let (_, claim, why) = wanting(judged_really(&world, &version, &channel(vec![])));
    assert_eq!(claim, tested_by(asked.to_vec()));
    (world, why)
}

/// `version` judged for a new move, the real host key half bound.
fn judged_really(world: &World, version: &Version, asks: &Required) -> Count {
    let seams = computer::seams(&world.fakes);
    let subject = Subject::Named(version.clone());
    let now = timber_fakes::NOW;
    judged_after(world, &seams, &subject, asks, None, now, false)
        .unwrap()
        .1
}

/// A pass of `test` by `computer`, in the merge queue's signing name.
fn result_of(computer: &Computer, world: &World, build: &BuildId) -> Option<Verdict> {
    Some(computer.pass(RESULT_NAMESPACE, &world.head, "test", build.as_str()))
}

/// The refusal gives the table to write and the requirement with `studio`
/// in it, in its words too.
#[test]
fn uncounted_key_not_listed_gives_the_lines_that_name_it() {
    let studio = Computer::new();
    let (world, why) = refused_over(&[landing()], &[landing()], |world, build| {
        result_of(&studio, world, build)
    });
    let words = check::wanting_words(&tested(), &why);
    let why = uncounted(why);
    assert_eq!(
        (why.signer.as_str(), why.check.as_str(), why.because),
        (STUDIO, "test", Because::Key)
    );
    assert_eq!(why.revision, world.start);
    let given = [
        format!("ssh = \"{}\"", studio.ssh()),
        "kinds = [\"verdict\"]".to_string(),
        "checks = [\"test\"]".to_string(),
        format!(
            "{{ kind = \"verdict\", check = \"test\", signers = [\"{LANDING}\", \"studio\"] }}"
        ),
    ];
    let tables = ["[signers.studio]"; 3].into_iter().chain(["[acceptance]"]);
    let expected: Vec<String> = tables
        .zip(&given)
        .map(|(t, l)| format!("{t} {l}"))
        .collect();
    assert_eq!(lines(&why), expected);
    for said in given
        .iter()
        .map(String::as_str)
        .chain([STUDIO, world.start.as_str()])
    {
        assert!(words.contains(said), "{words}");
    }
}

#[test]
fn uncounted_check_and_kind_give_the_one_that_is_lacking() {
    let studio = Computer::new();
    for (kinds, checks, because, line) in [
        (
            ClaimKind::Verdict,
            ["lint"],
            Because::Check,
            "[signers.studio] checks = [\"lint\", \"test\"]",
        ),
        (
            ClaimKind::Report,
            ["test"],
            Because::Kind,
            "[signers.studio] kinds = [\"report\", \"verdict\"]",
        ),
    ] {
        let listed = [studio.listed(&[kinds], &checks)];
        let (_, why) = refused_over(&listed, &listed, |world, build| {
            result_of(&studio, world, build)
        });
        let why = uncounted(why);
        assert_eq!(why.because, because);
        assert_eq!(lines(&why), [line]);
    }
}

#[test]
fn uncounted_signer_that_the_requirement_leaves_out_gives_the_requirement() {
    let studio = Computer::new();
    let listed = [landing(), studio.listed(&[ClaimKind::Verdict], &["test"])];
    let (_, why) = refused_over(&listed, &[landing()], |world, build| {
        result_of(&studio, world, build)
    });
    let why = uncounted(why);
    assert_eq!(why.because, Because::Requirement);
    let line = format!(
        "[acceptance] {{ kind = \"verdict\", check = \"test\", signers = [\"{LANDING}\", \"studio\"] }}"
    );
    assert_eq!(lines(&why), [line]);
}

#[test]
fn uncounted_result_in_timbers_name_gives_no_line() {
    let studio = Computer::new();
    let listed = [studio.listed(&[ClaimKind::Verdict], &["test"])];
    let (_, why) = refused_over(&listed, &listed, |world, build| {
        Some(studio.pass(NAMESPACE, &world.head, "test", build.as_str()))
    });
    let words = check::wanting_words(&tested(), &why);
    let why = uncounted(why);
    assert_eq!(
        (why.signer.as_str(), why.because),
        (STUDIO, Because::SigningName)
    );
    assert_eq!(lines(&why), [""; 0]);
    assert!(
        words.ends_with("only in the merge queue's signing name"),
        "{words}"
    );
}

/// `studio`'s pass is of a key not listed, and the landing's signer has
/// expired since it passed the same check.
#[test]
fn uncounted_result_is_named_after_an_expired_signer() {
    let world = studio_changed(&[landing()], &[landing()]);
    let studio = Computer::new();
    let version = published_passing(&world, &world.head, |build| {
        let theirs = verdict_at(&world.head, &[("test", Outcome::Pass)], build, LANDING);
        let landing = &world.fakes.landing;
        landing.verdict(&world.head, result_of(&studio, &world, build).unwrap());
        theirs.into_iter().next()
    });
    let signer = SignerId::new(LANDING);
    world.fakes.signer.expire(&signer);
    let (_, _, why) = wanting(judged_really(&world, &version, &channel(vec![])));
    assert_eq!(why, WhyWanting::Expired { signer });
}

#[test]
fn uncounted_is_no_answer_where_no_result_is_carried() {
    let (_, why) = refused_over(&[landing()], &[landing()], |_, _| None);
    assert_eq!(why, WhyWanting::Missing);
    let words = check::wanting_words(&tested(), &why);
    assert!(
        words.ends_with("no claim attached counts for it"),
        "{words}"
    );
}

/// A verdict that the channel itself requires is read at the head, and its
/// line is under the channel's table.
#[test]
fn uncounted_requirement_of_a_channel_is_given_under_its_table() {
    let studio = Computer::new();
    let listed = [landing(), studio.listed(&[ClaimKind::Verdict], &["test"])];
    let world = studio_changed(&listed, &listed);
    let version = published_passing(&world, &world.head, |build| {
        result_of(&studio, &world, build)
    });
    let asks = channel(vec![tested_by(vec![landing()])]);
    let (_, _, why) = wanting(judged_really(&world, &version, &asks));
    let why = uncounted(why);
    assert_eq!(
        (&why.revision, why.because),
        (&world.head, Because::Requirement)
    );
    assert_eq!(why.lines[0].table, "[channels.lib.stable]");
}

/// The judging revision counts the result, and the head lists no `studio`.
#[test]
fn uncounted_by_a_head_that_lists_no_such_signer_is_unlisted() {
    let world = studio_changed(&[landing(), studio("k1")], &[landing()]);
    let (version, under) = published_by_studio(&world, &world.head, "k1");
    let (_, _, why) = wanting(judged_keyed(&world, &version, &under));
    let (signer, revision) = (SignerId::new(STUDIO), world.head.clone());
    assert_eq!(why, WhyWanting::Unlisted { signer, revision });
}

// Requirement: A refusal says that the landed head no longer lists a signer

/// The refusal names the signer the head dropped and the head, and says so
/// in words a person reads.
#[test]
fn a_dropped_signer_is_named_with_the_head() {
    let (world, _) = published(vec![provenance()]);
    let head = listing_after(&world, &[]);
    let (_, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(
        why,
        WhyWanting::Unlisted {
            signer: SignerId::new(HOST),
            revision: head.clone(),
        }
    );
    let words = check::wanting_words(&claim, &why);
    assert!(
        words.ends_with(&format!("the policy at {head} lists no signer {HOST}")),
        "{words}"
    );
}

/// The requirement names a signer the head dropped and the publisher, whose
/// identity has expired: the expired one, whose claim is there, is named.
#[test]
fn an_expired_signer_is_named_before_a_dropped_one() {
    let mut either = provenance();
    let laptop = named("laptop", &[ClaimKind::Provenance], &[]);
    either.signers.insert(0, laptop);
    let (world, _) = published(vec![either]);
    listing_after(&world, &[host()]);
    world.fakes.signer.expire(&SignerId::new(HOST));
    let (_, _, why) = wanting(count(&world, &channel(vec![])));
    let signer = SignerId::new(HOST);
    assert_eq!(why, WhyWanting::Expired { signer });
}

// Requirement: A check holds a version to the policy its provenance names

/// The policy file at `revision` holds `text`; its digest.
fn policy_file_at(world: &World, revision: &Revision, text: &str) -> Digest {
    let policy = Digest::of(text.as_bytes());
    world.fakes.policy.signs_over(
        revision,
        timber_seams::SignedOver {
            policy: policy.clone(),
            ..timber_seams::SignedOver::nothing()
        },
    );
    policy
}

/// A second provenance of each artifact by the publisher, each naming
/// another policy, by `digest`, as SLSA's `resolvedDependencies` names it.
fn provenances_naming(world: &World, published: &Published, digest: &serde_json::Value) {
    let signer = FakeSigner::new();
    signer.hold(&SignerId::new(HOST));
    for artifact in every_artifact(published) {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let claim = form::judged_by(Claim::from_envelope(&held[0]).unwrap(), digest);
        let naming = signer.sign(&claim, &SignerId::new(HOST)).unwrap();
        world.fakes.store.attach(&artifact, &naming).unwrap();
    }
}

/// The head judged at the start, its judging revision, whose policy file and
/// the head's differ; the digest of each.
fn judged_at_the_start(world: &World) -> (Digest, Digest) {
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
    let judging = policy_file_at(world, &world.start, "the judging revision's policy");
    let head = policy_file_at(world, &world.head, "the head's policy");
    (judging, head)
}

#[test]
fn a_provenance_that_names_the_judging_revisions_policy_counts() {
    let mut judging = None;
    let (world, published) = published_after(vec![provenance()], |world| {
        judging = Some(judged_at_the_start(world).0);
    });
    for artifact in every_artifact(&published) {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let claim = Claim::from_envelope(&held[0]).unwrap();
        let named = timber_verify::provenance::policies(&claim);
        assert_eq!(named, std::slice::from_ref(&judging));
    }
    let count = count(&world, &channel(vec![]));
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
}

/// The judging revision's policy holds a key that timber does not know: its
/// acceptance, its declarations and its digest are read without the key,
/// and the version read for judging names it.
#[test]
fn unknown_key_at_the_judging_revision_is_left_out_of_a_check() {
    let (world, _) = published_after(vec![provenance(), tested()], |world| {
        judged_at_the_start(world);
    });
    let keys = crate::world::misspelled(&world.fakes.policy, &world.start);
    let (judging, count) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
    assert_eq!(judging.unknown_keys, keys);
}

/// The policy named is the head's, not the judging revision's, or is named
/// by no SHA-256 digest: the version is refused, though its publisher's
/// first provenance names the right one and counts, saying both digests, before a
/// claim it lacks and before a check it does not meet.
#[test]
fn a_provenance_that_names_another_policy_refuses_the_version() {
    let review = wanted(
        ClaimKind::Review,
        named("a", &[ClaimKind::Review], &[]),
        AskedOf::Every,
    );
    for by_digest in [true, false] {
        let mut policies = None;
        let (world, published) = published_after(vec![provenance()], |world| {
            policies = Some(judged_at_the_start(world));
        });
        let (judging, head) = policies.unwrap();
        let digest = if by_digest {
            json!({ "sha256": head.hex() })
        } else {
            json!({ "gitCommit": world.head })
        };
        provenances_naming(&world, &published, &digest);
        let (artifact, claim, why) = wanting(count(
            &world,
            &channel(vec![required_check(TOOLS), review.clone()]),
        ));
        assert_eq!(artifact, artifacts(&published)[0]);
        assert_eq!(claim, provenance());
        let named = by_digest.then(|| head.clone());
        assert_eq!(
            why,
            WhyWanting::OtherPolicy {
                signer: SignerId::new(HOST),
                named: named.clone(),
                read: judging.clone(),
                revision: world.start.clone(),
            }
        );
        let words = check::wanting_words(&claim, &why);
        assert!(words.contains(judging.as_str()), "{words}");
        assert_eq!(words.contains(head.as_str()), by_digest, "{words}");
    }
}

/// No provenance that counts names a policy, as a timber of before signed
/// none, though one by a signer that no requirement names does: the version
/// counts, and the policy file's digest is not asked.
#[test]
fn a_version_whose_provenance_names_no_policy_passes() {
    let (world, published) = signed_in(Form::Before, || published(vec![provenance()]));
    judged_at_the_start(&world);
    let stranger = FakeSigner::new();
    let laptop = SignerId::new("laptop");
    stranger.hold(&laptop);
    let artifact = &artifacts(&published)[0];
    let held = world.fakes.store.claims_of(artifact).unwrap();
    let claim = Claim::from_envelope(&held[0]).unwrap();
    let claim = form::judged_by(claim, &json!({ "sha256": "00" }));
    let envelope = stranger.sign(&claim, &laptop).unwrap();
    world.fakes.store.attach(artifact, &envelope).unwrap();
    let before = world.fakes.policy.calls().len();
    let count = count(&world, &channel(vec![]));
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
    let asked = &world.fakes.policy.calls()[before..];
    assert!(
        asked.iter().all(|c| c.op != PolicyOp::SignedOver),
        "{asked:?}"
    );
}

// Requirement: An independent rebuild is counted, never made

fn rebuild() -> RequiredClaim {
    RequiredClaim {
        signers: vec![
            named(HOST, &[ClaimKind::Provenance, ClaimKind::Rebuild], &[]),
            named("verifier", &[ClaimKind::Rebuild], &[]),
        ],
        ..wanted(
            ClaimKind::Rebuild,
            named("verifier", &[], &[]),
            AskedOf::Built,
        )
    }
}

fn rebuild_by(world: &World, published: &Published, signer: &str, matched: bool) {
    for artifact in artifacts(published) {
        attach(
            world,
            &artifact,
            ClaimKind::Rebuild,
            signer,
            json!({ "matched": matched }),
        );
    }
}

#[test]
fn a_rebuild_that_did_not_match_does_not_count_and_one_that_did_does() {
    let (world, published) = published(vec![provenance()]);
    rebuild_by(&world, &published, "verifier", false);
    let (_, _, why) = wanting(count(&world, &channel(vec![rebuild()])));
    assert_eq!(
        why,
        WhyWanting::Unmatched {
            signer: SignerId::new("verifier")
        }
    );
    rebuild_by(&world, &published, "verifier", true);
    let counted = count(&world, &channel(vec![rebuild()]));
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
}

// Requirement: A verdict counts only carried in the artifact's provenance

#[test]
fn a_verdict_attached_on_its_own_does_not_count() {
    let world = World::new();
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance(), tested()],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    for artifact in artifacts(&published) {
        attach(
            &world,
            &artifact,
            ClaimKind::Verdict,
            LANDING,
            json!({ "check": "test", "outcome": "pass" }),
        );
    }
    let (artifact, claim, _) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, tested());
}

// Requirement: A verdict of an output's task is asked of that output's
// artifact alone

/// The landing's verdict of `task`, asked of built artifacts alone.
fn task_verdict(task: &str) -> RequiredClaim {
    RequiredClaim {
        check: Some(Check::new(task)),
        ..wanted(
            ClaimKind::Verdict,
            named(MAKER, &[ClaimKind::Verdict], &[task]),
            AskedOf::Built,
        )
    }
}

/// Each output's artifact, told by the host's counted provenance, is
/// asked the verdict of its own task alone, and carries it: the version
/// counts though neither artifact carries the other's.
#[test]
fn each_artifact_is_asked_the_verdict_of_its_own_task_alone() {
    let (world, _) = published(vec![
        provenance(),
        task_verdict("lib-pack:make"),
        task_verdict("lib-docs:make"),
    ]);
    let counted = count(&world, &channel(vec![]));
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
}

/// A policy that asks no provenance tells no artifact's output, so each
/// built artifact is asked every task's verdict, and the first lacks the
/// other's.
#[test]
fn with_no_provenance_asked_a_tasks_verdict_is_asked_of_each_built_artifact() {
    let (world, published) = published(vec![
        task_verdict("lib-pack:make"),
        task_verdict("lib-docs:make"),
    ]);
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, task_verdict("lib-docs:make"));
    assert_eq!(why, WhyWanting::Missing);
}

/// The verdict of a task whose output no artifact of the version is told
/// as is asked of each built artifact, so a version without that output
/// is refused, naming its first artifact.
#[test]
fn a_tasks_verdict_whose_output_no_artifact_is_told_as_is_asked_of_each() {
    let (world, published) = published(vec![provenance()]);
    let mut declared = world.declared.clone();
    let lib = declared
        .components
        .iter_mut()
        .find(|c| c.name == ComponentName::new("lib"))
        .unwrap();
    lib.outputs.push(timber_seams::OutputName::new("lib-extra"));
    declared.tasks.insert(
        timber_seams::OutputName::new("lib-extra"),
        timber_seams::BuildTask::new("lib-extra:make"),
    );
    world.fakes.policy.declares(declared);
    let (artifact, claim, _) = wanting(count(
        &world,
        &channel(vec![task_verdict("lib-extra:make")]),
    ));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, task_verdict("lib-extra:make"));
}

/// The fake policy's declarations at `at` made the world's, with `lib`'s
/// outputs `outputs` and each of `tasks` an output made by its task.
fn redeclared(world: &World, at: &Revision, outputs: &[&str], tasks: &[(&str, &str)]) {
    let mut declared = world.declared.clone();
    let lib = declared
        .components
        .iter_mut()
        .find(|c| c.name == ComponentName::new("lib"))
        .unwrap();
    lib.outputs = outputs.iter().map(|o| OutputName::new(*o)).collect();
    for (output, task) in tasks {
        declared
            .tasks
            .insert(OutputName::new(*output), BuildTask::new(*task));
    }
    world.fakes.policy.declares_at_revision(at, declared);
}

/// The host's provenance of `artifact`, the version's own, as `signer`
/// signs it again of `to`, naming `output` and `build` and carrying
/// `carried` in place of its own verdicts; attached to `to`.
fn provenance_again(
    world: &World,
    artifact: &Digest,
    to: &Digest,
    signer: &str,
    (output, build): (&str, BuildId),
    carried: Vec<Carried>,
) {
    let own = world
        .fakes
        .store
        .claims_of(artifact)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .find(|c| c.kind == ClaimKind::Provenance)
        .unwrap();
    let mut provenance = Provenance::of(&own).unwrap();
    provenance.output = OutputName::new(output);
    provenance.carried = carried;
    let claim = provenance.claim(to.clone(), world.head.clone(), build);
    let theirs = FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let envelope = theirs.sign(&claim, &SignerId::new(signer)).unwrap();
    world.fakes.store.attach(to, &envelope).unwrap();
}

/// A task that the policy at the version's judging revision names for two
/// outputs, `lib-pack` and `lib-extra`, is asked of each built artifact where the version lacks
/// `lib-extra`'s, though `lib-pack`'s carries it: the fallback works per
/// output, so `lib-docs`'s artifact is asked it and lacks it.
#[test]
fn a_tasks_verdict_is_asked_of_each_where_one_of_its_outputs_is_lacking() {
    let (world, published) = published(vec![
        provenance(),
        task_verdict("lib-pack:make"),
        task_verdict("lib-docs:make"),
    ]);
    world.next("chore: declare the outputs again");
    redeclared(
        &world,
        &world.head,
        &["lib-pack", "lib-extra", "lib-docs"],
        &[("lib-extra", "lib-pack:make")],
    );
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[1]);
    assert_eq!(claim, task_verdict("lib-pack:make"));
    assert_eq!(why, WhyWanting::Missing);
}

/// An artifact whose counted provenance names an output the policy at the
/// version's judging revision does not declare is asked every output's task verdict, so `lib-docs`'s
/// artifact, told as no output of `lib`, lacks `lib-pack:make`'s.
#[test]
fn an_artifact_told_as_an_undeclared_output_is_asked_every_tasks_verdict() {
    let (world, published) = published(vec![provenance(), task_verdict("lib-pack:make")]);
    world.next("chore: declare the outputs again");
    redeclared(&world, &world.head, &["lib-pack"], &[]);
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[1]);
    assert_eq!(claim, task_verdict("lib-pack:make"));
    assert_eq!(why, WhyWanting::Missing);
}

/// Two counted provenances of one artifact that name different outputs
/// tell none: `lib-pack`'s artifact, also told as `lib-docs` by a second
/// provenance of the host's, is asked every task's verdict and lacks
/// `lib-docs:make`'s.
#[test]
fn provenances_that_name_different_outputs_tell_none() {
    let (world, published) = published(vec![
        provenance(),
        task_verdict("lib-pack:make"),
        task_verdict("lib-docs:make"),
    ]);
    let all = artifacts(&published);
    provenance_again(
        &world,
        &all[1],
        &all[0],
        HOST,
        ("lib-docs", build_of("lib-docs", &world.head)),
        vec![],
    );
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, all[0]);
    assert_eq!(claim, task_verdict("lib-docs:make"));
    assert_eq!(why, WhyWanting::Missing);
}

/// The verdict of a told output's task counts carried only in the
/// provenances that told it: a provenance from a signer the policy does
/// not name, carrying the landing's verdict of `lib-pack:make` on another
/// build, counts for neither artifact, so `lib-pack`'s, whose own carries
/// that task's verdict from a signer the policy does not name either,
/// lacks it.
#[test]
fn a_told_outputs_verdict_counts_only_in_the_provenances_that_told_it() {
    let world = World::new();
    world.verdict(
        "lib-pack:make",
        &build_of("lib-pack", &world.head),
        Outcome::Pass,
        "elsewhere",
    );
    world.tasks_passed(&["lib-docs"]);
    world.pushed(&["lib-pack", "lib-docs"]);
    // The publish is under a policy that lists no signer of a result.
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![
                provenance(),
                task_verdict("lib-pack:make"),
                task_verdict("lib-docs:make"),
            ],
        },
    );
    let all = artifacts(&published);
    let other = build_of("lib-pack-other", &world.head);
    let theirs = world.verdict("lib-pack:make", &other, Outcome::Pass, MAKER);
    for artifact in &all {
        provenance_again(
            &world,
            &all[0],
            artifact,
            "mallory",
            ("lib-pack", other.clone()),
            vec![Carried::from_landing(&theirs, &world.head)],
        );
    }
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, all[0]);
    assert_eq!(claim, task_verdict("lib-pack:make"));
    let why = uncounted(why);
    assert_eq!(
        (why.signer.as_str(), why.because),
        ("elsewhere", Because::Key)
    );
}

// Requirement: A verdict of another component's task is asked of no
// artifact

/// The world in sluice's shape: `lib`'s two outputs stand for sluice's
/// two archives and `web`'s `site` for its site, each made by its own
/// task. Its head grows the site too, so one publish makes a version of
/// each, every output carrying its own task's verdict; each version
/// requires the host's provenance and the verdict of all three tasks, as
/// sluice's `[acceptance]` does. Its versions, `lib`'s first.
fn both_published() -> (World, Vec<Published>) {
    let mut world = World::new();
    world.head = world.repo.touch("feat: the site grows", &["site"]);
    world.fakes = world.fakes_alike();
    let outputs = ["lib-pack", "lib-docs", "site"];
    world.tasks_passed(&outputs);
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![
                provenance(),
                task_verdict("lib-pack:make"),
                task_verdict("lib-docs:make"),
                task_verdict("site:make"),
            ],
        },
    );
    world.pushed(&outputs);
    let publish = world.publish(&world.ask()).expect("the publish answered");
    let names: Vec<&str> = publish.components.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(names, ["lib", "web"]);
    let published = publish
        .components
        .into_iter()
        .map(|(_, p)| p.expect("the version published"))
        .collect();
    (world, published)
}

/// Version 0.2.0 of `component` judged under the channel's `required`
/// at the branch's landed head.
fn count_of(world: &World, component: &str, required: &Required) -> Count {
    let seams = world.fakes.seams();
    let history = world.history();
    let head = history.head(&world.main).unwrap();
    let at_head = Landed::check(seams.landing.as_ref(), &world.main, &head).unwrap();
    let component = world
        .declared
        .components
        .iter()
        .find(|c| c.name == ComponentName::new(component))
        .cloned()
        .unwrap();
    let asked = Asked {
        branch: &world.main,
        at_head: &at_head,
        component: &component,
        subject: &named_version("0.2.0"),
        counted: None,
        at: timber_fakes::NOW,
        acted: false,
    };
    check::judge(&seams, &history, &asked, (&stable(), required))
        .expect("the check answered")
        .1
}

/// A verdict whose check is a task the policy names for another
/// component's output alone is asked of no artifact of the version: the
/// archives' version, whose artifacts carry their own tasks' verdicts,
/// is counted without `site:make`'s, and the site's version without
/// either archive's. Before, the archives' version was refused wanting
/// `site:make`'s, as run 50249723410 refused sluice 1.1.0 wanting
/// `site:archive`'s.
#[test]
fn each_components_version_is_asked_its_own_tasks_verdicts_alone() {
    let (world, _) = both_published();
    for component in ["lib", "web"] {
        let counted = count_of(&world, component, &channel(vec![]));
        assert!(
            matches!(counted, Count::Counted { .. }),
            "{component}: {counted:?}"
        );
    }
}

/// The fail-closed rule holds across components: `lib-pack`'s archive,
/// whose second provenance of the host's names `web`'s `site`, is told
/// as no output of `lib`, so it is asked every verdict of `lib`'s tasks
/// and lacks `lib-docs:make`'s.
#[test]
fn an_archive_told_as_no_output_of_its_component_is_asked_every_verdict() {
    let (world, published) = both_published();
    let all = artifacts(&published[0]);
    provenance_again(
        &world,
        &all[0],
        &all[0],
        HOST,
        ("site", build_of("lib-pack", &world.head)),
        vec![],
    );
    let (artifact, claim, why) = wanting(count_of(&world, "lib", &channel(vec![])));
    assert_eq!(artifact, all[0]);
    assert_eq!(claim, task_verdict("lib-docs:make"));
    assert_eq!(why, WhyWanting::Missing);
}

// Requirement: A version is counted or refused whole

#[test]
fn claims_that_cannot_be_read_are_unreadable_naming_the_digest() {
    let (world, _) = published(vec![provenance()]);
    world.fakes.store.fault(
        StoreOp::ClaimsOf,
        timber_fakes::Fault::Unreadable("connection reset by peer".into()),
        timber_fakes::Times::UntilHealed,
    );
    let Err(SeamError::Unreadable(u)) = judged(&world, &named_version("0.2.0"), &channel(vec![]))
    else {
        panic!("claims that cannot be read were judged")
    };
    assert_eq!(u.source.seam, Seam::Store);
    assert_eq!(u.said.as_deref(), Some("connection reset by peer"));
}

// Requirement: A move's signer is one the channel's policy names for its
// kind

/// `name` of `lib`, of `policy`, bound to `bound_to` where it names one,
/// coming after no installation and taking no prerelease.
pub(crate) fn declared(
    name: &str,
    policy: PromotionPolicy,
    bound_to: Option<&str>,
) -> DeclaredChannel {
    DeclaredChannel {
        channel: ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new(name)),
        policy,
        bound_to: bound_to.map(ChannelName::new),
        after: vec![],
        soak_time: None,
        prereleases: false,
        followers_see: vec![],
    }
}

/// Who signs a move in the properties: main's CI job's identity, a build
/// host's key, and two persons' passkeys.
const MOVERS: [&str; 4] = ["ci", "box", "desk", "laptop"];

/// The movers a mask names, each named for a promotion.
fn movers(mask: u8) -> Vec<NamedSigner> {
    MOVERS
        .iter()
        .enumerate()
        .filter(|(place, _)| mask & (1 << place) != 0)
        .map(|(_, id)| named(id, &[ClaimKind::Promotion], &[]))
        .collect()
}

fn ids(signers: &[NamedSigner]) -> Vec<SignerId> {
    signers.iter().map(|s| s.id.clone()).collect()
}

/// `beta` of `lib` in each shape the policy file answers: auto and bound
/// to none, taking prereleases or not; manual and bound to none; auto or
/// manual and bound to `first`; or auto, bound to `first` and coming
/// after the installations a mask names, naming a soak time or not.
fn moving() -> impl Strategy<Value = DeclaredChannel> {
    let policy = prop_oneof![Just(PromotionPolicy::Auto), Just(PromotionPolicy::Manual)];
    prop_oneof![
        any::<bool>().prop_map(|prereleases| DeclaredChannel {
            prereleases,
            ..declared("beta", PromotionPolicy::Auto, None)
        }),
        Just(declared("beta", PromotionPolicy::Manual, None)),
        policy.prop_map(|policy| declared("beta", policy, Some("first"))),
        (1..4u8, any::<bool>()).prop_map(|(mask, soaks)| DeclaredChannel {
            after: ["first", "second"]
                .iter()
                .enumerate()
                .filter(|(place, _)| mask & (1 << place) != 0)
                .map(|(_, e)| InstallationName::new(*e))
                .collect(),
            soak_time: soaks.then(|| SoakTime::parse("1h").unwrap()),
            ..declared("beta", PromotionPolicy::Auto, Some("first"))
        }),
    ]
}

fn asker() -> impl Strategy<Value = Asker> {
    prop_oneof![Just(Asker::Ci), Just(Asker::Person)]
}

/// What the policy's move names it moved on, or nothing.
fn cause() -> impl Strategy<Value = Option<Cause>> {
    prop_oneof![
        Just(None),
        Just(Some(Cause::Publish {
            revision: Revision::new("4f2a9c1"),
            index: Digest::of(b"0.2.0's index"),
        })),
        Just(Some(Cause::Reports(vec![Digest::of(b"first's report")]))),
        Just(Some(Cause::Requirements(vec![
            Digest::of(b"first's promotion"),
            Digest::of(b"first's report"),
        ]))),
    ]
}

/// A line's `require`: claims of any kind, each from movers that may
/// claim it and a promotion besides.
fn require() -> impl Strategy<Value = Vec<RequiredClaim>> {
    let kind = prop::sample::select(vec![
        ClaimKind::Review,
        ClaimKind::Verdict,
        ClaimKind::Rebuild,
        ClaimKind::Promotion,
    ]);
    prop::collection::vec(
        (kind, 0..16u8).prop_map(|(kind, mask)| RequiredClaim {
            kind,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: movers(mask)
                .into_iter()
                .map(|s| named(s.id.as_str(), &[kind, ClaimKind::Promotion], &[]))
                .collect(),
            asked_of: AskedOf::Built,
        }),
        0..3,
    )
}

fn why(answer: SeamResult<()>) -> Result<(), Why> {
    answer.map_err(|not| match not {
        SeamError::Refused(r) => r.why,
        other => panic!("the move's signer was answered {other:?}, not refused"),
    })
}

proptest! {
    /// A move counts only through the list its kind names: the policy's
    /// move through the channel's promoters, where its cause fits how the
    /// channel moves; a person's through its approvers, or each member
    /// that may claim a promotion where it names none, none where it names
    /// teams, whose members timber does not read, and never for a channel
    /// an `after` makes. Each refusal names the signer and who may sign, or
    /// the teams. A line's `require` adds no signer, and the approvers it
    /// names narrow who signs a person's move
    /// (a-gate-counts-an-approval-only-from-its-teams,
    /// a-moves-kind-names-the-list-its-signer-counts-through,
    /// a-channels-line-narrows-who-asks-and-never-widens-who-signs).
    #[test]
    fn a_moves_signer_counts_only_through_the_list_its_kind_names(
        channel in moving(),
        promoters in 0..16u8,
        may_promote in 0..16u8,
        approvers in prop::option::of(prop::collection::vec("@[a-z]{1,4}", 1..3)),
        require in require(),
        signer in prop::sample::select(MOVERS.to_vec()),
        asker in asker(),
        cause in cause(),
    ) {
        let required = |approvers: Approvers, require: Vec<RequiredClaim>| Required::Channel {
            claims: require,
            bound_to: None,
            promoted_by: movers(promoters),
            approvers,
        };
        let none_named = Approvers::NoneNamed(movers(may_promote));
        let line = match &approvers {
            Some(teams) => Approvers::Named(teams.iter().map(Team::new).collect()),
            None => none_named.clone(),
        };
        let signer = SignerId::new(signer);
        let answer = |required: &Required| {
            why(check::may_sign(&channel, required, &signer, asker, cause.as_ref()))
        };
        let answered = answer(&required(line.clone(), require.clone()));

        let after = channel.after.clone();
        let expected = match asker {
            Asker::Ci => {
                let fits = match &cause {
                    Some(Cause::Publish { .. }) => {
                        channel.policy == PromotionPolicy::Auto && after.is_empty()
                    }
                    Some(Cause::Reports(_)) => !after.is_empty(),
                    Some(Cause::Requirements(_)) => {
                        channel.policy == PromotionPolicy::Auto
                            && channel.bound_to.is_some()
                            && (after.is_empty() || channel.soak_time.is_some())
                    }
                    None => false,
                };
                let promoters = ids(&movers(promoters));
                if !fits {
                    Err(Why::CauseUnfit {
                        channel: channel.channel.clone(),
                        cause: cause.clone(),
                        policy: channel.policy,
                        after: after.clone(),
                    })
                } else if promoters.contains(&signer) {
                    Ok(())
                } else {
                    Err(Why::NotPromoter {
                        channel: channel.channel.clone(),
                        signer: signer.clone(),
                        promoters,
                    })
                }
            }
            Asker::Person if !after.is_empty() => Err(Why::MovesOnReports {
                channel: channel.channel.clone(),
                after,
            }),
            Asker::Person if approvers.is_some() => Err(Why::NoTeamMember {
                channel: channel.channel.clone(),
                teams: line.named().unwrap_or_default().to_vec(),
            }),
            Asker::Person => {
                let approvers = ids(line.signers());
                if approvers.contains(&signer) {
                    Ok(())
                } else {
                    Err(Why::NotApprover {
                        channel: channel.channel.clone(),
                        asker: signer.clone(),
                        approvers,
                        waits: None,
                    })
                }
            }
        };
        prop_assert_eq!(&answered, &expected);
        prop_assert_eq!(
            &answer(&required(line, vec![])),
            &answered,
            "a line's require changed who signs"
        );
        if answered.is_ok() {
            prop_assert_eq!(
                answer(&required(none_named, vec![])),
                Ok(()),
                "the approvers a line names widened who signs"
            );
        }
    }

    /// The policy's move counts by an executor that the policy lists: by a
    /// key made in no run, and by a workflow made in a run on the governed
    /// branch alone, so a workflow whose signature names no run counts for
    /// nothing, and nor does a member that signs the policy's move. A
    /// person's counts only made in no run
    /// (a-channels-policy-says-which-executors-it-trusts,
    /// a-policys-move-counts-only-for-a-version-that-landed-on-its-branch,
    /// a-channel-move-is-signed-by-whoever-makes-it).
    #[test]
    fn a_move_counts_only_made_where_its_kind_is_made(
        asker in asker(),
        ran in prop::option::of(prop::option::of(
            prop::sample::select(vec!["main", "dev", "main2"]),
        )),
        signer in prop::sample::select(MOVERS.to_vec()),
        listed in prop::sample::select(vec!["key", "workflow", "member", "not listed"]),
        reads in prop::sample::select(vec![check::Reads::Landings, check::Reads::SignaturesAlone]),
        expired in any::<bool>(),
    ) {
        let main = Branch::new("main");
        let profile = FakeSigner::new();
        if matches!(listed, "key" | "member") {
            profile.by_key(&SignerId::new(signer));
        }
        let listings: Vec<NamedSigner> = match listed {
            "not listed" => vec![],
            "member" => vec![NamedSigner {
                root: chuck().root,
                ..named(signer, &[ClaimKind::Promotion], &[])
            }],
            _ => vec![named(signer, &[ClaimKind::Promotion], &[])],
        };
        let bound: Vec<Box<dyn Signer>> = vec![Box::new(profile)];
        let ran = ran.map(|branch| Ran {
            branch: branch.map(Branch::new),
            revision: Revision::new("4f2a9c1"),
        });
        let made = timber_seams::Made {
            signer: SignerId::new(signer),
            expired,
            ran: ran.clone(),
            member: (listed == "member").then(|| timber_fakes::person(MEMBER)),
        };
        let expected = match (asker, ran) {
            (Asker::Person, None) => Ok(()),
            (Asker::Ci, None) if listed == "key" => match reads {
                check::Reads::Landings => Ok(()),
                check::Reads::SignaturesAlone => Err(Why::LandingUnread {
                    signer: made.signer.clone(),
                    branch: main.clone(),
                }),
            },
            (Asker::Ci, Some(ran)) if ran.branch.as_ref() == Some(&main) => Ok(()),
            (Asker::Ci, ran) => Err(Why::MoveRun {
                signer: made.signer.clone(),
                branch: main.clone(),
                ran,
            }),
            (Asker::Person, Some(ran)) => Err(Why::PersonInRun {
                signer: made.signer.clone(),
                ran,
            }),
        };
        prop_assert_eq!(
            why(check::ran(&bound, &listings, (&main, reads), asker, &made)),
            expected
        );
    }
}

// Requirement: A person's move of a channel bound to no other asks the
// build record

#[test]
fn a_persons_move_of_a_channel_bound_to_no_other_asks_the_build_record() {
    let (world, published) = published(vec![provenance()]);
    let (judging, _) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    let edge = declared("edge", PromotionPolicy::Manual, None);
    let before = counts(&world);
    let Err(SeamError::Refused(r)) = judging.built_for(
        &world.fakes.seams().signers,
        &at_home(),
        &world.main,
        &edge,
        &channel(vec![]),
        Asker::Person,
    ) else {
        panic!("a person's move of a channel bound to no other asked no build record")
    };
    let Why::BuildRecord {
        artifact,
        branch,
        revision,
        why,
    } = r.why
    else {
        panic!("refused for another reason: {:?}", r.why)
    };
    assert!(artifacts(&published).contains(&artifact), "{artifact}");
    assert_eq!(branch, Branch::new("main"));
    assert_eq!(revision, world.head);
    assert_eq!(
        why,
        Unbuilt::NoProvenance,
        "the host's provenance is no promoter's"
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert!(
        judging
            .built_for(
                &world.fakes.seams().signers,
                &at_home(),
                &world.main,
                &edge,
                &channel(vec![]),
                Asker::Ci
            )
            .is_err(),
        "the policy's move asked no build record"
    );
}

#[test]
fn a_bound_channels_person_move_asks_no_build_record() {
    let (world, _) = published(vec![provenance()]);
    let (judging, _) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    let stable = declared("stable", PromotionPolicy::Manual, Some("beta"));
    let before = world.fakes.signer.calls().len();
    assert_eq!(
        judging.built_for(
            &world.fakes.seams().signers,
            &at_home(),
            &world.main,
            &stable,
            &channel(vec![]),
            Asker::Person
        ),
        Ok(())
    );
    assert!(
        !world.fakes.signer.calls()[before..]
            .iter()
            .any(|c| c.op == SignerOp::Verify),
        "a bound channel's person's move asked the version's provenance"
    );
}

// Requirement: A move moves from where its predecessor moved to

fn a_move(from: Option<&str>, to: &str) -> Promotion {
    let moved = |version: &str| timber_seams::Moved {
        version: Version::new(version),
        index: Digest::of(version.as_bytes()),
    };
    Promotion {
        channel: ChannelName::new("stable"),
        component: ComponentName::new("lib"),
        to: moved(to),
        from: from.map(moved),
        predecessor: from.map(|f| Digest::of(format!("the move to {f}").as_bytes())),
        asked_by: Some(SignerId::new("desk")),
        asker: Some(Asker::Person),
        cause: None,
        executor: None,
        policy: timber_seams::Satisfied {
            revision: Revision::new("4f2a9c1"),
            claims: vec![],
        },
        at: 0,
    }
}

fn stable() -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("stable"))
}

const VERSIONS: [&str; 4] = ["0.1.0", "0.2.0", "0.3.0", "0.4.0"];

fn version() -> impl Strategy<Value = &'static str> {
    prop::sample::select(VERSIONS.to_vec())
}

proptest! {
    /// A head counts only where it moves from where the claim before it
    /// moved the channel, or from nothing where it is the chain's first,
    /// and a refusal names both
    /// (a-channel-moves-only-from-the-version-it-is-at).
    #[test]
    fn a_head_moves_only_from_where_the_channel_is(
        before in prop::option::of(version()),
        from in prop::option::of(version()),
        to in version(),
    ) {
        let before = before.map(|at| a_move(None, at));
        let should = before.as_ref().map(|p| p.to.index.clone());
        let names = from.map(|f| Digest::of(f.as_bytes()));
        let expected = if should == names {
            Ok(())
        } else {
            Err(Why::MovesFrom {
                channel: stable(),
                should,
                names,
            })
        };
        prop_assert_eq!(
            why(check::moves_from(&stable(), before.as_ref(), &a_move(from, to))),
            expected
        );
    }
}

/// `stable` of `lib`, of `policy`, bound to `beta`, promoted by `ci`.
fn stable_of(policy: PromotionPolicy) -> (DeclaredChannel, Required) {
    (
        declared("stable", policy, Some("beta")),
        Required::Channel {
            claims: vec![],
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![named("ci", &[ClaimKind::Promotion], &[])],
            approvers: Approvers::NoneNamed(vec![]),
        },
    )
}

fn a_publish() -> Cause {
    Cause::Publish {
        revision: Revision::new("4f2a9c1"),
        index: Digest::of(b"0.2.0's index"),
    }
}

/// A `ci` head of `stable`, auto and bound to `beta`, naming a publish
/// as its cause, is counted through `stable`'s promoters, and one signed
/// by no promoter is refused naming them
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
/// a-channel-move-is-signed-by-whoever-makes-it).
#[test]
fn the_policys_move_of_an_auto_channel_bound_to_another_counts_through_its_promoters() {
    let (stable, required) = stable_of(PromotionPolicy::Auto);
    let publish = a_publish();
    assert_eq!(
        why(check::may_sign(
            &stable,
            &required,
            &SignerId::new("ci"),
            Asker::Ci,
            Some(&publish)
        )),
        Ok(())
    );
    assert_eq!(
        why(check::may_sign(
            &stable,
            &required,
            &SignerId::new("box"),
            Asker::Ci,
            Some(&publish)
        )),
        Err(Why::NotPromoter {
            channel: stable.channel.clone(),
            signer: SignerId::new("box"),
            promoters: vec![SignerId::new("ci")],
        })
    );
}

/// A `ci` head of a manual `stable` naming a publish as its cause is
/// refused naming the cause and that `stable` is manual, though one of
/// its promoters signed it: a person's move alone moves a manual channel
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
#[test]
fn the_policys_move_of_a_manual_channel_is_refused_naming_its_cause() {
    let (stable, required) = stable_of(PromotionPolicy::Manual);
    let publish = a_publish();
    let refused = why(check::may_sign(
        &stable,
        &required,
        &SignerId::new("ci"),
        Asker::Ci,
        Some(&publish),
    ))
    .unwrap_err();
    assert_eq!(
        refused,
        Why::CauseUnfit {
            channel: stable.channel.clone(),
            cause: Some(publish),
            policy: PromotionPolicy::Manual,
            after: vec![],
        }
    );
    let words = refused.to_string();
    assert!(
        words.contains("the publish of") && words.contains("lib/stable is manual"),
        "{words}"
    );
}

// Requirement: A bound channel's move is to a version its bound channel
// held

/// `stable`, bound to `beta`.
fn stable_bound_to_beta() -> DeclaredChannel {
    declared("stable", PromotionPolicy::Manual, Some("beta"))
}

fn lib_beta() -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"))
}

/// `beta`'s chain in the drive store moved to each of `versions` in turn, each
/// promotion naming `asker`'s kind, or none as a move made before the
/// kinds were named, signed by `ci` as the fake signer signs and appended
/// after the one before it.
fn beta_moved_to(fakes: &Fakes, versions: &[&str], asker: Option<Asker>) {
    let ci = SignerId::new("ci");
    fakes.signer.hold(&ci);
    let mut head: Option<Digest> = None;
    let mut from: Option<&str> = None;
    for version in versions {
        let promotion = Promotion {
            channel: ChannelName::new("beta"),
            asked_by: Some(ci.clone()),
            asker,
            cause: (asker == Some(Asker::Ci)).then(|| Cause::Publish {
                revision: Revision::new("4f2a9c1"),
                index: Digest::of(version.as_bytes()),
            }),
            ..a_move(from, version)
        };
        let envelope = fakes
            .signer
            .sign(&promotion.claim(Revision::new("4f2a9c1")), &ci)
            .expect("the fake signer signs a held identity");
        head = Some(
            fakes
                .drive_store
                .append(&lib_beta(), &envelope, head.as_ref())
                .expect("the fake drive store appends after its head"),
        );
        from = Some(version);
    }
}

fn held_by_stable(fakes: &Fakes, version: &str) -> SeamResult<()> {
    check::held_by(
        &check::Chained(&fakes.drive_store),
        &stable_bound_to_beta(),
        &Digest::of(version.as_bytes()),
    )
}

fn never_held() -> Why {
    Why::NeverHeld {
        channel: stable(),
        bound_to: lib_beta(),
    }
}

proptest! {
    /// A move of a channel bound to another counts only to a version the
    /// bound channel's chain moved to, though it has since left it and
    /// whatever kind its moves name, and is refused naming both
    /// otherwise; a channel bound to none reads no chain
    /// (a-channel-is-its-component-and-its-name).
    #[test]
    fn a_bound_channel_takes_only_what_its_bound_channel_held(
        moved in prop::sample::subsequence(VERSIONS.to_vec(), 0..=VERSIONS.len()),
        asker in prop::option::of(asker()),
        asked in version(),
        bound in any::<bool>(),
    ) {
        let fakes = Fakes::new();
        beta_moved_to(&fakes, &moved, asker);
        let before = fakes.drive_store.calls().len();
        if !bound {
            let answer = check::held_by(
                &check::Chained(&fakes.drive_store),
                &declared("stable", PromotionPolicy::Manual, None),
                &Digest::of(asked.as_bytes()),
            );
            prop_assert_eq!(answer, Ok(()));
            prop_assert!(
                fakes.drive_store.calls()[before..].iter().all(|c| c.op != DriveStoreOp::Chain),
                "a chain was read for a channel bound to none"
            );
        } else if moved.contains(&asked) {
            prop_assert_eq!(held_by_stable(&fakes, asked), Ok(()));
        } else {
            prop_assert_eq!(why(held_by_stable(&fakes, asked)), Err(never_held()));
        }
    }
}

#[test]
fn a_bound_channels_chain_answered_as_last_read_serves() {
    let fakes = Fakes::new();
    beta_moved_to(&fakes, &["0.2.0"], Some(Asker::Ci));
    fakes
        .drive_store
        .chain(&lib_beta())
        .expect("beta's chain is read once from the source");
    fakes.drive_store.unreachable("ref unreadable");
    assert!(matches!(
        fakes.drive_store.chain(&lib_beta()).map(|c| c.read),
        Ok(timber_seams::Read::Kept { .. })
    ));
    assert_eq!(held_by_stable(&fakes, "0.2.0"), Ok(()));
    assert_eq!(why(held_by_stable(&fakes, "0.3.0")), Err(never_held()));
}

// Requirement: A layout's admission counts a promotion through the checks
// of a move

/// A person's move of `beta` signed by `signer` as the fake signer signs,
/// and what the fake signer tells of it through `listing`.
fn person_made_through(world: &World, signer: &str, listing: NamedSigner) -> timber_seams::Made {
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        asked_by: None,
        asker: Some(Asker::Person),
        cause: None,
        ..a_move(None, "0.2.0")
    };
    world.fakes.signer.hold(&SignerId::new(signer));
    let envelope = world
        .fakes
        .signer
        .sign(
            &promotion.claim(Revision::new("4f2a9c1")),
            &SignerId::new(signer),
        )
        .unwrap();
    world
        .fakes
        .signer
        .verify(&envelope, &[listing], SignedAs::Claim)
        .unwrap()
}

#[test]
fn the_member_test_refuses_a_persons_move_by_a_host_key_and_passes_a_members_and_the_policys() {
    let world = World::new();
    let channel = lib_beta();
    let by_key = person_made_through(
        &world,
        "desk",
        NamedSigner {
            verified_by: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv desk@laptop".into(),
            root: None,
            ..named("desk", &[ClaimKind::Promotion], &[])
        },
    );
    assert_eq!(by_key.member, None);
    let Err(SeamError::Refused(not)) = check::member(&channel, Asker::Person, &by_key) else {
        panic!("a person's move by a host key passed the member test")
    };
    assert_eq!(
        not.why,
        Why::NotAMember {
            channel: channel.clone(),
            signer: SignerId::new("desk"),
        }
    );
    assert_eq!(not.source.seam, Seam::Policy);
    let words = SeamError::Refused(not).to_string();
    assert!(
        words.contains("lib/beta")
            && words.contains("desk")
            && words.contains("a person's move is signed by a member"),
        "{words}"
    );
    assert_eq!(
        check::member(&channel, Asker::Ci, &by_key),
        Ok(()),
        "the policy's move asks no member"
    );

    let by_member = person_made_through(&world, CHUCK, chuck());
    assert_eq!(by_member.member, Some(timber_fakes::person(MEMBER)));
    assert_eq!(check::member(&channel, Asker::Person, &by_member), Ok(()));
}

/// `main`'s provenance of `artifact` at `revision`, signed as the fake
/// signer signs and forged as made in a run on `branch` at `revision`.
fn provenance_in_run(
    world: &World,
    artifact: &Digest,
    revision: &Revision,
    branch: &str,
) -> timber_seams::Envelope {
    let main = SignerId::new("main");
    world.fakes.signer.hold(&main);
    let claim = Claim {
        subject: artifact.clone(),
        kind: ClaimKind::Provenance,
        revision: revision.clone(),
        build: None,
        body: json!(null),
    };
    let envelope = world.fakes.signer.sign(&claim, &main).unwrap();
    FakeSigner::forge_run(
        &envelope,
        Some(&Ran {
            branch: Some(Branch::new(branch)),
            revision: revision.clone(),
        }),
    )
}

#[test]
fn the_build_record_over_two_artifacts_refuses_the_second_made_in_a_run_on_another_branch() {
    let world = World::new();
    let revision = Revision::new("4f2a9c1");
    let (first, second) = (Digest::of(b"lib-pack"), Digest::of(b"notes"));
    let on_first = vec![provenance_in_run(&world, &first, &revision, "main")];
    let on_second = vec![provenance_in_run(&world, &second, &revision, "dev")];
    let promoters = [named("main", &[ClaimKind::Promotion], &[])];
    let artifacts = [
        (&first, on_first.as_slice()),
        (&second, on_second.as_slice()),
    ];
    let landed = check::Landing {
        branch: &world.main,
        revision: &revision,
        results: None,
    };
    let Err(SeamError::Refused(not)) = check::build_record(
        &world.fakes.seams().signers,
        &read_for(&at_home()),
        &landed,
        &promoters,
        &artifacts,
    ) else {
        panic!("a version whose second artifact was built on dev has its build record")
    };
    assert_eq!(
        not.why,
        Why::BuildRecord {
            artifact: second.clone(),
            branch: Branch::new("main"),
            revision: revision.clone(),
            why: Unbuilt::OtherBranch {
                signer: SignerId::new("main"),
                ran: Ran {
                    branch: Some(Branch::new("dev")),
                    revision: revision.clone(),
                },
            },
        }
    );
    let words = SeamError::Refused(not).to_string();
    assert!(
        words.contains(second.as_str()) && words.contains("a run on dev"),
        "{words}"
    );
    assert_eq!(
        check::build_record(
            &world.fakes.seams().signers,
            &read_for(&at_home()),
            &landed,
            &promoters,
            &artifacts[..1],
        ),
        Ok(()),
        "the first artifact, built in a run on main, has no build record"
    );
}

/// The executors that a build record is told through, each signing as the
/// fake signer signs: `studio` and `laptop`, computers with a key each, and
/// `main`, a workflow in a run on `main`.
struct Executors(FakeSigner);

/// The revision that each build record below is of.
const BUILT: &str = "4f2a9c1";

impl Executors {
    fn new() -> Executors {
        let profile = FakeSigner::new();
        for key in ["studio", "laptop"] {
            profile.by_key(&SignerId::new(key));
        }
        profile.in_run(&SignerId::new("main"), Some(&Branch::new("main")));
        Executors(profile)
    }

    fn signed(&self, signer: &str, claim: &Claim) -> timber_seams::Envelope {
        let signer = SignerId::new(signer);
        self.0.hold(&signer);
        self.0.sign(claim, &signer).unwrap()
    }

    /// `signer`'s provenance of `artifact` at `revision`, which says nothing
    /// of what made it.
    fn bare(&self, signer: &str, artifact: &Digest, revision: &str) -> timber_seams::Envelope {
        self.signed(
            signer,
            &Claim {
                subject: artifact.clone(),
                kind: ClaimKind::Provenance,
                revision: Revision::new(revision),
                build: Some(BuildId::new("b7e1")),
                body: json!({}),
            },
        )
    }

    /// The build record of [`BUILT`], landed on `main` with `results` named,
    /// asked of `artifact` carrying `own` through `promoters`.
    fn record(
        &self,
        promoters: &[&str],
        results: Option<&[NamedResult]>,
        (artifact, own): (&Digest, &[timber_seams::Envelope]),
    ) -> Result<(), Why> {
        let bound: Vec<Box<dyn Signer>> = vec![Box::new(self.0.clone())];
        let promoters: Vec<NamedSigner> = promoters
            .iter()
            .map(|id| named(id, &[ClaimKind::Promotion], &[]))
            .collect();
        let landed = check::Landing {
            branch: &Branch::new("main"),
            revision: &Revision::new(BUILT),
            results,
        };
        why(check::build_record(
            &bound,
            &read_for(&at_home()),
            &landed,
            &promoters,
            &[(artifact, own)],
        ))
    }
}

/// Why `artifact` has no build record of [`BUILT`], and that in words.
fn wanting_record(artifact: &Digest, why: Unbuilt) -> (Why, String) {
    let why = Why::BuildRecord {
        artifact: artifact.clone(),
        branch: Branch::new("main"),
        revision: Revision::new(BUILT),
        why,
    };
    let words = why.to_string();
    (why, words)
}

#[test]
fn a_trusted_keys_provenance_is_a_build_record() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let own = [executors.bare("studio", &site, BUILT)];
    assert_eq!(
        executors.record(&["studio"], Some(&[]), (&site, &own)),
        Ok(())
    );
    // The same provenance by a computer that is no promoter is none.
    let own = [executors.bare("laptop", &site, BUILT)];
    let (refused, words) = wanting_record(&site, Unbuilt::NoPromotersProvenance);
    assert_eq!(
        executors.record(&["studio"], Some(&[]), (&site, &own)),
        Err(refused)
    );
    assert_eq!(
        words,
        format!(
            "the artifact {site} has no build record of 4f2a9c1, which landed on main: no \
             promoter's provenance of it is found"
        )
    );
}

/// A key proves no branch, so a check that read no landing counts nothing that
/// one signed, and says so before what else it found wanting.
#[test]
fn a_keys_provenance_is_none_where_the_landing_is_not_read() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    executors.0.in_no_run(&SignerId::new("main"));
    let own = [
        executors.bare("main", &site, BUILT),
        executors.bare("studio", &site, BUILT),
    ];
    let unread = Unbuilt::LandingUnread {
        signer: SignerId::new("studio"),
    };
    let (refused, words) = wanting_record(&site, unread);
    assert_eq!(
        executors.record(&["main", "studio"], None, (&site, &own)),
        Err(refused)
    );
    assert!(words.contains("cannot be read here"), "{words}");
    assert_eq!(
        executors.record(&["main", "studio"], Some(&[]), (&site, &own)),
        Ok(())
    );
}

#[test]
fn a_keys_provenance_of_another_revision_is_none() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let own = [executors.bare("studio", &site, "7b0e3d9")];
    assert_eq!(
        executors.record(&["studio"], Some(&[]), (&site, &own)),
        Err(wanting_record(&site, Unbuilt::NoPromotersProvenance).0)
    );
}

/// Of a key and a workflow that a channel's policy both names, each makes a
/// build record, and the workflow's still counts only from its run on the
/// branch.
#[test]
fn a_key_and_a_workflow_among_the_promoters_each_count() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let both = ["main", "studio"];
    for signer in both {
        let own = [executors.bare(signer, &site, BUILT)];
        assert_eq!(
            executors.record(&both, Some(&[]), (&site, &own)),
            Ok(()),
            "{signer}"
        );
    }
    executors.0.in_no_run(&SignerId::new("main"));
    let in_no_run = executors.bare("main", &site, BUILT);
    let no_run = Unbuilt::NoRun {
        signer: SignerId::new("main"),
    };
    assert_eq!(
        executors.record(&both, Some(&[]), (&site, std::slice::from_ref(&in_no_run))),
        Err(wanting_record(&site, no_run).0)
    );
    // The key's counts beside one that does not.
    let own = [in_no_run, executors.bare("studio", &site, BUILT)];
    assert_eq!(executors.record(&both, Some(&[]), (&site, &own)), Ok(()));
}

#[test]
fn a_policy_of_workflows_alone_is_refused_in_the_words_of_before() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let before =
        format!("the artifact {site} has no build record made in a run on main at 4f2a9c1");
    let own = [executors.bare("laptop", &site, BUILT)];
    let (refused, words) = wanting_record(&site, Unbuilt::NoProvenance);
    assert_eq!(
        executors.record(&["main"], None, (&site, &own)),
        Err(refused)
    );
    assert_eq!(
        words,
        format!("{before}: no promoter's provenance made in a run is found")
    );
    executors.0.in_no_run(&SignerId::new("main"));
    let own = [executors.bare("main", &site, BUILT)];
    let no_run = Unbuilt::NoRun {
        signer: SignerId::new("main"),
    };
    let (refused, words) = wanting_record(&site, no_run);
    assert_eq!(
        executors.record(&["main"], None, (&site, &own)),
        Err(refused)
    );
    assert_eq!(
        words,
        format!("{before}: main's provenance was made in no run")
    );
}

// Requirement: A file is the one that its landing's signed result names

const RELEASE: &str = "site:release";

/// `box`'s signed result of `check` on the build `b7e1`, which made and
/// pushed `file`.
fn made(check: &str, file: &Digest) -> timber_seams::Envelope {
    form::signed_by("box", form::made_file(BUILT, "b7e1", check, file))
}

/// The landing commit's name for the signed result `result` of `check`.
fn names(check: &str, result: &timber_seams::Envelope) -> NamedResult {
    NamedResult {
        check: Check::new(check),
        system: "darwin-arm64".into(),
        digest: run::digest(result),
    }
}

/// What a provenance says that its file came from: [`RELEASE`], and the
/// file `file` of `result`.
fn made_by(result: &timber_seams::Envelope, file: &Digest) -> MadeBy {
    MadeBy {
        check: Check::new(RELEASE),
        from: Some(FromResult {
            result: run::digest(result),
            file: file.clone(),
        }),
    }
}

impl Executors {
    /// `signer`'s provenance of the site's `artifact` from the build `b7e1`,
    /// saying `made_by` and carrying `carried`.
    fn of_the_site(
        &self,
        signer: &str,
        artifact: &Digest,
        made_by: Option<MadeBy>,
        carried: &[&timber_seams::Envelope],
    ) -> timber_seams::Envelope {
        let revision = Revision::new(BUILT);
        let carried = carried.iter().map(|envelope| {
            let verdict = Verdict {
                check: Check::new(RELEASE),
                build: BuildId::new("b7e1"),
                outcome: Outcome::Pass,
                signer: SignerId::new("box"),
                envelope: (*envelope).clone(),
                found: "a test's landing".into(),
                files: vec![],
                replays: vec![],
            };
            Carried::from_landing(&verdict, &revision)
        });
        let provenance = Provenance {
            output: OutputName::new("site"),
            ecosystem: timber_seams::Ecosystem::new("file"),
            name: timber_seams::EcosystemName::new("site"),
            version: Version::new("0.2.0"),
            outcome: Outcome::Pass,
            made_by,
            executor: None,
            carried: carried.collect(),
        };
        let claim = provenance.claim(artifact.clone(), revision.clone(), BuildId::new("b7e1"));
        self.signed(signer, &claim)
    }
}

/// A landing that is not known, or that names no result, asks none of a
/// provenance that names none.
#[test]
fn named_result_of_no_landing_and_no_provenance_is_asked_for_none() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let read = Some(&[][..]);
    for (signer, results) in [("studio", read), ("main", read), ("main", None)] {
        let own = [executors.of_the_site(signer, &site, None, &[])];
        assert_eq!(
            executors.record(&[signer], results, (&site, &own)),
            Ok(()),
            "{signer} {results:?}"
        );
    }
}

/// A landing known to name none asks nothing of a provenance that names one.
#[test]
fn named_result_of_a_landing_that_names_none_is_not_asked() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let file = Digest::of(b"the archive");
    let result = made(RELEASE, &file);
    let own = [executors.of_the_site("studio", &site, Some(made_by(&result, &file)), &[])];
    assert_eq!(
        executors.record(&["studio"], Some(&[]), (&site, &own)),
        Ok(())
    );
}

/// The notes are made by no check, so a landing that names results asks none
/// of them.
#[test]
fn named_result_is_asked_of_no_notes() {
    let (executors, notes) = (Executors::new(), Digest::of(b"the notes"));
    let results = [names(RELEASE, &made(RELEASE, &Digest::of(b"the archive")))];
    let claim = Claim {
        subject: notes.clone(),
        kind: ClaimKind::Provenance,
        revision: Revision::new(BUILT),
        build: None,
        body: json!({ "notes": { "component": "site", "version": "0.2.0" } }),
    };
    for form in Form::ALL {
        let own = [signed_in(form, || executors.signed("studio", &claim))];
        assert_eq!(
            executors.record(&["studio"], Some(&results), (&notes, &own)),
            Ok(()),
            "{form:?}"
        );
    }
}

/// Where the landing names any result, a provenance that names no check is
/// refused, saying that it names no signed result.
#[test]
fn named_result_and_a_provenance_that_names_no_check_is_refused() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let results = [names(RELEASE, &made(RELEASE, &Digest::of(b"the archive")))];
    let own = [executors.of_the_site("studio", &site, None, &[])];
    let no_result = Unbuilt::NoResult {
        signer: SignerId::new("studio"),
    };
    let (refused, words) = wanting_record(&site, no_result);
    assert_eq!(
        executors.record(&["studio"], Some(&results), (&site, &own)),
        Err(refused)
    );
    assert!(words.contains("names no signed result"), "{words}");
}

/// A check for which the landing names no result asks its name alone.
#[test]
fn named_result_of_another_check_asks_the_checks_name_alone() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let cli = Digest::of(b"the program");
    let results = [names("cli:dist", &made("cli:dist", &cli))];
    let by_release = MadeBy {
        check: Check::new(RELEASE),
        from: None,
    };
    let own = [executors.of_the_site("studio", &site, Some(by_release), &[])];
    assert_eq!(
        executors.record(&["studio"], Some(&results), (&site, &own)),
        Ok(())
    );
}

/// A provenance that names one of the results that the landing names for its
/// check, carries it, and names a file that it pushed counts, by a key and by
/// a workflow, in each form that a claim is signed in.
#[test]
fn named_result_carried_with_its_file_counts() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let (file, other) = (Digest::of(b"the archive"), Digest::of(b"another system's"));
    let (result, elsewhere) = (made(RELEASE, &file), made(RELEASE, &other));
    let results = [names(RELEASE, &elsewhere), names(RELEASE, &result)];
    for signer in ["studio", "main"] {
        for form in Form::ALL {
            let said = Some(made_by(&result, &file));
            let own = [signed_in(form, || {
                executors.of_the_site(signer, &site, said, &[&result])
            })];
            assert_eq!(
                executors.record(&[signer], Some(&results), (&site, &own)),
                Ok(()),
                "{signer} {form:?}"
            );
        }
    }
}

/// Anything else of a check that the landing names a result for is refused
/// naming the check, the digests that the landing names and what the
/// provenance names, a workflow's as a computer's.
#[test]
fn named_result_that_the_provenance_does_not_meet_is_refused() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let (file, other) = (Digest::of(b"the archive"), Digest::of(b"another archive"));
    let (result, unnamed) = (made(RELEASE, &file), made(RELEASE, &other));
    let results = [names(RELEASE, &result)];
    for signer in ["studio", "main"] {
        let id = SignerId::new(signer);
        let of_result = |result: Option<&timber_seams::Envelope>| Unbuilt::OtherResult {
            signer: id.clone(),
            check: Check::new(RELEASE),
            named: vec![results[0].digest.clone()],
            result: result.map(run::digest),
        };
        let of_none = MadeBy {
            check: Check::new(RELEASE),
            from: None,
        };
        let cases = [
            (of_none, vec![&result], of_result(None)),
            (
                made_by(&unnamed, &other),
                vec![&unnamed],
                of_result(Some(&unnamed)),
            ),
            (made_by(&result, &file), vec![], of_result(Some(&result))),
            (
                made_by(&result, &other),
                vec![&result],
                Unbuilt::OtherFile {
                    signer: id.clone(),
                    check: Check::new(RELEASE),
                    file: other.clone(),
                },
            ),
        ];
        for (said, carried, why) in cases {
            let own = [executors.of_the_site(signer, &site, Some(said), &carried)];
            let (refused, words) = wanting_record(&site, why);
            assert_eq!(
                executors.record(&[signer], Some(&results), (&site, &own)),
                Err(refused)
            );
            assert!(words.contains(RELEASE), "{words}");
        }
    }
}

/// A file that the result pushed for another build is none of this one's.
#[test]
fn named_result_that_made_the_file_on_another_build_is_refused() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let file = Digest::of(b"the archive");
    let elsewhere = form::signed_by("box", form::made_file(BUILT, "c3d4", RELEASE, &file));
    let results = [names(RELEASE, &elsewhere)];
    let said = Some(made_by(&elsewhere, &file));
    let own = [executors.of_the_site("studio", &site, said, &[&elsewhere])];
    let other = Unbuilt::OtherFile {
        signer: SignerId::new("studio"),
        check: Check::new(RELEASE),
        file,
    };
    assert_eq!(
        executors.record(&["studio"], Some(&results), (&site, &own)),
        Err(wanting_record(&site, other).0)
    );
}

// Requirement: A check with no landing to read holds a file to its
// provenance's own result

#[test]
fn named_result_with_no_landing_to_read_is_held_to_its_own() {
    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let (file, other) = (Digest::of(b"the archive"), Digest::of(b"another archive"));
    let result = made(RELEASE, &file);
    let asked = |file: &Digest, carried: &[&timber_seams::Envelope]| {
        let said = Some(made_by(&result, file));
        let own = [executors.of_the_site("main", &site, said, carried)];
        executors.record(&["main"], None, (&site, &own))
    };
    assert_eq!(asked(&file, &[&result]), Ok(()));
    let (check, digest) = (Check::new(RELEASE), run::digest(&result));
    let not_carried = Unbuilt::OtherResult {
        signer: SignerId::new("main"),
        check: check.clone(),
        named: vec![digest.clone()],
        result: Some(digest),
    };
    let (refused, words) = wanting_record(&site, not_carried);
    assert_eq!(asked(&file, &[]), Err(refused));
    for part in [site.as_str(), RELEASE, "does not carry it"] {
        assert!(words.contains(part), "{words}");
    }
    let other_file = Unbuilt::OtherFile {
        signer: SignerId::new("main"),
        check,
        file: other.clone(),
    };
    assert_eq!(
        asked(&other, &[&result]),
        Err(wanting_record(&site, other_file).0)
    );
}

/// The check of a move reads the results from the landing itself: a version
/// whose provenance names none counts where its landing names none, and is
/// refused once its landing names one.
#[test]
fn named_result_is_read_from_the_versions_landing() {
    let (world, _) = published(vec![provenance()]);
    let host = named(HOST, &[ClaimKind::Provenance, ClaimKind::Promotion], &[]);
    let by_host = Required::Channel {
        claims: vec![],
        bound_to: None,
        promoted_by: vec![host.clone()],
        approvers: Approvers::NoneNamed(vec![host]),
    };
    let beta = declared("beta", PromotionPolicy::Auto, None);
    let asked = || {
        let (judging, _) = judged(&world, &named_version("0.2.0"), &by_host).unwrap();
        let signers = world.fakes.seams().signers;
        why(judging.built_for(
            &signers,
            &at_home(),
            &world.main,
            &beta,
            &by_host,
            Asker::Ci,
        ))
    };
    assert_eq!(asked(), Ok(()));
    let result = names(RELEASE, &made(RELEASE, &Digest::of(b"the archive")));
    let landing = &world.fakes.landing;
    landing.names_result(&world.main, &world.head, result);
    let Err(Why::BuildRecord { why, .. }) = asked() else {
        panic!("a version was not held to the result that its landing names")
    };
    let signer = SignerId::new(HOST);
    assert_eq!(why, Unbuilt::NoResult { signer });
}

// Requirement: A check finds the version's index by its record first

#[test]
fn a_version_is_judged_in_the_store_its_record_names_and_not_in_the_bound_one() {
    let (world, published) = published(vec![provenance()]);
    let (_, index) = version_of(&published);
    let second = timber_fakes::FakeStore::named("second");
    let mut seams = world.fakes.seams();
    seams.store = Box::new(second.clone());
    let before = world.fakes.store.calls().len();
    let (judging, count) = judged_in(
        &world,
        &seams,
        &named_version("0.2.0"),
        &channel(vec![]),
        &[],
        timber_fakes::NOW,
        false,
    )
    .unwrap();
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
    assert_eq!(&judging.index, index);
    assert_eq!(judging.store, crate::world::store());
    assert!(
        second.calls().is_empty(),
        "second was asked: {:?}",
        second.calls()
    );
    assert!(
        world.fakes.store.calls()[before..]
            .iter()
            .any(|c| c.op == StoreOp::ClaimsOf),
        "the version's claims were not read in its record's store"
    );
}

// Requirement: A required test counts only a passed test of its suite and
// installation

fn qa() -> NamedSigner {
    named("qa", &[ClaimKind::Test], &[])
}

/// A test of `e2e` on `staging` by `qa`, asked of built artifacts alone.
fn e2e_on_staging() -> RequiredClaim {
    RequiredClaim {
        suite: Some(Suite::new("e2e")),
        installation: Some(InstallationName::new("staging")),
        ..wanted(ClaimKind::Test, qa(), AskedOf::Built)
    }
}

/// A test `qa` signed about the version's index, saying `result` of
/// `suite` on `installation`; its envelope's digest.
fn tested_on_index(world: &World, index: &Digest, body: serde_json::Value) -> Digest {
    let theirs = FakeSigner::new();
    theirs.hold(&SignerId::new("qa"));
    let claim = Claim {
        subject: index.clone(),
        kind: ClaimKind::Test,
        revision: world.head.clone(),
        build: None,
        body,
    };
    let envelope = theirs.sign(&claim, &SignerId::new("qa")).unwrap();
    world.fakes.store.attach(index, &envelope).unwrap();
    envelope.digest()
}

fn test_body(result: TestOutcome, suite: &str, installation: &str) -> serde_json::Value {
    serde_json::to_value(TestResult {
        result,
        suite: Some(Suite::new(suite)),
        installation: Some(InstallationName::new(installation)),
    })
    .unwrap()
}

/// e2e passed on staging counts for the required test of e2e on staging,
/// the test among the claims that satisfied the policy
/// (stable-moves-once-every-requirement-of-its-policy-holds).
#[test]
fn e2e_passed_on_staging_counts() {
    let (world, published) = published(vec![]);
    let (_, index) = version_of(&published);
    let passed = tested_on_index(
        &world,
        index,
        test_body(TestOutcome::Passed, "e2e", "staging"),
    );
    let Count::Counted { claims } = count(&world, &channel(vec![e2e_on_staging()])) else {
        panic!("a passed e2e on staging was not counted")
    };
    assert!(claims.contains(&passed), "{claims:?}");
}

/// A test that failed, one of the suite passed on another installation,
/// and one whose body is no test's each count for no required test: the
/// move is refused naming the required test of e2e on staging.
#[test]
fn a_test_failed_on_another_installation_or_of_no_test_body_counts_for_none() {
    for body in [
        test_body(TestOutcome::Failed, "e2e", "staging"),
        test_body(TestOutcome::Warned, "e2e", "staging"),
        test_body(TestOutcome::Passed, "e2e", "qa-eu"),
        test_body(TestOutcome::Passed, "smoke", "staging"),
    ] {
        let (world, published) = published(vec![]);
        let (_, index) = version_of(&published);
        tested_on_index(&world, index, body.clone());
        let required = channel(vec![e2e_on_staging()]);
        let (_, wanting, why) = wanting(count(&world, &required));
        assert_eq!(
            (wanting, why),
            (e2e_on_staging(), WhyWanting::Missing),
            "{body}"
        );
        let refused = judged(&world, &named_version("0.2.0"), &required)
            .unwrap()
            .1
            .counted(&stable());
        let Err(SeamError::Refused(r)) = refused else {
            panic!("{body} was not refused: {refused:?}")
        };
        assert!(
            r.said
                .as_deref()
                .is_some_and(|said| said.contains("lacks test of e2e on staging")),
            "{:?}",
            r.said
        );
    }

    // [acceptance] requiring a test by qa, the index carrying a test qa
    // signed whose body says nothing of a result.
    let any_test = wanted(ClaimKind::Test, qa(), AskedOf::Built);
    let (world, published) = published(vec![any_test.clone()]);
    let (_, index) = version_of(&published);
    tested_on_index(&world, index, json!({ "says": "ok" }));
    let (_, wanting, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!((wanting, why), (any_test, WhyWanting::Missing));
}

// Requirement: Each check judges a test and a soak as of the move's moment

/// Monday 2026-11-30, 09:00 UTC.
const MONDAY: u64 = 1_796_029_200;
const HOUR: u64 = 3_600;

/// `staging` of `lib`, following `lib`'s `beta`, declared at the head.
fn staging_declared(world: &World) {
    world.fakes.policy.declares_at(
        &world.head,
        DeclaredInstallation {
            name: InstallationName::new("staging"),
            channel: ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta")),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
}

/// A soak of `staging` for `1h` by `deployer`.
fn soak_of_staging() -> RequiredClaim {
    RequiredClaim {
        installation: Some(InstallationName::new("staging")),
        soak_time: Some(SoakTime::parse("1h").unwrap()),
        ..wanted(
            ClaimKind::Report,
            named("deployer", &[ClaimKind::Report], &[]),
            AskedOf::Every,
        )
    }
}

/// `staging`'s report of 0.2.0 at `index`, converged at `converged`, its
/// apply five minutes before, signed by `deployer` and recorded through
/// the drive store; its envelope's digest.
fn staging_reported(world: &World, index: &Digest, converged: u64) -> Digest {
    staging_reported_of(world, "0.2.0", index, converged)
}

/// `staging`'s report of `version` at `index`, as [`staging_reported`]
/// makes it.
fn staging_reported_of(world: &World, version: &str, index: &Digest, converged: u64) -> Digest {
    let report = timber_core::Reported {
        installation: InstallationName::new("staging"),
        component: ComponentName::new("lib"),
        channel: ChannelName::new("beta"),
        version: Version::new(version),
        index: index.clone(),
        runs: index.clone(),
        converged_at: jiff::Timestamp::from_second(converged as i64)
            .unwrap()
            .to_string(),
        at: converged - 300,
        credentials: Default::default(),
    };
    let theirs = FakeSigner::new();
    theirs.at(timber_seams::Roots::address(&world.fakes.roots).unwrap());
    theirs.hold(&SignerId::new("deployer"));
    let envelope = theirs
        .sign(
            &report.claim(world.head.clone()),
            &SignerId::new("deployer"),
        )
        .unwrap();
    world
        .fakes
        .drive_store
        .record(&Record::Report(InstallationReport {
            installation: InstallationName::new("staging"),
            component: ComponentName::new("lib"),
            channel: ChannelName::new("beta"),
            index: index.clone(),
            envelope: envelope.clone(),
        }))
        .unwrap();
    envelope.digest()
}

/// The check of a move counts a soak that held as of the moment it is
/// judged as of: at the moment a move was made the soak of staging held,
/// so an apply's check, judging as of the moment the head's promotion
/// names, counts it though staging's target refused an apply since, which
/// a check judging as of a later moment finds ended
/// (a-soak-counts-the-versions-after-it).
#[test]
fn an_apply_after_a_failed_apply_counts_the_soak_as_of_the_moves_moment() {
    let (world, published) = published(vec![]);
    let (_, index) = version_of(&published);
    staging_declared(&world);
    let report = staging_reported(&world, index, MONDAY);
    world
        .fakes
        .drive_store
        .record(&Record::Refusal(ActRefused {
            act: Act::Apply,
            branch: None,
            revision: None,
            component: Some(ComponentName::new("lib")),
            version: None,
            channel: Some(ChannelName::new("beta")),
            installation: Some(InstallationName::new("staging")),
            index: None,
            source: Source::new(Seam::Target, "fake"),
            words: "the apply did not converge".into(),
            at: MONDAY + 2 * HOUR,
        }))
        .unwrap();
    let required = channel(vec![soak_of_staging()]);
    let moved_at = MONDAY + 90 * 60;
    let (_, at_move) = judged_as_of(
        &world,
        &named_version("0.2.0"),
        &required,
        &[],
        moved_at,
        false,
    )
    .unwrap();
    let Count::Counted { claims } = at_move else {
        panic!("the soak as of the move's moment was not counted: {at_move:?}")
    };
    assert!(claims.contains(&report), "{claims:?}");
    let (_, later) = judged_as_of(
        &world,
        &named_version("0.2.0"),
        &required,
        &[],
        MONDAY + 3 * HOUR,
        false,
    )
    .unwrap();
    let (_, soak, why) = wanting(later);
    assert_eq!(
        (soak, why),
        (soak_of_staging(), WhyWanting::Soaking { ran: None })
    );
}

/// The policy's move reads staging's reports from the drive store's
/// source alone: as last read, the soak is unreadable naming the drive
/// store, and nothing counts.
#[test]
fn the_policys_move_on_reports_as_last_read_answers_the_soak_unreadable() {
    let (world, published) = published(vec![]);
    let (_, index) = version_of(&published);
    staging_declared(&world);
    staging_reported(&world, index, MONDAY);
    let required = channel(vec![soak_of_staging()]);
    // Read once from the source, so the drive store keeps them.
    let (_, read) = judged_as_of(
        &world,
        &named_version("0.2.0"),
        &required,
        &[],
        MONDAY + 2 * HOUR,
        true,
    )
    .unwrap();
    assert!(matches!(read, Count::Counted { .. }), "{read:?}");
    world
        .fakes
        .drive_store
        .unreachable("the source did not answer");
    match judged_as_of(
        &world,
        &named_version("0.2.0"),
        &required,
        &[],
        MONDAY + 2 * HOUR,
        true,
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::DriveStore);
            assert!(u.what.contains("as last read"), "{}", u.what);
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: A soak holds once its installation ran the version, or a
// later one, for its soak time

/// staging reported only 0.1.0: a check of 0.2.0 against a soak of
/// staging is refused naming staging and that no report started it, as
/// staging reported no 0.2.0 or later (a-soak-counts-the-versions-after-it).
#[test]
fn a_version_staging_never_ran_is_refused_naming_staging_and_no_start() {
    let (world, _) = published(vec![]);
    staging_declared(&world);
    staging_reported_of(&world, "0.1.0", &Digest::of(b"0.1.0's index"), MONDAY);
    let required = channel(vec![soak_of_staging()]);
    let (_, count) = judged_as_of(
        &world,
        &named_version("0.2.0"),
        &required,
        &[],
        MONDAY + 2 * HOUR,
        false,
    )
    .unwrap();
    let (_, soak, why) = wanting(count.clone());
    assert_eq!(
        (soak, why),
        (soak_of_staging(), WhyWanting::Soaking { ran: None })
    );
    let Err(SeamError::Refused(r)) = count.counted(&stable()) else {
        panic!("a soak no report started was not refused")
    };
    assert!(
        matches!(
            &r.why,
            Why::Wanting { installation: Some(i), ran: None, .. } if i.as_str() == "staging"
        ),
        "{:?}",
        r.why
    );
    let words = SeamError::Refused(r).to_string();
    assert!(
        words.contains("the soak of staging for 1h has not held, which no report started"),
        "{words}"
    );
}

// Requirement: A soak found wanting says how long it ran

/// A soak of `staging` for 48h by `deployer`.
fn soak_of_staging_for_48h() -> RequiredClaim {
    RequiredClaim {
        soak_time: Some(SoakTime::parse("48h").unwrap()),
        ..soak_of_staging()
    }
}

/// A soak of `installation` for 1h by `deployer`, `installation` declared
/// at the head following `lib`'s `beta` beside `staging`.
fn soak_of_another(world: &World, installation: &str) -> RequiredClaim {
    world.fakes.policy.declares_at(
        &world.head,
        DeclaredInstallation {
            name: InstallationName::new(installation),
            channel: ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta")),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
    RequiredClaim {
        installation: Some(InstallationName::new(installation)),
        ..soak_of_staging()
    }
}

/// A soak found wanting where the check refuses, as an apply's check of a
/// move judges as of the moment the move names, names its installation,
/// its soak time and the time it ran in its refusal's machine-readable
/// form as in its words (57): staging had run 0.2.0 for 20h of 48h, and a
/// soak of qa-eu that no report started names none run.
#[test]
fn a_soak_refused_at_an_apply_names_its_soak_time_and_the_time_it_ran() {
    let (world, published) = published(vec![]);
    let (_, index) = version_of(&published);
    staging_declared(&world);
    staging_reported(&world, index, MONDAY);
    let refusal = |required: RequiredClaim, at: u64| {
        let (_, count) = judged_as_of(
            &world,
            &named_version("0.2.0"),
            &channel(vec![required]),
            &[],
            at,
            false,
        )
        .unwrap();
        match count.counted(&stable()) {
            Err(SeamError::Refused(r)) => r,
            other => panic!("answered {other:?}, not refused"),
        }
    };

    let r = refusal(soak_of_staging_for_48h(), MONDAY + 20 * HOUR);
    assert_eq!(
        r.why,
        Why::Wanting {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(InstallationName::new("staging")),
            signers: vec![SignerId::new("deployer")],
            suite: None,
            soak_time: Some(SoakTime::parse("48h").unwrap()),
            ran: Some(20 * HOUR),
        }
    );
    let json = serde_json::to_value(SeamError::Refused(r.clone())).unwrap();
    let wanting = &json["refused"]["why"]["wanting"];
    assert_eq!(
        (
            &wanting["installation"],
            &wanting["soak_time"],
            &wanting["ran"]
        ),
        (&json!("staging"), &json!("48h"), &json!(20 * HOUR))
    );
    let words = SeamError::Refused(r).to_string();
    assert!(
        words.contains("the soak of staging for 48h has not held, which ran 20h"),
        "{words}"
    );

    let r = refusal(soak_of_another(&world, "qa-eu"), MONDAY + 20 * HOUR);
    let Why::Wanting {
        installation,
        soak_time,
        ran,
        ..
    } = &r.why
    else {
        panic!("refused for {:?}", r.why)
    };
    assert_eq!(
        (installation, soak_time, ran),
        (
            &Some(InstallationName::new("qa-eu")),
            &Some(SoakTime::parse("1h").unwrap()),
            &None
        )
    );
    let json = serde_json::to_value(SeamError::Refused(r.clone())).unwrap();
    assert!(
        json["refused"]["why"]["wanting"].get("ran").is_none(),
        "{json}"
    );
    let words = SeamError::Refused(r).to_string();
    assert!(
        words.contains("the soak of qa-eu for 1h has not held, which no report started"),
        "{words}"
    );
}

// Requirement: A move's signer is one the channel's policy names for its
// kind

/// The policy's move on requirements of an auto `stable` bound to `beta`
/// counts through `stable`'s promoters; of `beta`, bound to none, it is
/// refused naming the cause and that `beta` moves on a publish, on which
/// `beta` does move (stable-moves-once-every-requirement-of-its-policy-holds).
#[test]
fn the_policys_move_on_requirements_fits_an_auto_channel_bound_to_another() {
    let requirements = Cause::Requirements(vec![
        Digest::of(b"beta's promotion to 1.4.1"),
        Digest::of(b"staging's report of 1.4.1"),
    ]);
    let ci = SignerId::new("ci");
    let stable = declared("stable", PromotionPolicy::Auto, Some("beta"));
    let required = Required::Channel {
        claims: vec![],
        bound_to: Some(ChannelName::new("beta")),
        promoted_by: movers(0b0001),
        approvers: Approvers::NoneNamed(vec![]),
    };
    assert_eq!(
        check::may_sign(&stable, &required, &ci, Asker::Ci, Some(&requirements)),
        Ok(())
    );
    assert!(matches!(
        check::may_sign(
            &stable,
            &required,
            &SignerId::new("box"),
            Asker::Ci,
            Some(&requirements)
        ),
        Err(SeamError::Refused(r)) if matches!(r.why, Why::NotPromoter { .. })
    ));

    let beta = declared("beta", PromotionPolicy::Auto, None);
    let refused = check::may_sign(&beta, &required, &ci, Asker::Ci, Some(&requirements));
    let Err(SeamError::Refused(r)) = &refused else {
        panic!("a move on requirements of beta answered {refused:?}")
    };
    assert_eq!(
        r.why,
        Why::CauseUnfit {
            channel: beta.channel.clone(),
            cause: Some(requirements.clone()),
            policy: PromotionPolicy::Auto,
            after: vec![],
        }
    );
    assert!(
        r.why
            .to_string()
            .contains("beta is auto and moves on a publish"),
        "{}",
        r.why
    );
    let publish = Cause::Publish {
        revision: Revision::new("4f2a9c1"),
        index: Digest::of(b"1.4.1's index"),
    };
    assert_eq!(
        check::may_sign(&beta, &required, &ci, Asker::Ci, Some(&publish)),
        Ok(())
    );
}

// Requirement: A required check is asked of the version once

/// The claims that met `required`'s own requirements of 0.2.0, as the
/// policy's move asks for them.
fn met_its_own(world: &World, required: &Required) -> Vec<Digest> {
    let (seams, history) = (world.fakes.seams(), world.history());
    let head = history.head(&world.main).unwrap();
    let at_head = Landed::check(seams.landing.as_ref(), &world.main, &head).unwrap();
    let (component, subject) = (lib(world), named_version("0.2.0"));
    let gathered = check::Gathered::of(
        &seams,
        &history,
        &Asked {
            branch: &world.main,
            at_head: &at_head,
            component: &component,
            subject: &subject,
            counted: None,
            at: timber_fakes::NOW,
            acted: false,
        },
    );
    let judging = gathered.read().unwrap();
    judging
        .judge_own(&gathered.checking(), (&stable(), required))
        .unwrap()
        .1
}

/// A version of two built artifacts and its notes meets the one check
/// required with one result, which is counted once and before the claims
/// found on the artifacts, and is what met the channel's own requirement.
#[test]
fn a_required_check_is_met_once_whatever_artifacts_the_version_has() {
    let (world, published) = published(vec![provenance()]);
    assert_eq!(artifacts(&published).len(), 2);
    notes(&published);
    let pass = world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
    let required = channel(vec![required_check(TOOLS)]);
    let counted = count(&world, &required);
    let Count::Counted { claims } = counted else {
        panic!("{counted:?}")
    };
    assert_eq!(claims[0], pass);
    assert_eq!(claims.iter().filter(|c| **c == pass).count(), 1);
    assert_eq!(claims.len(), 4, "{claims:?}");
    assert_eq!(met_its_own(&world, &required), [pass]);
}

/// A version whose landing names a judging revision is asked for the results
/// at its own revision: a pass at the judging one meets nothing.
#[test]
fn a_required_checks_results_are_read_at_the_versions_own_revision() {
    let (world, _) = published(vec![]);
    judged_at_the_start(&world);
    let required = channel(vec![required_check(TOOLS)]);
    world.checked(&world.start, TOOLS, Outcome::Pass, FORGE);
    match count(&world, &required) {
        Count::ChecksWanting { revision, .. } => assert_eq!(revision, world.head),
        other => panic!("{other:?}"),
    }
    let pass = world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
    assert_eq!(
        count(&world, &required),
        Count::Counted { claims: vec![pass] }
    );
}

/// Each artifact's provenance carrying the signer's passing verdict of the
/// check meets nothing: the check is missing, asked of the version alone.
#[test]
fn a_required_check_is_not_met_by_a_verdict_a_provenance_carries() {
    let (world, _) = published(vec![provenance()]);
    let from_the_landing = RequiredClaim {
        check: Some(Check::new("test")),
        ..wanted(
            ClaimKind::Check,
            named(LANDING, &[ClaimKind::Verdict], &["test"]),
            AskedOf::Version,
        )
    };
    assert!(matches!(
        count(&world, &channel(vec![tested()])),
        Count::Counted { .. }
    ));
    let lacking = count(&world, &channel(vec![from_the_landing.clone()]));
    let Count::ChecksWanting {
        version,
        revision,
        standings,
        wanting,
        uncounted,
    } = lacking
    else {
        panic!("{lacking:?}")
    };
    assert_eq!(uncounted, []);
    assert_eq!(version, Version::new("0.2.0"));
    assert_eq!(revision, world.head);
    assert_eq!(wanting, from_the_landing);
    assert_eq!(standings.len(), 1);
    assert_eq!(standings[0].standing, Standing::Missing { expired: None });
}

/// Where a version meets neither of two checks and an artifact lacks a
/// provenance, the refusal names both checks and no artifact, and no claim
/// of an artifact's is told for it.
#[test]
fn a_required_check_not_met_is_named_with_every_other_and_no_artifact() {
    let (world, _) = published(vec![wanted(
        ClaimKind::Provenance,
        named("nobody", &[ClaimKind::Provenance], &[]),
        AskedOf::Every,
    )]);
    world.checked(&world.head, E2E, Outcome::Fail, FORGE);
    let required = channel(vec![required_check(TOOLS), required_check(E2E)]);
    let refused = count(&world, &required).counted(&stable());
    let Err(SeamError::Refused(r)) = refused else {
        panic!("{refused:?}")
    };
    let Why::ChecksWanting {
        channel,
        version,
        revision,
        checks,
    } = &r.why
    else {
        panic!("{r:?}")
    };
    assert_eq!(
        (channel, version, revision),
        (&stable(), &Version::new("0.2.0"), &world.head)
    );
    let forge = SignerId::new(FORGE);
    assert_eq!(
        checks,
        &[
            CheckWanting {
                check: Check::new(TOOLS),
                signers: vec![forge.clone()],
                unmet: Unmet::Missing { expired: None },
            },
            CheckWanting {
                check: Check::new(E2E),
                signers: vec![forge.clone()],
                unmet: Unmet::Failed { by: forge },
            },
        ]
    );
}

/// One signed record holding the passes of both checks is counted once,
/// and is once what met the channel's own requirements.
#[test]
fn a_required_check_and_another_met_by_one_record_name_it_once() {
    let (world, _) = published(vec![]);
    let record = verdict_at(
        &world.head,
        &[(TOOLS, Outcome::Pass), (E2E, Outcome::Pass)],
        &BuildId::new("x86_64-linux"),
        FORGE,
    );
    for result in &record {
        world.fakes.landing.check(&world.head, result.clone());
    }
    let required = channel(vec![required_check(TOOLS), required_check(E2E)]);
    let count = count(&world, &required);
    let digest = record[0].envelope.digest();
    assert_eq!(
        count,
        Count::Counted {
            claims: vec![digest.clone()]
        }
    );
    assert_eq!(met_its_own(&world, &required), [digest]);
}

/// Results the landing answers as last fetched make a move's judgement
/// unreadable naming the landing, though they hold a pass, and a check
/// whose pass the channel's move counted is counted from them.
#[test]
fn a_required_check_read_as_last_fetched_counts_only_a_pass_the_move_counted() {
    let (world, _) = published(vec![]);
    let pass = world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
    let required = channel(vec![required_check(TOOLS)]);
    let source = count(&world, &required);
    assert!(matches!(source, Count::Counted { .. }), "{source:?}");
    world.fakes.landing.unreachable("no route");
    match judged(&world, &named_version("0.2.0"), &required) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Landing);
            assert_eq!(u.said.as_deref(), Some("no route"));
        }
        other => panic!("{other:?}"),
    }
    let kept = judged_counting(
        &world,
        &named_version("0.2.0"),
        &required,
        std::slice::from_ref(&pass),
    )
    .unwrap()
    .1;
    assert_eq!(kept, Count::Counted { claims: vec![pass] });
}

// Requirement: A move names its version's revision

/// `beta`, unbound and moved by publishes, whose policy lets the host's
/// signer, main's CI job, promote and requires a review of `a` that no
/// version carries, and `edge` following it on a target. `beta`'s chain
/// is one move to 0.2.0 by the host, whose claim names `named`.
fn beta_moved_naming(
    world: &mut World,
    published: &Published,
    named_revision: &Revision,
) -> timber_fakes::FakeTarget {
    beta_moved_stating(world, published, named_revision, None)
}

/// [`beta_moved_naming`], the move stating `executor`.
fn beta_moved_stating(
    world: &mut World,
    published: &Published,
    named_revision: &Revision,
    executor: Option<Executor>,
) -> timber_fakes::FakeTarget {
    let (version, index) = version_of(published);
    let beta = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"));
    let review = wanted(
        ClaimKind::Review,
        named("a", &[ClaimKind::Review], &[]),
        AskedOf::Every,
    );
    world.fakes.policy.auto(&beta, false);
    world.fakes.policy.require(
        Audience::Channel(beta.clone()),
        Required::Channel {
            claims: vec![review],
            bound_to: None,
            promoted_by: vec![named(HOST, &[ClaimKind::Promotion], &[])],
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
    world.fakes.policy.declares_at(
        &world.head,
        DeclaredInstallation {
            name: InstallationName::new("edge"),
            channel: beta.clone(),
            waits: false,
            approvers: vec![],
            target: Some(timber_seams::TargetTable {
                profile: timber_seams::TargetProfile::new("fake"),
                settings: json!({}),
                definition: None,
            }),
            applied_by: None,
            setup: vec![],
            address: None,
            agents: Default::default(),
        },
    );
    let promotion = Promotion {
        channel: beta.name.clone(),
        component: beta.component_name(),
        to: Moved {
            version: version.clone(),
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asked_by: Some(SignerId::new(HOST)),
        asker: Some(Asker::Ci),
        cause: Some(Cause::Publish {
            revision: world.head.clone(),
            index: index.clone(),
        }),
        executor,
        policy: timber_seams::Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: timber_fakes::NOW,
    };
    let envelope = world
        .fakes
        .signer
        .sign(
            &promotion.claim(named_revision.clone()),
            &SignerId::new(HOST),
        )
        .unwrap();
    world
        .fakes
        .drive_store
        .append(&beta, &envelope, None)
        .unwrap();
    world
        .fakes
        .target(&timber_seams::TargetProfile::new("fake"))
}

/// Whether the target was asked anything but the settings it is to be handed,
/// the credentials they name and whether what runs an installation gives
/// them, by which the reading of the policy judges those settings.
fn asked(target: &timber_fakes::FakeTarget) -> bool {
    target.calls().iter().any(|c| {
        !matches!(
            c.op,
            TargetOp::SettingsHanded | TargetOp::Credentials | TargetOp::RunGivesCredentials
        )
    })
}

/// An apply of `edge`, which follows `beta`.
fn edge_applied(world: &World) -> SeamResult<timber_core::Applied> {
    timber_core::apply(
        &world.fakes.seams(),
        &world.history(),
        &timber_core::ApplyAsk {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            installation: InstallationName::new("edge"),
            signer: SignerId::new(HOST),
            at: timber_fakes::NOW,
        },
    )
}

#[test]
fn a_move_whose_claim_names_another_revision_is_refused_naming_both() {
    let (mut world, published) = published(vec![]);
    let named_revision = world.start.clone();
    let target = beta_moved_naming(&mut world, &published, &named_revision);
    let refused = why(edge_applied(&world).map(|_| ()));
    assert_eq!(
        refused,
        Err(Why::MoveRevision {
            named: world.start.clone(),
            revision: world.head.clone(),
        })
    );
    assert!(!asked(&target), "the target was asked");
}

#[test]
fn a_move_whose_claim_names_its_versions_revision_goes_on_to_the_versions_claims() {
    let (mut world, published) = published(vec![]);
    let named_revision = world.head.clone();
    let target = beta_moved_naming(&mut world, &published, &named_revision);
    let refused = why(edge_applied(&world).map(|_| ()));
    assert!(
        matches!(
            refused,
            Err(Why::Wanting {
                kind: ClaimKind::Review,
                ..
            })
        ),
        "{refused:?}"
    );
    assert!(!asked(&target), "the target was asked");
}

/// A person's signed move is recorded only where its claim names the
/// revision its version's tag names, so none is appended that an apply
/// would refuse.
#[test]
fn a_signed_move_whose_claim_names_another_revision_is_not_recorded() {
    let (world, published) = published(vec![]);
    let (version, index) = version_of(&published);
    let stable = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("stable"));
    world.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![named(HOST, &[ClaimKind::Promotion], &[])],
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
    let promotion = Promotion {
        channel: stable.name.clone(),
        component: stable.component_name(),
        to: Moved {
            version: version.clone(),
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asked_by: None,
        asker: Some(Asker::Person),
        cause: None,
        executor: None,
        policy: timber_seams::Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: timber_fakes::NOW,
    };
    let device = FakeSigner::new();
    device.hold(&SignerId::new(CHUCK));
    let record = |named_revision: &Revision| {
        let envelope = device
            .sign(
                &promotion.claim(named_revision.clone()),
                &SignerId::new(CHUCK),
            )
            .unwrap();
        timber_core::record_signed(
            &world.fakes.seams(),
            &world.history(),
            &timber_core::RecordAsk {
                branch: world.main.clone(),
                envelope,
                at: timber_fakes::NOW,
            },
        )
        .map(|_| ())
    };
    assert_eq!(
        why(record(&world.start)),
        Err(Why::MoveRevision {
            named: world.start.clone(),
            revision: world.head.clone(),
        })
    );
    assert!(matches!(
        world.fakes.drive_store.chain(&stable),
        Err(SeamError::Absent(_))
    ));
    assert_eq!(record(&world.head), Ok(()));
}

// Requirement: An artifact's making is told by its publisher's provenance;
// Another builder's provenance makes no artifact rendered

/// A version published in either form is judged alike: its notes as
/// rendered, so they are asked for no verdict, and its outputs as built,
/// each verdict they carry counted.
#[test]
fn claim_form_judges_the_notes_as_rendered_in_each_form() {
    for form in Form::ALL {
        let (world, published) = signed_in(form, || published(vec![provenance(), tested()]));
        let counted = count(&world, &channel(vec![]));
        assert!(
            matches!(counted, Count::Counted { .. }),
            "{form:?}: {counted:?}"
        );

        let reviewed = count(&world, &channel(vec![required_of_built("other")]));
        let (artifact, _, _) = wanting(reviewed);
        assert_eq!(artifact, artifacts(&published)[0], "{form:?}");
    }
}

/// A verdict of `check`, which no artifact carries, asked of built ones.
fn required_of_built(check: &str) -> RequiredClaim {
    RequiredClaim {
        check: Some(Check::new(check)),
        ..tested()
    }
}

/// An artifact that has a provenance of another builder's, naming its own
/// build type and no invocation, is a built one, so it is asked for the
/// verdict that rendered notes are not.
#[test]
fn claim_form_judges_another_builders_artifact_as_built() {
    let (world, published) = published(vec![tested()]);
    let (notes, _) = notes(&published);
    let either = RequiredClaim {
        signers: vec![
            named(HOST, &[ClaimKind::Provenance], &[]),
            named("builder", &[ClaimKind::Provenance], &[]),
        ],
        ..provenance()
    };
    let required = |claims: Vec<RequiredClaim>| {
        world
            .fakes
            .policy
            .require(Audience::Acceptance, Required::Acceptance { claims });
        count(&world, &channel(vec![]))
    };
    for artifact in every_artifact(&published) {
        attach_slsa(
            &world,
            &artifact,
            "builder",
            &another_builders(&world, None),
        );
    }
    lists_the_builder(&world);
    let counted = required(vec![either.clone()]);
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
    // Every artifact but the notes carries the verdict in its publisher's
    // provenance; the notes, built here, lack it.
    let (artifact, claim, why) = wanting(required(vec![either, tested()]));
    assert_eq!((artifact, claim), (notes, tested()));
    assert_eq!(why, WhyWanting::Missing);
}

/// Notes whose one provenance that counts is another builder's are a built
/// artifact, whatever the provenance beside it says that does not count: they
/// alone lack the test that is asked of built ones.
#[test]
fn claim_form_judges_an_artifact_by_another_builders_provenance_alone() {
    let (world, published) = published(vec![tested()]);
    let (notes, _) = notes(&published);
    let qa = named("qa", &[ClaimKind::Test], &[]);
    let test = wanted(ClaimKind::Test, qa.clone(), AskedOf::Built);
    let theirs = FakeSigner::new();
    theirs.hold(&qa.id);
    for artifact in every_artifact(&published) {
        let predicate = another_builders(&world, None);
        attach_slsa(&world, &artifact, "builder", &predicate);
        if artifact == notes {
            continue;
        }
        let claim = Claim {
            subject: artifact.clone(),
            kind: ClaimKind::Test,
            revision: world.head.clone(),
            build: None,
            body: test_body(TestOutcome::Passed, "smoke", "srv"),
        };
        let envelope = theirs.sign(&claim, &qa.id).unwrap();
        world.fakes.store.attach(&artifact, &envelope).unwrap();
    }
    let builder = named("builder", &[ClaimKind::Provenance], &[]);
    let host = named(HOST, &[ClaimKind::Provenance], &[]);
    world
        .fakes
        .policy
        .signers(&[host.clone(), builder.clone(), qa]);
    for (by, built) in [(builder, true), (host, false)] {
        let by = RequiredClaim {
            signers: vec![by],
            ..provenance()
        };
        world.fakes.policy.require(
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![by, test.clone()],
            },
        );
        let count = count(&world, &channel(vec![]));
        if built {
            let (artifact, claim, why) = wanting(count);
            assert_eq!((artifact, claim), (notes.clone(), test.clone()));
            assert_eq!(why, WhyWanting::Missing);
        } else {
            assert!(matches!(count, Count::Counted { .. }), "{count:?}");
        }
    }
}

/// The policy lists the host and another builder for a provenance, and the
/// landing for a verdict of `test`.
fn lists_the_builder(world: &World) {
    world.fakes.policy.signers(&[
        named(HOST, &[ClaimKind::Provenance], &[]),
        named("builder", &[ClaimKind::Provenance], &[]),
        named(LANDING, &[ClaimKind::Verdict], &["test"]),
    ]);
}

/// Another builder's provenance of `world`'s head, which names no
/// invocation, with `added` at the predicate's top.
fn another_builders(world: &World, added: Option<(&str, serde_json::Value)>) -> serde_json::Value {
    let mut predicate = json!({
        "buildDefinition": {
            "buildType": "https://example.com/build/v1",
            "externalParameters": {},
            "resolvedDependencies": [{ "digest": { "gitCommit": world.head } }],
        },
        "runDetails": { "builder": { "id": "https://example.com/builder" } },
    });
    if let Some((name, value)) = added {
        predicate[name] = value;
    }
    predicate
}

/// The count of a version whose notes carry `predicate` beside the host's own,
/// a provenance by another builder, where a provenance by one of `by` and
/// `more` are required; and the notes.
fn notes_with(
    by: &[&str],
    more: &[RequiredClaim],
    predicate: &dyn Fn(&World) -> serde_json::Value,
) -> (Digest, Count) {
    let (world, published) = published(vec![tested()]);
    let (notes, _) = notes(&published);
    let by = by.iter().map(|id| named(id, &[ClaimKind::Provenance], &[]));
    let mut claims = vec![RequiredClaim {
        signers: by.collect(),
        ..provenance()
    }];
    claims.extend_from_slice(more);
    for artifact in every_artifact(&published) {
        let predicate = if artifact == notes {
            predicate(&world)
        } else {
            another_builders(&world, None)
        };
        attach_slsa(&world, &artifact, "builder", &predicate);
    }
    lists_the_builder(&world);
    world
        .fakes
        .policy
        .require(Audience::Acceptance, Required::Acceptance { claims });
    (notes, count(&world, &channel(vec![])))
}

/// A member that another builder's signer adds to its provenance makes no
/// notes of the artifact, which is still asked for a built one's verdict.
#[test]
fn claim_form_added_member_leaves_another_builders_artifact_built() {
    let let_through: Vec<_> = [
        ("output", json!("dist/app")),
        ("notes", json!({ "text": "hi" })),
    ]
    .into_iter()
    .filter(|added| {
        let (notes, count) = notes_with(&[HOST, "builder"], &[tested()], &|world| {
            another_builders(world, Some(added.clone()))
        });
        match count {
            Count::Counted { .. } => true,
            count => {
                let (artifact, claim, why) = wanting(count);
                assert_eq!((artifact, claim), (notes, tested()));
                assert_eq!(why, WhyWanting::Missing);
                false
            }
        }
    })
    .collect();
    assert_eq!(let_through, []);
}

/// A provenance under SLSA's type that names no build type is of no
/// revision, so it neither counts nor makes notes of its artifact.
#[test]
fn claim_form_provenance_of_no_build_type_makes_no_artifact_rendered() {
    let (notes, count) = notes_with(&["builder"], &[], &|world| {
        let mut predicate = another_builders(world, None);
        let definition = predicate["buildDefinition"].as_object_mut().unwrap();
        definition.remove("buildType");
        predicate
    });
    let (artifact, claim, _) = wanting(count);
    assert_eq!((artifact, claim.kind), (notes, ClaimKind::Provenance));
}

/// `predicate` under SLSA's provenance type about `subject`, signed by
/// `signer` as the fake signer signs, and attached.
fn attach_slsa(world: &World, subject: &Digest, signer: &str, predicate: &serde_json::Value) {
    attach_statement(world, subject, signer, catalogue::PROVENANCE, predicate);
}

fn attach_statement(
    world: &World,
    subject: &Digest,
    signer: &str,
    predicate_type: &str,
    predicate: &serde_json::Value,
) {
    let statement = json!({
        "_type": "https://in-toto.io/Statement/v1",
        "subject": [{ "digest": { "sha256": subject.hex() } }],
        "predicateType": predicate_type,
        "predicate": predicate,
    });
    let envelope = form::signed_by(signer, serde_json::to_vec(&statement).unwrap());
    world.fakes.store.attach(subject, &envelope).unwrap();
}

// Requirement: An independent rebuild is counted, never made

/// A rebuild counts where it matched, in either form.
#[test]
fn claim_form_counts_a_rebuild_that_matched_in_each_form() {
    for form in Form::ALL {
        let (world, published) = published(vec![provenance()]);
        signed_in(form, || rebuild_by(&world, &published, "verifier", false));
        let (_, _, why) = wanting(count(&world, &channel(vec![rebuild()])));
        let signer = SignerId::new("verifier");
        assert_eq!(why, WhyWanting::Unmatched { signer }, "{form:?}");
        signed_in(form, || rebuild_by(&world, &published, "verifier", true));
        let counted = count(&world, &channel(vec![rebuild()]));
        assert!(
            matches!(counted, Count::Counted { .. }),
            "{form:?}: {counted:?}"
        );
    }
}

/// A rebuild by the signer of the artifact's provenance counts for none,
/// whichever form the two are in.
#[test]
fn claim_form_counts_no_rebuild_by_the_offering_host() {
    for (built, rebuilt) in [(Form::Before, Form::Stays), (Form::Stays, Form::Before)] {
        let (world, published) = signed_in(built, || published(vec![provenance()]));
        signed_in(rebuilt, || rebuild_by(&world, &published, HOST, true));
        let (_, _, why) = wanting(count(&world, &channel(vec![rebuild()])));
        let signer = SignerId::new(HOST);
        assert_eq!(why, WhyWanting::Unmatched { signer });
    }
}

/// A verification summary that passed another policy says nothing of a
/// rebuild, though it names the version's revision.
#[test]
fn claim_form_counts_no_summary_of_another_policy() {
    let (world, published) = published(vec![provenance()]);
    for artifact in artifacts(&published) {
        attach_statement(
            &world,
            &artifact,
            "verifier",
            catalogue::VERIFICATION_SUMMARY,
            &json!({
                "verificationResult": "PASSED",
                "policy": { "uri": "https://example.com/policy" },
                "https://timber.dev/rebuild/v1": { "revision": world.head },
            }),
        );
    }
    let (_, claim, why) = wanting(count(&world, &channel(vec![rebuild()])));
    assert_eq!(claim, rebuild());
    let signer = SignerId::new("verifier");
    assert_eq!(why, WhyWanting::Unmatched { signer });
}

// Requirement: A person's move counts only through a member's signature

/// `stable`, bound to `beta`, promoted by `ci` and moved by a person
/// through `approvers`, and what [`check::signed`] tells of its move by
/// `signer` of `asker`'s kind.
fn signed_through(
    world: &World,
    approvers: Vec<NamedSigner>,
    signer: &str,
    asker: Asker,
) -> SeamResult<check::Signed> {
    let (stable, required) = stable_of(PromotionPolicy::Auto);
    let required = crate::world::naming(&required, approvers);
    let promotion = Promotion {
        asked_by: None,
        asker: Some(asker),
        cause: (asker == Asker::Ci).then(a_publish),
        ..a_move(None, "0.2.0")
    };
    let signer = SignerId::new(signer);
    let device = FakeSigner::new();
    device.hold(&signer);
    let envelope = device
        .sign(&promotion.claim(Revision::new("4f2a9c1")), &signer)
        .unwrap();
    check::signed(
        &world.fakes.seams(),
        &stable,
        &required,
        &envelope,
        &promotion,
        None,
    )
}

/// A move that `chuck`, a member, signed: told as made by the member, and
/// how it stands is asked once, of the domain that the member's root pins.
#[test]
fn a_members_move_is_told_with_how_it_stands_in_the_ledger_its_root_pins() {
    let world = World::new();
    let signed = signed_through(&world, vec![chuck()], CHUCK, Asker::Person).unwrap();
    assert_eq!(signed.made.member, Some(timber_fakes::person(MEMBER)));
    assert!(signed.stands.is_some());
    assert_eq!(signed.counts(), Ok(()));
    let calls = world.fakes.keys.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(
        calls[0].given["domain"],
        crate::world::acme().domain.as_str()
    );
}

/// A person's move that the host key `desk` signed, listed as an approver:
/// refused naming `desk` and that a member signs it, no ledger asked.
#[test]
fn a_persons_move_a_host_key_signed_is_refused_and_asks_no_ledger() {
    let world = World::new();
    let desk = named("desk", &[ClaimKind::Promotion], &[]);
    let Err(SeamError::Refused(not)) =
        signed_through(&world, vec![desk, chuck()], "desk", Asker::Person)
    else {
        panic!("a host key's move was told as a person's")
    };
    assert_eq!(
        not.why,
        Why::NotAMember {
            channel: stable_of(PromotionPolicy::Auto).0.channel,
            signer: SignerId::new("desk"),
        }
    );
    assert_eq!(world.fakes.keys.calls(), vec![]);
}

/// The policy's move that `ci` signed, under a policy that lists `chuck`:
/// told and counted, and the keys' seam asked nothing, though no ledger of
/// the domain is held.
#[test]
fn a_ci_signature_under_a_policy_that_lists_a_person_asks_no_ledger() {
    let world = World::new();
    let mut elsewhere = chuck();
    elsewhere.root.as_mut().unwrap().domain = Digest::of(b"a domain with no ledger here");
    let signed = signed_through(&world, vec![elsewhere], "ci", Asker::Ci).unwrap();
    assert_eq!((signed.asker, &signed.stands), (Asker::Ci, &None));
    assert_eq!(signed.counts(), Ok(()));
    assert_eq!(world.fakes.keys.calls(), vec![]);
}

// Requirement: What a claim states of its executor counts for nothing by
// itself

/// Another's name, a confined executor, an open one and none, each stated of
/// a move and of a provenance, leave every answer as it is: a claim counts by
/// its signature and the policy
/// (a-claim-counts-only-through-a-signer-the-policy-names).
#[test]
fn a_stated_executor_changes_no_answer() {
    let stated = |name: &str, confined: bool| {
        Some(Executor {
            name: SignerId::new(name),
            confined,
        })
    };

    let moved = |executor: Option<Executor>| {
        let (mut world, published) = published(vec![]);
        let revision = world.head.clone();
        let target = beta_moved_stating(&mut world, &published, &revision, executor);
        let answer = why(edge_applied(&world).map(|_| ()));
        assert!(!asked(&target), "the target was asked");
        answer
    };
    let unsaid = moved(None);
    assert!(
        matches!(
            unsaid,
            Err(Why::Wanting {
                kind: ClaimKind::Review,
                ..
            })
        ),
        "{unsaid:?}"
    );
    for executor in [
        stated("elsewhere", false),
        stated(HOST, true),
        stated(HOST, false),
    ] {
        assert_eq!(moved(executor.clone()), unsaid, "{executor:?}");
    }

    let (executors, site) = (Executors::new(), Digest::of(b"the site"));
    let made = |signer: &str, executor: Option<Executor>| {
        let own = executors.of_the_site(signer, &site, None, &[]);
        let claim = Claim::from_envelope(&own).unwrap();
        let provenance = Provenance {
            executor,
            ..Provenance::of(&claim).unwrap()
        };
        let build = claim.build.clone().unwrap();
        let claim = provenance.claim(site.clone(), claim.revision.clone(), build);
        let own = [executors.signed(signer, &claim)];
        executors.record(&["studio"], Some(&[]), (&site, &own))
    };
    for executor in [
        None,
        stated("laptop", false),
        stated("studio", true),
        stated("studio", false),
    ] {
        assert_eq!(made("studio", executor.clone()), Ok(()), "{executor:?}");
        assert_eq!(
            made("laptop", executor.clone()),
            Err(wanting_record(&site, Unbuilt::NoPromotersProvenance).0),
            "{executor:?}"
        );
    }
}

// Requirement: A claim for another repository counts for nothing
// Requirement: A claim for another component counts for nothing

/// `edge`'s apply, which reads the head of `beta`, once its move's names and
/// those of its version's build records hold: refused for want of the review
/// that `beta` requires.
fn goes_on_to_the_claims(world: &World) {
    let answer = why(edge_applied(world).map(|_| ()));
    let review = matches!(
        answer,
        Err(Why::Wanting {
            kind: ClaimKind::Review,
            ..
        })
    );
    assert!(review, "{answer:?}");
}

/// The key that the policies of both projects list signs a move for the
/// other one.
#[test]
fn names_head_a_move_of_another_project_by_a_shared_key_is_refused_naming_both() {
    let (mut world, published) = published(vec![]);
    let head = world.head.clone();
    world.is_at(Some(SITE));
    let target = beta_moved_naming(&mut world, &published, &head);
    world.is_at(Some(APP));
    let refused = misnamed(edge_applied(&world));
    assert_eq!(
        (refused.kind, refused.why),
        (ClaimKind::Promotion, of_site())
    );
    assert!(!asked(&target), "the target was asked");
}

/// A build record of another repository, and one of another component, count
/// for no move of this one's channel, and for no claim that it requires.
#[test]
fn names_head_a_build_record_of_another_repository_or_component_is_refused() {
    let another = timber_seams::Misnamed::Component {
        named: ComponentName::new("web"),
        read_for: ComponentName::new("lib"),
    };
    let site: fn(&World) = |world| world.is_at(Some(SITE));
    let web: fn(&World) = |world| {
        let web = ComponentName::new("web");
        world.fakes.signer.naming(timber_fakes::Naming::Of(web));
    };
    for (made_as, expected) in [(site, of_site()), (web, another)] {
        let (mut world, published) = published_after(vec![provenance()], made_as);
        world.is_at(Some(APP));
        world.fakes.signer.naming(timber_fakes::Naming::Kept);
        let (_, wanted, not) = wanting(count(&world, &channel(vec![])));
        assert_eq!(wanted.kind, ClaimKind::Provenance);
        match not {
            WhyWanting::Misnamed(claim) => assert_eq!(claim.why, expected),
            other => panic!("wanting for {other:?}"),
        }

        let head = world.head.clone();
        beta_moved_naming(&mut world, &published, &head);
        let refused = misnamed(edge_applied(&world));
        assert_eq!(
            (refused.kind, refused.why),
            (ClaimKind::Provenance, expected)
        );
    }
}

/// A report of the other project starts no soak of this one.
#[test]
fn names_head_a_soak_counts_no_report_of_another_repository() {
    let (world, published) = published(vec![]);
    let (_, index) = version_of(&published);
    staging_declared(&world);
    let soaked = || {
        let required = channel(vec![soak_of_staging()]);
        let at = MONDAY + 2 * HOUR;
        let version = named_version("0.2.0");
        let (_, count) = judged_as_of(&world, &version, &required, &[], at, false).unwrap();
        count
    };
    world.is_at(Some(SITE));
    staging_reported(&world, index, MONDAY);
    world.is_at(Some(APP));
    assert_eq!(wanting(soaked()).2, WhyWanting::Soaking { ran: None });
    let ours = staging_reported(&world, index, MONDAY + 60);
    match soaked() {
        Count::Counted { claims } => assert!(claims.contains(&ours), "{claims:?}"),
        other => panic!("{other:?}"),
    }
}

// Requirement: No channel takes a version with no address

/// `stable`'s move to `0.2.0`, asked by a person, whatever the channel
/// requires.
fn person_asks(world: &World) -> SeamResult<timber_core::Asked> {
    let kinds = [ClaimKind::Provenance, ClaimKind::Promotion];
    let required = Required::Channel {
        claims: vec![],
        bound_to: None,
        promoted_by: vec![named(HOST, &kinds, &[])],
        approvers: Approvers::NoneNamed(vec![chuck()]),
    };
    let of = Audience::Channel(stable());
    world.fakes.policy.require(of, required);
    timber_core::promote(
        &world.fakes.seams(),
        &world.history(),
        &timber_core::PromoteAsk {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            channel: stable().name,
            to: timber_core::To::Version(Version::new("0.2.0")),
            from: None,
            at: timber_fakes::NOW,
        },
    )
}

/// A version published before its repository had a remote moves no channel,
/// by the policy or by a person, and moves once it is published again.
#[test]
fn names_head_a_version_with_no_address_moves_no_channel_until_published_again() {
    let (mut world, published) = published_after(vec![], |world| world.is_at(None));
    world.is_at(Some(APP));
    let head = world.head.clone();
    beta_moved_naming(&mut world, &published, &head);
    let none = timber_seams::Misnamed::NoAddress {
        read_for: APP.into(),
    };
    let signs = world.fakes.signer.calls().len();
    for refused in [
        misnamed(edge_applied(&world)),
        misnamed(person_asks(&world)),
    ] {
        assert_eq!(refused.kind, ClaimKind::Provenance);
        assert_eq!(refused.why, none);
        assert!(refused.to_string().contains("publish"), "{refused}");
    }
    let signed = world.fakes.signer.calls()[signs..]
        .iter()
        .any(|c| c.op == SignerOp::Sign);
    assert!(!signed, "a refused move was signed");

    world.publish_one(&world.ask_for("lib")).unwrap();
    goes_on_to_the_claims(&world);
    let asked = person_asks(&world);
    assert!(
        matches!(asked, Ok(timber_core::Asked::Move { .. })),
        "{asked:?}"
    );
}

/// A repository that has no address still moves no channel to a version of its
/// own: a trial on a computer stays on it.
#[test]
fn names_head_a_repository_with_no_address_moves_no_channel() {
    let (world, _) = published_after(vec![], |world| world.is_at(None));
    let refused = misnamed(person_asks(&world));
    assert!(matches!(
        refused.why,
        timber_seams::Misnamed::NoAddress { .. }
    ));
}

// Requirement: A claim without the names counts only from before them
// Requirement: A version's claims without the names count by its publish

/// `beta` moved by the host on the publish of `to` at `revision`, after the
/// head of its chain; its envelope.
fn beta_moved_on(
    world: &World,
    to: (&str, &Digest),
    revision: &Revision,
) -> timber_seams::Envelope {
    let chain = world.fakes.drive_store.chain(&lib_beta()).unwrap().claims;
    let last = chain.last().unwrap();
    let before = Promotion::of(&Claim::from_envelope(last).unwrap()).unwrap();
    let promotion = Promotion {
        to: Moved {
            version: Version::new(to.0),
            index: to.1.clone(),
        },
        from: Some(before.to),
        predecessor: Some(last.digest()),
        cause: Some(Cause::Publish {
            revision: revision.clone(),
            index: to.1.clone(),
        }),
        policy: timber_seams::Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: before.at + 60,
        ..before
    };
    let claim = promotion.claim(revision.clone());
    let envelope = world
        .fakes
        .signer
        .sign(&claim, &SignerId::new(HOST))
        .unwrap();
    let store = &world.fakes.drive_store;
    store
        .append(&lib_beta(), &envelope, promotion.predecessor.as_ref())
        .unwrap();
    envelope
}

/// A chain of before goes on: `0.2.0` published and moved without the names,
/// and then `0.3.0` with them. Each of the two counts, as does a move back to
/// `0.2.0`, which names its repository. A move without the names after that is
/// an old claim shown late.
#[test]
fn names_of_a_chain_from_before_them_count_and_one_shown_late_does_not() {
    let (mut world, first) = published_after(vec![], |world| {
        world.fakes.signer.naming(timber_fakes::Naming::Before);
    });
    let (head, one) = (world.head.clone(), version_of(&first).1.clone());
    beta_moved_naming(&mut world, &first, &head);
    goes_on_to_the_claims(&world);

    world.fakes.signer.naming(timber_fakes::Naming::Kept);
    let later = world.next("feat: lib grows again");
    let next = timber_core::Ask {
        revision: later.clone(),
        ..world.ask_for("lib")
    };
    let second = world.publish_one(&next).unwrap();
    let (version, two) = version_of(&second);
    let version = version.as_str().to_string();
    let forward = beta_moved_on(&world, (&version, two), &later);
    let back = beta_moved_on(&world, ("0.2.0", &one), &head);
    goes_on_to_the_claims(&world);

    let late = world.before_the_names(|| beta_moved_on(&world, (&version, two), &later));
    let refused = misnamed(edge_applied(&world));
    assert_eq!(refused.claim, late.digest());
    assert_eq!(
        refused.why,
        timber_seams::Misnamed::NotNamed {
            read_for: APP.into()
        }
    );

    // The whole chain, each told by its names alone.
    let seams = world.fakes.seams();
    let own = timber_core::names::own(&seams);
    let chain = world.fakes.drive_store.chain(&lib_beta()).unwrap().claims;
    let counts: Vec<bool> = chain
        .iter()
        .map(|envelope| timber_core::names::held(envelope, &read_for(&own)).is_ok())
        .collect();
    assert_eq!(counts, [true, true, true, false]);
    assert_eq!(chain[1..3], [forward, back]);
}

/// A version published after the first that has the names, whose own build
/// records have none: nothing shows that they were made before.
#[test]
fn names_missing_from_a_new_versions_build_records_count_for_nothing() {
    let (world, _) = published(vec![provenance()]);
    let later = world.next("feat: lib grows again");
    let version = world.before_the_names(|| published_next(&world, &later));
    let judging = judged(&world, &Subject::Named(version), &channel(vec![]));
    match wanting(judging.unwrap().1).2 {
        WhyWanting::Misnamed(claim) => assert_eq!(
            claim.why,
            timber_seams::Misnamed::NotNamed {
                read_for: APP.into()
            }
        ),
        other => panic!("wanting for {other:?}"),
    }
}

// Requirement: A store that can't be read refuses nothing

#[test]
fn names_missing_ask_the_store_and_leave_the_check_unreadable_where_it_is() {
    let (world, _) = published(vec![provenance()]);
    count(&world, &channel(vec![]));
    assert_eq!(world.takens_asked(), 0, "a claim that names the address");

    let (world, _) = published_after(vec![provenance()], |world| {
        world.fakes.signer.naming(timber_fakes::Naming::Before);
    });
    let counted = count(&world, &channel(vec![]));
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
    assert_eq!(world.takens_asked(), 1, "asked once for the check");

    world.fakes.drive_store.fault(
        DriveStoreOp::Taken,
        Fault::Unreadable("the store is on another disk".into()),
        Times::Once,
    );
    match judged(&world, &named_version("0.2.0"), &channel(vec![])) {
        Err(SeamError::Unreadable(not)) => {
            assert_eq!(not.said.as_deref(), Some("the store is on another disk"));
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// The newest report is another project's, and an older one is this one's:
/// the older one is what the installation's newest is.
#[test]
fn names_of_another_repository_pass_over_an_installations_newest_report() {
    let (world, published) = published(vec![]);
    let (_, index) = version_of(&published);
    let ours = staging_reported(&world, index, MONDAY);
    world.is_at(Some(SITE));
    staging_reported(&world, index, MONDAY + HOUR);
    world.is_at(Some(APP));
    let (newest, _) = crate::after::newest_by(
        &world.fakes.seams(),
        ("lib", "staging"),
        &[named("deployer", &[ClaimKind::Report], &[])],
    )
    .unwrap();
    assert_eq!(newest.claim, ours);
}
