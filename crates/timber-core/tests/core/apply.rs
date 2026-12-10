//! An environment applied, and its report: the environment `cache` of
//! `lib` converged on its channel's head over the fakes, two versions of
//! `lib` published in the test, each carrying the gate's acceptance and a
//! second signer's rebuild, `stable` promoted to the second, and the
//! report the deployer signs once it converged.

use std::cell::Cell;
use std::rc::Rc;

use crate::world::{build_of, version_of, World};
use serde_json::{json, Value};
use timber_core::{
    answer_json, apply, promote, Applied, ApplyAsk, PromoteAsk, Published, Reported, To,
};
use timber_fakes::{
    FakeStore, FakeTarget, Fault, LedgerOp, SignerOp, StoreOp, TargetOp, Times, NO_MARKER,
};
use timber_seams::{
    channel_name, Approvers, AskedOf, Audience, Branch, ChannelId, ChannelName, Claim, ClaimKind,
    ComponentName, DeclaredEnvironment, Digest, Envelope, Environment, EnvironmentName, Head,
    Ledger, MemberId, NamedSigner, Outcome, OutputName, Report, Required, RequiredClaim, Root,
    Running, Seam, SeamError, SeamResult, Seams, Signer, SignerId, Store, Target, TargetProfile,
    TargetTable, Verified, Version, Why,
};

/// The identity the host signs promotions and its reports as, which the
/// policy names for acceptance and promotion, and lets claim a report.
const GATE: &str = "gate";

/// The second signer, whose rebuild the policy for `stable` requires.
const REBUILD: &str = "rebuild";

/// The person who asks for `stable`'s moves, a member under `acme`, whom
/// the fake signer tells as `mbr_7Q2`.
const CHUCK: &str = "chuck";

/// The moment the promotion is asked at.
const AT: u64 = 1_767_225_600;

/// The moment the apply is asked at, an hour after.
const APPLIED_AT: u64 = AT + 3_600;

/// When the fake target's apply converges.
const CONVERGED: &str = "2026-11-05T09:00:00Z";

/// A target's own words, carried verbatim
/// (absent-refused-and-unreadable-are-three-answers).
const WORDS: &str = "push refused: cache \"fleet\" is read-only\n\t\u{fc} \u{1f6ab} ";

fn named(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: vec![],
        root: None,
    }
}

fn wanted(kind: ClaimKind, signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        environment: None,
        signers,
        asked_of: AskedOf::Every,
    }
}

fn gate() -> NamedSigner {
    named(GATE, &[ClaimKind::Acceptance, ClaimKind::Promotion])
}

/// The root `acme`, as the policy at the landed head holds it.
fn acme() -> Root {
    Root {
        name: "acme".into(),
        bytes: b"acme's trusted root".to_vec(),
    }
}

/// `chuck`, listed as the member `mbr_7Q2` under `acme`, who may claim a
/// promotion.
fn chuck() -> NamedSigner {
    NamedSigner {
        verified_by: "mbr_7Q2@acme".into(),
        root: Some(acme()),
        ..named(CHUCK, &[ClaimKind::Promotion])
    }
}

/// The host, main's CI job, which builds each version in a run on
/// `main`, so a person's move of a channel bound to no other finds the
/// version's build record.
fn builder() -> NamedSigner {
    named(
        crate::world::HOST,
        &[ClaimKind::Provenance, ClaimKind::Promotion],
    )
}

/// `stable` requires the gate's acceptance and a rebuild by
/// `rebuilt_by`, is promoted by the gate and the host, and moved by a
/// person through `chuck`, the one member that may claim a promotion.
fn stable_policy(rebuilt_by: &str) -> Required {
    Required::Channel {
        claims: vec![wanted(
            ClaimKind::Rebuild,
            vec![named(rebuilt_by, &[ClaimKind::Rebuild])],
        )],
        bound_to: None,
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![chuck()]),
    }
}

/// `component`'s `channel` moved by `chuck` to `to` at `at`, as a person's
/// move is, the fake signer holding the gate again after.
fn promoted_by_chuck(world: &World, component: &str, channel: ChannelName, to: To, at: u64) {
    world.fakes.signer.hold(&SignerId::new(CHUCK));
    let promoted = promote(
        &world.fakes.seams(),
        &world.history(),
        &PromoteAsk {
            branch: world.main.clone(),
            component: Some(ComponentName::new(component)),
            channel,
            to,
            from: None,
            signer: SignerId::new(CHUCK),
            at,
        },
    );
    world.fakes.signer.hold(&SignerId::new(GATE));
    assert!(promoted.is_ok(), "{promoted:?}");
}

/// The channel `name` of `component`, as the world declares components.
fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

fn stable() -> ChannelId {
    of("lib", "stable")
}

fn fake() -> TargetProfile {
    TargetProfile::new("fake")
}

fn cache() -> EnvironmentName {
    EnvironmentName::new("cache")
}

/// The target's own settings, as the environment's table writes them
/// (timber-keeps-no-credential).
fn settings() -> Value {
    json!({ "at": "a place of its own", "outputs": ["lib-pack"] })
}

/// `cache` following `channel`, its target the profile `profile` names
/// with the settings, or none.
fn cache_on(channel: ChannelId, profile: Option<&str>) -> DeclaredEnvironment {
    DeclaredEnvironment {
        name: cache(),
        channel,
        waits: false,
        approvers: vec![],
        target: profile.map(|p| TargetTable {
            profile: TargetProfile::new(p),
            settings: settings(),
            definition: None,
        }),
        applied_by: None,
    }
}

/// `cache` as the target is handed it.
fn handed() -> Environment {
    Environment {
        name: cache(),
        channel: stable(),
        waits: false,
        settings: settings(),
    }
}

/// The world, the fake target bound under `fake`, and `lib`'s two
/// indexes.
struct Applying {
    world: World,
    target: FakeTarget,
    first: Digest,
    second: Digest,
}

/// `lib` published at `start` as 0.1.0 and at the head as 0.2.0, each
/// index carrying the gate's acceptance and the second signer's rebuild;
/// `stable` promoted to 0.2.0 by the gate under its policy; `cache`
/// declared at the head following `stable` on the fake target, which
/// runs 0.1.0.
fn applying() -> Applying {
    let mut world = World::new();
    world.fakes.landing.land(&world.main, &world.start);
    for o in ["lib-pack", "lib-docs"] {
        world.fakes.build.made(
            &world.start,
            &OutputName::new(o),
            Report {
                build: build_of(o, &world.start),
                outcome: Outcome::Pass,
                files: vec![format!("dist/{o}.tar")],
            },
        );
    }
    let at_start = timber_core::Ask {
        revision: world.start.clone(),
        ..world.ask_for("lib")
    };
    let first = index_of(&world.publish_one(&at_start).unwrap(), "0.1.0");
    let second = index_of(&world.publish_one(&world.ask_for("lib")).unwrap(), "0.2.0");
    for index in [&first, &second] {
        attach(&world, index, GATE, ClaimKind::Acceptance, json!({}));
        attach(
            &world,
            index,
            REBUILD,
            ClaimKind::Rebuild,
            json!({ "matched": true }),
        );
    }
    world.fakes.signer.hold(&SignerId::new(GATE));
    world
        .fakes
        .signer
        .member(&SignerId::new(CHUCK), &MemberId::new("mbr_7Q2"), &acme());
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy(REBUILD));
    world.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![
                named(REBUILD, &[ClaimKind::Rebuild]),
                named(
                    GATE,
                    &[
                        ClaimKind::Acceptance,
                        ClaimKind::Promotion,
                        ClaimKind::Report,
                    ],
                ),
            ],
        },
    );
    promoted_by_chuck(
        &world,
        "lib",
        stable().name,
        To::Version(Version::new("0.2.0")),
        AT,
    );

    world
        .fakes
        .policy
        .declares_at(&world.head, cache_on(stable(), Some("fake")));
    let target = world.fakes.target(&fake());
    target.runs(
        &cache(),
        Running {
            digest: first.clone(),
            converged_at: "2026-01-01T00:00:00Z".into(),
        },
    );
    target.at(CONVERGED);
    Applying {
        world,
        target,
        first,
        second,
    }
}

fn index_of(published: &Published, version: &str) -> Digest {
    let (v, index) = version_of(published);
    assert_eq!(v.as_str(), version);
    index.clone()
}

/// A claim of `kind` about `index` by `signer`, attached to it.
fn attach(world: &World, index: &Digest, signer: &str, kind: ClaimKind, body: Value) {
    let theirs = timber_fakes::FakeSigner::new();
    let id = SignerId::new(signer);
    theirs.hold(&id);
    let revision = match world.fakes.store.read(index) {
        Ok(timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta))) => meta
            .revision()
            .cloned()
            .unwrap_or_else(|| world.head.clone()),
        _ => world.head.clone(),
    };
    let claim = Claim {
        subject: index.clone(),
        kind,
        revision,
        build: None,
        body,
    };
    let envelope = theirs.sign(&claim, &id).unwrap();
    world.fakes.store.attach(index, &envelope).unwrap();
}

fn ask() -> ApplyAsk {
    ApplyAsk {
        branch: Branch::new("main"),
        component: Some(ComponentName::new("lib")),
        environment: cache(),
        signer: SignerId::new(GATE),
        at: APPLIED_AT,
    }
}

fn applied(world: &World) -> SeamResult<Applied> {
    apply(&world.fakes.seams(), &world.history(), &ask())
}

fn applied_over(world: &World, seams: &Seams, ask: &ApplyAsk) -> SeamResult<Applied> {
    apply(seams, &world.history(), ask)
}

/// The envelopes of report claims attached to `index`, in the order
/// attached.
fn reports_on(world: &World, index: &Digest) -> Vec<Envelope> {
    world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .into_iter()
        .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Report))
        .collect()
}

/// The report claims the host's signer was asked to sign, in order.
fn signed(world: &World) -> Vec<Value> {
    world
        .fakes
        .signer
        .calls()
        .into_iter()
        .filter(|c| c.op == SignerOp::Sign && c.given["claim"]["kind"] == "report")
        .map(|c| c.given["claim"].clone())
        .collect()
}

/// The operations the fake target was asked, in order.
fn ops(target: &FakeTarget) -> Vec<TargetOp> {
    target.calls().into_iter().map(|c| c.op).collect()
}

fn absent(answer: SeamResult<Applied>) -> timber_seams::Absent {
    match answer {
        Err(SeamError::Absent(a)) => a,
        other => panic!("answered {other:?}, not absent"),
    }
}

fn refused(answer: SeamResult<Applied>) -> Why {
    match answer {
        Err(SeamError::Refused(r)) => r.why,
        other => panic!("answered {other:?}, not a refusal"),
    }
}

/// The unread answer the fake target gives of `cache` once it holds no
/// marker.
fn unmarked() -> SeamError {
    SeamError::unreadable(
        &timber_seams::Source::new(Seam::Target, "fake"),
        "what cache runs",
        Some(NO_MARKER.into()),
    )
}

/// A target that answers desired with what it reads itself, as a target
/// that pulls answers it, and asks the fake target everything else.
struct ReadsItself {
    inner: FakeTarget,
    reads: Digest,
}

impl Target for ReadsItself {
    fn desired(&self, _environment: &Environment, _head: Head<'_>) -> SeamResult<Digest> {
        Ok(self.reads.clone())
    }

    fn current(&self, environment: &Environment) -> SeamResult<Digest> {
        self.inner.current(environment)
    }

    fn apply(&self, environment: &Environment, version: &Verified) -> SeamResult<()> {
        self.inner.apply(environment, version)
    }

    fn report(&self, environment: &Environment) -> SeamResult<Running> {
        self.inner.report(environment)
    }
}

/// A target whose report answers `reports`, whatever it applied, and
/// asks the fake target everything else.
struct ReportsOther {
    inner: FakeTarget,
    reports: Digest,
}

impl Target for ReportsOther {
    fn desired(&self, environment: &Environment, head: Head<'_>) -> SeamResult<Digest> {
        self.inner.desired(environment, head)
    }

    fn current(&self, environment: &Environment) -> SeamResult<Digest> {
        self.inner.current(environment)
    }

    fn apply(&self, environment: &Environment, version: &Verified) -> SeamResult<()> {
        self.inner.apply(environment, version)
    }

    fn report(&self, environment: &Environment) -> SeamResult<Running> {
        let mut running = self.inner.report(environment)?;
        running.digest = self.reports.clone();
        Ok(running)
    }
}

/// A target that, at an apply, records how many operations the store
/// had been asked, then asks the fake target.
struct Watched {
    inner: FakeTarget,
    store: FakeStore,
    at: Rc<Cell<Option<usize>>>,
}

impl Target for Watched {
    fn desired(&self, environment: &Environment, head: Head<'_>) -> SeamResult<Digest> {
        self.inner.desired(environment, head)
    }

    fn current(&self, environment: &Environment) -> SeamResult<Digest> {
        self.inner.current(environment)
    }

    fn apply(&self, environment: &Environment, version: &Verified) -> SeamResult<()> {
        self.at.set(Some(self.store.calls().len()));
        self.inner.apply(environment, version)
    }

    fn report(&self, environment: &Environment) -> SeamResult<Running> {
        self.inner.report(environment)
    }
}

// Requirement: Apply finds the environment at the landed head

#[test]
fn an_environment_the_policy_does_not_declare_in_the_component_is_absent_naming_both() {
    let Applying { world, target, .. } = applying();
    let web = ApplyAsk {
        component: Some(ComponentName::new("web")),
        ..ask()
    };
    let a = absent(applied_over(&world, &world.fakes.seams(), &web));
    assert_eq!(a.source.seam, Seam::Policy);
    assert!(a.what.contains("environment cache of web"), "{}", a.what);
    assert!(target.calls().is_empty(), "the target was asked");
}

#[test]
fn the_environments_are_asked_of_the_policy_at_the_branchs_landed_head() {
    let Applying { world, .. } = applying();
    let before = world.fakes.policy.calls().len();
    assert!(applied(&world).is_ok());
    let asked: Vec<Value> = world.fakes.policy.calls()[before..]
        .iter()
        .filter(|c| c.op == timber_fakes::PolicyOp::Environments)
        .map(|c| c.given["revision"].clone())
        .collect();
    assert_eq!(asked, [json!(world.head)]);
}

// Requirement: Apply reaches the target the environment names

#[test]
fn a_target_profile_no_binding_holds_is_absent_naming_it_and_no_target_is_asked() {
    let Applying { world, target, .. } = applying();
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_on(stable(), Some("bucket")));
    let a = absent(applied(&world));
    assert_eq!(a.source.seam, Seam::Target);
    assert!(a.what.contains("bucket"), "{}", a.what);
    assert!(target.calls().is_empty(), "the target was asked");
}

/// `cache` following `stable`, its target the adapter `adapter` with the
/// settings and the repository's definition of it.
fn cache_defined(adapter: &str, definition: Value) -> DeclaredEnvironment {
    DeclaredEnvironment {
        target: Some(TargetTable {
            profile: TargetProfile::new(adapter),
            settings: settings(),
            definition: Some(definition),
        }),
        ..cache_on(stable(), None)
    }
}

/// The repository's definition of an adapter, as the policy carries it.
fn definition() -> Value {
    json!({ "apply": [["alchemy", "deploy", "alchemy.run.ts", "--stage", "{{stage}}", "--yes"]] })
}

#[test]
fn a_definition_of_the_repositorys_is_made_into_the_target() {
    let Applying {
        mut world,
        target: bound_fake,
        second,
        ..
    } = applying();
    let alchemy = TargetProfile::new("alchemy");
    let bound = world.fakes.target(&alchemy);
    let made = FakeTarget::new();
    made.at(CONVERGED);
    world.fakes.adapters.makes(&alchemy, &made);
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_defined("alchemy", definition()));
    let applied = applied(&world).unwrap();
    assert!(applied.applied, "{applied:?}");
    assert_eq!(applied.running.as_ref().map(|r| &r.digest), Ok(&second));
    assert_eq!(
        world.fakes.adapters.handed(),
        [(alchemy, definition())],
        "the maker was handed another name or definition"
    );
    assert_eq!(
        ops(&made),
        [
            TargetOp::Desired,
            TargetOp::Current,
            TargetOp::Apply,
            TargetOp::Report
        ]
    );
    assert!(
        bound.calls().is_empty(),
        "the target bound as alchemy was asked"
    );
    assert!(bound_fake.calls().is_empty(), "the fake target was asked");
}

#[test]
fn a_definition_the_maker_cannot_read_asks_no_target() {
    let Applying { world, target, .. } = applying();
    let fly = TargetProfile::new("fly");
    let words = "[adapters.fly] holds the key command, which no definition holds";
    world.fakes.adapters.refuses(&fly, words);
    let foreign = json!({ "command": "flyctl deploy", "apply": [["flyctl", "deploy"]] });
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_defined("fly", foreign.clone()));
    match applied(&world) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Target, "{u:?}");
            assert_eq!(u.what, "[adapters.fly]", "{u:?}");
            assert_eq!(u.said.as_deref(), Some(words), "{u:?}");
        }
        other => panic!("answered {other:?}, not the maker's words"),
    }
    assert_eq!(world.fakes.adapters.handed(), [(fly, foreign)]);
    assert!(target.calls().is_empty(), "the target was asked");
}

#[test]
fn an_environment_with_no_target_is_absent_naming_its_target_and_no_target_is_asked() {
    let Applying { world, target, .. } = applying();
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_on(stable(), None));
    let a = absent(applied(&world));
    assert_eq!(a.source.seam, Seam::Policy);
    assert!(
        a.what.contains("target of environment cache of lib"),
        "{}",
        a.what
    );
    assert!(target.calls().is_empty(), "the target was asked");
}

// Requirement: Apply reads what the environment should run from its
// channel's chain

#[test]
fn an_empty_channel_is_absent_naming_it_and_the_target_is_asked_nothing() {
    let Applying { world, target, .. } = applying();
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_on(of("lib", "beta"), Some("fake")));
    let a = absent(applied(&world));
    assert_eq!(a.source.seam, Seam::Ledger);
    assert!(a.what.contains("lib/beta"), "{}", a.what);
    assert!(target.calls().is_empty(), "the target was asked");
}

#[test]
fn desired_is_handed_the_chains_head_never_the_channels_name_in_the_store() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let name = channel_name(&stable());
    world
        .fakes
        .store
        .name(&name, &first, Some(&second))
        .unwrap();
    let before = world.fakes.store.calls().len();
    let answer = applied(&world).unwrap();
    assert_eq!(answer.index, second, "applied the name's digest");
    let desired = &target.calls()[0];
    assert_eq!(desired.op, TargetOp::Desired);
    assert_eq!(desired.answer, Ok(json!(second)));
    assert!(
        !world.fakes.store.calls()[before..]
            .iter()
            .any(|c| c.op == StoreOp::Resolve),
        "a name was resolved"
    );
}

#[test]
fn a_chain_the_ledger_answers_as_last_read_is_unreadable_and_the_target_is_asked_nothing() {
    let Applying { world, target, .. } = applying();
    world.fakes.ledger.unreachable(WORDS);
    let answer = applied(&world);
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("answered {answer:?}, not unreadable")
    };
    assert_eq!(u.source.seam, Seam::Ledger);
    assert!(u.what.contains("lib/stable"), "{}", u.what);
    assert_eq!(u.said.unwrap().as_bytes(), WORDS.as_bytes());
    assert!(target.calls().is_empty(), "the target was asked");
}

// Requirement: A target's desired must be the chain's head

#[test]
fn a_target_that_answers_another_digest_than_the_head_is_refused_naming_both() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let mut seams = world.fakes.seams();
    seams.targets.insert(
        fake(),
        Box::new(ReadsItself {
            inner: target.clone(),
            reads: first.clone(),
        }),
    );
    let answer = applied_over(&world, &seams, &ask());
    let Err(SeamError::Refused(r)) = &answer else {
        panic!("answered {answer:?}, not a refusal")
    };
    assert_eq!(r.source.seam, Seam::Target);
    assert_eq!(
        r.why,
        Why::Desired {
            channel: stable(),
            head: second,
            desired: first,
        }
    );
    assert!(!ops(&target).contains(&TargetOp::Apply), "applied");
}

// Requirement: Apply judges the head's claims before it hands over the
// version

#[test]
fn a_head_whose_claim_is_wanting_is_refused_naming_it_and_nothing_is_applied() {
    let Applying { world, target, .. } = applying();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy("box"));
    assert_eq!(
        refused(applied(&world)),
        Why::Wanting {
            kind: ClaimKind::Rebuild,
            check: None,
            environment: None,
            signers: vec![SignerId::new("box")],
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    assert!(signed(&world).is_empty(), "a report was signed");
}

#[test]
fn the_heads_claims_are_read_before_the_target_is_handed_the_version() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    let at = Rc::new(Cell::new(None));
    let mut seams = world.fakes.seams();
    seams.targets.insert(
        fake(),
        Box::new(Watched {
            inner: target.clone(),
            store: world.fakes.store.clone(),
            at: at.clone(),
        }),
    );
    let before = world.fakes.store.calls().len();
    assert!(applied_over(&world, &seams, &ask()).is_ok());
    let at = at.get().expect("the target was asked to apply");
    let read = |range: &[timber_fakes::Call<StoreOp>]| {
        range
            .iter()
            .any(|c| c.op == StoreOp::ClaimsOf && c.given["digest"] == json!(second))
    };
    let calls = world.fakes.store.calls();
    assert!(
        read(&calls[before..at]),
        "applied before the claims were read"
    );
    assert!(!read(&calls[at..]), "the claims were read after the apply");
}

// Requirement: Apply hands the target the verified version

#[test]
fn the_channels_head_is_applied_and_the_answer_names_it_with_the_targets_report() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let answer = applied(&world);
    let report = reports_on(&world, &second);
    assert_eq!(report.len(), 1, "{report:?}");
    assert_eq!(
        answer,
        Ok(Applied {
            environment: cache(),
            component: ComponentName::new("lib"),
            channel: ChannelName::new("stable"),
            version: Version::new("0.2.0"),
            index: second.clone(),
            applied: true,
            current: Ok(first),
            running: Ok(Running {
                digest: second.clone(),
                converged_at: CONVERGED.into(),
            }),
            report: Ok(report[0].digest()),
        })
    );
    assert_eq!(
        ops(&target),
        [
            TargetOp::Desired,
            TargetOp::Current,
            TargetOp::Apply,
            TargetOp::Report
        ]
    );
    let apply = &target.calls()[2];
    assert_eq!(
        apply.given,
        json!({
            "environment": handed(),
            "version": Verified::new(second, Version::new("0.2.0"), "lib-v0.2.0"),
        }),
        "the target was handed another environment or version"
    );
}

#[test]
fn the_verified_version_names_the_components_tag() {
    // `web`, which declares the prefix `web-v`, tagged 1.1.0 at the head
    // and grown by a feature since, so its next version is 1.2.0.
    let mut world = World::new();
    world.repo.tag("web-v1.1.0", &world.head);
    world.repo.push(&["refs/tags/web-v1.1.0"]);
    let revision = world.repo.touch("feat: web grows", &["site"]);
    world.fakes.landing.land(&world.main, &revision);
    world.fakes.build.made(
        &revision,
        &OutputName::new("site"),
        Report {
            build: build_of("site", &revision),
            outcome: Outcome::Pass,
            files: vec!["dist/site.tar".into()],
        },
    );
    let published = world
        .publish_one(&timber_core::Ask {
            revision: revision.clone(),
            ..world.ask_for("web")
        })
        .unwrap();
    let index = index_of(&published, "1.2.0");
    attach(&world, &index, GATE, ClaimKind::Acceptance, json!({}));
    world.fakes.signer.hold(&SignerId::new(GATE));
    world
        .fakes
        .signer
        .member(&SignerId::new(CHUCK), &MemberId::new("mbr_7Q2"), &acme());
    let web = of("web", "stable");
    world.fakes.policy.require(
        Audience::Channel(web.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
    promoted_by_chuck(
        &world,
        "web",
        web.name.clone(),
        To::Version(Version::new("1.2.0")),
        AT,
    );
    world
        .fakes
        .policy
        .declares_at(&revision, cache_on(web, Some("fake")));
    let target = world.fakes.target(&fake());

    let answer = applied_over(
        &world,
        &world.fakes.seams(),
        &ApplyAsk {
            component: Some(ComponentName::new("web")),
            ..ask()
        },
    );
    assert!(answer.is_ok(), "{answer:?}");
    let apply = target
        .calls()
        .into_iter()
        .find(|c| c.op == TargetOp::Apply)
        .expect("the target was asked to apply");
    assert_eq!(
        apply.given["version"],
        json!(Verified::new(index, Version::new("1.2.0"), "web-v1.2.0")),
        "the target was handed another version or tag"
    );
    assert_eq!(apply.given["version"]["tag"], json!("web-v1.2.0"));
}

// Requirement: Apply does not apply what the environment already runs

#[test]
fn an_environment_that_runs_the_head_already_is_not_applied_and_the_answer_says_so() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    target.runs(
        &cache(),
        Running {
            digest: second.clone(),
            converged_at: "2026-02-01T00:00:00Z".into(),
        },
    );
    let answer = applied(&world).unwrap();
    assert!(!answer.applied, "{answer:?}");
    assert_eq!(answer.current, Ok(second.clone()));
    assert_eq!(answer.version, Version::new("0.2.0"));
    assert!(!ops(&target).contains(&TargetOp::Apply), "applied");
}

// Requirement: Apply's answer

#[test]
fn a_target_that_cannot_apply_is_the_answer_in_its_own_words() {
    let Applying { world, target, .. } = applying();
    target.fault(
        TargetOp::Apply,
        Fault::Unreadable(WORDS.into()),
        Times::Once,
    );
    let answer = applied(&world);
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("answered {answer:?}, not unreadable")
    };
    assert_eq!(u.source.seam, Seam::Target);
    assert_eq!(u.said.unwrap().as_bytes(), WORDS.as_bytes());
    assert_eq!(ops(&target).last(), Some(&TargetOp::Apply));
}

#[test]
fn a_target_that_keeps_no_marker_is_applied_and_answers_current_and_report_unread() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    target.holds_no_marker();
    let answer = applied(&world).unwrap();
    assert!(answer.applied, "{answer:?}");
    assert_eq!(answer.index, second);
    assert_eq!(answer.current, Err(unmarked()));
    assert_eq!(answer.running, Err(unmarked()));
    assert_eq!(answer.report, Err(unmarked()));
    let json = serde_json::to_value(&answer).unwrap();
    assert_eq!(json["current"]["answer"], "unreadable", "{json}");
    assert_eq!(json["running"]["unreadable"]["said"], NO_MARKER, "{json}");
    assert_eq!(json["report"]["unreadable"]["said"], NO_MARKER, "{json}");
    assert!(signed(&world).is_empty(), "a report was signed");
    assert!(
        reports_on(&world, &second).is_empty(),
        "a report was attached"
    );
}

#[test]
fn the_answer_serializes_in_the_one_form_every_surface_renders() {
    let Applying {
        world,
        first,
        second,
        ..
    } = applying();
    let answer = applied(&world);
    let report = reports_on(&world, &second)[0].digest();
    assert_eq!(
        answer_json(&answer),
        json!({
            "answer": "ok",
            "value": {
                "environment": "cache",
                "component": "lib",
                "channel": "stable",
                "version": "0.2.0",
                "index": second,
                "applied": true,
                "current": { "answer": "ok", "value": first },
                "running": {
                    "answer": "ok",
                    "value": { "digest": second, "converged_at": CONVERGED },
                },
                "report": { "answer": "ok", "value": report },
            },
        })
    );
}

// Requirement: Apply moves no name and makes no store

#[test]
fn an_apply_moves_no_name_appends_nothing_and_writes_only_its_report_beside_the_index() {
    let Applying { world, second, .. } = applying();
    let held = world.fakes.store.contents();
    let chain = world.fakes.ledger.chain(&stable()).unwrap();
    let (store, ledger, signer) = (
        world.fakes.store.calls().len(),
        world.fakes.ledger.calls().len(),
        world.fakes.signer.calls().len(),
    );
    assert!(applied(&world).unwrap().applied);
    let writes: Vec<(StoreOp, Value)> = world.fakes.store.calls()[store..]
        .iter()
        .filter(|c| {
            matches!(
                c.op,
                StoreOp::PutBytes | StoreOp::PutArtifact | StoreOp::Attach | StoreOp::Name
            )
        })
        .map(|c| (c.op, c.given["subject"].clone()))
        .collect();
    assert_eq!(writes, [(StoreOp::Attach, json!(second))]);
    let now = world.fakes.store.contents();
    assert_eq!(
        (now.held, now.names),
        (held.held, held.names),
        "bytes or a name were written"
    );
    assert!(
        !world.fakes.ledger.calls()[ledger..]
            .iter()
            .any(|c| c.op == LedgerOp::Append),
        "the ledger was appended"
    );
    let signs = world.fakes.signer.calls()[signer..]
        .iter()
        .filter(|c| c.op == SignerOp::Sign)
        .count();
    assert_eq!(signs, 1, "signed other than the one report");
    assert_eq!(world.fakes.ledger.chain(&stable()).unwrap(), chain);
}

// Requirement: A converged apply signs one report

#[test]
fn a_converged_apply_signs_one_report_beside_the_index_and_answers_its_digest() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    let answer = applied(&world).unwrap();
    let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
    assert_eq!(answer.report, Ok(report.digest()));
    assert_eq!(
        report.sole().map(|s| s.signer.as_str()),
        Some(GATE),
        "signed by another identity"
    );
    assert_eq!(ops(&target).last(), Some(&TargetOp::Report));
    assert_eq!(signed(&world).len(), 1);
}

// Requirement: A report claim says what runs where, and when

#[test]
fn the_report_names_the_environment_its_channel_the_version_what_runs_and_when() {
    let Applying { world, second, .. } = applying();
    applied(&world).unwrap();
    let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
    let claim = Claim::from_envelope(&report).unwrap();
    assert_eq!(claim.subject, second);
    assert_eq!(claim.revision, world.head, "names another revision");
    assert_eq!(claim.build, None);
    assert_eq!(
        Reported::of(&claim),
        Some(Reported {
            environment: cache(),
            component: ComponentName::new("lib"),
            channel: ChannelName::new("stable"),
            version: Version::new("0.2.0"),
            index: second.clone(),
            runs: second.clone(),
            converged_at: CONVERGED.into(),
            at: APPLIED_AT,
        })
    );
    let statement: Value = serde_json::from_slice(&report.payload).unwrap();
    assert_eq!(
        statement["predicateType"],
        "https://agentplot.github.io/timber/claim/report/v1"
    );
}

#[test]
fn a_report_that_names_another_digest_signs_nothing_and_is_unread_naming_both() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let mut seams = world.fakes.seams();
    seams.targets.insert(
        fake(),
        Box::new(ReportsOther {
            inner: target.clone(),
            reports: first.clone(),
        }),
    );
    let answer = applied_over(&world, &seams, &ask()).unwrap();
    assert!(answer.applied, "{answer:?}");
    let Err(SeamError::Unreadable(u)) = &answer.report else {
        panic!("the report answered {:?}, not unreadable", answer.report)
    };
    assert_eq!(u.source.seam, Seam::Target);
    assert!(u.what.contains(first.as_str()), "{}", u.what);
    assert!(u.what.contains(second.as_str()), "{}", u.what);
    assert!(signed(&world).is_empty(), "a report was signed");
    assert!(
        reports_on(&world, &second).is_empty(),
        "a report was attached"
    );
}

#[test]
fn an_unread_report_signs_nothing_and_carries_the_targets_answer_in_its_place() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    target.fault(
        TargetOp::Report,
        Fault::Unreadable(WORDS.into()),
        Times::Once,
    );
    let answer = applied(&world).unwrap();
    assert!(answer.applied, "{answer:?}");
    let Err(SeamError::Unreadable(u)) = &answer.report else {
        panic!("the report answered {:?}, not unreadable", answer.report)
    };
    assert_eq!(u.source.seam, Seam::Target);
    assert_eq!(u.said.as_deref().map(str::as_bytes), Some(WORDS.as_bytes()));
    assert_eq!(answer.running.as_ref().err(), answer.report.as_ref().err());
    assert!(signed(&world).is_empty(), "a report was signed");
    assert!(
        reports_on(&world, &second).is_empty(),
        "a report was attached"
    );
}

// Requirement: An environment already running the head is reported once

#[test]
fn an_environment_already_reported_running_the_head_is_not_reported_again() {
    let Applying { world, second, .. } = applying();
    let first = applied(&world).unwrap();
    assert!(first.applied);
    let signs = signed(&world).len();
    let again = applied(&world).unwrap();
    assert!(!again.applied, "{again:?}");
    assert_eq!(again.report, first.report, "answered another report");
    assert_eq!(signed(&world).len(), signs, "a report was signed again");
    assert_eq!(reports_on(&world, &second).len(), 1);
}

#[test]
fn an_environment_running_the_head_whose_newest_report_names_another_index_is_reported() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let old = Reported {
        environment: cache(),
        component: ComponentName::new("lib"),
        channel: ChannelName::new("stable"),
        version: Version::new("0.1.0"),
        index: first.clone(),
        runs: first.clone(),
        converged_at: "2026-01-01T00:00:00Z".into(),
        at: AT - 1,
    };
    // Signed as the host signed it at an earlier apply.
    let earlier = timber_fakes::FakeSigner::new();
    earlier.hold(&SignerId::new(GATE));
    let envelope = earlier
        .sign(&old.claim(world.start.clone()), &SignerId::new(GATE))
        .unwrap();
    world.fakes.store.attach(&first, &envelope).unwrap();
    // The chain has held 0.1.0 too, so the old report is the newest.
    promote_to(&world, To::Version(Version::new("0.1.0")), AT + 1);
    promote_to(&world, To::Version(Version::new("0.2.0")), AT + 2);
    target.runs(
        &cache(),
        Running {
            digest: second.clone(),
            converged_at: CONVERGED.into(),
        },
    );
    let answer = applied(&world).unwrap();
    assert!(!answer.applied, "{answer:?}");
    let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
    assert_eq!(answer.report, Ok(report.digest()));
    assert_eq!(signed(&world).len(), 1);
}

#[test]
fn a_report_the_store_refused_to_hold_is_attached_again_by_the_next_apply_and_signed_once() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    world
        .fakes
        .store
        .fault(StoreOp::Attach, Fault::Refused(WORDS.into()), Times::Once);
    let lost = applied(&world).unwrap();
    assert!(lost.applied && lost.report.is_err(), "{lost:?}");
    assert!(reports_on(&world, &second).is_empty());

    let again = applied(&world).unwrap();
    assert!(!again.applied, "{again:?}");
    let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
    assert_eq!(again.report, Ok(report.digest()));
    assert_eq!(
        ops(&target)
            .iter()
            .filter(|op| **op == TargetOp::Report)
            .count(),
        2,
        "the target's report was not asked again"
    );
    assert_eq!(applied(&world).unwrap().report, Ok(report.digest()));
    assert_eq!(reports_on(&world, &second).len(), 1, "reported twice");
    assert_eq!(signed(&world).len(), 1, "a report was signed twice");
    let kept = world.fakes.ledger.reports_recorded();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        kept[0].envelope, report,
        "the attach is not the keeper's report"
    );
}

/// A keeper that notes, as it records a report, how many attaches the
/// store had been asked by then.
struct RecordWatch {
    inner: timber_fakes::FakeLedger,
    store: FakeStore,
    attaches: Rc<Cell<Option<usize>>>,
}

impl Ledger for RecordWatch {
    fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
        self.inner.append(c, p, d)
    }
    fn chain(&self, c: &ChannelId) -> SeamResult<timber_seams::Chain> {
        self.inner.chain(c)
    }
    fn record(&self, r: &timber_seams::Record) -> SeamResult<()> {
        if matches!(r, timber_seams::Record::Report(_)) {
            let attaches = self
                .store
                .calls()
                .iter()
                .filter(|c| c.op == StoreOp::Attach)
                .count();
            self.attaches.set(Some(attaches));
        }
        self.inner.record(r)
    }
    fn published(&self, c: Option<&ComponentName>) -> SeamResult<Vec<timber_seams::Publish>> {
        self.inner.published(c)
    }
    fn reports(
        &self,
        e: &EnvironmentName,
        c: &ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        self.inner.reports(e, c)
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        self.inner.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        self.inner.policies()
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.inner.sync()
    }

    fn read(&self) -> SeamResult<timber_seams::Read> {
        self.inner.read()
    }
}

#[test]
fn the_report_is_recorded_through_the_keeper_before_it_is_attached() {
    let Applying { world, second, .. } = applying();
    let before = world
        .fakes
        .store
        .calls()
        .iter()
        .filter(|c| c.op == StoreOp::Attach)
        .count();
    let attaches = Rc::new(Cell::new(None));
    let mut seams = world.fakes.seams();
    seams.ledger = Box::new(RecordWatch {
        inner: world.fakes.ledger.clone(),
        store: world.fakes.store.clone(),
        attaches: attaches.clone(),
    });
    let answer = applied_over(&world, &seams, &ask()).unwrap();
    assert_eq!(
        attaches.get(),
        Some(before),
        "the report was attached before the keeper recorded it"
    );
    let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
    assert_eq!(answer.report, Ok(report.digest()));
    let kept = world.fakes.ledger.reports_recorded();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].envelope, report);
    assert_eq!(kept[0].environment, cache());
    assert_eq!(kept[0].index, second);
}

#[test]
fn a_keeper_that_cannot_record_the_report_leaves_it_unattached_with_its_words() {
    let Applying { world, second, .. } = applying();
    world.fakes.ledger.fault(
        LedgerOp::Record,
        Fault::Unreadable("disk full".into()),
        Times::UntilHealed,
    );
    let answer = applied(&world).unwrap();
    assert!(answer.applied, "{answer:?}");
    let Err(SeamError::Unreadable(u)) = &answer.report else {
        panic!("the report answered {:?}, not unreadable", answer.report)
    };
    assert_eq!(u.source.seam, Seam::Ledger);
    assert_eq!(u.said.as_deref(), Some("disk full"));
    assert!(
        reports_on(&world, &second).is_empty(),
        "a report the keeper does not hold was attached"
    );
}

#[test]
fn a_refused_apply_is_recorded_naming_the_environment_the_version_and_the_index() {
    let Applying { world, second, .. } = applying();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy("box"));
    let answer = applied(&world);
    let words = answer.as_ref().unwrap_err().to_string();
    refused(answer);
    let refusals = world.fakes.ledger.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    let refusal = &refusals[0];
    assert_eq!(refusal.act, timber_seams::Act::Apply);
    assert_eq!(refusal.environment, Some(cache()));
    assert_eq!(refusal.component, Some(ComponentName::new("lib")));
    assert_eq!(refusal.channel, Some(ChannelName::new("stable")));
    assert_eq!(refusal.version, Some(Version::new("0.2.0")));
    assert_eq!(
        refusal.index,
        Some(second),
        "the refusal does not name the index the apply was to apply"
    );
    assert_eq!(refusal.branch, Some(Branch::new("main")));
    assert_eq!(refusal.words, words);
    assert_eq!(refusal.at, APPLIED_AT);
}

#[test]
fn an_unreadable_apply_records_no_refusal() {
    let Applying { world, .. } = applying();
    world.fakes.ledger.unreachable("connection reset");
    assert!(matches!(applied(&world), Err(SeamError::Unreadable(_))));
    assert!(world.fakes.ledger.refusals_recorded().is_empty());
}

// Requirement: A report is attached beside its index

#[test]
fn a_refused_attach_is_the_reports_answer_in_the_stores_words_with_the_convergence_made() {
    let Applying { world, second, .. } = applying();
    world
        .fakes
        .store
        .fault(StoreOp::Attach, Fault::Refused(WORDS.into()), Times::Once);
    let answer = applied(&world).unwrap();
    assert!(answer.applied, "{answer:?}");
    assert_eq!(
        answer.running,
        Ok(Running {
            digest: second.clone(),
            converged_at: CONVERGED.into(),
        })
    );
    let Err(SeamError::Refused(r)) = &answer.report else {
        panic!("the report answered {:?}, not refused", answer.report)
    };
    assert_eq!(r.source.seam, Seam::Store);
    assert_eq!(r.said.as_deref().map(str::as_bytes), Some(WORDS.as_bytes()));
}

/// `stable` moved by `chuck` to `to` at `at`.
fn promote_to(world: &World, to: To, at: u64) {
    promoted_by_chuck(world, "lib", stable().name, to, at);
}

// Requirement: Apply checks the head's signer for its kind, and that it
// moves from where its predecessor moved to

/// A move of `stable` appended at the head of its chain, signed by
/// `signer`, naming `asker` and `cause`, from `from` to `to`, each a
/// version and its index.
fn head_moved(
    world: &World,
    signer: &str,
    kind: (Option<timber_seams::Asker>, Option<timber_seams::Cause>),
    from: Option<(&str, &Digest)>,
    to: (&str, &Digest),
) {
    head_moved_in(world, signer, None, kind, from, to);
}

/// [`head_moved`], signed in a CI job's run on `run` where given, and in
/// no run otherwise.
fn head_moved_in(
    world: &World,
    signer: &str,
    run: Option<&Branch>,
    kind: (Option<timber_seams::Asker>, Option<timber_seams::Cause>),
    from: Option<(&str, &Digest)>,
    to: (&str, &Digest),
) {
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    if let Some(branch) = run {
        theirs.in_run(&SignerId::new(signer), Some(branch));
    }
    head_moved_by(world, &theirs, signer, kind, from, to);
}

/// [`head_moved`], signed by `theirs` as `signer` and appended at the
/// head as it is, as a host holding the ledger's credential appends it,
/// with no check of it.
fn head_moved_by(
    world: &World,
    theirs: &timber_fakes::FakeSigner,
    signer: &str,
    (asker, cause): (Option<timber_seams::Asker>, Option<timber_seams::Cause>),
    from: Option<(&str, &Digest)>,
    to: (&str, &Digest),
) {
    let chain = world.fakes.ledger.chain(&stable()).unwrap().claims;
    let predecessor = chain.last().map(Envelope::digest);
    let moved = |(version, index): (&str, &Digest)| timber_seams::Moved {
        version: Version::new(version),
        index: index.clone(),
    };
    let promotion = timber_seams::Promotion {
        channel: stable().name,
        component: ComponentName::new("lib"),
        to: moved(to),
        from: from.map(moved),
        predecessor: predecessor.clone(),
        asked_by: Some(SignerId::new(signer)),
        asker,
        cause,
        policy: timber_seams::Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: AT + 60,
    };
    let revision = if to.0 == "0.1.0" {
        world.start.clone()
    } else {
        world.head.clone()
    };
    let envelope = theirs
        .sign(&promotion.claim(revision), &SignerId::new(signer))
        .unwrap();
    timber_seams::Ledger::append(
        &world.fakes.ledger,
        &stable(),
        &envelope,
        predecessor.as_ref(),
    )
    .unwrap();
}

fn person() -> (Option<timber_seams::Asker>, Option<timber_seams::Cause>) {
    (Some(timber_seams::Asker::Person), None)
}

/// That the last refusal the keeper recorded is of the act `apply`.
fn recorded_as_apply(world: &World) {
    let refusals = timber_seams::Ledger::refusals(&world.fakes.ledger).unwrap();
    assert_eq!(
        refusals.last().map(|r| r.act),
        Some(timber_seams::Act::Apply),
        "{refusals:?}"
    );
}

#[test]
fn a_head_signed_by_a_signer_its_kind_does_not_name_is_refused_and_the_target_asked_nothing() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    head_moved(
        &world,
        "laptop",
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    assert_eq!(
        refused(applied(&world)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new("laptop"),
            approvers: vec![SignerId::new(CHUCK)],
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

#[test]
fn a_persons_move_by_a_promoter_who_is_no_approver_is_refused() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let Required::Channel {
        claims,
        bound_to,
        promoted_by,
        ..
    } = stable_policy(REBUILD)
    else {
        unreachable!("stable's policy is a channel's")
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            bound_to,
            promoted_by,
            approvers: Approvers::Named(vec![named("ops", &[ClaimKind::Promotion])]),
        },
    );
    head_moved(
        &world,
        GATE,
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    assert_eq!(
        refused(applied(&world)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(GATE),
            approvers: vec![SignerId::new("ops")],
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
}

#[test]
fn a_policys_move_whose_cause_does_not_fit_how_the_channel_moves_is_refused() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let cause = timber_seams::Cause::Publish {
        revision: world.start.clone(),
        index: first.clone(),
    };
    head_moved(
        &world,
        GATE,
        (Some(timber_seams::Asker::Ci), Some(cause.clone())),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    assert_eq!(
        refused(applied(&world)),
        Why::CauseUnfit {
            channel: stable(),
            cause: Some(cause),
            moves: timber_seams::Moves::Promotion,
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
}

#[test]
fn a_head_that_moves_from_elsewhere_is_refused_naming_both_and_the_target_asked_nothing() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    head_moved(
        &world,
        CHUCK,
        person(),
        Some(("0.1.0", &first)),
        ("0.1.0", &first),
    );
    assert_eq!(
        refused(applied(&world)),
        Why::MovesFrom {
            channel: stable(),
            should: Some(second.clone()),
            names: Some(first.clone()),
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

/// That `answer` refuses the head of `stable`'s chain, signed by
/// `signer`, as naming no asker's kind, in words naming its claim, the
/// signer and that it names no kind, and that the keeper recorded it as
/// the act `apply`.
fn refused_naming_no_kind(world: &World, answer: SeamResult<Applied>, signer: &str) {
    let head = world
        .fakes
        .ledger
        .chain(&stable())
        .unwrap()
        .claims
        .last()
        .map(Envelope::digest)
        .expect("stable has a head");
    let Err(SeamError::Refused(not)) = answer else {
        panic!("answered {answer:?}, not a refusal")
    };
    assert_eq!(
        not.why,
        Why::NoAskersKind {
            channel: stable(),
            claim: head.clone(),
            signer: Some(SignerId::new(signer)),
        }
    );
    let words = not.why.to_string();
    assert!(
        words.contains(&head.to_string())
            && words.contains(signer)
            && words.contains("names no asker's kind"),
        "{words}"
    );
    recorded_as_apply(world);
}

#[test]
fn a_move_made_before_the_kinds_is_refused_naming_its_claim_and_the_target_asked_nothing() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    head_moved(
        &world,
        GATE,
        (None, None),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    refused_naming_no_kind(&world, applied(&world), GATE);
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
}

#[test]
fn a_promoters_move_that_names_no_kind_of_a_channel_that_waits_on_a_person_is_refused() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let Required::Channel { claims, .. } = stable_policy(REBUILD) else {
        unreachable!("stable's policy is a channel's")
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            bound_to: None,
            promoted_by: vec![named("main", &[ClaimKind::Promotion])],
            approvers: Approvers::Named(vec![named("desk", &[ClaimKind::Promotion])]),
        },
    );
    head_moved_in(
        &world,
        "main",
        Some(&world.main),
        (None, None),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    refused_naming_no_kind(&world, applied(&world), "main");
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
}

// Requirement: Apply checks a policy's move's run and the version's build
// record; Apply refuses a person's move made in a CI job's run

/// `stable` following each publish, promoted by the gate and the host,
/// main's CI job, which built both versions in a run on `main`; asked
/// for by the gate.
fn stable_follows_publishes(world: &World) {
    let Required::Channel { claims, .. } = stable_policy(REBUILD) else {
        unreachable!("stable's policy is a channel's")
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            bound_to: None,
            promoted_by: vec![
                gate(),
                named(
                    crate::world::HOST,
                    &[ClaimKind::Provenance, ClaimKind::Promotion],
                ),
            ],
            approvers: Approvers::NoneNamed(vec![gate()]),
        },
    );
    world.fakes.policy.follows(&stable(), false);
}

/// The policy's move naming the publish of `index` at `revision`.
fn policys(
    revision: &timber_seams::Revision,
    index: &Digest,
) -> (Option<timber_seams::Asker>, Option<timber_seams::Cause>) {
    (
        Some(timber_seams::Asker::Ci),
        Some(timber_seams::Cause::Publish {
            revision: revision.clone(),
            index: index.clone(),
        }),
    )
}

#[test]
fn a_head_mains_workflow_signed_for_a_version_it_built_is_handed_the_target() {
    let Applying {
        world,
        first,
        second,
        ..
    } = applying();
    stable_follows_publishes(&world);
    head_moved_in(
        &world,
        crate::world::HOST,
        Some(&world.main),
        policys(&world.start, &first),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, first);
}

#[test]
fn a_policys_head_signed_with_a_promoters_key_is_refused_and_the_target_asked_nothing() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    stable_follows_publishes(&world);
    head_moved_in(
        &world,
        crate::world::HOST,
        None,
        policys(&world.start, &first),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    let why = refused(applied(&world));
    assert_eq!(
        why,
        Why::MoveRun {
            signer: SignerId::new(crate::world::HOST),
            branch: Branch::new("main"),
            ran: None,
        }
    );
    assert!(why.to_string().contains("made in no run"), "{why}");
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

// Requirement: S9, a stolen build credential moves no channel

/// A promoter's key away from main's workflow: a host holding a key that
/// no listing of main's CI job names signs a `ci` move of `stable` naming
/// itself that promoter, in no run, and it is appended at the head as a
/// stolen credential appends it. The move counts through no listing, so
/// the apply is refused naming the move's signer and `stable`'s
/// promoters, before its run is asked, and the target is asked nothing.
#[test]
fn a_promoters_key_away_from_mains_workflow_at_the_head_is_refused_naming_the_promoters() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    stable_follows_publishes(&world);
    let thief = timber_fakes::FakeSigner::new();
    thief.hold(&SignerId::new(crate::world::HOST));
    thief.stray(&SignerId::new(crate::world::HOST));
    head_moved_by(
        &world,
        &thief,
        crate::world::HOST,
        policys(&world.start, &first),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    assert_eq!(
        refused(applied(&world)),
        Why::NotPromoter {
            channel: stable(),
            signer: SignerId::new(crate::world::HOST),
            promoters: vec![SignerId::new(GATE), SignerId::new(crate::world::HOST)],
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

#[test]
fn a_policys_head_whose_versions_notes_were_built_elsewhere_is_refused_naming_them() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    stable_follows_publishes(&world);
    // The gate alone promotes, and builds each output of 0.1.0 in a run
    // on `main`; the notes carry the host's provenance alone.
    let Required::Channel { claims, .. } = stable_policy(REBUILD) else {
        unreachable!("stable's policy is a channel's")
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            bound_to: None,
            promoted_by: vec![gate()],
            approvers: Approvers::NoneNamed(vec![gate()]),
        },
    );
    let Ok(timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta))) =
        world.fakes.store.read(&first)
    else {
        panic!("0.1.0's index is not held")
    };
    let (notes, outputs) = meta.artifacts().split_last().expect("artifacts");
    let gate_signer = timber_fakes::FakeSigner::new();
    gate_signer.hold(&SignerId::new(GATE));
    gate_signer.in_run(&SignerId::new(GATE), Some(&world.main));
    for artifact in outputs {
        let provenance = world
            .fakes
            .store
            .claims_of(&artifact.digest)
            .unwrap()
            .iter()
            .filter_map(Claim::from_envelope)
            .find(|c| c.kind == ClaimKind::Provenance)
            .expect("a provenance");
        let envelope = gate_signer.sign(&provenance, &SignerId::new(GATE)).unwrap();
        world
            .fakes
            .store
            .attach(&artifact.digest, &envelope)
            .unwrap();
    }
    let notes_provenance = world
        .fakes
        .store
        .claims_of(&notes.digest)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .find(|c| c.kind == ClaimKind::Provenance)
        .expect("the notes' provenance");
    assert_eq!(
        notes_provenance.build, None,
        "the last artifact is no notes"
    );
    head_moved_in(
        &world,
        GATE,
        Some(&world.main),
        policys(&world.start, &first),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    let why = refused(applied(&world));
    assert_eq!(
        why,
        Why::BuildRecord {
            artifact: notes.digest.clone(),
            branch: Branch::new("main"),
            revision: world.start.clone(),
            why: timber_seams::Unbuilt::NoProvenance,
        }
    );
    assert!(why.to_string().contains("no build record"), "{why}");
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

#[test]
fn a_persons_head_main_signed_in_a_ci_jobs_run_is_refused_through_the_approvers() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    head_moved_in(
        &world,
        GATE,
        Some(&world.main),
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    assert_eq!(
        refused(applied(&world)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(GATE),
            approvers: vec![SignerId::new(CHUCK)],
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

#[test]
fn a_members_person_head_told_as_made_in_a_run_is_refused_naming_the_run() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    world
        .fakes
        .signer
        .in_run(&SignerId::new(CHUCK), Some(&world.main));
    head_moved_in(
        &world,
        CHUCK,
        Some(&world.main),
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    assert_eq!(
        refused(applied(&world)),
        Why::PersonInRun {
            signer: SignerId::new(CHUCK),
            ran: timber_seams::Ran {
                branch: Some(Branch::new("main")),
                revision: world.start.clone(),
            },
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

// Requirement: Apply verifies a person's head under the root at the
// landed head

#[test]
fn a_members_person_head_is_handed_the_target() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    head_moved(
        &world,
        CHUCK,
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    target.runs(
        &cache(),
        Running {
            digest: second.clone(),
            converged_at: "2026-01-01T00:00:00Z".into(),
        },
    );
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, first);
    assert!(
        ops(&target).contains(&TargetOp::Apply),
        "the target was not handed the version: {:?}",
        ops(&target)
    );
}

#[test]
fn a_person_head_whose_members_root_no_longer_names_its_authority_is_refused() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    head_moved(
        &world,
        CHUCK,
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    // The landed head's `acme` names none of the authorities that issued
    // chuck's certificate: the fake signer tells chuck only through the
    // root it was certified under.
    let Required::Channel {
        claims,
        bound_to,
        promoted_by,
        ..
    } = stable_policy(REBUILD)
    else {
        unreachable!("stable's policy is a channel's")
    };
    let rotated = NamedSigner {
        root: Some(Root {
            name: "acme".into(),
            bytes: b"acme's trusted root, naming only a newer authority".to_vec(),
        }),
        ..chuck()
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            bound_to,
            promoted_by,
            approvers: Approvers::NoneNamed(vec![rotated]),
        },
    );
    assert_eq!(
        refused(applied(&world)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(CHUCK),
            approvers: vec![SignerId::new(CHUCK)],
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

#[test]
fn a_person_head_a_host_key_signed_is_refused_as_no_members() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let Required::Channel {
        claims,
        bound_to,
        promoted_by,
        ..
    } = stable_policy(REBUILD)
    else {
        unreachable!("stable's policy is a channel's")
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            bound_to,
            promoted_by,
            approvers: Approvers::Named(vec![named("desk", &[ClaimKind::Promotion])]),
        },
    );
    head_moved(
        &world,
        "desk",
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    let answer = applied(&world);
    let words = answer.as_ref().unwrap_err().to_string();
    assert_eq!(
        refused(answer),
        Why::NotAMember {
            channel: stable(),
            signer: SignerId::new("desk"),
        }
    );
    assert!(
        words.contains("a person's move is signed by a member"),
        "{words}"
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

// Requirement: Apply checks that a bound channel held the head's version

fn beta() -> ChannelId {
    of("lib", "beta")
}

/// `stable`'s policy as [`stable_policy`] writes it, bound to `beta`.
fn stable_bound_to_beta() -> Required {
    let Required::Channel {
        claims,
        promoted_by,
        approvers,
        ..
    } = stable_policy(REBUILD)
    else {
        unreachable!("stable's policy is a channel's")
    };
    Required::Channel {
        claims,
        bound_to: Some(beta().name),
        promoted_by,
        approvers,
    }
}

/// `beta`'s chain moved to each of `to` in turn, each a version and its
/// index, signed by the gate as a person's move and appended after the
/// one before it, as `beta`'s own moves append it.
fn beta_moved_to(world: &World, to: &[(&str, &Digest)]) {
    beta_moved_naming(world, Some(timber_seams::Asker::Person), to);
}

/// `beta`'s chain moved as [`beta_moved_to`] moves it, each promotion
/// naming `asker`, or no asker's kind where it is `None`, as a move made
/// before the kinds were named.
fn beta_moved_naming(world: &World, asker: Option<timber_seams::Asker>, to: &[(&str, &Digest)]) {
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(GATE));
    let moved = |(version, index): (&str, &Digest)| timber_seams::Moved {
        version: Version::new(version),
        index: index.clone(),
    };
    let mut predecessor: Option<Digest> = None;
    let mut from = None;
    for (i, step) in to.iter().enumerate() {
        let promotion = timber_seams::Promotion {
            channel: beta().name,
            component: ComponentName::new("lib"),
            to: moved(*step),
            from: from.map(moved),
            predecessor: predecessor.clone(),
            asked_by: Some(SignerId::new(GATE)),
            asker,
            cause: None,
            policy: timber_seams::Satisfied {
                revision: world.head.clone(),
                claims: vec![],
            },
            at: AT + i as u64,
        };
        let revision = if step.0 == "0.1.0" {
            world.start.clone()
        } else {
            world.head.clone()
        };
        let envelope = theirs
            .sign(&promotion.claim(revision), &SignerId::new(GATE))
            .unwrap();
        predecessor = Some(
            Ledger::append(
                &world.fakes.ledger,
                &beta(),
                &envelope,
                predecessor.as_ref(),
            )
            .unwrap(),
        );
        from = Some(*step);
    }
}

/// The channels the ledger was asked the chain of since `before` calls,
/// in order.
fn chains_read_since(world: &World, before: usize) -> Vec<Value> {
    world.fakes.ledger.calls()[before..]
        .iter()
        .filter(|c| c.op == LedgerOp::Chain)
        .map(|c| c.given["channel"].clone())
        .collect()
}

fn as_given(channel: &ChannelId) -> Value {
    serde_json::to_value(channel).unwrap()
}

#[test]
fn a_head_its_bound_channel_never_held_is_refused_naming_both_and_recorded() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_bound_to_beta());
    beta_moved_to(&world, &[("0.2.0", &second)]);
    head_moved(
        &world,
        CHUCK,
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    let answer = applied(&world);
    let words = answer.as_ref().unwrap_err().to_string();
    let why = refused(answer);
    assert_eq!(
        why,
        Why::NeverHeld {
            channel: stable(),
            bound_to: beta(),
        }
    );
    assert!(words.contains("lib/stable is bound to lib/beta"), "{words}");
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    let refusals = world.fakes.ledger.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    let refusal = &refusals[0];
    assert_eq!(refusal.act, timber_seams::Act::Apply);
    assert_eq!(refusal.environment, Some(cache()));
    assert_eq!(refusal.channel, Some(ChannelName::new("stable")));
    assert_eq!(refusal.version, Some(Version::new("0.1.0")));
    assert_eq!(refusal.index, Some(first));
    assert_eq!(refusal.words, words);
}

#[test]
fn a_head_its_bound_channel_held_and_has_since_left_is_handed_the_target() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_bound_to_beta());
    beta_moved_to(&world, &[("0.1.0", &first), ("0.2.0", &second)]);
    head_moved(
        &world,
        CHUCK,
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    target.runs(
        &cache(),
        Running {
            digest: second.clone(),
            converged_at: "2026-01-01T00:00:00Z".into(),
        },
    );
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, first);
    assert!(applied.applied, "{applied:?}");
    assert!(
        ops(&target).contains(&TargetOp::Apply),
        "the target was not handed the version: {:?}",
        ops(&target)
    );
}

/// A bound channel's chain is read for the versions its promotions moved
/// to, as status reads it: a promotion there that names no asker's kind,
/// a move made before the kinds were named, still holds the version it
/// moved to, while the head of the applied channel names its own kind and
/// counts on its own.
#[test]
fn a_head_its_bound_channel_held_by_a_move_that_names_no_kind_is_handed_the_target() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_bound_to_beta());
    beta_moved_naming(&world, None, &[("0.1.0", &first)]);
    head_moved(
        &world,
        CHUCK,
        person(),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    target.runs(
        &cache(),
        Running {
            digest: second.clone(),
            converged_at: "2026-01-01T00:00:00Z".into(),
        },
    );
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, first);
    assert!(applied.applied, "{applied:?}");
    assert!(
        ops(&target).contains(&TargetOp::Apply),
        "the target was not handed the version: {:?}",
        ops(&target)
    );
}

#[test]
fn the_head_of_a_channel_an_after_makes_its_bound_channel_never_held_is_refused_naming_both() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    world.fakes.policy.after(
        &stable(),
        &[EnvironmentName::new("first")],
        &[gate()],
        stable_bound_to_beta(),
    );
    beta_moved_to(&world, &[("0.2.0", &second)]);
    head_moved_in(
        &world,
        GATE,
        Some(&world.main),
        (
            Some(timber_seams::Asker::Ci),
            Some(timber_seams::Cause::Reports(vec![])),
        ),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    assert_eq!(
        refused(applied(&world)),
        Why::NeverHeld {
            channel: stable(),
            bound_to: beta(),
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    recorded_as_apply(&world);
}

#[test]
fn a_head_that_moves_from_elsewhere_to_a_version_never_held_is_refused_for_where_it_moves_from() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_bound_to_beta());
    beta_moved_to(&world, &[("0.2.0", &second)]);
    head_moved(
        &world,
        CHUCK,
        person(),
        Some(("0.1.0", &first)),
        ("0.1.0", &first),
    );
    let before = world.fakes.ledger.calls().len();
    assert_eq!(
        refused(applied(&world)),
        Why::MovesFrom {
            channel: stable(),
            should: Some(second.clone()),
            names: Some(first.clone()),
        }
    );
    let read = chains_read_since(&world, before);
    assert!(
        !read.contains(&as_given(&beta())),
        "beta's chain was read: {read:?}"
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
}

#[test]
fn an_environment_on_a_channel_bound_to_none_reads_no_chain_but_its_own() {
    let Applying {
        world,
        first,
        second,
        ..
    } = applying();
    stable_follows_publishes(&world);
    beta_moved_to(&world, &[("0.1.0", &first)]);
    head_moved_in(
        &world,
        crate::world::HOST,
        Some(&world.main),
        policys(&world.start, &first),
        Some(("0.2.0", &second)),
        ("0.1.0", &first),
    );
    let before = world.fakes.ledger.calls().len();
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, first);
    let read = chains_read_since(&world, before);
    assert!(!read.is_empty(), "no chain was read");
    assert!(
        read.iter().all(|channel| *channel == as_given(&stable())),
        "a chain but stable's was read: {read:?}"
    );
}
