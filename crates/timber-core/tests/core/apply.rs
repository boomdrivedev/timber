//! An installation applied, and its report: the installation `cache` of
//! `lib` converged on its channel's head over the fakes, two versions of
//! `lib` published in the test, each carrying the gate's test and a
//! second signer's rebuild, `stable` promoted to the second, and the
//! report the deployer signs once it converged.

use std::cell::Cell;

use crate::world::{
    acme, build_of, chuck, required_check, seams_keyed, version_of, World, CHUCK, FORGE, MEMBER,
    TOOLS,
};
use serde_json::{json, Value};
use timber_core::release::AsOf;
use timber_core::{
    answer_json, apply, apply_asking, Answered, Applied, ApplyAsk, ApplyShown, PolicyShown,
    PromoteAsk, Published, Reported, RunsBefore, To, Yes,
};
use timber_fakes::{
    Call, DriveStoreOp, FakeTarget, Fault, LandingOp, PolicyOp, Recording, SignerOp, StoreOp,
    TargetOp, Times, ToolsOp,
};
use timber_seams::keys::{PrincipalKind, Standing};
use timber_seams::{
    channel_name, AgentRules, AppliedBy, Approvers, AskedOf, Audience, Branch, BranchPattern,
    ChannelId, ChannelName, ChannelPattern, Claim, ClaimKind, ComponentName, CredentialName,
    DeclaredInstallation, Digest, DriveStore, Envelope, Given, Head, Installation,
    InstallationAddress, InstallationId, InstallationName, IntegrationName, NamedSigner, Outcome,
    OutputName, OutputSetting, Proof, ProvenAt, Report, RepositoryName, Required, RequiredClaim,
    Revision, Root, Running, Seam, SeamError, SeamResult, Seams, Secrets, Signer, SignerId, Source,
    Step, Store, Stores, Target, TargetPlace, TargetProfile, TargetTable, ToolTold, Untold,
    Verified, Version, Why,
};

/// The identity the host signs promotions and its reports as, which the
/// policy names for tests and promotion, and lets claim a report.
const GATE: &str = "gate";

/// The second signer, whose rebuild the policy for `stable` requires.
const REBUILD: &str = "rebuild";

/// The moment the promotion is asked at.
pub(crate) const AT: u64 = 1_767_225_600;

/// The moment the apply is asked at, an hour after.
pub(crate) const APPLIED_AT: u64 = AT + 3_600;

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
        installations: None,
        machines: None,
    }
}

fn wanted(kind: ClaimKind, signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers,
        asked_of: AskedOf::Every,
    }
}

fn gate() -> NamedSigner {
    named(GATE, &[ClaimKind::Test, ClaimKind::Promotion])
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

/// `stable` requires the gate's test and a rebuild by
/// `rebuilt_by`, is promoted by the gate and the host, and moved by a
/// person through `chuck`, the one member that may claim a promotion.
pub(crate) fn stable_policy(rebuilt_by: &str) -> Required {
    Required::Channel {
        claims: vec![wanted(
            ClaimKind::Rebuild,
            vec![named(rebuilt_by, &[ClaimKind::Rebuild])],
        )],
        promotes_from: None,
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![chuck()]),
    }
}

/// `component`'s `channel` moved by `chuck` to `to` at `at`, as a person's
/// move is: asked, signed on chuck's device and recorded.
fn promoted_by_chuck(world: &World, component: &str, channel: ChannelName, to: To, at: u64) {
    let promoted = world.chuck_moves(&PromoteAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new(component)),
        channel,
        to,
        from: None,
        at,
    });
    assert!(promoted.is_ok(), "{promoted:?}");
}

/// The channel `name` of `component`, as the world declares components.
pub(crate) fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

pub(crate) fn stable() -> ChannelId {
    of("lib", "stable")
}

fn fake() -> TargetProfile {
    TargetProfile::new("fake")
}

pub(crate) fn cache() -> InstallationName {
    InstallationName::new("cache")
}

/// The target's own settings, as the installation's table writes them
/// (timber-keeps-no-credential).
fn settings() -> Value {
    json!({ "at": "a place of its own", "outputs": ["lib-pack"] })
}

/// `cache` following `channel`, its target the profile `profile` names
/// with the settings, or none.
pub(crate) fn cache_on(channel: ChannelId, profile: Option<&str>) -> DeclaredInstallation {
    DeclaredInstallation {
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
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// The world, the fake target bound under `fake`, and `lib`'s two
/// indexes.
pub(crate) struct Applying {
    pub(crate) world: World,
    pub(crate) target: FakeTarget,
    pub(crate) first: Digest,
    pub(crate) second: Digest,
}

/// `lib` published at `start` as 0.1.0 and at the head as 0.2.0, each
/// index carrying the gate's test and the second signer's rebuild;
/// `stable` promoted to 0.2.0 by the gate under its policy; `cache`
/// declared at the head following `stable` on the fake target, which
/// runs 0.1.0.
pub(crate) fn applying() -> Applying {
    applying_recorded_as(&crate::world::store().profile)
}

/// [`applying`], each publish recorded as made into the store `name`,
/// which the fakes open as their bound store, where the bytes went.
fn applying_recorded_as(name: &str) -> Applying {
    applying_in(World::new(), name)
}

/// [`applying_recorded_as`] over `world`, with nothing asked of it yet.
fn applying_in(world: World, name: &str) -> Applying {
    applying_over(world, name, |_, _| {})
}

/// [`applying`], `stable` moved to 0.2.0 at its index once `before`
/// changed the world.
fn applying_after(before: impl FnOnce(&World, &Digest)) -> Applying {
    applying_over(World::new(), &crate::world::store().profile, before)
}

/// [`applying_in`], `before` changing the world ahead of `stable`'s move.
fn applying_over(mut world: World, name: &str, before: impl FnOnce(&World, &Digest)) -> Applying {
    world.fakes.stores.bind(name, world.fakes.store.clone());
    let recorded = timber_seams::Source::new(Seam::Store, name);
    world.fakes.landing.land(&world.main, &world.start);
    world.fakes.landing.land(&world.main, &world.head);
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
        store: recorded.clone(),
        ..world.ask_for("lib")
    };
    let at_head = timber_core::Ask {
        store: recorded,
        ..world.ask_for("lib")
    };
    let first = index_of(&world.publish_one(&at_start).unwrap(), "0.1.0");
    let second = index_of(&world.publish_one(&at_head).unwrap(), "0.2.0");
    for index in [&first, &second] {
        crate::world::tested_by(&world, index, GATE);
        crate::world::rebuilt_by(&world, index, REBUILD, true);
    }
    world.fakes.signer.hold(&SignerId::new(GATE));
    world.fakes.member(
        &SignerId::new(CHUCK),
        &timber_fakes::person(MEMBER),
        &acme(),
    );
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
                    &[ClaimKind::Test, ClaimKind::Promotion, ClaimKind::Report],
                ),
            ],
        },
    );
    before(&world, &second);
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
            note: None,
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

pub(crate) fn ask() -> ApplyAsk {
    ApplyAsk {
        branch: Branch::new("main"),
        component: Some(ComponentName::new("lib")),
        installation: cache(),
        signer: SignerId::new(GATE),
        at: APPLIED_AT,
    }
}

fn applied(world: &World) -> SeamResult<Applied> {
    apply(&world.fakes.seams(), &world.history(), &ask())
}

pub(crate) fn applied_over(world: &World, seams: &Seams, ask: &ApplyAsk) -> SeamResult<Applied> {
    apply(seams, &world.history(), ask)
}

/// The envelopes of report claims attached to `index`, in the order
/// attached.
pub(crate) fn reports_on(world: &World, index: &Digest) -> Vec<Envelope> {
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

/// What the fake target was asked of what it runs, or to apply, in order:
/// every operation but the settings it is to be handed and the credentials
/// they name, by which the reading of the policy judges those settings,
/// whether what runs an installation gives them, and which settings name
/// outputs.
fn asked(target: &FakeTarget) -> Vec<Call<TargetOp>> {
    let mut calls = target.calls();
    calls.retain(|c| {
        !matches!(
            c.op,
            TargetOp::SettingsHanded
                | TargetOp::Credentials
                | TargetOp::RunGivesCredentials
                | TargetOp::Outputs
        )
    });
    calls
}

/// The operations of [`asked`], in order.
pub(crate) fn ops(target: &FakeTarget) -> Vec<TargetOp> {
    asked(target).into_iter().map(|c| c.op).collect()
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

/// A target that answers desired with what it reads itself, as a target
/// that pulls answers it, and asks the fake target everything else.
struct ReadsItself {
    inner: FakeTarget,
    reads: Digest,
}

impl Target for ReadsItself {
    fn desired(&self, _installation: &Installation, _head: Head<'_>) -> SeamResult<Digest> {
        Ok(self.reads.clone())
    }

    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest> {
        self.inner.current(installation, given)
    }

    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        self.inner.apply(installation, version, given)
    }

    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        self.inner.report(installation, given)
    }

    fn credentials(&self, _installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        Ok(vec![])
    }

    fn settings_handed(
        &self,
        written: &serde_json::Value,
        runs: Option<&AppliedBy>,
    ) -> SeamResult<serde_json::Value> {
        self.inner.settings_handed(written, runs)
    }

    fn run_gives_credentials(&self, runs: &AppliedBy) -> SeamResult<bool> {
        self.inner.run_gives_credentials(runs)
    }

    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        Target::outputs(&self.inner, installation)
    }

    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        self.inner.place(installation)
    }
}

/// A target whose report answers `reports`, whatever it applied, and
/// asks the fake target everything else. The store in `silences`, where there is
/// one, answers no claims from that report on.
struct ReportsOther {
    inner: FakeTarget,
    reports: Digest,
    silences: Option<timber_fakes::FakeStore>,
}

impl Target for ReportsOther {
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        self.inner.desired(installation, head)
    }

    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest> {
        self.inner.current(installation, given)
    }

    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        self.inner.apply(installation, version, given)
    }

    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        let mut running = self.inner.report(installation, given)?;
        running.digest = self.reports.clone();
        if let Some(store) = &self.silences {
            let silent = Fault::Unreadable(WORDS.into());
            store.fault(StoreOp::ClaimsOf, silent, Times::UntilHealed);
        }
        Ok(running)
    }

    fn credentials(&self, _installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        Ok(vec![])
    }

    fn settings_handed(
        &self,
        written: &serde_json::Value,
        runs: Option<&AppliedBy>,
    ) -> SeamResult<serde_json::Value> {
        self.inner.settings_handed(written, runs)
    }

    fn run_gives_credentials(&self, runs: &AppliedBy) -> SeamResult<bool> {
        self.inner.run_gives_credentials(runs)
    }

    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        Target::outputs(&self.inner, installation)
    }

    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        self.inner.place(installation)
    }
}

// Requirement: A recorded head reads the bound channel's policy at the
// revision it names

/// `beta`'s promoter is another computer since `stable` moved: `stable`'s
/// apply goes on, for what `beta` held by the policy that `stable`'s head
/// names.
#[test]
fn an_apply_of_a_bound_channel_goes_on_once_the_other_channels_promoter_is_renamed() {
    use crate::moves::{appended, promoter, STUDIO};
    let of_beta = |id: &str| Required::Channel {
        claims: vec![],
        promotes_from: None,
        promoted_by: vec![promoter(id)],
        approvers: Approvers::NoneNamed(vec![chuck()]),
    };
    let beta = Audience::Channel(of("lib", "beta"));
    let applying = applying_after(|world, second| {
        let policy = &world.fakes.policy;
        policy.require(beta.clone(), of_beta(STUDIO));
        let Required::Channel {
            claims,
            promoted_by,
            approvers,
            ..
        } = stable_policy(REBUILD)
        else {
            unreachable!("stable's policy is a channel's")
        };
        policy.require(
            Audience::Channel(stable()),
            Required::Channel {
                claims,
                promotes_from: Some(ChannelName::new("beta")),
                promoted_by,
                approvers,
            },
        );
        policy.auto(&of("lib", "beta"), false);
        world.fakes.signer.by_key(&SignerId::new(STUDIO));
        appended(world, &of("lib", "beta"), STUDIO, ("0.2.0", second));
        world.fakes.signer.hold(&SignerId::new(GATE));
    });
    let world = &applying.world;
    let next = world.next("chore: another computer");
    let policy = &world.fakes.policy;
    policy.require_at(&next, beta, of_beta("studio-2"));
    policy.declares_at(&next, cache_on(stable(), Some("fake")));

    let answer = applied(world).unwrap();
    assert_eq!(answer.index, applying.second);
}

// Requirement: Apply finds the installation at the landed head

/// One landing more, made by another clone: the checkout's own `main` stays
/// where it was.
fn landed_elsewhere(world: &World) -> Revision {
    let newest = world.next("chore: another clone");
    world
        .repo
        .update_ref("refs/heads/main", world.head.as_str());
    newest
}

#[test]
fn an_apply_behind_another_clones_landing_reads_the_policy_there() {
    // The newest landing declares no `cache`, which the checkout's own does.
    let Applying { world, target, .. } = applying();
    let newest = landed_elsewhere(&world);
    let a = absent(applied(&world));
    assert!(a.what.contains(newest.as_str()), "{}", a.what);
    assert_eq!(ops(&target), [], "the target was asked");

    let policy = &world.fakes.policy;
    policy.declares_at(&newest, cache_on(stable(), Some("fake")));
    assert!(applied(&world).unwrap().applied);
    assert_eq!(world.repo.head(), world.head, "the checkout was moved");
}

/// Another clone lands while the person answers: the yes puts nothing live by
/// the policy that it was shown.
#[test]
fn an_apply_whose_branch_another_clone_landed_on_before_the_yes_reads_it_again() {
    let Applying { world, target, .. } = applying();
    let (answer, times) = asked_of(&world, |_, _| {
        landed_elsewhere(&world);
        Some(YES_AT)
    });
    assert_eq!(times, 1);
    let Err(SeamError::Absent(_)) = answer else {
        panic!("the apply answered {answer:?}, not absent")
    };
    assert!(!ops(&target).contains(&TargetOp::Apply));
}

#[test]
fn an_apply_whose_newest_landing_lacks_the_checkouts_is_refused_saying_what_to_do() {
    let Applying { world, target, .. } = applying();
    world.fakes.landing.land(&world.main, &world.start);
    let Err(SeamError::Refused(not)) = applied(&world) else {
        panic!("the apply was not refused")
    };
    let said = not.said.unwrap_or_default();
    assert!(said.contains("start the apply again"), "{said}");
    assert_eq!(ops(&target), [], "the target was asked");
}

#[test]
fn an_installation_the_policy_does_not_declare_in_the_component_is_absent_naming_both() {
    let Applying { world, target, .. } = applying();
    let web = ApplyAsk {
        component: Some(ComponentName::new("web")),
        ..ask()
    };
    let a = absent(applied_over(&world, &world.fakes.seams(), &web));
    assert_eq!(a.source.seam, Seam::Policy);
    assert!(a.what.contains("installation cache of web"), "{}", a.what);
    assert_eq!(ops(&target), [], "the target was asked");
}

#[test]
fn the_installations_are_asked_of_the_policy_at_the_branchs_landed_head() {
    let Applying { world, .. } = applying();
    let before = world.fakes.policy.calls().len();
    assert!(applied(&world).is_ok());
    let asked: Vec<Value> = world.fakes.policy.calls()[before..]
        .iter()
        .filter(|c| c.op == PolicyOp::Installations)
        .map(|c| c.given["revision"].clone())
        .collect();
    assert_eq!(asked, [json!(world.head)]);
}

// Requirement: Apply reads the whole policy first, as timber check does
// Requirement: Apply passes over another installation's adapter that its
// host lacks

/// `lib`'s installation `name`, on beta and on the target `profile`, its
/// settings `settings`.
fn beside(name: &str, profile: &str, settings: Value) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        target: Some(TargetTable {
            profile: TargetProfile::new(profile),
            settings,
            definition: None,
        }),
        ..cache_on(of("lib", "beta"), None)
    }
}

/// What the drive store, the store and the signer have been asked.
fn asked_elsewhere(world: &World) -> [usize; 3] {
    [
        world.fakes.drive_store.calls().len(),
        world.fakes.store.calls().len(),
        world.fakes.signer.calls().len(),
    ]
}

#[test]
fn another_installations_settings_the_target_cannot_read_stop_the_apply() {
    let Applying { world, target, .. } = applying();
    target.reads(["at", "outputs"]);
    world
        .fakes
        .policy
        .declares_at(&world.head, beside("docs", "fake", json!({ "floder": 1 })));
    let before = asked_elsewhere(&world);
    let answer = applied(&world);
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("answered {answer:?}, not unreadable")
    };
    assert_eq!(u.what, "setting floder of docs");
    assert_eq!(ops(&target), [], "the target was asked");
    assert_eq!(asked_elsewhere(&world), before);
}

#[test]
fn a_workflow_table_that_cannot_be_read_stops_the_apply_before_any_chain_is_read() {
    let Applying { world, target, .. } = applying();
    world.fakes.policy.fault(
        PolicyOp::WorkflowAction,
        Fault::Unreadable(WORDS.into()),
        Times::Once,
    );
    let before = asked_elsewhere(&world);
    let answer = applied(&world);
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("answered {answer:?}, not unreadable")
    };
    assert_eq!(u.source.seam, Seam::Policy);
    assert_eq!(u.said.unwrap().as_bytes(), WORDS.as_bytes());
    assert_eq!(ops(&target), [], "the target was asked");
    assert_eq!(asked_elsewhere(&world), before);
}

#[test]
fn another_installation_on_an_adapter_this_host_lacks_is_passed_over() {
    let Applying { world, .. } = applying();
    world
        .fakes
        .policy
        .declares_at(&world.head, beside("lab", "fly", json!({ "app": "lab" })));
    assert!(applied(&world).unwrap().applied);
}

// Requirement: Apply reaches the target the installation names

#[test]
fn an_installation_with_no_target_is_absent_naming_its_target_and_no_target_is_asked() {
    let Applying { world, target, .. } = applying();
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_on(stable(), None));
    let a = absent(applied(&world));
    assert_eq!(a.source.seam, Seam::Policy);
    assert!(
        a.what.contains("target of installation cache of lib"),
        "{}",
        a.what
    );
    assert_eq!(ops(&target), [], "the target was asked");
}

// Requirement: Apply reads what the installation should run from its
// channel's chain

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
    let desired = &asked(&target)[0];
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
fn a_chain_the_drive_store_answers_as_last_read_is_unreadable_and_the_target_is_asked_nothing() {
    let Applying { world, target, .. } = applying();
    world.fakes.drive_store.unreachable(WORDS);
    let answer = applied(&world);
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("answered {answer:?}, not unreadable")
    };
    assert_eq!(u.source.seam, Seam::DriveStore);
    assert!(u.what.contains("lib/stable"), "{}", u.what);
    assert_eq!(u.said.unwrap().as_bytes(), WORDS.as_bytes());
    assert_eq!(ops(&target), [], "the target was asked");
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

// Requirement: Apply hands the target the verified version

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
    crate::world::tested_by(&world, &index, GATE);
    world.fakes.signer.hold(&SignerId::new(GATE));
    world.fakes.member(
        &SignerId::new(CHUCK),
        &timber_fakes::person(MEMBER),
        &acme(),
    );
    let web = of("web", "stable");
    world.fakes.policy.require(
        Audience::Channel(web.clone()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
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
        .declares_at(&revision, cache_on(web.clone(), Some("fake")));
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
    let handed = verified(&apply.given["version"]);
    let proof = handed.proof().expect("a proof was gathered");
    assert!(proof.unwrap().indexes.contains_key(&index));
    // The one move that this test made, to that version.
    let moves = world.fakes.drive_store.chain(&web).unwrap().claims;
    let [made] = &moves[..] else {
        panic!("not one move: {moves:?}")
    };
    let made = Claim::from_envelope(made).and_then(|claim| timber_seams::Promotion::of(&claim));
    let to = timber_seams::Moved {
        version: Version::new("1.2.0"),
        index: index.clone(),
    };
    assert_eq!(made.map(|promotion| promotion.to), Some(to));
    let expected = Verified::new(
        index,
        Version::new("1.2.0"),
        "web-v1.2.0",
        crate::world::store(),
    );
    assert_eq!(
        handed.clone(),
        expected
            .with_proof(handed.proof().unwrap().cloned())
            .with_moves(moves),
        "the target was handed another version or tag"
    );
    assert_eq!(apply.given["version"]["tag"], json!("web-v1.2.0"));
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
                "installation": "cache",
                "component": "lib",
                "channel": "stable",
                "version": "0.2.0",
                "index": second,
                "asker": "person",
                "signer": CHUCK,
                "member": MEMBER,
                "applied": true,
                "current": { "answer": "ok", "value": first },
                "running": {
                    "answer": "ok",
                    "value": { "digest": second, "converged_at": CONVERGED },
                },
                "report": { "answer": "ok", "value": report },
                "stands": answer.unwrap().stands,
            },
        })
    );
}

// Requirement: Apply's answer says where its report does not count

/// The policy lets the host's signer, the gate, claim `kinds`, a report
/// among them of `installations` alone, or of each where none.
fn gate_may(world: &World, kinds: &[ClaimKind], installations: Option<&[&str]>) {
    world.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![NamedSigner {
                installations: installations.map(|i| i.iter().map(ToString::to_string).collect()),
                ..named(GATE, kinds)
            }],
        },
    );
}

#[test]
fn apply_says_where_its_report_does_not_count() {
    // Another installation named, and no report among its kinds: the
    // report is signed, recorded and attached, and does not count.
    for (kinds, installations) in [
        (ClaimKind::Report, Some(&["lib.staging"][..])),
        (ClaimKind::Promotion, None),
    ] {
        let Applying { world, second, .. } = applying();
        gate_may(&world, &[kinds], installations);
        let answer = applied(&world).unwrap();
        let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
        assert_eq!(answer.report, Ok(report.digest()));
        assert_eq!(answer.uncounted, Some(Ok(SignerId::new(GATE))));
        assert_eq!(world.fakes.drive_store.reports_recorded().len(), 1);
        assert_eq!(
            answer_json(&Ok(answer))["value"]["uncounted"],
            json!({ "answer": "ok", "value": GATE })
        );

        // No counted report names the head, so the next apply signs again.
        let again = applied_over(
            &world,
            &world.fakes.seams(),
            &ApplyAsk {
                at: APPLIED_AT + 1,
                ..ask()
            },
        )
        .unwrap();
        assert!(!again.applied, "{again:?}");
        assert_eq!(again.uncounted, Some(Ok(SignerId::new(GATE))));
        assert_eq!(signed(&world).len(), 2);
        assert_eq!(reports_on(&world, &second).len(), 2);
    }
}

#[test]
fn apply_says_where_its_report_does_not_count_and_nothing_where_it_does() {
    let Applying { world, .. } = applying();
    gate_may(&world, &[ClaimKind::Report], Some(&["lib.cache"]));
    let answer = applied(&world).unwrap();
    assert!(answer.report.is_ok(), "{answer:?}");
    assert_eq!(answer.uncounted, None);
    assert!(answer_json(&Ok(answer))["value"].get("uncounted").is_none());

    // Applied again, the counted report is found and none is signed.
    let again = applied(&world).unwrap();
    assert!(!again.applied, "{again:?}");
    assert_eq!(again.uncounted, None);
    assert_eq!(signed(&world).len(), 1);
}

#[test]
fn apply_says_where_its_report_does_not_count_in_the_policys_words_where_it_cannot_say() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    // The policy answers until the target applied, and no more after.
    let mut seams = world.fakes.seams();
    seams.targets.insert(
        fake(),
        Box::new(PolicyLost {
            inner: target,
            policy: world.fakes.policy.clone(),
        }),
    );
    let answer = applied_over(&world, &seams, &ask()).unwrap();
    assert_eq!(
        answer.report,
        Ok(reports_on(&world, &second)[0].digest()),
        "the report was not attached"
    );
    let Some(Err(SeamError::Unreadable(u))) = &answer.uncounted else {
        panic!("answered {:?}, not the policy's words", answer.uncounted)
    };
    assert_eq!(u.source.seam, Seam::Policy);
    assert_eq!(u.said.as_deref(), Some(WORDS));
}

/// The fake target, after whose apply the policy cannot be read.
struct PolicyLost {
    inner: FakeTarget,
    policy: timber_fakes::FakePolicy,
}

impl Target for PolicyLost {
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        self.inner.desired(installation, head)
    }

    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest> {
        self.inner.current(installation, given)
    }

    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        self.policy.fault(
            timber_fakes::PolicyOp::PolicyFor,
            Fault::Unreadable(WORDS.into()),
            Times::UntilHealed,
        );
        self.inner.apply(installation, version, given)
    }

    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        self.inner.report(installation, given)
    }

    fn credentials(&self, _installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        Ok(vec![])
    }

    fn settings_handed(
        &self,
        written: &serde_json::Value,
        runs: Option<&AppliedBy>,
    ) -> SeamResult<serde_json::Value> {
        self.inner.settings_handed(written, runs)
    }

    fn run_gives_credentials(&self, runs: &AppliedBy) -> SeamResult<bool> {
        self.inner.run_gives_credentials(runs)
    }

    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        Target::outputs(&self.inner, installation)
    }

    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        self.inner.place(installation)
    }
}

// Requirement: Apply moves no name and makes no store

#[test]
fn an_apply_moves_no_name_appends_nothing_and_writes_only_its_report_beside_the_index() {
    let Applying { world, second, .. } = applying();
    let held = world.fakes.store.contents();
    let chain = world.fakes.drive_store.chain(&stable()).unwrap();
    let (store, drive_store, signer) = (
        world.fakes.store.calls().len(),
        world.fakes.drive_store.calls().len(),
        world.fakes.signer.calls().len(),
    );
    assert!(applied(&world).unwrap().applied);
    let writes: Vec<(StoreOp, Value)> = world.fakes.store.calls()[store..]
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
        !world.fakes.drive_store.calls()[drive_store..]
            .iter()
            .any(|c| c.op == DriveStoreOp::Append),
        "the promotion chain was appended to"
    );
    let signs = world.fakes.signer.calls()[signer..]
        .iter()
        .filter(|c| c.op == SignerOp::Sign)
        .count();
    assert_eq!(signs, 1, "signed other than the one report");
    assert_eq!(world.fakes.drive_store.chain(&stable()).unwrap(), chain);
}

// Requirement: A report claim says what runs where, and when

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
            silences: None,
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

// Requirement: An installation already running the head is reported once

#[test]
fn an_installation_already_reported_running_the_head_is_not_reported_again() {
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
fn an_installation_running_the_head_whose_newest_report_names_another_index_is_reported() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let old = Reported {
        installation: cache(),
        component: ComponentName::new("lib"),
        channel: ChannelName::new("stable"),
        version: Version::new("0.1.0"),
        index: first.clone(),
        runs: first.clone(),
        converged_at: "2026-01-01T00:00:00Z".into(),
        at: AT - 1,
        credentials: Default::default(),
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
            note: None,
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
    let signed_once = world.fakes.drive_store.reports_recorded()[0]
        .envelope
        .digest();
    assert!(lost.applied, "{lost:?}");
    assert_eq!(lost.report, Ok(signed_once), "the report is recorded");
    let Some(SeamError::Refused(refused)) = &lost.unattached else {
        panic!("the refusal of the copy answered {lost:?}")
    };
    assert_eq!(refused.said.as_deref(), Some(WORDS));
    assert!(reports_on(&world, &second).is_empty());

    let again = applied(&world).unwrap();
    assert!(!again.applied, "{again:?}");
    let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
    assert_eq!(again.report, Ok(report.digest()));
    assert_eq!(again.unattached, None);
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
    let kept = world.fakes.drive_store.reports_recorded();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        kept[0].envelope, report,
        "the attach is not the drive store's report"
    );
}

/// The registry that is silent as the version's claims are asked whether the copy is
/// among them: the installation runs the version and its report is recorded.
#[test]
fn a_store_that_does_not_say_whether_it_holds_the_copy_leaves_the_report_the_answer() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    let store = &world.fakes.store;
    store.fault(
        StoreOp::Attach,
        Fault::Unreadable(WORDS.into()),
        Times::Once,
    );
    let first = applied(&world).unwrap();
    assert!(first.applied && first.report.is_ok(), "{first:?}");
    assert!(matches!(first.unattached, Some(SeamError::Unreadable(_))));

    let mut seams = world.fakes.seams();
    let silencing = ReportsOther {
        inner: target.clone(),
        reports: second.clone(),
        silences: Some(store.clone()),
    };
    seams.targets.insert(fake(), Box::new(silencing));
    let silent = applied_over(&world, &seams, &ask()).unwrap();
    assert!(!silent.applied, "{silent:?}");
    assert_eq!(silent.report, first.report);
    assert!(
        matches!(silent.unattached, Some(SeamError::Unreadable(_))),
        "{silent:?}"
    );

    store.heal(StoreOp::ClaimsOf);
    let again = applied(&world).unwrap();
    assert_eq!((&again.report, again.unattached), (&first.report, None));
    assert_eq!(reports_on(&world, &second).len(), 1);
    assert_eq!(signed(&world).len(), 1, "a report was signed twice");
}

#[test]
fn a_drive_store_that_cannot_record_the_report_leaves_it_unattached_with_its_words() {
    let Applying { world, second, .. } = applying();
    world.fakes.drive_store.fault(
        DriveStoreOp::Record,
        Fault::Unreadable("disk full".into()),
        Times::UntilHealed,
    );
    let answer = applied(&world).unwrap();
    assert!(answer.applied, "{answer:?}");
    let Err(SeamError::Unreadable(u)) = &answer.report else {
        panic!("the report answered {:?}, not unreadable", answer.report)
    };
    assert_eq!(u.source.seam, Seam::DriveStore);
    assert_eq!(u.said.as_deref(), Some("disk full"));
    assert!(
        reports_on(&world, &second).is_empty(),
        "a report the drive store does not hold was attached"
    );
}

#[test]
fn a_refused_apply_is_recorded_naming_the_installation_the_version_and_the_index() {
    let Applying { world, second, .. } = applying();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy("box"));
    let answer = applied(&world);
    let words = answer.as_ref().unwrap_err().to_string();
    refused(answer);
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    let refusal = &refusals[0];
    assert_eq!(refusal.act, timber_seams::Act::Apply);
    assert_eq!(refusal.installation, Some(cache()));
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

/// `stable` moved by `chuck` to `to` at `at`.
pub(crate) fn promote_to(world: &World, to: To, at: u64) {
    promoted_by_chuck(world, "lib", stable().name, to, at);
}

// Requirement: Apply checks a policy's move's run and the version's build
// record

/// A move of `stable` appended at the head of its chain, signed by
/// `signer` in a CI job's run on `run`, naming `asker` and `cause`, from
/// `from` to `to`, each a version and its index, as a host holding the
/// drive store's credential appends it, with no check of it.
fn head_moved_in(
    world: &World,
    signer: &str,
    run: &Branch,
    (asker, cause): (timber_seams::Asker, Option<timber_seams::Cause>),
    from: (&str, &Digest),
    to: (&str, &Digest),
) {
    let policy = world.head.clone();
    head_moved_under(world, &policy, signer, Some(run), (asker, cause), from, to);
}

/// [`head_moved_in`], the move naming `policy` as the revision of the
/// policy it satisfied, made in `run`, or in none as a key signs.
fn head_moved_under(
    world: &World,
    policy: &Revision,
    signer: &str,
    run: Option<&Branch>,
    (asker, cause): (timber_seams::Asker, Option<timber_seams::Cause>),
    from: (&str, &Digest),
    to: (&str, &Digest),
) {
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    if let Some(run) = run {
        theirs.in_run(&SignerId::new(signer), Some(run));
    }
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    let predecessor = chain.last().map(Envelope::digest);
    let moved = |(version, index): (&str, &Digest)| timber_seams::Moved {
        version: Version::new(version),
        index: index.clone(),
    };
    let promotion = timber_seams::Promotion {
        channel: stable().name,
        component: ComponentName::new("lib"),
        to: moved(to),
        from: Some(moved(from)),
        predecessor: predecessor.clone(),
        asker,
        cause,
        executor: None,
        policy: timber_seams::Satisfied {
            revision: policy.clone(),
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
    timber_seams::DriveStore::append(
        &world.fakes.drive_store,
        &stable(),
        &envelope,
        predecessor.as_ref(),
    )
    .unwrap();
}

/// `stable` following each publish, promoted by the gate and the host,
/// main's CI job, which built both versions in a run on `main`; moved by
/// a person through `chuck`.
fn stable_follows_publishes(world: &World) {
    let Required::Channel { claims, .. } = stable_policy(REBUILD) else {
        unreachable!("stable's policy is a channel's")
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            promotes_from: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
    world.fakes.policy.auto(&stable(), false);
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
        &world.main,
        (
            timber_seams::Asker::Ci,
            Some(timber_seams::Cause::Publish {
                revision: world.start.clone(),
                index: first.clone(),
            }),
        ),
        ("0.2.0", &second),
        ("0.1.0", &first),
    );
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, first);
}

// Requirement: An apply counts a claim its move counted through the entry at
// the move's revision

/// [`applying`], each version requiring its provenance by the host, which
/// `stable`'s move to 0.2.0 counted.
fn applying_what_the_host_published() -> Applying {
    applying_after(|world, _| {
        world.fakes.policy.require_at(
            &world.head,
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![wanted(ClaimKind::Provenance, vec![builder()])],
            },
        );
    })
}

/// A policy landed after `stable`'s move that lists `signers` alone and
/// declares `cache` as before; its revision.
fn landed_after(world: &World, signers: &[NamedSigner]) -> Revision {
    let later = world.next("chore: change the policy");
    world.fakes.policy.signers_at(&later, signers);
    world
        .fakes
        .policy
        .declares_at(&later, cache_on(stable(), Some("fake")));
    later
}

/// `signer` under another key.
fn rekeyed(signer: NamedSigner) -> NamedSigner {
    NamedSigner {
        verified_by: format!("{}'s new key", signer.id),
        ..signer
    }
}

fn rebuilder() -> NamedSigner {
    named(REBUILD, &[ClaimKind::Rebuild])
}

/// The apply answered, the target handed 0.2.0.
fn handed_the_second(answer: SeamResult<Applied>, at: &Applying) {
    let applied = answer.expect("the apply answered");
    assert_eq!(applied.index, at.second);
    assert!(applied.applied, "{applied:?}");
    assert!(ops(&at.target).contains(&TargetOp::Apply));
}

/// The head lists the publisher no more, and `stable`'s move counted its
/// provenance while it did: the apply counts it still.
#[test]
fn an_apply_counts_a_dropped_signers_claim_its_move_counted() {
    let at = applying_what_the_host_published();
    landed_after(&at.world, &[rebuilder()]);
    handed_the_second(applied(&at.world), &at);
}

/// The policy that `stable`'s move names, which is the one that `0.2.0` is
/// judged by, holds a key that timber does not know: the apply counts the
/// provenance through its entry there, and names the key once.
#[test]
fn unknown_key_at_the_moves_revision_is_named_once_by_the_apply() {
    let at = applying_what_the_host_published();
    landed_after(&at.world, &[rebuilder()]);
    let keys = crate::world::misspelled(&at.world.fakes.policy, &at.world.head);
    let answer = applied(&at.world);
    assert_eq!(answer.as_ref().unwrap().unknown_keys, keys);
    handed_the_second(answer, &at);
}

/// The head lists the publisher under a new key: the apply counts the
/// provenance its move counted through the older one.
#[test]
fn an_apply_reads_the_key_its_move_counted_by() {
    let at = applying_what_the_host_published();
    landed_after(&at.world, &[rebuilder(), rekeyed(builder())]);
    let store = &at.world.fakes.store;
    let Ok(timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta))) =
        store.read(&at.second)
    else {
        panic!("no index under {}", at.second)
    };
    let older: Vec<(Digest, &str)> = meta
        .artifacts()
        .iter()
        .flat_map(|artifact| store.claims_of(&artifact.digest).unwrap())
        .map(|envelope| (envelope.digest(), "host's key"))
        .collect();
    assert_eq!(older.len(), 3, "two outputs' provenances and the notes'");
    let seams = seams_keyed(&at.world, &older);
    handed_the_second(applied_over(&at.world, &seams, &ask()), &at);
}

/// `stable`'s policy at the head adds a test by `box`, attached after the
/// move, so no move counted it: it counts through `box`'s entry at the
/// head, and not through another key.
#[test]
fn an_apply_counts_a_later_claim_by_the_head() {
    let at = applying_what_the_host_published();
    let boxed = named("box", &[ClaimKind::Test]);
    let later = landed_after(&at.world, &[rebuilder(), builder(), boxed.clone()]);
    let Required::Channel {
        mut claims,
        promotes_from,
        promoted_by,
        approvers,
    } = stable_policy(REBUILD)
    else {
        unreachable!("stable's policy is a channel's")
    };
    claims.push(wanted(ClaimKind::Test, vec![boxed]));
    at.world.fakes.policy.require_at(
        &later,
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            promotes_from,
            promoted_by,
            approvers,
        },
    );
    crate::world::tested_by(&at.world, &at.second, "box");
    let on_index = at.world.fakes.store.claims_of(&at.second).unwrap();
    let test = on_index.last().unwrap().digest();
    let under = |key: &str| {
        let seams = seams_keyed(&at.world, &[(test.clone(), key)]);
        applied_over(&at.world, &seams, &ask())
    };
    assert!(
        matches!(
            refused(under("another key")),
            Why::Wanting {
                kind: ClaimKind::Test,
                ..
            }
        ),
        "a test under another key counted"
    );
    handed_the_second(under("box's key"), &at);
}

/// `stable`'s move counted the deployer's report for its soak, and the head
/// lists the deployer under a new key: the report counts still, and the
/// soak holds.
#[test]
fn an_apply_holds_a_soak_its_move_counted() {
    let deployer = named("deployer", &[ClaimKind::Report]);
    let staging = || DeclaredInstallation {
        name: InstallationName::new("staging"),
        ..cache_on(of("lib", "beta"), None)
    };
    let soaked = |by: &NamedSigner| Required::Channel {
        claims: vec![RequiredClaim {
            installation: Some(InstallationName::new("staging")),
            soak_time: Some(timber_seams::SoakTime::parse("1h").unwrap()),
            ..wanted(ClaimKind::Report, vec![by.clone()])
        }],
        promotes_from: None,
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![chuck()]),
    };
    let mut report = None;
    let at = applying_after(|world, index| {
        world.fakes.policy.declares_at(&world.head, staging());
        world
            .fakes
            .policy
            .require(Audience::Channel(stable()), soaked(&deployer));
        let converged = AT - 2 * 3_600;
        let claim = Reported {
            installation: InstallationName::new("staging"),
            component: ComponentName::new("lib"),
            channel: ChannelName::new("beta"),
            version: Version::new("0.2.0"),
            index: index.clone(),
            runs: index.clone(),
            converged_at: jiff::Timestamp::from_second(converged as i64)
                .unwrap()
                .to_string(),
            at: converged,
            credentials: Default::default(),
        }
        .claim(world.head.clone());
        let theirs = timber_fakes::FakeSigner::new();
        theirs.hold(&deployer.id);
        let envelope = theirs.sign(&claim, &deployer.id).unwrap();
        report = Some(envelope.digest());
        world
            .fakes
            .drive_store
            .record(&timber_seams::Record::Report(
                timber_seams::InstallationReport {
                    installation: InstallationName::new("staging"),
                    component: ComponentName::new("lib"),
                    channel: ChannelName::new("beta"),
                    index: index.clone(),
                    envelope,
                },
            ))
            .unwrap();
    });
    let anew = rekeyed(deployer.clone());
    let later = landed_after(&at.world, std::slice::from_ref(&anew));
    at.world.fakes.policy.declares_at(&later, staging());
    at.world
        .fakes
        .policy
        .require_at(&later, Audience::Channel(stable()), soaked(&anew));
    let seams = seams_keyed(&at.world, &[(report.unwrap(), "deployer's key")]);
    handed_the_second(applied_over(&at.world, &seams, &ask()), &at);
}

/// The head's promotion names as its policy's a revision that `main` has
/// not landed and the clone does not hold: the apply is refused naming both,
/// as the clone's being behind with the landing's no beside it, and the target
/// is asked nothing.
#[test]
fn a_move_naming_a_revision_not_landed_refuses_the_apply() {
    let at = applying();
    stable_follows_publishes(&at.world);
    let elsewhere = Revision::new("0".repeat(40));
    let cause = timber_seams::Cause::Publish {
        revision: at.world.start.clone(),
        index: at.first.clone(),
    };
    head_moved_under(
        &at.world,
        &elsewhere,
        crate::world::HOST,
        Some(&at.world.main),
        (timber_seams::Asker::Ci, Some(cause)),
        ("0.2.0", &at.second),
        ("0.1.0", &at.first),
    );
    let Err(SeamError::Refused(refusal)) = applied(&at.world) else {
        panic!("the apply was not refused")
    };
    let not_landed = Why::NotLanded {
        branch: at.world.main.clone(),
        revision: elsewhere.clone(),
    };
    let said = refusal.said.unwrap();
    assert!(said.contains(&not_landed.to_string()), "{said}");
    assert_eq!(
        refusal.why,
        Why::CloneBehind {
            named: elsewhere,
            branch: at.world.main.clone(),
            remote: Some("origin".into()),
        }
    );
    assert_eq!(ops(&at.target), [], "the target was asked");
}

// Requirement: An acceptance landed after a move stops no apply

/// `[acceptance]` at the head requires a review 0.2.0 does not carry,
/// landed after `stable`'s move: the apply hands the target the version.
#[test]
fn an_acceptance_landed_after_the_move_stops_no_apply() {
    let at = applying_what_the_host_published();
    let boxed = named("box", &[ClaimKind::Review]);
    let later = landed_after(&at.world, &[rebuilder(), builder(), boxed.clone()]);
    at.world.fakes.policy.require_at(
        &later,
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![wanted(ClaimKind::Review, vec![boxed])],
        },
    );
    handed_the_second(applied(&at.world), &at);
}

// Requirement: Apply verifies a person's head under the root at the
// landed head

#[test]
fn a_person_head_whose_members_root_pins_another_domain_is_refused() {
    let Applying { world, target, .. } = applying();
    // The landed head's `acme` pins another domain than the one that holds
    // chuck's key: the fake signer tells chuck only through the root it
    // scripts chuck under.
    let Required::Channel {
        claims,
        promotes_from,
        promoted_by,
        ..
    } = stable_policy(REBUILD)
    else {
        unreachable!("stable's policy is a channel's")
    };
    let rotated = NamedSigner {
        root: Some(Root {
            name: "acme".into(),
            domain: Digest::of(b"another domain's first entry"),
        }),
        ..chuck()
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            promotes_from,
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
            waits: None,
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    let refusals = timber_seams::DriveStore::refusals(&world.fakes.drive_store).unwrap();
    assert_eq!(
        refusals.last().map(|r| r.act),
        Some(timber_seams::Act::Apply),
        "{refusals:?}"
    );
}

// Requirement: A person's move counts through the counted approvers;
// Apply counts a person's head through the counted approvers

/// `stable`'s counted approver `chuck`, and the head adding `alice` with no
/// signed policy over it.
fn alice_waits(world: &World) {
    world.approvers_change(&stable(), &stable_policy(REBUILD));
}

/// A person's move of `stable` signed by `signer` in no run, from 0.2.0 to
/// 0.1.0, appended at the head of its chain with no check of it.
fn person_head(world: &World, signer: &str, first: &Digest, second: &Digest) {
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    let predecessor = chain.last().map(Envelope::digest);
    let promotion = timber_seams::Promotion {
        channel: stable().name,
        component: ComponentName::new("lib"),
        to: timber_seams::Moved {
            version: Version::new("0.1.0"),
            index: first.clone(),
        },
        from: Some(timber_seams::Moved {
            version: Version::new("0.2.0"),
            index: second.clone(),
        }),
        predecessor: predecessor.clone(),
        asker: timber_seams::Asker::Person,
        cause: None,
        executor: None,
        policy: timber_seams::Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: AT + 60,
    };
    let envelope = theirs
        .sign(
            &promotion.claim(world.start.clone()),
            &SignerId::new(signer),
        )
        .unwrap();
    DriveStore::append(
        &world.fakes.drive_store,
        &stable(),
        &envelope,
        predecessor.as_ref(),
    )
    .unwrap();
}

/// The head of `stable`'s chain a move `alice` signed while her addition
/// waits: the apply is refused naming her, `chuck` as who may sign and the
/// head's revision as the change that waits, and the target is asked
/// nothing.
#[test]
fn a_head_an_approver_of_the_head_alone_signed_is_refused_naming_the_change_that_waits() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    alice_waits(&world);
    person_head(&world, crate::world::ALICE, &first, &second);
    assert_eq!(
        refused(applied(&world)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(crate::world::ALICE),
            approvers: vec![SignerId::new(CHUCK)],
            waits: Some(world.head.clone()),
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
}

/// The head of `stable`'s chain a move `chuck`, its counted approver,
/// signed while `alice`'s addition waits: the apply hands the target the
/// head's version, and its answer names the change, `alice` added and
/// `chuck` as who may sign it.
#[test]
fn a_counted_approvers_head_is_applied_naming_the_change_that_waits() {
    let Applying { world, second, .. } = applying();
    alice_waits(&world);
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, second);
    let waits = applied
        .waits
        .clone()
        .expect("the answer names no change that waits");
    assert_eq!(waits.revision, world.head);
    assert_eq!(waits.adds, [crate::world::ALICE]);
    assert_eq!(waits.may_sign, [SignerId::new(CHUCK)]);
    let json = answer_json(&Ok::<_, SeamError>(applied));
    assert_eq!(
        json["value"]["waits"]["revision"],
        world.head.as_str(),
        "{json}"
    );
}

/// The policy's move at the head of `stable`'s chain while `alice`'s
/// addition waits counts through the promoters at the landed head, and no
/// change that waits is named for it.
#[test]
fn the_policys_head_while_a_change_waits_counts_through_the_promoters_and_names_none() {
    let Applying {
        world,
        first,
        second,
        ..
    } = applying();
    stable_follows_publishes(&world);
    alice_waits(&world);
    world.fakes.policy.require_at(
        &world.head,
        Audience::Channel(stable()),
        crate::world::naming(
            &Required::Channel {
                claims: stable_policy(REBUILD).claims().to_vec(),
                promotes_from: None,
                promoted_by: vec![gate(), builder()],
                approvers: Approvers::NoneNamed(vec![]),
            },
            vec![chuck(), crate::world::alice()],
        ),
    );
    head_moved_in(
        &world,
        crate::world::HOST,
        &world.main,
        (
            timber_seams::Asker::Ci,
            Some(timber_seams::Cause::Publish {
                revision: world.start.clone(),
                index: first.clone(),
            }),
        ),
        ("0.2.0", &second),
        ("0.1.0", &first),
    );
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, first);
    assert_eq!(
        applied.waits, None,
        "the policy's move named a change that waits"
    );
}

/// The drive store, holding `stable`'s chain, answering its signed policies as
/// last read.
struct SignedKept(timber_fakes::FakeDriveStore);

const KEPT: &str = "the drive's sync is not connected";

impl DriveStore for SignedKept {
    fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
        self.0.append(c, p, d)
    }
    fn chain(&self, c: &ChannelId) -> SeamResult<timber_seams::Chain> {
        self.0.chain(c)
    }
    fn record(&self, r: &timber_seams::Record) -> SeamResult<()> {
        self.0.record(r)
    }
    fn published(&self, c: Option<&ComponentName>) -> SeamResult<Vec<timber_seams::Publish>> {
        self.0.published(c)
    }
    fn reports(
        &self,
        i: &InstallationName,
        c: &ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        self.0.reports(i, c)
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        self.0.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        self.0.policies()
    }
    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        Ok(timber_seams::HeldSignedPolicies {
            signed: vec![],
            read: timber_seams::Read::Kept {
                at: AT,
                said: KEPT.into(),
            },
        })
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.0.sync()
    }
    fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
        self.0.tree()
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
        self.0.roots(sizes)
    }

    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.0.place(envelope)
    }
    fn read(&self) -> SeamResult<timber_seams::Read> {
        self.0.read()
    }
}

// Requirement: A check reads the signed policies from the drive store's source

/// The drive store answers the signed policies as last read: the apply of a
/// person's head is unreadable, naming the signed policies and the
/// drive store's words, and the target is asked nothing.
#[test]
fn signed_policies_read_as_last_read_make_an_apply_unreadable() {
    let Applying { world, target, .. } = applying();
    alice_waits(&world);
    let mut seams = world.fakes.seams();
    seams.drive_store = Box::new(SignedKept(world.fakes.drive_store.clone()));
    match applied_over(&world, &seams, &ask()) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.what, "the signed policies");
            assert_eq!(u.said.as_deref(), Some(KEPT));
        }
        other => panic!("the apply answered {other:?}"),
    }
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
}

// Requirement: Apply hands the target the verified version
// Requirement: A recorded store that no longer serves the version refuses it
// Requirement: A later claim is attached only in its version's store

/// The fakes as one binding whose bound store is `second`, a store of its
/// own holding nothing.
fn promotes_from(world: &World, bound: &timber_fakes::FakeStore) -> Seams {
    let mut seams = world.fakes.seams();
    seams.store = Box::new(bound.clone());
    seams
}

#[test]
fn the_head_recorded_in_first_is_judged_there_and_handed_over_naming_first() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying_recorded_as("first");
    let bound = timber_fakes::FakeStore::named("second");
    let before = world.fakes.store.calls().len();
    let answer = applied_over(&world, &promotes_from(&world, &bound), &ask());
    assert!(answer.is_ok(), "{answer:?}");
    assert!(
        world.fakes.store.calls()[before..]
            .iter()
            .any(|c| c.op == StoreOp::ClaimsOf && c.given["digest"] == json!(second)),
        "the head's claims were not judged in first"
    );
    let apply = target
        .calls()
        .into_iter()
        .find(|c| c.op == TargetOp::Apply)
        .expect("the target was asked to apply");
    assert_eq!(
        apply.given["version"]["store"],
        json!(timber_seams::Source::new(Seam::Store, "first"))
    );
    assert!(
        !bound.calls().iter().any(|c| c.op != StoreOp::Resolve),
        "the bound store was asked of the head: {:?}",
        bound.calls()
    );
}

#[test]
fn the_heads_report_is_attached_in_first_alone() {
    let Applying { world, second, .. } = applying_recorded_as("first");
    let bound = timber_fakes::FakeStore::named("second");
    let answer = applied_over(&world, &promotes_from(&world, &bound), &ask()).unwrap();
    let report = answer.report.expect("the apply was reported");
    assert!(
        reports_on(&world, &second)
            .iter()
            .any(|e| e.digest() == report),
        "the report is not beside the head in first"
    );
    assert!(
        bound.contents().attached.is_empty(),
        "{:?}",
        bound.contents().attached
    );
}

#[test]
fn a_recorded_store_that_serves_no_head_refuses_the_apply_and_asks_the_target_nothing() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying_recorded_as("first");
    let mut seams = world.fakes.seams();
    let stores = timber_fakes::FakeStores::new(world.fakes.store.clone());
    stores.bind("first", timber_fakes::FakeStore::named("first"));
    seams.stores = Box::new(stores);
    let answer = applied_over(&world, &seams, &ask());
    let words = answer.as_ref().map(drop).unwrap_err().to_string();
    assert_eq!(
        refused(answer),
        Why::Unserved {
            store: "first".into(),
            index: second.clone(),
        }
    );
    assert!(words.contains(&second.to_string()), "{words}");
    assert!(
        !ops(&target).contains(&TargetOp::Apply),
        "the target was asked to apply: {:?}",
        ops(&target)
    );
    assert!(
        !ops(&target).contains(&TargetOp::Desired),
        "{:?}",
        ops(&target)
    );
    let refusals = world.fakes.drive_store.refusals_recorded();
    let [refusal] = <[_; 1]>::try_from(refusals).unwrap();
    assert_eq!(refusal.act, timber_seams::Act::Apply);
    assert_eq!(refusal.index, Some(second));
}

/// The drive store, keeping in `seen` each time it is let go, with what
/// the target was asked by then, and each report recorded.
struct LettingGo {
    store: timber_fakes::FakeDriveStore,
    target: FakeTarget,
    seen: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl DriveStore for LettingGo {
    fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
        self.store.append(c, p, d)
    }
    fn chain(&self, c: &ChannelId) -> SeamResult<timber_seams::Chain> {
        self.store.chain(c)
    }
    fn record(&self, r: &timber_seams::Record) -> SeamResult<()> {
        if matches!(r, timber_seams::Record::Report(_)) {
            self.seen.lock().unwrap().push("report recorded".into());
        }
        self.store.record(r)
    }
    fn published(&self, c: Option<&ComponentName>) -> SeamResult<Vec<timber_seams::Publish>> {
        self.store.published(c)
    }
    fn reports(
        &self,
        i: &InstallationName,
        c: &ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        self.store.reports(i, c)
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        self.store.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        self.store.policies()
    }
    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        self.store.signed_policies()
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.store.sync()
    }
    fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
        self.store.tree()
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
        self.store.roots(sizes)
    }

    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.store.place(envelope)
    }
    fn read(&self) -> SeamResult<timber_seams::Read> {
        self.store.read()
    }
    fn let_go(&self) {
        let asked = ops(&self.target);
        self.seen
            .lock()
            .unwrap()
            .push(format!("let go, the target asked {asked:?}"));
    }
}

// Requirement: Apply lets the drive store go while the target applies

/// The target's apply may wait on a person, so the drive store is let go
/// once every check has read it and before the target is handed the
/// version, and the report is recorded after, the drive store opened again;
/// where nothing is applied, nothing is let go
/// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
#[test]
fn the_drive_store_is_let_go_while_the_target_applies_and_the_report_recorded_after() {
    let Applying { world, target, .. } = applying();
    let seen = std::sync::Arc::default();
    let mut seams = world.fakes.seams();
    seams.drive_store = Box::new(LettingGo {
        store: world.fakes.drive_store.clone(),
        target: target.clone(),
        seen: std::sync::Arc::clone(&seen),
    });
    let applied = applied_over(&world, &seams, &ask()).unwrap();
    assert!(applied.applied, "{applied:?}");
    assert!(applied.report.is_ok(), "{applied:?}");
    assert_eq!(
        *seen.lock().unwrap(),
        [
            format!(
                "let go, the target asked {:?}",
                [TargetOp::Desired, TargetOp::Current]
            ),
            "report recorded".to_string(),
        ]
    );
    assert!(ops(&target).contains(&TargetOp::Apply));

    seen.lock().unwrap().clear();
    let again = applied_over(&world, &seams, &ask()).unwrap();
    assert!(!again.applied, "{again:?}");
    assert!(
        !seen.lock().unwrap().iter().any(|s| s.starts_with("let go")),
        "an apply that applied nothing let its store go: {:?}",
        seen.lock().unwrap()
    );
}

// Requirement: A move that was made keeps the results it names

/// `stable`'s policy requiring each of `checks` from `forge`.
fn stable_requires(world: &World, checks: &[&str]) {
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: checks.iter().map(|c| required_check(c)).collect(),
            promotes_from: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
}

/// [`applying`], `stable` requiring [`TOOLS`], which `forge` passed at
/// both versions' revisions, and moved back to 0.1.0 and on to 0.2.0 under
/// it, so its head names the pass at 0.2.0's revision.
fn moved_on_a_check() -> Applying {
    let applying = applying();
    let world = &applying.world;
    stable_requires(world, &[TOOLS]);
    world.checked(&world.start, TOOLS, Outcome::Pass, FORGE);
    let pass = world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
    promote_to(world, To::Version(Version::new("0.1.0")), AT + 60);
    promote_to(world, To::Version(Version::new("0.2.0")), AT + 120);
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    let head = chain
        .last()
        .and_then(Claim::from_envelope)
        .and_then(|claim| timber_seams::Promotion::of(&claim))
        .expect("stable's head is a promotion");
    assert_eq!(head.policy.claims, [pass]);
    applying
}

/// That the apply counted `stable`'s head and handed 0.2.0 to the target.
fn handed_over(applying: &Applying) {
    let applied = applied(&applying.world).expect("the apply answered");
    assert_eq!(applied.index, applying.second);
    assert!(ops(&applying.target).contains(&TargetOp::Apply));
}

#[test]
fn an_apply_keeps_a_check_that_failed_since_the_move() {
    let applying = moved_on_a_check();
    let world = &applying.world;
    world.checked(&world.head, TOOLS, Outcome::Fail, FORGE);
    handed_over(&applying);
}

#[test]
fn an_apply_keeps_a_check_whose_signer_has_expired_since_the_move() {
    let applying = moved_on_a_check();
    applying.world.fakes.signer.expire(&SignerId::new(FORGE));
    handed_over(&applying);
}

/// A newer landing may hold a tighter policy, so a landing that answers as last
/// fetched stops the apply, whatever the move counted.
#[test]
fn an_apply_whose_landing_answers_as_last_fetched_is_unreadable_and_asks_no_target() {
    let applying = moved_on_a_check();
    applying.world.fakes.landing.unreachable("no route");
    let Err(SeamError::Unreadable(not)) = applied(&applying.world) else {
        panic!("the apply was not unreadable")
    };
    assert_eq!(not.source.seam, Seam::Landing);
    assert_eq!(not.said.as_deref(), Some("no route"));
    for words in ["the newest landing of main", "nothing is applied"] {
        assert!(not.what.contains(words), "no {words} in {}", not.what);
    }
    assert_eq!(ops(&applying.target), [], "the target was asked");
}

/// The remote stops answering while the person reads: they were not told, so
/// they are asked again, over the policy as last read, and the answer says so.
#[test]
fn an_apply_whose_remote_stops_answering_before_the_yes_asks_again_and_says_so() {
    let Applying { world, target, .. } = applying();
    let mut seen = Vec::new();
    let seams = world.fakes.seams();
    let (answer, times, said) = asked_and_said(&world, &seams, &mut |_, shown| {
        seen.push(shown.as_of.clone());
        world.fakes.landing.unreachable("no route");
        Some(YES_AT)
    });
    let Ok(Answered::Applied(applied)) = answer else {
        panic!("the apply answered {answer:?}, not applied")
    };
    assert_eq!(times, 2);
    let as_of = AsOf {
        revision: world.head.clone(),
        when: ProvenAt::Read(timber_fakes::NOW),
        said: "no route".into(),
        newer: None,
    };
    assert_eq!(seen, [None, Some(as_of.clone())]);
    assert_eq!(said, Some(as_of));
    // The answer in JSON is one that no person was asked for.
    let applied = serde_json::to_value(&applied).unwrap();
    assert_eq!(applied.get("as_of"), None);
    assert!(ops(&target).contains(&TargetOp::Apply));
}

/// The world of [`applying`] once more landed, which git alone read before the
/// remote stopped answering: that landing, and when its commit is from.
fn pulled_and_cut_off(world: &World) -> (Revision, u64) {
    let (newest, merged) = (world.next("feat: lib grows again"), 1_790_000_000);
    let declared = cache_on(stable(), Some("fake"));
    world.fakes.policy.declares_at(&newest, declared);
    let landing = &world.fakes.landing;
    landing.read_by_git(&world.main, &newest, merged);
    landing.unreachable("no route");
    (newest, merged)
}

/// `as_of` of an apply of `world` that a person said yes to.
fn applied_as_of(applying: &Applying) -> Option<AsOf> {
    let world = &applying.world;
    let (answer, times, said) =
        asked_and_said(world, &world.fakes.seams(), &mut |_, _| Some(YES_AT));
    let Ok(Answered::Applied(_)) = answer else {
        panic!("the apply answered {answer:?}, not applied")
    };
    assert_eq!(times, 1);
    assert!(ops(&applying.target).contains(&TargetOp::Apply));
    said
}

/// After a pull the clone holds a landing that the landing's own copy lacks:
/// the policy is that one's, said by its commit's time.
#[test]
fn an_apply_after_a_pull_with_the_remote_away_is_by_the_pulled_landing() {
    let applying = applying();
    let (newest, merged) = pulled_and_cut_off(&applying.world);
    let as_of = AsOf {
        revision: newest,
        when: ProvenAt::Merged(merged),
        said: "no route".into(),
        newer: None,
    };
    assert_eq!(applied_as_of(&applying), Some(as_of));
}

#[test]
fn an_apply_after_a_pull_with_the_remote_away_and_nobody_there_is_unreadable() {
    let applying = applying();
    pulled_and_cut_off(&applying.world);
    let answer = applied(&applying.world);
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    assert_eq!(ops(&applying.target), [], "the target was asked");
}

/// A commit on the clone's own `main` that never landed gives no policy.
#[test]
fn an_apply_with_the_remote_away_reads_no_policy_from_a_commit_that_never_landed() {
    let applying = applying();
    let world = &applying.world;
    let own = world.repo.touch("feat: not landed", &["crates/lib"]);
    assert_eq!(world.history().head(&world.main), Ok(own));
    world.fakes.landing.unreachable("no route");
    let as_of = applied_as_of(&applying).expect("the remote is away");
    assert_eq!(as_of.revision, world.head);
    assert_eq!(as_of.when, ProvenAt::Read(timber_fakes::NOW));
}

/// Which of two copies that neither hold the other is the newer is not known.
#[test]
fn an_apply_whose_two_copies_of_the_remote_part_is_refused() {
    let Applying { world, target, .. } = applying();
    let landing = &world.fakes.landing;
    landing.read_by_git(&world.main, &Revision::new("never-landed"), 1);
    landing.unreachable("no route");
    let (answer, times) = asked_of(&world, |_, _| Some(YES_AT));
    let Err(SeamError::Refused(not)) = answer else {
        panic!("the apply answered {answer:?}, not refused")
    };
    assert!(not.said.unwrap().contains("neither holds the other"));
    assert_eq!(times, 0);
    assert_eq!(ops(&target), [], "the target was asked");
}

/// The remote names the newest landing and then answers no more, so the roots
/// are as last read: a person is told so, and nobody else's apply goes on.
#[test]
fn an_apply_whose_remote_answers_once_says_so_or_is_unreadable() {
    let applying = applying();
    let landing = &applying.world.fakes.landing;
    landing.unreachable_after(LandingOp::Newest, "no route");
    let answer = applied(&applying.world);
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    landing.reachable();
    landing.unreachable_after(LandingOp::Newest, "no route");
    let as_of = applied_as_of(&applying).expect("the remote is away");
    assert_eq!(as_of.said, "no route");
}

/// The remote names a newer landing and does not give it: a person is told
/// that one has merged, and which.
#[test]
fn an_apply_whose_remote_names_a_landing_it_does_not_give_says_that_one_merged() {
    let applying = applying();
    let world = &applying.world;
    let landing = &world.fakes.landing;
    timber_seams::Landing::newest(landing).unwrap();
    let newer = world.next("feat: lib grows again");
    landing.land(&world.main, &newer);
    landing.names_and_gives_nothing("no route");
    let as_of = applied_as_of(&applying).expect("the remote is away");
    assert_eq!(
        (as_of.revision.clone(), &as_of.newer),
        (world.head.clone(), &Some(newer.clone()))
    );
    let [_, line] = as_of.lines(|_| "then".into());
    let merged = format!("A newer one has merged, {newer}, and could not be read.");
    assert!(line.ends_with(&merged), "{line}");
}

/// The channel's chain as last read stops the apply that a person would say
/// yes to, too (nothing-acts-on-a-chain-read-as-last-read).
#[test]
fn an_apply_by_the_policy_as_last_read_acts_on_no_chain_as_last_read() {
    let Applying { world, target, .. } = applying();
    world.fakes.landing.unreachable("no route");
    world.fakes.drive_store.unreachable("no store");
    let (answer, times) = asked_of(&world, |_, _| Some(YES_AT));
    let Err(SeamError::Unreadable(not)) = answer else {
        panic!("the apply answered {answer:?}, not unreadable")
    };
    assert_eq!((times, not.source.seam), (0, Seam::DriveStore));
    assert!(!ops(&target).contains(&TargetOp::Apply));
}

/// A check the landed policy came to require since the move is asked of
/// the version as any claim is: the apply is refused naming it missing,
/// the check the move counted not among those wanting, and the target is
/// asked nothing.
#[test]
fn an_apply_keeps_a_check_and_is_refused_for_one_required_since_the_move() {
    let applying = moved_on_a_check();
    let world = &applying.world;
    stable_requires(world, &[TOOLS, "cli:test-e2e"]);
    let why = refused(applied(world));
    let Why::ChecksWanting {
        channel,
        version,
        checks,
        ..
    } = why
    else {
        panic!("{why:?}")
    };
    assert_eq!((channel, version), (stable(), Version::new("0.2.0")));
    let words: Vec<String> = checks.iter().map(ToString::to_string).collect();
    assert_eq!(words, ["check cli:test-e2e missing (counted from forge)"]);
    assert_eq!(ops(&applying.target), Vec::<TargetOp>::new());
}

/// The address of the installation's place, held to the one kept where the
/// apply runs, after desired answered the head and before current.
mod place {
    use timber_fakes::{Fake, KeptOp, PolicyOp, CI_WORDS};
    use timber_seams::Place;

    use super::*;

    const ADDRESS: &str = "vault://b.acme.dev/lib-cache";
    const OLD: &str = "vault://a.acme.dev/lib-cache";

    /// `cache` on a target of `profile`, run by `applied_by`, whose target
    /// names `keys`, and a policy that names no store. `github-actions`
    /// gives the credentials of the target `github_release` alone.
    fn with_no_store(profile: &str, applied_by: Option<AppliedBy>, keys: &[&str]) -> Applying {
        let mut it = applying();
        let declared = DeclaredInstallation {
            applied_by,
            ..cache_on(stable(), Some(profile))
        };
        it.world.fakes.policy.declares_at(&it.world.head, declared);
        it.target = it.world.fakes.target(&TargetProfile::new(profile));
        it.target.runs(
            &cache(),
            Running {
                digest: it.first.clone(),
                converged_at: "2026-01-01T00:00:00Z".into(),
                note: None,
            },
        );
        it.target.at(CONVERGED);
        if profile == "github_release" {
            it.target
                .credentials_given_by(AppliedBy::Ci("github-actions".into()));
        }
        credentialed(&it.world, &it.target, keys, keys);
        it
    }

    /// [`with_no_store`], and a policy that names [`STORE`], which no setup
    /// kept.
    fn on(profile: &str, applied_by: Option<AppliedBy>, keys: &[&str]) -> Applying {
        let it = with_no_store(profile, applied_by, keys);
        names_store(&it.world);
        it
    }

    fn by_github() -> Option<AppliedBy> {
        Some(AppliedBy::Ci("github-actions".into()))
    }

    /// Run by the CI service whose words the fakes give.
    fn by_builds() -> Option<AppliedBy> {
        Some(AppliedBy::Ci(CI_WORDS.service.into()))
    }

    fn by_a_kind() -> Option<AppliedBy> {
        Some(AppliedBy::Kind("timber/apply".into()))
    }

    /// How often the fake `of` was asked `op`.
    fn asked<S, O: Copy + PartialEq>(of: &Fake<S, O>, op: O) -> usize {
        of.calls().iter().filter(|c| c.op == op).count()
    }

    /// `it` applied, its answer one that stopped it after desired: no
    /// credential read, current, apply and report unasked, and no report
    /// signed.
    fn stopped(it: &Applying) -> SeamError {
        let answer = unapplied(it);
        let ops = ops(&it.target);
        assert!(ops.contains(&TargetOp::Desired), "{ops:?}");
        answer
    }

    /// What an apply was refused, with the target asked no current, apply
    /// or report, no key read and no report signed.
    fn unapplied(it: &Applying) -> SeamError {
        let answer = applied(&it.world).expect_err("it was applied");
        let after =
            |op: &TargetOp| matches!(op, TargetOp::Current | TargetOp::Apply | TargetOp::Report);
        let ops = ops(&it.target);
        assert!(!ops.iter().any(after), "{ops:?}");
        let reads = it.world.fakes.credentials.reads();
        assert!(reads.is_empty(), "{reads:?}");
        assert!(signed(&it.world).is_empty());
        answer
    }

    /// The words of a refusal, which name GitHub nowhere.
    fn said(answer: SeamError) -> String {
        match answer {
            SeamError::Refused(r) => {
                assert_eq!(r.why, Why::Said);
                let said = r.said.expect("the words");
                assert!(!said.contains("GitHub"), "{said}");
                said
            }
            other => panic!("answered {other:?}, not a refusal"),
        }
    }

    #[test]
    fn the_kept_address_goes_on() {
        for applied_by in [by_github(), by_a_kind(), None] {
            let it = on("fake", applied_by, &["CACHIX"]);
            it.world.fakes.kept.keep("lib/cache", ADDRESS);
            assert!(applied(&it.world).unwrap().applied);
            let calls = it.world.fakes.kept.calls();
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].given, json!({ "installation": "lib/cache" }));
            let reads = it.world.fakes.credentials.reads();
            assert_eq!(reads.len(), 1);
            let place = Place {
                address: ADDRESS.into(),
                sign_in: vec!["access_token".into()],
            };
            assert_eq!(reads[0].place, Some(place));
        }
    }

    #[test]
    fn another_address_is_refused_naming_both_and_the_setup() {
        let it = on("fake", by_builds(), &["CACHIX"]);
        it.world.fakes.kept.keep("lib/cache", OLD);
        let said = said(stopped(&it));
        for named in ["lib/cache", ADDRESS, OLD, "timber init", CI_WORDS.setup_on] {
            assert!(said.contains(named), "{said} does not name {named}");
        }
    }

    #[test]
    fn none_kept_is_refused_naming_where_to_run_the_setup() {
        let it = on("fake", by_a_kind(), &["CACHIX"]);
        let on_a_host = said(stopped(&it));
        for named in [
            "lib/cache",
            ADDRESS,
            "this machine keeps none",
            "timber init on this machine",
        ] {
            assert!(
                on_a_host.contains(named),
                "{on_a_host} does not name {named}"
            );
        }
        let it = on("fake", by_builds(), &["CACHIX"]);
        let in_a_job = said(stopped(&it));
        assert!(in_a_job.contains(CI_WORDS.keeps_none), "{in_a_job}");
        assert!(in_a_job.contains(CI_WORDS.setup_on), "{in_a_job}");
    }

    // Requirement: A CI service's words are said of what it runs alone

    #[test]
    fn another_ci_service_is_refused_in_a_hosts_words() {
        let other = || Some(AppliedBy::Ci("other".into()));
        let no_store = said(unapplied(&with_no_store("fake", other(), &["CACHIX"])));
        assert!(
            no_store.ends_with("run timber init on the machine that applies it"),
            "{no_store}"
        );
        let none_kept = said(stopped(&on("fake", other(), &["CACHIX"])));
        for named in [
            "this machine keeps none for it",
            "timber init on this machine",
        ] {
            assert!(
                none_kept.contains(named),
                "{none_kept} does not name {named}"
            );
        }
        for said in [no_store, none_kept] {
            assert!(!said.to_lowercase().contains("builds"), "{said}");
        }
    }

    #[test]
    fn a_kept_address_that_cannot_be_read_is_the_answer_in_its_words() {
        let it = on("fake", None, &["CACHIX"]);
        it.world.fakes.kept.fault(
            KeptOp::Address,
            Fault::Unreadable(WORDS.into()),
            Times::Once,
        );
        let SeamError::Unreadable(u) = stopped(&it) else {
            panic!("it was not unreadable")
        };
        assert_eq!(u.said.as_deref(), Some(WORDS));
    }

    #[test]
    fn a_target_of_no_credential_asks_for_no_store_and_no_kept_address() {
        let it = on("fake", by_a_kind(), &[]);
        assert!(applied(&it.world).unwrap().applied);
        assert!(it.world.fakes.credentials.reads().is_empty());
        assert_eq!(asked(&it.world.fakes.kept, KeptOp::Address), 0);
    }

    // Requirement: A GitHub release's credential in a job is the job's own
    // token

    #[test]
    fn a_release_in_a_job_takes_the_jobs_own_token_and_reports_no_credential() {
        let it = with_no_store("github_release", by_github(), &["GITHUB_TOKEN"]);
        let applied = applied(&it.world).unwrap();
        assert!(applied.applied && applied.report.is_ok(), "{applied:?}");
        assert_eq!(asked(&it.world.fakes.kept, KeptOp::Address), 0);
        let reads = it.world.fakes.credentials.reads();
        assert_eq!(reads.len(), 1, "{reads:?}");
        assert_eq!(reads[0].place, None);
        let body = &signed(&it.world)[0]["body"];
        assert!(body.get("credentials").is_none(), "{body}");
    }

    #[test]
    fn a_job_that_holds_no_token_applies_nothing() {
        let it = with_no_store("github_release", by_github(), &["GITHUB_TOKEN"]);
        it.target.credentials(&cache(), ["ANOTHER"]);
        let Err(SeamError::Unreadable(u)) = applied(&it.world) else {
            panic!("it was not unreadable")
        };
        assert!(u.what.contains("ANOTHER"), "{u:?}");
        assert_eq!(ops(&it.target), [TargetOp::Desired]);
        assert!(signed(&it.world).is_empty());
    }

    #[test]
    fn a_release_that_a_kind_runs_needs_the_kept_address() {
        let it = on("github_release", by_a_kind(), &["GITHUB_TOKEN"]);
        assert!(said(stopped(&it)).contains("this machine keeps none"));
    }

    // Requirement: An apply that reads a key needs `[secrets]`

    #[test]
    fn a_policy_that_names_no_store_is_refused_naming_the_table_and_the_setup() {
        let on_a_host = "the machine that applies it";
        for (applied_by, setup_on) in [
            (by_a_kind(), on_a_host),
            (by_builds(), CI_WORDS.setup_on),
            (None, on_a_host),
        ] {
            let it = with_no_store("fake", applied_by, &["CACHIX"]);
            let [records, stored, signs] = asked_elsewhere(&it.world);
            applied(&it.world).expect_err("it was applied");
            assert_eq!(
                asked_elsewhere(&it.world),
                [records + 1, stored, signs],
                "more was asked than the record of the refusal"
            );
            let said = said(unapplied(&it));
            assert!(!ops(&it.target).contains(&TargetOp::Desired));
            for named in [
                "lib/cache",
                "[secrets]",
                "store",
                "sign_in",
                "timber init",
                setup_on,
            ] {
                assert!(said.contains(named), "{said} does not name {named}");
            }
            assert_eq!(asked(&it.world.fakes.kept, KeptOp::Address), 0);
        }
    }

    #[test]
    fn a_release_that_a_host_runs_is_refused_where_the_policy_names_no_store() {
        let it = with_no_store("github_release", by_a_kind(), &["GITHUB_TOKEN"]);
        assert!(said(unapplied(&it)).contains("[secrets]"));
    }

    /// `site` reads a key that the policy says no place of, and `cache` is a
    /// release that takes its job's token: each apply is judged by the
    /// installation it was asked for.
    #[test]
    fn another_installation_that_reads_a_key_stops_no_apply_where_no_store_is_named() {
        let mut it = with_no_store("github_release", by_github(), &["GITHUB_TOKEN"]);
        let world = &mut it.world;
        let site = world.fakes.target(&TargetProfile::new("sites"));
        site.credentials(&InstallationName::new("site"), ["CF_PRODUCTION"]);
        let declared = beside("site", "sites", json!({}));
        world.fakes.policy.declares_at(&world.head, declared);
        assert!(applied(world).unwrap().applied);
    }

    // Requirement: Apply reads `[secrets]` at the landed head alone

    /// The landing of the version names a judging revision whose policy
    /// names [`OLD`]'s store, and the head's names [`STORE`].
    #[test]
    fn the_store_is_the_landed_heads_and_not_the_judging_revisions() {
        let it = on("fake", by_a_kind(), &["CACHIX"]);
        let world = &it.world;
        let judging = Revision::new(JUDGING);
        world
            .fakes
            .landing
            .land_judged(&world.main, &world.head, &judging);
        it.target.names_outputs("files", false);
        world
            .fakes
            .policy
            .declares_at(&judging, cache_of(json!({})));
        let olds = Secrets::new("vault://a.acme.dev/{installation}", vec![]).unwrap();
        world.fakes.policy.names_secrets_at(&judging, olds);
        world.fakes.kept.keep("lib/cache", ADDRESS);
        assert!(applied(world).unwrap().applied);
        let reads = world.fakes.credentials.reads();
        assert_eq!(reads.len(), 1, "{reads:?}");
        assert_eq!(reads[0].place.as_ref().unwrap().address, ADDRESS);
        let calls = world.fakes.policy.calls();
        let asked: Vec<&Value> = calls
            .iter()
            .filter(|c| c.op == PolicyOp::Secrets)
            .map(|c| &c.given["revision"])
            .collect();
        assert!(!asked.is_empty());
        assert!(asked.iter().all(|r| **r == json!(world.head)), "{asked:?}");
        let judged = calls.iter().any(|c| c.given["revision"] == json!(judging));
        assert!(judged, "the judging revision was never read");
    }

    #[test]
    fn a_policy_that_names_no_store_applies_a_target_of_no_credential() {
        let it = with_no_store("fake", by_a_kind(), &[]);
        assert!(applied(&it.world).unwrap().applied);
        assert!(it.world.fakes.credentials.reads().is_empty());
    }
}

/// The policy's store in the tests of an apply that reads a key.
const STORE: &str = "vault://b.acme.dev/{installation}";

/// `world`'s policy names [`STORE`], opened by one sign-in.
fn names_store(world: &World) {
    let secrets = Secrets::new(STORE, vec!["access_token".into()]).unwrap();
    world.fakes.policy.names_secrets(secrets);
}

// Requirement: Apply reads every credential before the target's tool starts

/// The value and the fingerprint the fake store gives `name`.
fn credential(name: &str) -> (String, String) {
    (
        format!("{}-token-9a8b7c", name.to_lowercase()),
        Digest::of(name.as_bytes())
            .as_str()
            .replace("sha256:", "hmac-sha256:"),
    )
}

/// [`credentialed`], in a policy that names a store whose address the setup
/// kept for `cache`.
pub(crate) fn keyed(world: &World, target: &FakeTarget, names: &[&str], held: &[&str]) {
    names_store(world);
    world
        .fakes
        .kept
        .keep("lib/cache", "vault://b.acme.dev/lib-cache");
    credentialed(world, target, names, held);
}

/// `target` names `names` for `cache`, and `world`'s store holds each of
/// `held`.
fn credentialed(world: &World, target: &FakeTarget, names: &[&str], held: &[&str]) {
    target.credentials(&cache(), names.iter().copied());
    for name in held {
        let (value, fingerprint) = credential(name);
        let name = CredentialName::of(*name).unwrap();
        world.fakes.credentials.holds(&name, &value, &fingerprint);
    }
}

#[test]
fn apply_credentials_the_second_of_two_unreadable_asks_the_target_nothing_after() {
    let Applying { world, target, .. } = applying();
    let names = ["AWS_STAGING", "CF_PRODUCTION"];
    keyed(&world, &target, &names, &["AWS_STAGING"]);
    let answer = applied(&world);
    let Err(SeamError::Unreadable(u)) = &answer else {
        panic!("answered {answer:?}, not unreadable")
    };
    assert_eq!(u.source.seam, Seam::Host);
    assert!(u.what.contains("CF_PRODUCTION"), "{u:?}");
    assert_eq!(ops(&target), [TargetOp::Desired]);
    assert!(signed(&world).is_empty(), "a report was signed");
    assert_eq!(world.fakes.credentials.reads().len(), 1);
}

#[test]
fn apply_credentials_are_not_read_for_a_head_that_does_not_count() {
    let Applying { world, target, .. } = applying();
    keyed(&world, &target, &["CF_PRODUCTION"], &["CF_PRODUCTION"]);
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy("another"));
    refused(applied(&world));
    assert!(
        world.fakes.credentials.reads().is_empty(),
        "a credential was read"
    );
    assert!(ops(&target).is_empty(), "the target was asked");
    assert!(signed(&world).is_empty(), "a report was signed");
}

#[test]
fn apply_credentials_of_a_target_that_names_none_read_no_store() {
    let Applying { world, .. } = applying();
    assert!(applied(&world).unwrap().applied);
    assert!(
        world.fakes.credentials.reads().is_empty(),
        "a store was read"
    );
}

#[test]
fn apply_credentials_are_read_once_and_handed_to_every_operation() {
    let Applying { world, target, .. } = applying();
    let names = ["AWS_STAGING", "CF_PRODUCTION"];
    keyed(&world, &target, &names, &names);
    assert!(applied(&world).unwrap().applied);
    let reads = world.fakes.credentials.reads();
    assert_eq!(reads.len(), 1, "{reads:?}");
    assert_eq!(reads[0].installation, cache());
    let named = |op| {
        let call = target.calls().into_iter().find(|c| c.op == op).unwrap();
        call.given.get("credentials").cloned()
    };
    for op in [TargetOp::Current, TargetOp::Apply, TargetOp::Report] {
        assert_eq!(named(op), Some(json!(names)), "{op:?}");
    }
    for op in [TargetOp::Desired, TargetOp::Credentials] {
        assert_eq!(named(op), None, "{op:?}");
    }
}

// Requirement: A report names a fingerprint of each credential, never the
// credential

#[test]
fn report_credentials_names_the_fingerprint_and_no_value() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    keyed(
        &world,
        &target,
        &["CLOUDFLARE_SITES"],
        &["CLOUDFLARE_SITES"],
    );
    let answer = applied(&world);
    let (value, fingerprint) = credential("CLOUDFLARE_SITES");
    let body = &signed(&world)[0]["body"];
    assert_eq!(
        body["credentials"],
        json!({ "CLOUDFLARE_SITES": fingerprint })
    );
    let envelope = &reports_on(&world, &second)[0];
    let claim = Claim::from_envelope(envelope).unwrap();
    for held in [
        String::from_utf8(envelope.written().to_vec()).unwrap(),
        String::from_utf8(envelope.payload.clone()).unwrap(),
        serde_json::to_string(&claim).unwrap(),
        answer_json(&answer).to_string(),
        format!("{:?}", world.fakes.drive_store.calls()),
        format!("{:?}", target.calls()),
    ] {
        assert!(!held.contains(&value), "{held}");
    }
}

#[test]
fn report_credentials_are_left_out_where_the_target_names_none() {
    let Applying { world, .. } = applying();
    assert!(applied(&world).is_ok());
    let body = &signed(&world)[0]["body"];
    assert!(body.get("credentials").is_none(), "{body}");
}

#[test]
fn report_credentials_absent_from_a_report_leave_it_counted() {
    let Applying { world, target, .. } = applying();
    let before = applied(&world).unwrap().report.unwrap();
    assert_eq!(signed(&world).len(), 1);
    keyed(&world, &target, &["CF_PRODUCTION"], &["CF_PRODUCTION"]);
    let again = applied(&world).unwrap();
    assert!(!again.applied, "{again:?}");
    assert_eq!(
        again.report,
        Ok(before),
        "the report with no credential did not count"
    );
    assert_eq!(signed(&world).len(), 1, "a report was signed again");
}

// Requirement: Apply reads each setting that names an output at the
// judging revision

/// The revision whose gate judged the landing of `lib`'s 0.2.0, which the
/// branch need not have landed.
const JUDGING: &str = "7b0e3d9";

/// [`applying`], each output of `lib` packed as a file, and the fake
/// target's `files`, which each table must give, and `archive` naming
/// outputs.
fn naming_outputs() -> Applying {
    let mut declared = crate::world::two_components();
    let packed = declared
        .projections
        .get_mut(&ComponentName::new("lib"))
        .expect("the world declares lib");
    for ecosystem in packed.values_mut() {
        *ecosystem = crate::world::eco(timber_seams::FILE);
    }
    let mut world = World::with_declared(crate::world::POLICY, declared);
    world
        .fakes
        .projection(&crate::world::eco(timber_seams::FILE));
    let applying = applying_in(world, &crate::world::store().profile);
    applying.target.names_outputs("files", true);
    applying.target.names_outputs("archive", false);
    applying
}

/// [`naming_outputs`], the landing of 0.2.0 naming [`JUDGING`], `cache`
/// declared at the head with the settings `head`, and at [`JUDGING`] with
/// `judged` where it is given.
fn judged_with(head: Value, judged: Option<Value>) -> Applying {
    let applying = naming_outputs();
    let world = &applying.world;
    let judging = Revision::new(JUDGING);
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &judging);
    world.fakes.policy.declares_at(&world.head, cache_of(head));
    if let Some(judged) = judged {
        world.fakes.policy.declares_at(&judging, cache_of(judged));
    }
    applying
}

/// `cache` following `stable` on the fake target, its settings `settings`.
fn cache_of(settings: Value) -> DeclaredInstallation {
    DeclaredInstallation {
        target: Some(TargetTable {
            profile: fake(),
            settings,
            definition: None,
        }),
        ..cache_on(stable(), None)
    }
}

/// The settings each asking of `cache` after its table was made was
/// handed, which are one: desired's, current's, the apply's and the
/// report's.
fn handed_settings(target: &FakeTarget) -> Value {
    let calls = asked(target);
    let ops: Vec<TargetOp> = calls.iter().map(|c| c.op).collect();
    assert_eq!(
        ops,
        [
            TargetOp::Desired,
            TargetOp::Current,
            TargetOp::Apply,
            TargetOp::Report
        ]
    );
    let settings: Vec<&Value> = calls
        .iter()
        .map(|c| &c.given["installation"]["settings"])
        .collect();
    assert!(
        settings.iter().all(|s| *s == settings[0]),
        "the target was handed two tables: {settings:?}"
    );
    settings[0].clone()
}

/// The revisions the policy's installations were asked at, in order.
fn installations_asked(world: &World, since: usize) -> Vec<Value> {
    world.fakes.policy.calls()[since..]
        .iter()
        .filter(|c| c.op == PolicyOp::Installations)
        .map(|c| c.given["revision"].clone())
        .collect()
}

#[test]
fn output_settings_are_read_at_the_judging_revision() {
    let Applying { world, target, .. } = judged_with(
        json!({ "files": ["lib-new", "lib-pack"] }),
        Some(json!({ "files": ["lib-pack"] })),
    );
    let before = world.fakes.landing.calls().len();
    assert!(applied(&world).unwrap().applied);
    assert_eq!(handed_settings(&target), json!({ "files": ["lib-pack"] }));
    let landed = world.fakes.landing.calls()[before..]
        .iter()
        .filter(|c| c.op == LandingOp::Landed)
        .count();
    assert_eq!(landed, 2, "the version's landing was asked again");
}

#[test]
fn output_settings_of_one_name_are_read_at_the_judging_revision() {
    let Applying { world, target, .. } = judged_with(
        json!({ "files": [], "archive": "lib-new" }),
        Some(json!({ "files": [], "archive": "lib-pack" })),
    );
    assert!(applied(&world).unwrap().applied);
    assert_eq!(
        handed_settings(&target),
        json!({ "files": [], "archive": "lib-pack" })
    );
}

#[test]
fn output_settings_left_out_at_the_judging_revision_take_their_default() {
    let Applying { world, target, .. } = judged_with(
        json!({ "files": [], "archive": "lib-new" }),
        Some(json!({ "files": [] })),
    );
    assert!(applied(&world).unwrap().applied);
    assert_eq!(handed_settings(&target), json!({ "files": [] }));
}

#[test]
fn output_settings_alone_leave_the_head() {
    let Applying { world, target, .. } = judged_with(
        json!({ "dataset": "new", "files": ["lib-docs", "lib-pack"] }),
        Some(json!({ "dataset": "old", "folder": "gone", "files": ["lib-pack"] })),
    );
    assert!(applied(&world).unwrap().applied);
    assert_eq!(
        handed_settings(&target),
        json!({ "dataset": "new", "files": ["lib-pack"] })
    );
}

#[test]
fn output_settings_of_a_landing_that_names_no_judging_revision_are_its_own() {
    let Applying { world, target, .. } = naming_outputs();
    let files = |files: &[&str]| cache_of(json!({ "files": files }));
    world
        .fakes
        .policy
        .declares_at(&world.head, files(&["lib-pack"]));
    let head = world.next("feat: lib lists more");
    world
        .fakes
        .policy
        .declares_at(&head, files(&["lib-docs", "lib-pack"]));
    let before = world.fakes.policy.calls().len();
    assert!(applied(&world).unwrap().applied);
    assert_eq!(handed_settings(&target), json!({ "files": ["lib-pack"] }));
    assert_eq!(
        installations_asked(&world, before),
        [json!(head), json!(world.head)]
    );
}

/// The judging revision's policy holds a key that timber does not know: its
/// settings are read without the key, and the answer names it.
#[test]
fn unknown_key_at_the_judging_revision_is_named_by_the_apply() {
    let Applying { world, target, .. } = judged_with(
        json!({ "files": ["lib-new", "lib-pack"] }),
        Some(json!({ "files": ["lib-pack"] })),
    );
    let keys = crate::world::misspelled(&world.fakes.policy, &Revision::new(JUDGING));
    let answer = applied(&world).unwrap();
    assert_eq!(answer.unknown_keys, keys);
    assert_eq!(handed_settings(&target), json!({ "files": ["lib-pack"] }));
}

#[test]
fn output_settings_of_none_ask_the_policy_at_the_head_alone() {
    let Applying { world, target, .. } = applying();
    let judging = Revision::new(JUDGING);
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &judging);
    let judged = cache_of(json!({ "at": "elsewhere" }));
    world.fakes.policy.declares_at(&judging, judged);
    let before = world.fakes.policy.calls().len();
    assert!(applied(&world).unwrap().applied);
    assert_eq!(handed_settings(&target), settings());
    assert_eq!(installations_asked(&world, before), [json!(world.head)]);
}

// Requirement: Apply reads the output settings at the head where the
// judging revision has none

/// The head's table, whose list no judging revision of these tests gives.
fn at_the_head() -> Value {
    json!({ "files": ["lib-docs", "lib-pack"] })
}

#[test]
fn head_settings_for_an_installation_the_judging_revision_lacks() {
    let Applying { world, target, .. } = judged_with(at_the_head(), None);
    let judging = Revision::new(JUDGING);
    // Another installation of `lib`, and `cache` of another component.
    let other = beside("docs", "fake", json!({ "files": ["lib-pack"] }));
    world.fakes.policy.declares_at(&judging, other);
    let webs = DeclaredInstallation {
        channel: of("web", "stable"),
        ..cache_of(json!({ "files": ["lib-pack"] }))
    };
    world.fakes.policy.declares_at(&judging, webs);
    assert!(applied(&world).unwrap().applied);
    assert_eq!(handed_settings(&target), at_the_head());
}

#[test]
fn head_settings_for_another_target_at_the_judging_revision() {
    let Applying { world, target, .. } = judged_with(at_the_head(), None);
    let mut other = cache_of(json!({ "files": ["lib-pack"] }));
    other.target.as_mut().unwrap().profile = TargetProfile::new("alchemy");
    world
        .fakes
        .policy
        .declares_at(&Revision::new(JUDGING), other);
    assert!(applied(&world).unwrap().applied);
    assert_eq!(handed_settings(&target), at_the_head());
}

/// The policy answers a revision that holds no policy file with no
/// installation.
#[test]
fn head_settings_where_the_judging_revision_holds_no_policy() {
    let Applying { world, target, .. } = judged_with(at_the_head(), None);
    let before = world.fakes.policy.calls().len();
    assert!(applied(&world).unwrap().applied);
    assert_eq!(handed_settings(&target), at_the_head());
    assert_eq!(
        installations_asked(&world, before),
        [json!(world.head), json!(JUDGING)]
    );
}

#[test]
fn head_settings_for_a_required_key_the_judged_table_lacks() {
    let Applying { world, target, .. } =
        judged_with(at_the_head(), Some(json!({ "docs": ["lib-pack"] })));
    assert!(applied(&world).unwrap().applied);
    assert_eq!(handed_settings(&target), at_the_head());
}

// Requirement: A release in a job that names no credential takes the job's
// token by timber's name

/// The job's token by timber's name.
const TOKEN: &str = "TIMBER_GITHUB_TOKEN";

/// `cache` as a GitHub release that `by` runs and whose table names no
/// credential, the policy naming no `[secrets]`, and `held` what a read of
/// a credential finds.
fn release_with_no_credential(by: AppliedBy, held: &[&str]) -> Applying {
    let profile = TargetProfile::new("github_release");
    let mut it = applying();
    let mut declared = cache_of(json!({ "files": ["lib-pack"] }));
    declared.target.as_mut().unwrap().profile = profile.clone();
    declared.applied_by = Some(by);
    it.world.fakes.policy.declares_at(&it.world.head, declared);
    it.target = it.world.fakes.target(&profile);
    let running = Running {
        digest: it.first.clone(),
        converged_at: "2026-01-01T00:00:00Z".into(),
        note: None,
    };
    it.target.runs(&cache(), running);
    it.target.at(CONVERGED);
    credentialed(&it.world, &it.target, &[], held);
    it.target.names_credential_in("credential");
    it.target.fills(github_actions(), "credential", TOKEN);
    it.target.credentials_given_by(github_actions());
    it
}

fn github_actions() -> AppliedBy {
    AppliedBy::Ci("github-actions".into())
}

/// In a job, with no `[secrets]`: each operation is handed the token, no
/// place is asked, and the report names no credential.
#[test]
fn release_token_is_the_jobs_where_the_table_names_none() {
    let it = release_with_no_credential(github_actions(), &[TOKEN]);
    let answer = applied(&it.world).unwrap();
    assert!(answer.applied);
    assert!(!format!("{answer:?}").contains(TOKEN), "{answer:?}");
    let written = json!({ "files": ["lib-pack"] });
    let calls = it.target.calls();
    let settings: Vec<&Value> = calls
        .iter()
        .filter(|c| c.op == TargetOp::SettingsHanded)
        .map(|c| &c.given)
        .collect();
    let given = json!({ "written": written, "runs": github_actions() });
    assert_eq!(settings, [&given]);
    let handed: Vec<String> = it.target.handed().keys().map(ToString::to_string).collect();
    assert_eq!(handed, [TOKEN]);
    let reads = it.world.fakes.credentials.reads();
    assert_eq!(reads.len(), 1, "{reads:?}");
    assert_eq!(reads[0].place, None);
    let body = &signed(&it.world)[0]["body"];
    assert!(body.get("credentials").is_none(), "{body}");
    assert!(!body.to_string().contains(TOKEN), "{body}");
}

/// By hand no job holds it: refused naming it, and nothing is applied.
#[test]
fn release_token_outside_a_job_is_unreadable_naming_it() {
    let it = release_with_no_credential(github_actions(), &[]);
    let Err(SeamError::Unreadable(u)) = applied(&it.world) else {
        panic!("it was not unreadable")
    };
    assert!(u.what.contains(TOKEN), "{u:?}");
    assert_eq!(ops(&it.target), [TargetOp::Desired]);
    assert!(signed(&it.world).is_empty());
}

/// A kind's host has no such token, so the table names its own.
#[test]
fn release_token_is_none_where_a_kind_runs_the_release() {
    let it = release_with_no_credential(AppliedBy::Kind("timber/apply".into()), &[TOKEN]);
    let Err(SeamError::Unreadable(u)) = applied(&it.world) else {
        panic!("it was not unreadable")
    };
    assert!(u.what.contains("credential of cache"), "{u:?}");
    assert!(ops(&it.target).is_empty(), "{:?}", ops(&it.target));
}

// Requirement: Integrations are read at the landed head, and a release's
// files at the judging revision

/// `files` as `github_release` reads it, a setting that a table may leave
/// out, at the head `head` and at the judging revision `judged`.
fn release_files(head: Value, judged: Value) -> Value {
    let Applying { world, target, .. } = judged_with(head, Some(judged));
    target.names_outputs("files", false);
    assert!(applied(&world).unwrap().applied);
    handed_settings(&target)
}

#[test]
fn release_files_are_the_judging_revisions() {
    assert_eq!(
        release_files(at_the_head(), json!({ "files": ["lib-pack"] })),
        json!({ "files": ["lib-pack"] })
    );
}

#[test]
fn release_files_are_none_where_the_judging_revision_names_none() {
    assert_eq!(release_files(at_the_head(), json!({})), json!({}));
}

// Requirement: Output settings that cannot be read stop the apply

/// The fake target, at whose first answer of the settings that name
/// outputs the policy's next read of the installations, the judging
/// revision's, answers `fault`.
struct JudgedPolicyLost {
    inner: FakeTarget,
    policy: timber_fakes::FakePolicy,
    fault: Fault,
}

impl Target for JudgedPolicyLost {
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        self.inner.desired(installation, head)
    }

    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest> {
        self.inner.current(installation, given)
    }

    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        self.inner.apply(installation, version, given)
    }

    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        self.inner.report(installation, given)
    }

    fn credentials(&self, installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        Target::credentials(&self.inner, installation)
    }

    fn settings_handed(
        &self,
        written: &serde_json::Value,
        runs: Option<&AppliedBy>,
    ) -> SeamResult<serde_json::Value> {
        self.inner.settings_handed(written, runs)
    }

    fn run_gives_credentials(&self, runs: &AppliedBy) -> SeamResult<bool> {
        self.inner.run_gives_credentials(runs)
    }

    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        self.policy
            .fault(PolicyOp::Installations, self.fault.clone(), Times::Once);
        Target::outputs(&self.inner, installation)
    }

    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        self.inner.place(installation)
    }
}

#[test]
fn unread_settings_of_a_judging_policy_stop_the_apply() {
    for fault in [
        Fault::Unreadable(WORDS.into()),
        Fault::Refused(WORDS.into()),
    ] {
        let Applying { world, target, .. } = judged_with(at_the_head(), Some(at_the_head()));
        let mut seams = world.fakes.seams();
        seams.targets.insert(
            fake(),
            Box::new(JudgedPolicyLost {
                inner: target.clone(),
                policy: world.fakes.policy.clone(),
                fault,
            }),
        );
        match applied_over(&world, &seams, &ask()) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source.seam, Seam::Policy);
                assert!(u.what.contains(JUDGING), "{}", u.what);
                assert!(u.said.as_deref().unwrap().contains(WORDS), "{u:?}");
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
        assert_eq!(ops(&target), [], "the target was asked");
    }
}

#[test]
fn unread_settings_of_another_form_stop_the_apply() {
    let Applying { world, target, .. } = judged_with(
        json!({ "files": ["lib-pack"] }),
        Some(json!({ "files": { "lib-pack": true } })),
    );
    match applied(&world) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Target);
            assert_eq!(u.what, format!("setting files of cache at {JUDGING}"));
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
    assert_eq!(ops(&target), [], "the target was asked");
}

// Requirement: Apply answers absent where the version lacks an output its
// settings name

#[test]
fn lacking_output_is_absent_naming_the_revision() {
    let new = || json!({ "files": ["lib-pack", "lib-new"] });
    for (judged, at) in [(None, None), (Some(new()), Some(JUDGING))] {
        let Applying { world, target, .. } = judged_with(new(), judged);
        let at = at.map_or(world.head.to_string(), str::to_string);
        let a = absent(applied(&world));
        assert_eq!(
            a.what,
            format!(
                "output lib-new in version 0.2.0 of lib, which the installation cache names in \
                 files at {at}"
            )
        );
        assert_eq!(ops(&target), [TargetOp::Desired, TargetOp::Current]);
        assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
    }
}

#[test]
fn lacking_output_is_none_for_an_empty_list() {
    let none = json!({ "files": [] });
    let Applying { world, .. } = judged_with(none.clone(), Some(none));
    assert!(applied(&world).unwrap().applied);
}

#[test]
fn lacking_output_leaves_a_converged_installation_converged() {
    let Applying {
        world,
        target,
        second,
        ..
    } = judged_with(json!({ "files": ["lib-new"] }), None);
    target.runs(
        &cache(),
        Running {
            digest: second.clone(),
            converged_at: CONVERGED.into(),
            note: None,
        },
    );
    let answer = applied(&world).unwrap();
    assert!(!answer.applied, "{answer:?}");
    assert_eq!(answer.current, Ok(second));
}

// Requirement: A report is signed only with a time of convergence

/// The target's time is signed in UTC, whatever zone the target writes it
/// in, and the report's own moment as text beside it.
#[test]
fn names_lasting_converged_at_is_signed_in_utc() {
    let at = applying();
    at.target.at("2026-11-06T20:04:11+02:00");
    let answer = applied(&at.world).unwrap();
    let [envelope] = <[Envelope; 1]>::try_from(reports_on(&at.world, &at.second)).unwrap();
    assert_eq!(answer.report, Ok(envelope.digest()));
    let statement: Value = serde_json::from_slice(&envelope.payload).unwrap();
    assert_eq!(
        statement["predicateType"],
        "https://timber.dev/claim/report/v1"
    );
    let body = &statement["predicate"];
    assert_eq!(body["converged_at"], "2026-11-06T18:04:11Z");
    assert_eq!(body["at"], timber_seams::utc(APPLIED_AT));
}

/// A target whose time is no time has its version applied and no report
/// signed, and the report's answer says which installation, what the target
/// said and how a time is written.
#[test]
fn names_lasting_converged_at_that_is_no_time_signs_no_report() {
    let at = applying();
    at.target.at("yesterday");
    let answer = applied(&at.world).unwrap();
    assert!(answer.applied, "{answer:?}");
    let not = answer.report.unwrap_err();
    assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
    let words = not.to_string();
    for said in ["cache", "yesterday", "2026-11-06T18:04:11Z"] {
        assert!(words.contains(said), "{words}");
    }
    assert!(reports_on(&at.world, &at.second).is_empty());
    assert!(signed(&at.world).is_empty());
}

/// A version applied has its report signed once, and the next apply reads it
/// as the newest.
#[test]
fn claim_form_applies_a_version_and_reports_it_once() {
    let at = applying();
    let answer = applied(&at.world);
    let report = answer.as_ref().unwrap().report.clone();
    handed_the_second(answer, &at);
    let [envelope] = <[Envelope; 1]>::try_from(reports_on(&at.world, &at.second)).unwrap();
    assert_eq!(report, Ok(envelope.digest()));
    assert_eq!(
        Claim::from_envelope(&envelope)
            .and_then(|c| Reported::of(&c))
            .map(|r| r.at),
        Some(APPLIED_AT)
    );

    let again = applied(&at.world).unwrap();
    assert!(!again.applied, "{again:?}");
    assert_eq!(again.report, report, "answered another report");
    assert_eq!(reports_on(&at.world, &at.second).len(), 1);
}

/// `staging`'s report of 0.2.0 at `index`, converged and applied at
/// `converged`, signed by the deployer and recorded; its envelope's digest.
fn staging_ran(world: &World, index: &Digest, converged: u64) -> Digest {
    let claim = Reported {
        installation: InstallationName::new("staging"),
        component: ComponentName::new("lib"),
        channel: ChannelName::new("beta"),
        version: Version::new("0.2.0"),
        index: index.clone(),
        runs: index.clone(),
        converged_at: timber_seams::utc(converged),
        at: converged,
        credentials: Default::default(),
    }
    .claim(world.head.clone());
    let deployer = SignerId::new("deployer");
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&deployer);
    let envelope = theirs.sign(&claim, &deployer).unwrap();
    let digest = envelope.digest();
    world
        .fakes
        .drive_store
        .record(&timber_seams::Record::Report(
            timber_seams::InstallationReport {
                installation: InstallationName::new("staging"),
                component: ComponentName::new("lib"),
                channel: ChannelName::new("beta"),
                index: index.clone(),
                envelope,
            },
        ))
        .unwrap();
    digest
}

/// `staging` ran 0.2.0 for two hours, reported then and again ten minutes ago,
/// recorded in the other order: the soak starts at the first by its moment, and
/// the newest report is the second.
#[test]
fn claim_form_soaks_from_the_first_report_by_its_moment() {
    let deployer = named("deployer", &[ClaimKind::Report]);
    let mut reports = None;
    let at = applying_after(|world, index| {
        world.fakes.policy.declares_at(
            &world.head,
            DeclaredInstallation {
                name: InstallationName::new("staging"),
                ..cache_on(of("lib", "beta"), None)
            },
        );
        world.fakes.policy.require(
            Audience::Channel(stable()),
            Required::Channel {
                claims: vec![RequiredClaim {
                    installation: Some(InstallationName::new("staging")),
                    soak_time: Some(timber_seams::SoakTime::parse("1h").unwrap()),
                    ..wanted(ClaimKind::Report, vec![deployer.clone()])
                }],
                promotes_from: None,
                promoted_by: vec![gate(), builder()],
                approvers: Approvers::NoneNamed(vec![chuck()]),
            },
        );
        let again = staging_ran(world, index, AT - 600);
        let first = staging_ran(world, index, AT - 2 * 3_600);
        reports = Some((first, again));
    });
    let (first, again) = reports.unwrap();
    let chain = at.world.fakes.drive_store.chain(&stable()).unwrap().claims;
    let head = Claim::from_envelope(chain.last().unwrap()).unwrap();
    let head = timber_seams::Promotion::of(&head).unwrap();
    assert!(head.policy.claims.contains(&first), "{:?}", head.policy);
    let newest = timber_core::newest(
        &at.world.fakes.seams(),
        &InstallationName::new("staging"),
        &ComponentName::new("lib"),
        std::slice::from_ref(&deployer),
        None,
    )
    .unwrap();
    assert_eq!(newest.newest.claim, again);
    handed_the_second(applied(&at.world), &at);
}

// Requirement: The machine that makes a deploy tells each tool of it

/// The address of `cache`, as its table names it.
const CACHE_ADDRESS: &str = "https://cache.acme.example";

/// An integration told of `cache`'s deploys by a program that takes no key.
fn tool(name: &str) -> ToolTold {
    ToolTold {
        integration: IntegrationName::new(name),
        adapter: TargetProfile::new(name),
        credential: None,
        definition: Some(json!({ "program": [name] })),
        settings: Default::default(),
        pass_env: Vec::new(),
        installations: vec![InstallationId {
            component: Some(ComponentName::new("lib")),
            name: cache(),
        }],
    }
}

/// `at`'s policy at the landed head telling `tools`, `cache` at its address.
fn telling(at: &Applying, tools: Vec<ToolTold>) {
    let policy = &at.world.fakes.policy;
    policy.tells_at(&at.world.head, tools);
    let declared = DeclaredInstallation {
        address: Some(InstallationAddress::new(CACHE_ADDRESS)),
        ..cache_on(stable(), Some("fake"))
    };
    policy.declares_at(&at.world.head, declared);
}

/// [`applying`], `tracker` told of `cache`'s deploys.
fn applying_told() -> Applying {
    let it = applying();
    telling(&it, vec![tool("tracker")]);
    it
}

/// The states that the tools were told, in order.
fn told(world: &World) -> Vec<String> {
    let told = world.fakes.tools.told();
    told.into_iter().map(|(_, state)| state).collect()
}

/// `it`'s installation running the head, by no apply of timber's.
pub(crate) fn runs_the_head(it: &Applying) {
    let running = Running {
        digest: it.second.clone(),
        converged_at: "2026-01-01T00:00:00Z".into(),
        note: None,
    };
    it.target.runs(&cache(), running);
}

/// Why each `failed` was told, in order.
fn why(world: &World) -> Vec<String> {
    let calls = world.fakes.tools.calls();
    let whys = calls
        .iter()
        .filter_map(|c| c.given["state"]["why"].as_str());
    whys.map(str::to_string).collect()
}

/// `started` before the target is asked to apply, and `succeeded` after the
/// report is recorded, each with the deploy.
#[test]
fn tells_started_before_the_target_and_succeeded_after_the_report() {
    let it = applying_told();
    let applied = applied(&it.world).unwrap();
    assert!(applied.report.is_ok(), "{applied:?}");
    let fakes = &it.world.fakes;
    let at = |all: Vec<u64>| *all.last().unwrap();
    let apply = it.target.in_order().into_iter();
    let apply = at(apply
        .filter(|(_, c)| c.op == TargetOp::Apply)
        .map(|(at, _)| at)
        .collect());
    let record = fakes.drive_store.in_order().into_iter();
    let record = at(record
        .filter(|(_, c)| c.op == DriveStoreOp::Record)
        .map(|(at, _)| at)
        .collect());
    let tells: Vec<(u64, Value)> = fakes
        .tools
        .in_order()
        .into_iter()
        .filter(|(_, c)| c.op == ToolsOp::Tell)
        .map(|(at, c)| (at, c.given))
        .collect();
    let [(started, first), (succeeded, last)] = tells.as_slice() else {
        panic!("told {tells:?}")
    };
    assert_eq!(first["state"]["state"], "started");
    assert_eq!(last["state"]["state"], "succeeded");
    assert!(*started < apply && apply < record && record < *succeeded);
    for given in [first, last] {
        let deploy = &given["deploy"];
        assert_eq!(
            deploy["installation"],
            json!({ "component": "lib", "name": "cache" })
        );
        assert_eq!(deploy["channel"], "stable");
        assert_eq!(deploy["address"], CACHE_ADDRESS);
        assert_eq!(deploy["version"]["version"], "0.2.0");
        assert_eq!(deploy["version"]["index"], it.second.as_str());
    }
    assert_eq!(fakes.tools.untold_lines(), []);
}

/// Each tool that names the installation, each state to each in turn; one
/// that leaves it out, or names one of that name in another component, is
/// asked nothing.
#[test]
fn tells_each_tool_that_names_the_installation_and_no_other() {
    let it = applying();
    let of = |component: &str, name: &str| ToolTold {
        installations: vec![InstallationId {
            component: Some(ComponentName::new(component)),
            name: InstallationName::new(name),
        }],
        ..tool("other")
    };
    telling(
        &it,
        vec![
            tool("chat"),
            of("lib", "docs"),
            of("web", "cache"),
            tool("tracker"),
        ],
    );
    applied(&it.world).unwrap();
    let told = it.world.fakes.tools.told();
    let told: Vec<(&str, &str)> = told.iter().map(|(i, s)| (i.as_str(), s.as_str())).collect();
    assert_eq!(
        told,
        [
            ("chat", "started"),
            ("tracker", "started"),
            ("chat", "succeeded"),
            ("tracker", "succeeded"),
        ]
    );
}

// Requirement: The landed head names the tools that a deploy tells

/// The version's judging revision gives the same tool another program and
/// another key, and turns on one more, as the checkout's own file does: each
/// key is there to be read, and the landed head's alone is.
#[test]
fn tells_the_landed_heads_tool_and_not_the_judging_revisions_or_the_checkouts() {
    let it = applying();
    let world = &it.world;
    let judging = Revision::new(JUDGING);
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &judging);
    it.target.names_outputs("files", false);
    let policy = &world.fakes.policy;
    policy.declares_at(&judging, cache_on(stable(), Some("fake")));
    let landed = keyed_tool("tracker", Some("TRACKER"));
    let another = ToolTold {
        definition: Some(json!({
            "program": ["elsewhere"], "credentials": "value", "credential": "TOKEN",
        })),
        ..keyed_tool("tracker", Some("OTHER"))
    };
    let others = vec![another, keyed_tool("chat", Some("CHAT"))];
    telling(&it, vec![landed.clone()]);
    policy.tells_at(&judging, others.clone());
    policy.in_checkout(|checkout| checkout.tools = others);
    let held = ["CF_PRODUCTION", "CHAT", "OTHER", "TRACKER"];
    keyed(world, &it.target, &["CF_PRODUCTION"], &held);

    assert!(applied(world).unwrap().report.is_ok());

    let judged = policy.calls();
    let judged = judged.iter().any(|c| c.given["revision"] == json!(judging));
    assert!(judged, "the judging revision was never read");
    let calls = world.fakes.tools.calls();
    let opened: Vec<&Value> = calls
        .iter()
        .filter(|c| c.op == ToolsOp::Open)
        .map(|c| &c.given["tool"])
        .collect();
    assert_eq!(opened, [&json!(landed)]);
    let states = [("tracker", "started"), ("tracker", "succeeded")];
    assert_eq!(
        world.fakes.tools.told(),
        states.map(|(tool, state)| (tool.to_string(), state.to_string()))
    );
    assert_eq!(handed_to(world, "tracker"), ["TRACKER"]);
    let reads = world.fakes.credentials.reads();
    let names: Vec<String> = reads.iter().map(|r| r.names[0].to_string()).collect();
    assert_eq!(names, ["CF_PRODUCTION", "TRACKER"]);
}

// Requirement: A deploy starts once its version is judged

/// A head refused for its claims names no version that a tool may be told.
#[test]
fn tells_nothing_where_the_version_is_not_judged() {
    let it = applying_told();
    let another = stable_policy("another");
    let policy = &it.world.fakes.policy;
    policy.require(Audience::Channel(stable()), another);
    refused(applied(&it.world));
    assert_eq!(it.world.fakes.tools.calls(), []);
}

/// A required check that is missing refuses the move, and no tool hears of
/// it; with that check no longer required, the same move is told.
#[test]
fn tells_nothing_where_a_required_check_is_missing() {
    let it = moved_on_a_check();
    telling(&it, vec![tool("tracker")]);
    stable_requires(&it.world, &[TOOLS, "cli:test-e2e"]);
    let why = refused(applied(&it.world));
    assert!(matches!(why, Why::ChecksWanting { .. }), "{why:?}");
    assert_eq!(it.world.fakes.tools.calls(), []);

    stable_requires(&it.world, &[TOOLS]);
    applied(&it.world).unwrap();
    assert_eq!(told(&it.world), ["started", "succeeded"]);
}

// Requirement: A deploy succeeded once its report is recorded

/// Applied again, with its report held, there was no deploy.
#[test]
fn tells_nothing_where_the_version_runs_with_its_report_held() {
    let it = applying_told();
    applied(&it.world).unwrap();
    let before = it.world.fakes.tools.calls().len();
    assert!(!applied(&it.world).unwrap().applied);
    assert_eq!(it.world.fakes.tools.calls().len(), before);
}

/// The missing report made corrects a `failed` that an earlier apply told.
#[test]
fn tells_succeeded_alone_where_a_missing_report_is_made() {
    let it = applying_told();
    runs_the_head(&it);
    let applied = applied(&it.world).unwrap();
    assert!(!applied.applied && applied.report.is_ok(), "{applied:?}");
    assert_eq!(told(&it.world), ["succeeded"]);
}

// Requirement: A deploy that is refused or fails is told as failed

/// The target's own answer, the step and how it ended alone told.
#[test]
fn tells_failed_in_timbers_own_words_and_answers_the_targets() {
    let it = applying_told();
    let words = "401 for key-4f5a6b\r\u{1b}[31mred\nand a trace";
    let fault = Fault::Unreadable(words.into());
    it.target.fault(TargetOp::Apply, fault, Times::Once);
    let not = applied(&it.world).unwrap_err();
    assert!(not.to_string().contains(words), "{not}");
    assert_eq!(told(&it.world), ["started", "failed"]);
    let [why] = <[_; 1]>::try_from(why(&it.world)).unwrap();
    assert_eq!(why, "the target's apply did not finish (lib/cache)");
}

/// Between the judging and the target, a refusal is told with no
/// `started`.
#[test]
fn tells_failed_and_no_started_where_a_key_of_the_deploy_lacks() {
    let it = applying_told();
    keyed(&it.world, &it.target, &["CF_PRODUCTION"], &[]);
    let not = applied(&it.world).unwrap_err();
    assert!(not.to_string().contains("CF_PRODUCTION"), "{not}");
    assert_eq!(told(&it.world), ["failed"]);
    let keys = "the read of the deploy's keys did not finish (lib/cache)";
    assert_eq!(why(&it.world), [keys]);
}

/// Deployed, and the report not signed: the answer is made, and the tool
/// told why there is no report.
#[test]
fn tells_failed_where_the_deploy_signs_no_report() {
    let it = applying_told();
    let mut seams = it.world.fakes.seams();
    seams.targets.insert(
        fake(),
        Box::new(ReportsOther {
            inner: it.target.clone(),
            reports: it.first.clone(),
            silences: None,
        }),
    );
    let answer = applied_over(&it.world, &seams, &ask()).unwrap();
    assert!(answer.applied && answer.report.is_err(), "{answer:?}");
    assert_eq!(told(&it.world), ["started", "failed"]);
    let line = "the deploy ended with no recorded report (lib/cache)";
    assert_eq!(why(&it.world), [line]);
}

/// The stores of the fakes, each open after the first refused.
struct OpensOnce {
    inner: timber_fakes::FakeStores,
    opened: Cell<bool>,
}

impl Stores for OpensOnce {
    fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        if self.opened.replace(true) {
            return Err(SeamError::refused(store, Why::Said, Some(WORDS.into())));
        }
        self.inner.open(store)
    }

    fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        self.inner.cache_of(store)
    }

    fn open_for(&self, store: &Source, repository: &RepositoryName) -> SeamResult<Box<dyn Store>> {
        self.inner.open_for(store, repository)
    }
}

/// The version's store answered as the judging read it and not again after:
/// the refusal is the apply's answer, and told as any other step's.
#[test]
fn tells_failed_where_the_versions_store_does_not_open_again() {
    let it = applying_told();
    let mut seams = it.world.fakes.seams();
    let stores = OpensOnce {
        inner: it.world.fakes.stores.clone(),
        opened: Cell::new(false),
    };
    seams.stores = Box::new(stores);
    let not = applied_over(&it.world, &seams, &ask()).unwrap_err();
    assert!(not.to_string().contains(WORDS), "{not}");
    assert_eq!(ops(&it.target), [], "the target was asked");
    assert_eq!(told(&it.world), ["failed"]);
    let line = "the read of the version's store was refused (lib/cache)";
    assert_eq!(why(&it.world), [line]);
}

/// The version runs and its report counts once it is recorded, so a refused
/// attach is told as no failure and stands beside the report; the apply
/// that attaches the same report tells nothing.
#[test]
fn tells_succeeded_once_where_the_store_refuses_the_report() {
    let it = applying_told();
    refuses_the_attach(&it);
    let lost = applied(&it.world).unwrap();
    assert!(lost.report.is_ok());
    let not = lost.unattached.unwrap().to_string();
    assert!(lost.applied && not.contains(WORDS), "{not}");
    assert!(reports_on(&it.world, &it.second).is_empty());
    assert_eq!(told(&it.world), ["started", "succeeded"]);

    let again = applied(&it.world).unwrap();
    let kept = it.world.fakes.drive_store.reports_recorded();
    let [kept] = <[_; 1]>::try_from(kept).unwrap();
    assert_eq!(again.report, Ok(kept.envelope.digest()));
    assert_eq!(reports_on(&it.world, &it.second), [kept.envelope]);
    assert_eq!(signed(&it.world).len(), 1, "a report was signed twice");
    assert_eq!(told(&it.world), ["started", "succeeded"]);
}

/// The store of `it`'s version refusing its next attach.
fn refuses_the_attach(it: &Applying) {
    let fault = Fault::Refused(WORDS.into());
    let store = &it.world.fakes.store;
    store.fault(StoreOp::Attach, fault, Times::Once);
}

/// The step after `step` in the order of an apply, the first after none. It
/// names each step, so one that is added has its place here, and with it
/// its row in the table of ends.
fn step_after(step: Option<Step>) -> Option<Step> {
    match step {
        None => Some(Step::Store),
        Some(Step::Store) => Some(Step::Settings),
        Some(Step::Settings) => Some(Step::Desired),
        Some(Step::Desired) => Some(Step::Keys),
        Some(Step::Keys) => Some(Step::Files),
        Some(Step::Files) => Some(Step::Apply),
        Some(Step::Apply) => None,
    }
}

/// One end of an apply after its version is judged: what brings it about,
/// over a world of its own, and each state told, with why it failed.
struct End {
    is: &'static str,
    brought: fn(&Applying, &mut Seams),
    told: &'static [&'static str],
    why: Option<&'static str>,
}

/// `op` of `it`'s target not read, once.
fn unread(it: &Applying, op: TargetOp) {
    it.target
        .fault(op, Fault::Unreadable(WORDS.into()), Times::Once);
}

/// Every end after the judging, each told as its row says: one for each step
/// that can stop the apply, and one for each way that its report ends, for a
/// version just deployed and for one that ran already.
#[test]
fn tells_each_end_after_the_judging_by_its_row() {
    const NONE: &str = "the deploy ended with no recorded report (lib/cache)";
    let ends = [
        End {
            is: "the version's store does not open again",
            brought: |it, seams| {
                let inner = it.world.fakes.stores.clone();
                let opened = Cell::new(false);
                seams.stores = Box::new(OpensOnce { inner, opened });
            },
            told: &["failed"],
            why: Some("the read of the version's store was refused (lib/cache)"),
        },
        End {
            is: "the settings are not read",
            brought: |it, _| unread(it, TargetOp::Outputs),
            told: &["failed"],
            why: Some("the read of the target's settings did not finish (lib/cache)"),
        },
        End {
            is: "the target does not say what should run",
            brought: |it, _| unread(it, TargetOp::Desired),
            told: &["failed"],
            why: Some("the check of the channel's version did not finish (lib/cache)"),
        },
        End {
            is: "a key lacks",
            brought: |it, _| keyed(&it.world, &it.target, &["CF_PRODUCTION"], &[]),
            told: &["failed"],
            why: Some("the read of the deploy's keys did not finish (lib/cache)"),
        },
        End {
            is: "the version lacks a file",
            brought: |it, _| {
                let lacking = cache_of(json!({ "files": ["lib-new"] }));
                it.target.names_outputs("files", true);
                let world = &it.world;
                world.fakes.policy.declares_at(&world.head, lacking);
            },
            told: &["failed"],
            why: Some("the check of the version's files found something missing (lib/cache)"),
        },
        End {
            is: "the target's apply fails",
            brought: |it, _| unread(it, TargetOp::Apply),
            told: &["started", "failed"],
            why: Some("the target's apply did not finish (lib/cache)"),
        },
        End {
            is: "deployed, the target's report not read",
            brought: |it, _| unread(it, TargetOp::Report),
            told: &["started", "failed"],
            why: Some(NONE),
        },
        End {
            is: "deployed, the target's report naming another index",
            brought: |it, seams| {
                let inner = it.target.clone();
                let reports = it.first.clone();
                let silences = None;
                let other = ReportsOther {
                    inner,
                    reports,
                    silences,
                };
                seams.targets.insert(fake(), Box::new(other));
            },
            told: &["started", "failed"],
            why: Some(NONE),
        },
        End {
            is: "deployed, the signer refusing",
            brought: |it, _| {
                let fault = Fault::Refused(WORDS.into());
                let signer = &it.world.fakes.signer;
                signer.fault(SignerOp::Sign, fault, Times::Once);
            },
            told: &["started", "failed"],
            why: Some(NONE),
        },
        End {
            is: "deployed and signed, the drive store refusing the record",
            brought: |it, _| {
                let fault = Fault::Refused(WORDS.into());
                let drive_store = &it.world.fakes.drive_store;
                drive_store.fault_recording(Recording::Report, fault, Times::Once);
            },
            told: &["started", "failed"],
            why: Some(NONE),
        },
        End {
            is: "deployed and recorded, the attach refused",
            brought: |it, _| refuses_the_attach(it),
            told: &["started", "succeeded"],
            why: None,
        },
        End {
            is: "deployed, the report attached",
            brought: |_, _| {},
            told: &["started", "succeeded"],
            why: None,
        },
        End {
            is: "running already, a missing report signed",
            brought: |it, _| runs_the_head(it),
            told: &["succeeded"],
            why: None,
        },
        End {
            is: "running already, a missing report recorded and its attach refused",
            brought: |it, _| {
                runs_the_head(it);
                refuses_the_attach(it);
            },
            told: &["succeeded"],
            why: None,
        },
        End {
            is: "running already, its report held",
            brought: |it, _| drop(applied(&it.world).unwrap()),
            told: &[],
            why: None,
        },
        End {
            is: "running already, a recorded report attached",
            brought: |it, _| {
                refuses_the_attach(it);
                applied(&it.world).unwrap();
            },
            told: &[],
            why: None,
        },
        End {
            is: "running already, a recorded report's attach refused again",
            brought: |it, _| {
                refuses_the_attach(it);
                applied(&it.world).unwrap();
                refuses_the_attach(it);
            },
            told: &[],
            why: None,
        },
        End {
            is: "running already, no report made",
            brought: |it, _| {
                runs_the_head(it);
                unread(it, TargetOp::Report);
            },
            told: &[],
            why: None,
        },
    ];
    let mut step = step_after(None);
    while let Some(named) = step {
        let line = format!("{named} ");
        let has = |end: &End| end.why.is_some_and(|why| why.starts_with(&line));
        assert!(ends.iter().any(has), "no end is of {named}");
        step = step_after(step);
    }
    for end in ends {
        let it = applying_told();
        let mut seams = it.world.fakes.seams();
        (end.brought)(&it, &mut seams);
        let (states, whys) = (told(&it.world).len(), why(&it.world).len());
        let answer = applied_over(&it.world, &seams, &ask());
        let is = end.is;
        assert_eq!(told(&it.world)[states..], *end.told, "{is}: {answer:?}");
        assert_eq!(why(&it.world)[whys..], *end.why.as_slice(), "{is}");
    }
}

/// Where the version runs already, a report that cannot be made is no
/// deploy that failed.
#[test]
fn tells_no_failed_where_the_version_runs() {
    let it = applying_told();
    runs_the_head(&it);
    let fault = Fault::Unreadable("no signer".into());
    it.world
        .fakes
        .signer
        .fault(SignerOp::Sign, fault, Times::Once);
    assert!(applied(&it.world).unwrap().report.is_err());
    assert_eq!(it.world.fakes.tools.calls(), []);
}

// Requirement: No tool decides anything
// Requirement: The run names what a tool never took

/// The answer and the report are those of an apply that tells no tool, and
/// each state is tried and named.
#[test]
fn tells_a_tool_that_takes_nothing_and_answers_the_same() {
    let answer = |it: &Applying| {
        let answer = answer_json(&applied(&it.world));
        (answer, signed(&it.world))
    };
    let quiet = answer(&applying());
    let it = applying_told();
    it.world.fakes.tools.takes_nothing("tracker", "503");
    assert_eq!(answer(&it), quiet);
    assert_eq!(told(&it.world), ["started", "succeeded"]);
    let untold = it.world.fakes.tools.untold_lines();
    let named: Vec<_> = untold
        .iter()
        .map(|u| {
            (
                u.integration.as_str(),
                u.installation.to_string(),
                u.version.as_str(),
                u.state.as_ref().map(|s| s.as_str()),
                u.why.as_str(),
            )
        })
        .collect();
    let of = |state| {
        (
            "tracker",
            "lib/cache".to_string(),
            "0.2.0",
            Some(state),
            "503",
        )
    };
    assert_eq!(named, [of("started"), of("succeeded")]);
}

/// A tool that the binding tells nothing of the deploy is named once, and
/// told no state.
#[test]
fn tells_nothing_to_a_tool_the_binding_leaves_out() {
    let it = applying_told();
    let why = "the installation names no address";
    it.world.fakes.tools.leaves_out("tracker", why);
    assert!(applied(&it.world).unwrap().applied);
    assert!(told(&it.world).is_empty());
    let [untold] = <[Untold; 1]>::try_from(it.world.fakes.tools.untold_lines()).unwrap();
    assert_eq!((untold.state, untold.why.as_str()), (None, why));
}

/// The drive store is let go before each state is told, as before the
/// target's apply.
#[test]
fn tells_with_the_drive_store_let_go() {
    struct Told {
        inner: timber_fakes::FakeTools,
        seen: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    }
    struct Telling<'a>(Box<dyn timber_seams::Telling + 'a>, &'a Told);
    impl timber_seams::Tools for Told {
        fn run_gives_credential(
            &self,
            tool: &ToolTold,
            runs: Option<&AppliedBy>,
        ) -> SeamResult<Option<CredentialName>> {
            self.inner.run_gives_credential(tool, runs)
        }
        fn open(
            &self,
            tool: &ToolTold,
            deploy: &timber_seams::Deploy,
            key: &dyn Fn() -> Result<Given, String>,
        ) -> Result<Box<dyn timber_seams::Telling + '_>, String> {
            let telling = self.inner.open(tool, deploy, key)?;
            Ok(Box::new(Telling(telling, self)))
        }
        fn untold(&self, _: &Untold) {}
        fn before_unread(&self, _: &Untold) {}
    }
    impl timber_seams::Telling for Telling<'_> {
        fn tell(&mut self, state: &timber_seams::DeployState) -> Result<(), String> {
            self.1.seen.lock().unwrap().push(state.as_str().into());
            self.0.tell(state)
        }
    }
    let it = applying_told();
    let seen: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::default();
    let mut seams = it.world.fakes.seams();
    seams.drive_store = Box::new(LettingGo {
        store: it.world.fakes.drive_store.clone(),
        target: it.target.clone(),
        seen: std::sync::Arc::clone(&seen),
    });
    seams.tools = Box::new(Told {
        inner: it.world.fakes.tools.clone(),
        seen: std::sync::Arc::clone(&seen),
    });
    applied_over(&it.world, &seams, &ask()).unwrap();
    let seen = seen.lock().unwrap();
    for state in ["started", "succeeded"] {
        let at = seen.iter().position(|s| s == state).unwrap();
        assert!(seen[at - 1].starts_with("let go"), "{seen:?}");
    }
}

// Requirement: The key that tells a tool is no key of the deploy

/// `tool` told with a key: `credential` where its table names one.
fn keyed_tool(name: &str, credential: Option<&str>) -> ToolTold {
    ToolTold {
        credential: credential.map(|c| CredentialName::of(c).unwrap()),
        definition: Some(json!({
            "program": [name], "credentials": "value", "credential": "TOKEN",
        })),
        ..tool(name)
    }
}

/// The names of the keys that `integration`'s tool was handed.
fn handed_to(world: &World, integration: &str) -> Vec<String> {
    let handed = world.fakes.tools.handed(integration);
    handed.keys().map(ToString::to_string).collect()
}

/// The one line of what was not told, which names no state.
fn untold(world: &World) -> String {
    let lines = world.fakes.tools.untold_lines();
    let [line] = <[Untold; 1]>::try_from(lines).unwrap();
    assert_eq!(line.state, None);
    assert_eq!(line.integration.as_str(), "tracker");
    line.why
}

/// A reading of its own: the report names the deploy's key alone, and
/// neither the target nor the other tool is handed the tool's.
#[test]
fn tells_key_that_reaches_neither_the_report_nor_the_target() {
    let it = applying();
    let tools = vec![
        keyed_tool("chat", Some("CHAT")),
        keyed_tool("tracker", Some("TRACKER")),
    ];
    telling(&it, tools);
    let held = ["CF_PRODUCTION", "CHAT", "TRACKER"];
    keyed(&it.world, &it.target, &["CF_PRODUCTION"], &held);
    let answer = applied(&it.world);
    assert!(answer.as_ref().unwrap().report.is_ok(), "{answer:?}");
    let (_, fingerprint) = credential("CF_PRODUCTION");
    let body = &signed(&it.world)[0]["body"];
    assert_eq!(body["credentials"], json!({ "CF_PRODUCTION": fingerprint }));
    let handed: Vec<String> = it.target.handed().keys().map(ToString::to_string).collect();
    assert_eq!(handed, ["CF_PRODUCTION"]);
    assert_eq!(handed_to(&it.world, "tracker"), ["TRACKER"]);
    assert_eq!(handed_to(&it.world, "chat"), ["CHAT"]);
    let reads = it.world.fakes.credentials.reads();
    let names: Vec<String> = reads.iter().map(|r| r.names[0].to_string()).collect();
    assert_eq!(names, held);
    assert!(reads.iter().all(|r| r.place == reads[0].place), "{reads:?}");
    assert_eq!(reads.len(), 3, "a key was read for each state");
}

/// A program that takes no key has none read, whatever the policy says of
/// its keys.
#[test]
fn tells_key_less_program_with_no_read() {
    let it = applying_told();
    applied(&it.world).unwrap();
    assert!(it.world.fakes.credentials.reads().is_empty());
    assert_eq!(told(&it.world), ["started", "succeeded"]);
}

// Requirement: A missing key stops the telling alone

#[test]
fn tells_key_that_the_table_does_not_name() {
    let it = applying();
    telling(&it, vec![keyed_tool("tracker", None)]);
    assert!(applied(&it.world).unwrap().report.is_ok());
    assert!(told(&it.world).is_empty());
    let why = untold(&it.world);
    assert!(
        why.contains("[integrations.tracker]") && why.contains("credential"),
        "{why}"
    );
}

/// A tool that the binding tells nothing of this deploy is named with that
/// alone, whether or not its table names a key, and no key is read for it.
#[test]
fn tells_key_of_a_tool_left_out_is_neither_read_nor_named() {
    let why = "the installation names no address";
    for credential in [None, Some("TRACKER")] {
        let it = applying();
        telling(&it, vec![keyed_tool("tracker", credential)]);
        keyed(&it.world, &it.target, &[], &["TRACKER"]);
        it.world.fakes.tools.leaves_out("tracker", why);
        assert!(applied(&it.world).unwrap().report.is_ok());
        assert_eq!(untold(&it.world), why);
        assert!(it.world.fakes.credentials.reads().is_empty());
    }
}

/// With no `[secrets]`, with an address that is not the one kept, and with
/// a place that does not hold the key: the deploy succeeds, and one line
/// says which.
#[test]
fn tells_key_that_was_not_read_and_deploys() {
    type Set = fn(&World, &FakeTarget);
    let lacks: [(Set, &str); 3] = [
        (|_, _| {}, "[secrets]"),
        (
            |world, _| {
                names_store(world);
                world
                    .fakes
                    .kept
                    .keep("lib/cache", "vault://a.acme.dev/lib-cache");
            },
            "vault://a.acme.dev/lib-cache",
        ),
        (
            |world, target| keyed(world, target, &[], &[]),
            "holds no TRACKER",
        ),
    ];
    for (set, word) in lacks {
        let it = applying();
        telling(&it, vec![keyed_tool("tracker", Some("TRACKER"))]);
        set(&it.world, &it.target);
        let answer = applied(&it.world).unwrap();
        assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
        assert!(told(&it.world).is_empty());
        let why = untold(&it.world);
        assert!(why.contains("TRACKER") && why.contains(word), "{why}");
    }
}

/// timber's own `github` told of a deploy that `applied_by` runs.
fn told_by_github(applied_by: AppliedBy, definition: Option<Value>) -> Applying {
    let it = applying();
    if definition.is_none() {
        let tools = &it.world.fakes.tools;
        tools.credential_given_by("tracker", github_actions(), TOKEN);
    }
    let github = ToolTold {
        adapter: TargetProfile::new("github"),
        definition,
        ..keyed_tool("tracker", Some("DEPLOYS"))
    };
    telling(&it, vec![github]);
    let declared = DeclaredInstallation {
        applied_by: Some(applied_by),
        ..cache_on(stable(), Some("fake"))
    };
    it.world.fakes.policy.declares_at(&it.world.head, declared);
    keyed(&it.world, &it.target, &[], &["DEPLOYS", TOKEN]);
    it
}

/// In a job the token is the job's own, whatever the table names; on a
/// host it is the table's, and so it is for a repository's own `github`.
#[test]
fn tells_key_of_githubs_is_the_jobs_own_token_in_a_job() {
    let program = || Some(json!({ "program": ["ours"], "credentials": "path", "credential": "T" }));
    let kind = || AppliedBy::Kind("timber/apply".into());
    for (applied_by, definition, name) in [
        (github_actions(), None, TOKEN),
        (kind(), None, "DEPLOYS"),
        (github_actions(), program(), "DEPLOYS"),
    ] {
        let it = told_by_github(applied_by, definition);
        applied(&it.world).unwrap();
        assert_eq!(handed_to(&it.world, "tracker"), [name]);
        let reads = it.world.fakes.credentials.reads();
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].place.is_none(), name == TOKEN);
        assert_eq!(told(&it.world), ["started", "succeeded"]);
    }
}

// Requirement: The version that an apply hands over carries its issues

/// [`applying_told`] of a head whose commit's message is `message`.
fn applying_message(message: &str) -> Applying {
    let world = World::with_head(crate::world::POLICY, message);
    let it = applying_in(world, &crate::world::store().profile);
    telling(&it, vec![tool("tracker")]);
    it
}

/// The issues with the version that the target was asked to apply, and with
/// the one of each state that the tool was told, each as its JSON.
fn issues_handed(it: &Applying) -> Vec<Value> {
    let mut handed: Vec<Value> = it
        .target
        .calls()
        .iter()
        .filter(|c| c.op == TargetOp::Apply)
        .map(|c| c.given["version"]["issues"].clone())
        .collect();
    assert_eq!(handed.len(), 1);
    let tells = it.world.fakes.tools.calls();
    let tells = tells.iter().filter(|c| c.op == ToolsOp::Tell);
    handed.extend(tells.map(|c| c.given["deploy"]["version"]["issues"].clone()));
    assert_eq!(handed.len(), 3);
    handed
}

/// The commits that the publish of the head recorded.
fn noted(it: &Applying) -> timber_seams::NotesFrom {
    let publishes = it.world.fakes.drive_store.publishes_recorded();
    let publish = publishes.into_iter().find(|p| p.index == it.second);
    publish.unwrap().notes.unwrap().from
}

#[test]
fn issues_of_the_versions_commits_reach_the_target_and_each_tool() {
    let it = applying_message("feat: pay by card (SHOP-142)\n\nRefs: SHOP-9, SHOP-142");
    let answer = applied(&it.world).unwrap();
    assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
    for handed in issues_handed(&it) {
        assert_eq!(handed, json!({ "Ok": ["SHOP-9", "SHOP-142"] }));
    }
}

/// The recorded commits are read and no other: the head's own message names
/// an issue that the record leaves out.
#[test]
fn issues_are_those_of_the_commits_that_the_publish_recorded() {
    let it = applying_message("feat: pay by card (SHOP-142)");
    let earlier = timber_seams::NotesFrom {
        commits: vec![it.world.start.clone()],
        ..noted(&it)
    };
    it.world
        .fakes
        .drive_store
        .noted_from(&it.second, Some(earlier));
    applied(&it.world).unwrap();
    for handed in issues_handed(&it) {
        assert_eq!(handed, Value::Null);
    }
}

#[test]
fn issues_are_derived_again_where_no_record_names_the_commits() {
    let it = applying_message("feat: pay by card (SHOP-142)");
    it.world.fakes.drive_store.noted_from(&it.second, None);
    applied(&it.world).unwrap();
    for handed in issues_handed(&it) {
        assert_eq!(handed, json!({ "Ok": ["SHOP-142"] }));
    }
}

/// A commit that the history lacks is named in place of the issues, and the
/// apply answers as it does with the whole history.
#[test]
fn issues_of_a_commit_that_the_history_lacks_are_unread_and_stop_nothing() {
    let whole = applying_message("feat: pay by card (SHOP-142)");
    let expected = applied(&whole.world).unwrap();
    let it = applying_message("feat: pay by card (SHOP-142)");
    let lacks = Revision::new("0123456789abcdef0123456789abcdef01234567");
    let mut cut = noted(&it);
    cut.commits.push(lacks.clone());
    it.world.fakes.drive_store.noted_from(&it.second, Some(cut));
    let answer = applied(&it.world).unwrap();
    assert_eq!((answer.applied, &answer.report.is_ok()), (true, &true));
    assert_eq!(answer.version, expected.version);
    for handed in issues_handed(&it) {
        let unread = &handed["Err"]["unreadable"];
        assert_eq!(unread["what"], "the issues of lib 0.2.0");
        let said = unread["said"].as_str().unwrap();
        assert_eq!(said, format!("the history holds no commit {lacks}"));
    }
}

// Requirement: An apply hands over the version's proof

/// The verified version that a fake recorded as `given`.
fn verified(given: &Value) -> Verified {
    serde_json::from_value(given.clone()).expect("a verified version")
}

/// The version of each apply that the target was asked for, and then of each
/// state that the tool was told.
fn versions_handed(it: &Applying) -> Vec<Verified> {
    let asked = it.target.calls().into_iter();
    let asked = asked.filter(|c| c.op == TargetOp::Apply);
    let mut handed: Vec<Verified> = asked.map(|c| verified(&c.given["version"])).collect();
    let told = it.world.fakes.tools.calls().into_iter();
    let told = told.filter(|c| c.op == ToolsOp::Tell);
    handed.extend(told.map(|c| verified(&c.given["deploy"]["version"])));
    handed
}

/// The one proof that every version of `handed` carries.
fn one_proof(handed: &[Verified]) -> Proof {
    let first = handed.first().expect("a version handed over").proof();
    for version in handed {
        assert_eq!(version.proof(), first, "two proofs of one version");
    }
    first.expect("a proof was gathered").unwrap().clone()
}

/// The claims of `stable`'s chain, oldest first.
fn stables_chain(world: &World) -> Vec<Envelope> {
    let drive_store = &world.fakes.drive_store;
    drive_store.chain(&stable()).unwrap().claims
}

/// How many times a proof was gathered: the store was asked for its first
/// bytes, and then for those of each other digest once.
fn gathered(world: &World) -> usize {
    let calls = world.fakes.store.calls().into_iter();
    let asked: Vec<_> = calls
        .filter(|c| c.op == StoreOp::BytesOf)
        .map(|c| c.given)
        .collect();
    let first = asked.first();
    asked.iter().filter(|one| Some(*one) == first).count()
}

/// `cache` runs 0.1.0, which `stable` came back to before 0.2.0: the one
/// proof holds the move to it and the head's own, and none before, with the
/// head's index and the claims beside it and its artifacts.
#[test]
fn proof_reaches_the_target_and_each_tool_with_the_version() {
    let it = applying_told();
    for (version, after) in [("0.1.0", 60), ("0.2.0", 120)] {
        let to = To::Version(Version::new(version));
        promoted_by_chuck(&it.world, "lib", stable().name, to, AT + after);
    }
    let store = &it.world.fakes.store;
    let mut claims = store.claims_of(&it.second).unwrap();
    let timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta)) =
        store.read(&it.second).unwrap()
    else {
        panic!("{} is no index", it.second)
    };
    for artifact in meta.artifacts() {
        claims.extend(store.claims_of(&artifact.digest).unwrap());
    }
    let mut once = std::collections::BTreeSet::new();
    claims.retain(|claim| once.insert(claim.digest()));
    let answer = applied_after(&it, 180).unwrap();
    assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
    let handed = versions_handed(&it);
    assert_eq!(handed.len(), 3, "one apply and two states: {handed:?}");
    let proof = one_proof(&handed);
    let indexes: Vec<&Digest> = proof.indexes.keys().collect();
    assert_eq!(indexes, [&it.second]);
    assert_eq!(Digest::of(&proof.indexes[&it.second].0), it.second);
    assert_eq!(proof.claims, claims);
    let chain = stables_chain(&it.world);
    assert_eq!((chain.len(), &proof.moves[..]), (3, &chain[1..]));
    assert_eq!(gathered(&it.world), 1, "gathered more than once");
}

/// The tool remembers a move from before what runs, as one that stopped
/// between its deploy and its record does: the proof goes back to it.
#[test]
fn proof_goes_back_to_the_move_that_the_deploy_tool_last_took() {
    let it = applying_told();
    for (version, after) in [("0.1.0", 60), ("0.2.0", 120)] {
        let to = To::Version(Version::new(version));
        promoted_by_chuck(&it.world, "lib", stable().name, to, AT + after);
    }
    let chain = stables_chain(&it.world);
    it.target.took(&cache(), chain[0].payload_digest());
    applied_after(&it, 180).unwrap();
    assert_eq!(one_proof(&versions_handed(&it)).moves, chain);
}

/// Where the target cannot say what runs, no move is known to begin with.
#[test]
fn proof_holds_every_move_where_what_runs_cannot_be_read() {
    let it = applying_told();
    for (version, after) in [("0.1.0", 60), ("0.2.0", 120)] {
        let to = To::Version(Version::new(version));
        promoted_by_chuck(&it.world, "lib", stable().name, to, AT + after);
    }
    unread(&it, TargetOp::Current);
    let answer = applied_after(&it, 180).unwrap();
    assert!(answer.applied && answer.current.is_err(), "{answer:?}");
    let chain = stables_chain(&it.world);
    assert_eq!(chain.len(), 3);
    assert_eq!(one_proof(&versions_handed(&it)).moves, chain);
}

// Requirement: A proof that cannot be read stops no apply by itself

/// The store's words stand in the proof's place, and the target that needs
/// no proof deploys the version.
#[test]
fn proof_not_read_stops_no_apply_and_is_handed_over_as_that_answer() {
    let it = applying_told();
    let fault = Fault::Unreadable(WORDS.into());
    let store = &it.world.fakes.store;
    store.fault(StoreOp::BytesOf, fault, Times::Once);
    let answer = applied(&it.world).unwrap();
    assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
    assert_eq!(told(&it.world), ["started", "succeeded"]);
    let handed = versions_handed(&it);
    assert_eq!(handed.len(), 3);
    for version in handed {
        let Some(Err(SeamError::Unreadable(not))) = version.proof() else {
            panic!("handed over with {:?}", version.proof())
        };
        assert_eq!(not.said.as_deref(), Some(WORDS));
    }
}

/// An installation that runs the head has nothing handed over, so the store
/// is asked for no bytes, and what a tool is told of its report has no proof.
#[test]
fn proof_is_not_gathered_where_the_version_runs() {
    let it = applying_told();
    runs_the_head(&it);
    let answer = applied(&it.world).unwrap();
    assert!(!answer.applied && answer.report.is_ok(), "{answer:?}");
    assert_eq!(gathered(&it.world), 0);
    let handed = versions_handed(&it);
    assert_eq!(handed.len(), 1, "one state: {handed:?}");
    assert_eq!(handed[0].proof(), None);
}

// Requirement: An apply hands over every move of the channel

/// `stable` moved to 0.2.0, back to 0.1.0 and to 0.2.0 again.
fn moved_away_and_back(it: &Applying) -> Vec<Envelope> {
    for (version, after) in [("0.1.0", 60), ("0.2.0", 120)] {
        let to = To::Version(Version::new(version));
        promoted_by_chuck(&it.world, "lib", stable().name, to, AT + after);
    }
    stables_chain(&it.world)
}

/// `cache` runs 0.1.0, so the proof's own moves begin with the second one.
#[test]
fn apply_moves_are_every_one_whatever_runs() {
    let it = applying_told();
    let chain = moved_away_and_back(&it);
    applied_after(&it, 180).unwrap();
    let handed = versions_handed(&it);
    assert_eq!((chain.len(), handed[0].moves()), (3, &chain[..]));
    assert_eq!(one_proof(&handed).moves, chain[1..]);
}

// Requirement: A target that keeps the moves is handed the version that runs

/// The version of each time that the target was handed the moves of what it
/// runs already.
fn versions_kept(it: &Applying) -> Vec<Verified> {
    let asked = it.target.calls().into_iter();
    let asked = asked.filter(|c| c.op == TargetOp::KeepMoves);
    asked.map(|c| verified(&c.given["version"])).collect()
}

/// The channel moved away and back with no apply between. The report of the
/// first apply is held, so nothing is told of the second one.
#[test]
fn apply_moves_reach_a_target_that_keeps_them_for_a_version_that_runs() {
    let it = applying_told();
    it.target.keeps_moves();
    applied(&it.world).unwrap();
    assert_eq!(
        versions_kept(&it),
        [],
        "an apply hands the moves over itself"
    );
    let told_before = told(&it.world);
    let chain = moved_away_and_back(&it);
    let answer = applied_after(&it, 180).unwrap();
    assert!(!answer.applied && answer.report.is_ok(), "{answer:?}");
    let kept = versions_kept(&it);
    assert_eq!(kept.len(), 1);
    assert_eq!((chain.len(), kept[0].moves()), (3, &chain[..]));
    let proof = kept[0].proof().expect("a proof was gathered").unwrap();
    assert!(proof.indexes.contains_key(&it.second));
    let applies = it.target.calls().into_iter();
    let applies = applies.filter(|c| c.op == TargetOp::Apply).count();
    assert_eq!((applies, told(&it.world)), (1, told_before));
}

#[test]
fn apply_moves_that_a_target_cannot_keep_stand_in_the_reports_place() {
    let it = applying_told();
    it.target.keeps_moves();
    runs_the_head(&it);
    unread(&it, TargetOp::KeepMoves);
    let before = signed(&it.world);
    let answer = applied(&it.world).unwrap();
    assert!(!answer.applied, "{answer:?}");
    for not in [answer.running.err(), answer.report.err()] {
        let Some(SeamError::Unreadable(not)) = not else {
            panic!("answered {not:?}")
        };
        assert_eq!(not.said.as_deref(), Some(WORDS));
    }
    assert_eq!(signed(&it.world), before, "a report was signed");
    assert_eq!(told(&it.world), Vec::<String>::new());
}

#[test]
fn apply_moves_are_handed_to_no_other_target_whose_version_runs() {
    let it = applying_told();
    runs_the_head(&it);
    applied(&it.world).unwrap();
    assert_eq!((versions_kept(&it), gathered(&it.world)), (vec![], 0));
}

/// An apply that ends before the proof tells its end with none.
#[test]
fn proof_is_none_where_the_apply_ends_before_it() {
    let it = applying_told();
    unread(&it, TargetOp::Desired);
    applied(&it.world).unwrap_err();
    assert_eq!(gathered(&it.world), 0);
    let handed = versions_handed(&it);
    assert_eq!(handed.len(), 1, "one state: {handed:?}");
    assert_eq!(handed[0].proof(), None);
}

/// The channel moves back to 0.1.0 and forward again while the person
/// reads: the version handed over has a proof gathered anew, which ends with
/// the move that it was judged by.
#[test]
fn proof_is_gathered_anew_where_the_channel_moved_while_a_person_decides() {
    let it = applying_told();
    let (answer, times) = asked_of(&it.world, |before, _| {
        if before == 0 {
            for (version, after) in [("0.1.0", 1), ("0.2.0", 2)] {
                promote_to(&it.world, To::Version(Version::new(version)), AT + after);
            }
        }
        Some(YES_AT)
    });
    assert!(matches!(answer, Ok(Answered::Applied(_))), "{answer:?}");
    assert_eq!((times, gathered(&it.world)), (2, 2));
    let proof = one_proof(&versions_handed(&it));
    let chain = stables_chain(&it.world);
    assert_eq!((chain.len(), &proof.moves[..]), (3, &chain[1..]));
}

// Requirement: A deploy carries its move's number

/// The numbers of the moves that the tool was told of, one for each state.
fn numbers(it: &Applying) -> Vec<u64> {
    let tells = it.world.fakes.tools.calls().into_iter();
    let tells = tells.filter(|c| c.op == ToolsOp::Tell);
    tells
        .map(|c| c.given["deploy"]["number"].as_u64().unwrap())
        .collect()
}

/// A channel moved to a version, back and to it again: each move has its own
/// number, and the third deployed twice has one.
#[test]
fn tells_number_of_the_move_in_its_channels_chain() {
    let it = applying_told();
    applied(&it.world).unwrap();
    assert_eq!(numbers(&it), [1, 1]);
    moved_and_applied(&it, "0.1.0", 60).unwrap();
    assert_eq!(numbers(&it), [1, 1, 2, 2, 2]);
    let fault = Fault::Unreadable("no such stage".into());
    it.target.fault(TargetOp::Apply, fault, Times::Once);
    assert!(moved_and_applied(&it, "0.2.0", 120).is_err());
    applied_after(&it, 180).unwrap();
    assert_eq!(numbers(&it), [1, 1, 2, 2, 2, 3, 3, 3, 3, 3]);
}

// Requirement: A tool's program is told that the version before is inactive

/// Each state that the tools were told, with the version that it is of: the
/// one before for `inactive`, and the deploy's for any other.
fn told_of(world: &World) -> Vec<(String, String)> {
    let calls = world.fakes.tools.calls().into_iter();
    let tells = calls.filter(|c| c.op == ToolsOp::Tell).map(|c| c.given);
    let text = |value: &Value| value.as_str().unwrap().to_string();
    tells
        .map(|given| {
            let state = text(&given["state"]["state"]);
            let version = match state.as_str() {
                "inactive" => &given["state"]["before"]["version"],
                _ => &given["deploy"]["version"]["version"],
            };
            (state, text(version))
        })
        .collect()
}

/// What [`told_of`] answers for `told`.
fn states(told: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = told.iter().map(|(s, v)| (s.to_string(), v.to_string()));
    owned.collect()
}

/// `stable` moved to `version`, `after` seconds past its first move, and
/// applied as long past the first apply.
fn moved_and_applied(it: &Applying, version: &str, after: u64) -> SeamResult<Applied> {
    let to = To::Version(Version::new(version));
    promoted_by_chuck(&it.world, "lib", stable().name, to, AT + after);
    applied_after(it, after)
}

/// The apply asked `after` seconds past the first.
fn applied_after(it: &Applying, after: u64) -> SeamResult<Applied> {
    let ask = ApplyAsk {
        at: APPLIED_AT + after,
        ..ask()
    };
    applied_over(&it.world, &it.world.fakes.seams(), &ask)
}

/// A report that `cache` ran 0.1.0 from `channel` before the first apply,
/// signed as `signer` and recorded.
pub(crate) fn ran_the_first(it: &Applying, channel: &str, signer: &str) {
    let claim = Reported {
        installation: cache(),
        component: ComponentName::new("lib"),
        channel: ChannelName::new(channel),
        version: Version::new("0.1.0"),
        index: it.first.clone(),
        runs: it.first.clone(),
        converged_at: timber_seams::utc(AT),
        at: AT,
        credentials: Default::default(),
    }
    .claim(it.world.start.clone());
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let envelope = theirs.sign(&claim, &SignerId::new(signer)).unwrap();
    let report = timber_seams::Record::Report(timber_seams::InstallationReport {
        installation: cache(),
        component: ComponentName::new("lib"),
        channel: ChannelName::new(channel),
        index: it.first.clone(),
        envelope,
    });
    it.world.fakes.drive_store.record(&report).unwrap();
}

/// None at the first deploy; then, back and forth, of the version that each
/// deploy replaced, told last and with the deploy that replaced it.
#[test]
fn tells_inactive_of_the_version_before_and_none_at_a_first_deploy() {
    let it = applying_told();
    applied(&it.world).unwrap();
    let mut all = states(&[("started", "0.2.0"), ("succeeded", "0.2.0")]);
    assert_eq!(told_of(&it.world), all);
    for (version, before, index, after) in [
        ("0.1.0", "0.2.0", &it.second, 60),
        ("0.2.0", "0.1.0", &it.first, 120),
    ] {
        assert!(moved_and_applied(&it, version, after).unwrap().applied);
        all.extend(states(&[
            ("started", version),
            ("succeeded", version),
            ("inactive", before),
        ]));
        assert_eq!(told_of(&it.world), all);
        let last = it.world.fakes.tools.calls().pop().unwrap().given;
        assert_eq!(last["deploy"]["version"]["version"], version);
        let told = &last["state"]["before"];
        assert_eq!(told["index"], index.as_str());
        assert_eq!(told["tag"], format!("lib-v{before}"));
    }
    assert_eq!(it.world.fakes.tools.untold_lines(), []);
}

/// Applied again with its report held, and deployed again where something
/// else had changed what runs.
#[test]
fn tells_inactive_never_for_the_same_version_again() {
    let it = applying_told();
    ran_the_first(&it, "stable", GATE);
    applied(&it.world).unwrap();
    let mut all = states(&[
        ("started", "0.2.0"),
        ("succeeded", "0.2.0"),
        ("inactive", "0.1.0"),
    ]);
    assert_eq!(told_of(&it.world), all);
    assert!(!applied_after(&it, 60).unwrap().applied);
    assert_eq!(told_of(&it.world), all);
    let running = Running {
        digest: it.first.clone(),
        converged_at: "2026-01-01T00:00:00Z".into(),
        note: None,
    };
    it.target.runs(&cache(), running);
    assert!(applied_after(&it, 120).unwrap().applied);
    all.extend(states(&[("started", "0.2.0"), ("succeeded", "0.2.0")]));
    assert_eq!(told_of(&it.world), all);
}

/// A deploy that fails tells none, and the next that succeeds tells of the
/// version that ran, whether the target failed or no report was recorded.
#[test]
fn tells_inactive_after_succeeded_alone() {
    let fails: [fn(&Applying); 2] = [
        |it| unread(it, TargetOp::Apply),
        |it| {
            let fault = Fault::Refused(WORDS.into());
            let drive_store = &it.world.fakes.drive_store;
            drive_store.fault_recording(Recording::Report, fault, Times::Once);
        },
    ];
    for fail in fails {
        let it = applying_told();
        ran_the_first(&it, "stable", GATE);
        fail(&it);
        drop(applied(&it.world));
        let failed = states(&[("started", "0.2.0"), ("failed", "0.2.0")]);
        assert_eq!(told_of(&it.world), failed);
        applied_after(&it, 60).unwrap();
        let told = told_of(&it.world);
        let end = states(&[("succeeded", "0.2.0"), ("inactive", "0.1.0")]);
        assert_eq!(told[told.len() - 2..], end);
    }
}

/// A report from another channel, and one that no signer of the policy's
/// made, name no version before.
#[test]
fn tells_inactive_by_a_counted_report_of_the_same_channel_alone() {
    for (channel, signer, tells) in [
        ("stable", GATE, true),
        ("beta", GATE, false),
        ("stable", REBUILD, false),
    ] {
        let it = applying_told();
        ran_the_first(&it, channel, signer);
        applied(&it.world).unwrap();
        let inactive = told(&it.world).contains(&"inactive".to_string());
        assert_eq!(inactive, tells, "{channel}, signed as {signer}");
    }
}

/// The issues are the version's before, and not the new one's.
#[test]
fn tells_inactive_with_the_issues_of_the_version_before() {
    let it = applying_message("feat: pay by card (SHOP-142)");
    applied(&it.world).unwrap();
    moved_and_applied(&it, "0.1.0", 60).unwrap();
    let last = it.world.fakes.tools.calls().pop().unwrap().given;
    assert_eq!(last["state"]["before"]["version"], "0.2.0");
    let issues = &last["state"]["before"]["issues"];
    assert_eq!(*issues, json!({ "Ok": ["SHOP-142"] }));
}

/// A tool that timber's own code tells is told none, and nothing is said.
#[test]
fn tells_inactive_to_a_repositorys_own_program_alone() {
    let it = applying();
    keyed(&it.world, &it.target, &[], &["GITHUB"]);
    let github = ToolTold {
        definition: None,
        ..keyed_tool("github", Some("GITHUB"))
    };
    telling(&it, vec![github, tool("tracker")]);
    ran_the_first(&it, "stable", GATE);
    applied(&it.world).unwrap();
    let told = it.world.fakes.tools.told();
    let to = told.iter().filter(|(_, state)| state == "inactive");
    let to: Vec<&str> = to.map(|(tool, _)| tool.as_str()).collect();
    assert_eq!(to, ["tracker"]);
    assert_eq!(it.world.fakes.tools.untold_lines(), []);
}

// Requirement: An inactive that was not told changes no deploy

#[test]
fn tells_inactive_to_a_tool_that_does_not_take_it_and_answers_the_same() {
    let it = applying_told();
    ran_the_first(&it, "stable", GATE);
    it.world.fakes.tools.takes_nothing("tracker", "503");
    let answer = applied(&it.world).unwrap();
    assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
    let last = it.world.fakes.tools.untold_lines().pop().unwrap();
    let Some(timber_seams::DeployState::Inactive { before }) = &last.state else {
        panic!("{last:?}")
    };
    assert_eq!(before.version.as_str(), "0.1.0");
    assert_eq!(last.why, "503");
}

/// The run is told that no one knows which version was replaced, with the
/// drive store's words.
#[test]
fn tells_inactive_of_none_where_the_reports_cannot_be_read() {
    let it = applying_told();
    ran_the_first(&it, "stable", GATE);
    let fault = Fault::Unreadable("the drive store is away".into());
    let drive_store = &it.world.fakes.drive_store;
    drive_store.fault(DriveStoreOp::Reports, fault, Times::Once);
    let answer = applied(&it.world).unwrap();
    assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
    assert_eq!(told(&it.world), ["started", "succeeded"]);
    let [line] = <[Untold; 1]>::try_from(it.world.fakes.tools.befores_unread()).unwrap();
    assert_eq!(line.version.as_str(), "0.2.0");
    assert_eq!(it.world.fakes.tools.untold_lines(), []);
    assert!(line.why.contains("the drive store is away"), "{}", line.why);
}

// Requirement: A target's report may hold a note

/// The note is answered with what runs, and the report claim is the one of
/// an apply with none, byte for byte.
#[test]
fn note_is_answered_with_what_runs_and_signed_by_no_claim() {
    let answered = |note: Option<&str>| {
        let it = applying();
        if let Some(note) = note {
            it.target.note(&cache(), note);
        }
        let answer = applied(&it.world).unwrap();
        let running = answer.running.clone().unwrap();
        assert_eq!(running.note.as_deref(), note);
        let shown = answer_json(&Ok(answer.clone()));
        let held = &shown["value"]["running"]["value"];
        assert_eq!(held.get("note"), note.map(|note| json!(note)).as_ref());
        let reports = it.world.fakes.drive_store.reports_recorded();
        let [report] = reports.as_slice() else {
            panic!("recorded {reports:?}")
        };
        Claim::from_envelope(&report.envelope).unwrap()
    };
    let with = answered(Some("not sent to Jira"));
    assert!(!json!(with).to_string().contains("not sent"));
    assert_eq!(with, answered(None));
}

// Requirement: Apply runs a person's move only once it counts for good;
// A gate counts a person's move only once it counts for good

/// The digest of the move at the head of `stable`'s chain.
fn head_of(world: &World) -> Digest {
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    chain.last().expect("stable has a head").digest()
}

/// `chuck`'s move, which no head in the ledger holds: refused naming the
/// move and the store's head it waits for, the target asked nothing and the
/// refusal recorded; and once a head that holds it entered, the same apply
/// hands the target the version and names the ledger's entry.
#[test]
fn a_head_that_waits_is_refused_and_applied_once_it_counts_for_good() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    let act = head_of(&world);
    world.fakes.keys.stands(&act, Standing::Waits);
    let answer = applied(&world);
    let words = answer.as_ref().unwrap_err().to_string();
    match refused(answer) {
        Why::ActWaits {
            signer,
            act: named,
            store,
            ..
        } => {
            assert_eq!((signer, named), (SignerId::new(CHUCK), act.clone()));
            assert!(words.contains(&store), "{words}");
        }
        other => panic!("refused for {other:?}"),
    }
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].act, timber_seams::Act::Apply);
    assert_eq!(refusals[0].words, words);

    world
        .fakes
        .keys
        .stands(&act, Standing::ForGood { entry: 31 });
    let applied = applied(&world).expect("the apply answered");
    assert_eq!(applied.index, second);
    assert_eq!(
        applied.stands.map(|s| s.standing),
        Some(Standing::ForGood { entry: 31 })
    );
    assert!(ops(&target).contains(&TargetOp::Apply));
}

/// `chuck`'s move whose key was revoked before any head held it: refused
/// naming `chuck`, the key's fingerprint and the revocation's entry.
#[test]
fn a_head_whose_key_was_revoked_first_is_refused_naming_the_entry() {
    let Applying { world, target, .. } = applying();
    world
        .fakes
        .keys
        .stands(&head_of(&world), Standing::Revoked { entry: 28 });
    assert_eq!(
        refused(applied(&world)),
        Why::KeyRevoked {
            signer: SignerId::new(CHUCK),
            key: timber_core::domain::fingerprint(&timber_fakes::person(MEMBER).key),
            entry: 28,
        }
    );
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
}

/// A host with no ledger of the pinned domain: a person's head is
/// unreadable there, and the policy's own move is applied with the keys'
/// seam asked nothing.
#[test]
fn the_policys_head_is_applied_where_no_ledger_can_be_read() {
    let Applying {
        world,
        target,
        first,
        second,
    } = applying();
    let asked = |world: &World| world.fakes.keys.calls().len();
    world.fakes.keys.fault(
        timber_fakes::KeysOp::Standing,
        Fault::Unreadable("this host holds no ledger".into()),
        Times::Once,
    );
    assert!(matches!(applied(&world), Err(SeamError::Unreadable(_))));
    assert_eq!(ops(&target), Vec::<TargetOp>::new(), "the target was asked");
    stable_follows_publishes(&world);
    head_moved_in(
        &world,
        crate::world::HOST,
        &world.main,
        (
            timber_seams::Asker::Ci,
            Some(timber_seams::Cause::Publish {
                revision: world.start.clone(),
                index: first.clone(),
            }),
        ),
        ("0.2.0", &second),
        ("0.1.0", &first),
    );
    let before = asked(&world);
    let applied = applied(&world).expect("the apply answered");
    assert_eq!((applied.index, applied.stands), (first, None));
    assert_eq!(asked(&world), before, "the policy's move asked a ledger");
}

/// [`applying`], `stable` following each publish and moved to 0.1.0 by the
/// key of the computer `gate`, which the pinned domain's ledger holds for a
/// principal of `kind` from its entry 12.
fn moved_by_a_computers_key(kind: PrincipalKind) -> (Applying, timber_seams::Member) {
    let applying = applying();
    let (world, listed) = (&applying.world, gate().id);
    let held = timber_fakes::person(MEMBER);
    stable_follows_publishes(world);
    world.fakes.signer.by_key(&listed);
    world.fakes.signer.lists(&listed, held.key.as_str());
    let domain = acme().domain;
    world.fakes.policy.pins("acme", domain.clone());
    world.fakes.keys.holds_as(&domain, &held, kind, 12);
    let cause = timber_seams::Cause::Publish {
        revision: world.start.clone(),
        index: applying.first.clone(),
    };
    head_moved_under(
        world,
        &world.head.clone(),
        listed.as_str(),
        None,
        (timber_seams::Asker::Ci, Some(cause)),
        ("0.2.0", &applying.second),
        ("0.1.0", &applying.first),
    );
    (applying, held)
}

/// The command that a refusal of the policy's move to 0.1.0 names.
const ANEW: &str = "`timber follow 0.1.0 --component lib`";

/// A computer's key that an `ssh` line lists moved the channel, and the
/// pinned domain's ledger holds that key: held for a person it is refused
/// naming the person and how another signer moves the channel anew, and the
/// target is asked nothing; held for a machine, the policy's word stands.
#[test]
fn a_key_that_the_ledger_holds_for_a_person_signs_no_move_of_the_policy() {
    for kind in [PrincipalKind::Owner, PrincipalKind::Member] {
        let (it, _) = moved_by_a_computers_key(kind);
        match applied(&it.world) {
            Err(SeamError::Refused(not)) => {
                let said = not.said.unwrap_or_default();
                assert!(said.contains(MEMBER), "{said}");
                assert!(said.contains(&format!("the {kind}")), "{said}");
                assert!(said.contains(ANEW), "{said}");
            }
            other => panic!("a person's key moved the channel as a computer's: {other:?}"),
        }
        assert_eq!(
            ops(&it.target),
            Vec::<TargetOp>::new(),
            "the target was asked"
        );
    }
    let (it, _) = moved_by_a_computers_key(PrincipalKind::Machine);
    let answer = applied(&it.world);
    assert!(answer.is_ok(), "{answer:?}");
}

/// A host that holds no ledger of the pinned domain takes the policy's word
/// and warns that a revocation can't be seen; one whose ledger can't be read
/// is unreadable, and the target is asked nothing.
#[test]
fn a_host_with_no_copy_of_the_ledger_says_that_a_revocation_cannot_be_seen() {
    let (it, _) = moved_by_a_computers_key(PrincipalKind::Machine);
    let another = Digest::of(b"another domain's first entry");
    it.world.fakes.policy.pins("acme", another.clone());
    let seams = it.world.fakes.seams();
    let answer = apply(&seams, &it.world.history(), &ask());
    assert!(answer.is_ok(), "{answer:?}");
    let warned = seams.heads.warnings();
    assert!(
        warned
            .iter()
            .any(|w| w.contains("can't be seen") && w.contains(another.as_str())),
        "{warned:?}"
    );

    let (it, _) = moved_by_a_computers_key(PrincipalKind::Machine);
    it.world.fakes.keys.fault(
        timber_fakes::KeysOp::Holder,
        Fault::Unreadable("the ledger's head is refused".into()),
        Times::UntilHealed,
    );
    let answer = applied(&it.world);
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    assert_eq!(
        ops(&it.target),
        Vec::<TargetOp>::new(),
        "the target was asked"
    );
}

/// The computer's key was revoked after it moved the channel: the move is
/// applied where a head of the store's own tree holds it before the
/// revocation, and is refused where none does, naming the revocation and how
/// another signer moves the channel anew.
#[test]
fn an_earlier_move_by_a_revoked_key_counts_only_by_a_head_before_the_revocation() {
    for (entry, own, counts) in [
        (Some(20), true, true),
        (Some(20), false, false),
        (Some(30), true, false),
        (None, true, false),
    ] {
        let (it, held) = moved_by_a_computers_key(PrincipalKind::Machine);
        let (world, domain) = (&it.world, acme().domain);
        world.fakes.keys.revokes(&domain, &held.key, 28);
        let tree = world.fakes.drive_store.tree().unwrap();
        let root = if own {
            tree.root
        } else {
            timber_seams::domain::Root::new("another tree's root")
        };
        let heads = entry.map(|entry| timber_seams::keys::HeldHead {
            entry,
            size: tree.size,
            root,
            unlisted: None,
        });
        world
            .fakes
            .keys
            .holds_heads(&domain, heads.into_iter().collect());
        let answer = applied(world);
        if counts {
            assert!(answer.is_ok(), "{answer:?}");
            continue;
        }
        match answer {
            Err(SeamError::Refused(not)) => {
                assert!(
                    matches!(not.why, Why::KeyRevoked { entry: 28, .. }),
                    "{:?}",
                    not.why
                );
                let said = not.said.unwrap_or_default();
                assert!(said.contains(ANEW), "{said}");
            }
            other => panic!("a revoked key's move answered {other:?}"),
        }
        assert_eq!(
            ops(&it.target),
            Vec::<TargetOp>::new(),
            "the target was asked"
        );
    }
}

// Requirement: Apply asks once every check passed

/// `cache` applied, `question` asked with how many times it was before.
fn asked_of(
    world: &World,
    question: impl FnMut(usize, &ApplyShown) -> Option<u64>,
) -> (SeamResult<Answered>, usize) {
    asked_over(world, &world.fakes.seams(), question)
}

/// [`asked_of`] over `seams`.
fn asked_over(
    world: &World,
    seams: &timber_seams::Seams,
    mut question: impl FnMut(usize, &ApplyShown) -> Option<u64>,
) -> (SeamResult<Answered>, usize) {
    let (answer, times, _) = asked_and_said(world, seams, &mut question);
    (answer, times)
}

/// [`asked_over`], and as of when the policy of the answer is known.
fn asked_and_said(
    world: &World,
    seams: &timber_seams::Seams,
    question: &mut dyn FnMut(usize, &ApplyShown) -> Option<u64>,
) -> (SeamResult<Answered>, usize, Option<AsOf>) {
    let (mut times, mut as_of) = (0, None);
    let history = world.history();
    let answer = apply_asking(
        seams,
        &history,
        &ask(),
        Yes::Typed,
        &mut as_of,
        &mut |shown| {
            times += 1;
            question(times - 1, shown)
        },
    );
    (answer, times, as_of)
}

/// The moment a person says yes at.
const YES_AT: u64 = APPLIED_AT + 300;

fn changed(shown: &ApplyShown) -> Vec<(bool, &str)> {
    let PolicyShown::Changed(lines) = &shown.policy else {
        panic!("no changed lines: {:?}", shown.policy)
    };
    lines.iter().map(|l| (l.added, l.text.as_str())).collect()
}

/// The policy that is counted names another approver while the person
/// answers: the head is checked whole again after the yes, and the target is
/// handed nothing.
#[test]
fn a_head_that_counts_no_more_after_the_yes_is_refused() {
    let Applying { world, target, .. } = applying();
    let approver_gone = || {
        let Required::Channel {
            claims,
            promotes_from,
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
                promotes_from,
                promoted_by,
                approvers: Approvers::NoneNamed(vec![crate::world::alice()]),
            },
        );
    };
    let (answer, times) = asked_of(&world, |_, _| {
        approver_gone();
        Some(YES_AT)
    });
    assert_eq!(times, 1);
    let Err(SeamError::Refused(refused)) = answer else {
        panic!("the apply answered {answer:?}, not refused")
    };
    assert!(
        matches!(refused.why, Why::NotApprover { .. }),
        "{refused:?}"
    );
    assert!(!ops(&target).contains(&TargetOp::Apply));
}

/// The target is handed nothing before the yes, the drive store is let go
/// for the wait, and the report is of the moment of the yes.
#[test]
fn a_question_is_asked_after_every_check_and_before_the_target_is_handed_anything() {
    let it = applying();
    ran_the_first(&it, "stable", GATE);
    let Applying {
        world,
        target,
        second,
        ..
    } = it;
    let (start, head) = (&world.start, &world.head);
    let policy = &world.fakes.policy;
    policy.writes_at(start, "[channels.lib.stable]\npolicy = \"manual\"\n", "");
    policy.writes_at(head, "[signers.studio]\n[channels.lib.stable]\n", "");
    let seen: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::default();
    let mut seams = world.fakes.seams();
    seams.drive_store = Box::new(LettingGo {
        store: world.fakes.drive_store.clone(),
        target: target.clone(),
        seen: std::sync::Arc::clone(&seen),
    });
    let (answer, times) = asked_over(&world, &seams, |_, shown| {
        assert!(!ops(&target).contains(&TargetOp::Apply));
        assert_eq!(
            seen.lock().unwrap().len(),
            1,
            "the drive store is held while the person answers"
        );
        assert_eq!(shown.before, RunsBefore::Version(Version::new("0.1.0")));
        assert_eq!(shown.version, Version::new("0.2.0"));
        assert_eq!(
            changed(shown),
            [(true, "[signers.studio]"), (false, "policy = \"manual\""),]
        );
        let built: Vec<(&str, bool)> = shown
            .built_by
            .iter()
            .map(|by| (by.signer.as_str(), by.sealed))
            .collect();
        assert_eq!(built, [(crate::world::HOST, false)]);
        Some(YES_AT)
    });
    assert_eq!(times, 1);
    let Ok(Answered::Applied(applied)) = answer else {
        panic!("not applied: {answer:?}")
    };
    assert!(applied.applied);
    let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
    let report = Reported::of(&Claim::from_envelope(&report).unwrap()).unwrap();
    assert_eq!(report.at, YES_AT);
}

#[test]
fn a_policy_that_did_not_change_shows_no_line() {
    let it = applying();
    ran_the_first(&it, "stable", GATE);
    let world = &it.world;
    for at in [&world.start, &world.head] {
        world
            .fakes
            .policy
            .writes_at(at, "[channels.lib.stable]\n", "");
    }
    let (answer, times) = asked_of(world, |_, shown| {
        assert_eq!(changed(shown), []);
        Some(YES_AT)
    });
    assert_eq!(times, 1);
    assert!(matches!(answer, Ok(Answered::Applied(_))), "{answer:?}");
}

/// With no report the whole tables are shown: a first release where the
/// target says that nothing runs, and a version unreported where it says
/// that something does.
#[test]
fn an_installation_with_no_report_shows_its_tables() {
    for (runs, before) in [(false, RunsBefore::Nothing), (true, RunsBefore::Unreported)] {
        let Applying { world, target, .. } = applying();
        let tables = "[installations.lib.cache]\nchannel = \"stable\"\n";
        world.fakes.policy.writes_at(&world.head, tables, tables);
        if !runs {
            target.runs_nothing(&cache());
        }
        let (answer, _) = asked_of(&world, |_, shown| {
            assert_eq!(shown.before, before);
            let lines = tables.lines().map(str::to_string).collect();
            assert_eq!(shown.policy, PolicyShown::Tables(lines));
            None
        });
        assert!(matches!(answer, Ok(Answered::Declined(_))), "{answer:?}");
    }
}

/// A build that states a confined executor is shown as not sealed: the
/// statement is the build's own, and the policy lets no signer claim it
/// (a-channels-policy-says-which-executors-it-trusts).
#[test]
fn a_build_that_says_it_was_confined_is_shown_as_not_sealed() {
    let Applying { world, second, .. } = applying();
    let store = &world.fakes.store;
    let Ok(timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta))) = store.read(&second)
    else {
        panic!("no index at {second}")
    };
    let host = SignerId::new(crate::world::HOST);
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&host);
    let mut stated = 0;
    for artifact in meta.artifacts() {
        for envelope in store.claims_of(&artifact.digest).unwrap() {
            let mut claim = Claim::from_envelope(&envelope).unwrap();
            if claim.kind != ClaimKind::Provenance {
                continue;
            }
            claim.body["runDetails"]["builder"]["timber_executor"] =
                json!({ "name": "studio", "confined": true });
            let signed = theirs.sign(&claim, &host).unwrap();
            store.attach(&artifact.digest, &signed).unwrap();
            stated += 1;
        }
    }
    assert!(stated > 0, "0.2.0 carries no provenance");
    let (answer, times) = asked_of(&world, |_, shown| {
        let built: Vec<(&SignerId, bool)> = shown
            .built_by
            .iter()
            .map(|by| (&by.signer, by.sealed))
            .collect();
        assert_eq!(built, [(&host, false)]);
        None
    });
    assert_eq!(times, 1);
    assert!(matches!(answer, Ok(Answered::Declined(_))), "{answer:?}");
}

/// A no hands the target nothing, signs and records nothing, and tells no
/// tool of a deploy.
#[test]
fn a_no_changes_nothing() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    let (answer, times) = asked_of(&world, |_, _| None);
    assert_eq!(times, 1);
    let Ok(Answered::Declined(shown)) = answer else {
        panic!("not declined: {answer:?}")
    };
    assert_eq!(shown.version, Version::new("0.2.0"));
    assert!(!ops(&target).contains(&TargetOp::Apply));
    assert_eq!(reports_on(&world, &second), []);
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
}

/// The channel's head moves back to 0.1.0 while the person reads: the yes
/// puts nothing live, and they are asked again of the version there now.
#[test]
fn a_head_that_moved_before_the_yes_is_shown_and_asked_again() {
    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    target.runs(
        &cache(),
        Running {
            digest: Digest::of(b"another"),
            converged_at: "2026-01-01T00:00:00Z".into(),
            note: None,
        },
    );
    let mut shown_as = Vec::new();
    let (answer, times) = asked_of(&world, |before, shown| {
        shown_as.push(shown.version.clone());
        assert!(!ops(&target).contains(&TargetOp::Apply));
        if before == 0 {
            promote_to(&world, To::Version(Version::new("0.1.0")), AT + 1);
        }
        Some(YES_AT)
    });
    assert_eq!(times, 2);
    assert_eq!(shown_as, [Version::new("0.2.0"), Version::new("0.1.0")]);
    let Ok(Answered::Applied(applied)) = answer else {
        panic!("not applied: {answer:?}")
    };
    assert_eq!(applied.version, Version::new("0.1.0"));
    assert_eq!(reports_on(&world, &second), []);
}

/// The change that takes `chuck` off `stable`'s approvers is signed while
/// the person reads: the move at the head, which `chuck` signed, counts no
/// more, so the yes puts nothing live and the apply is refused.
#[test]
fn a_head_whose_approver_was_taken_off_before_the_yes_is_refused() {
    let Applying { world, target, .. } = applying();
    alice_waits(&world);
    world.fakes.policy.require_at(
        &world.head,
        Audience::Channel(stable()),
        crate::world::naming(&stable_policy(REBUILD), vec![crate::world::alice()]),
    );
    let (answer, times) = asked_of(&world, |_, _| {
        let signed = world.policy_signed(&world.head, CHUCK);
        world
            .fakes
            .drive_store
            .record(&timber_seams::Record::SignedPolicy(signed))
            .unwrap();
        Some(YES_AT)
    });
    assert_eq!(times, 1);
    let Err(SeamError::Refused(not)) = answer else {
        panic!("the apply answered {answer:?}")
    };
    match not.why {
        Why::NotApprover {
            asker, approvers, ..
        } => {
            assert_eq!(asker, SignerId::new(CHUCK));
            assert_eq!(approvers, [SignerId::new(crate::world::ALICE)]);
        }
        other => panic!("refused for {other:?}"),
    }
    assert!(!ops(&target).contains(&TargetOp::Apply));
}

/// The ledger takes the revocation of the key that signed the policy's move
/// while the person reads: the whole check of the head is made again after
/// the yes, so nothing goes live and the refusal names how the channel is
/// moved anew.
#[test]
fn a_head_whose_key_was_revoked_before_the_yes_is_refused() {
    let (it, held) = moved_by_a_computers_key(PrincipalKind::Machine);
    // What runs is another version than the head's, or nothing is asked.
    it.target.runs(
        &cache(),
        Running {
            digest: it.second.clone(),
            converged_at: "2026-01-01T00:00:00Z".into(),
            note: None,
        },
    );
    let keys = &it.world.fakes.keys;
    let domain = acme().domain;
    keys.holds_heads(&domain, vec![]);
    let (answer, times) = asked_of(&it.world, |_, _| {
        keys.revokes(&domain, &held.key, 28);
        Some(YES_AT)
    });
    assert_eq!(times, 1);
    let Err(SeamError::Refused(not)) = answer else {
        panic!("the apply answered {answer:?}")
    };
    assert!(
        matches!(not.why, Why::KeyRevoked { entry: 28, .. }),
        "{:?}",
        not.why
    );
    let said = not.said.unwrap_or_default();
    assert!(said.contains(ANEW), "{said}");
    assert!(!ops(&it.target).contains(&TargetOp::Apply));
}

/// What an apply refuses it refuses with no question, and one that has
/// nothing to do asks nothing.
#[test]
fn a_refusal_and_a_version_that_runs_already_ask_nothing() {
    let Applying { world, target, .. } = applying();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy("nobody"));
    let (answer, times) = asked_of(&world, |_, _| Some(YES_AT));
    assert!(matches!(answer, Err(SeamError::Refused(_))), "{answer:?}");
    assert_eq!(times, 0);
    assert!(!ops(&target).contains(&TargetOp::Apply));

    let Applying {
        world,
        target,
        second,
        ..
    } = applying();
    target.runs(
        &cache(),
        Running {
            digest: second,
            converged_at: CONVERGED.into(),
            note: None,
        },
    );
    let (answer, times) = asked_of(&world, |_, _| Some(YES_AT));
    let Ok(Answered::Applied(applied)) = answer else {
        panic!("not applied: {answer:?}")
    };
    assert_eq!((applied.applied, times), (false, 0));
}

// Requirement: Each claim that timber signs names its repository

#[test]
fn names_of_an_applys_report_hold_the_address_and_the_component() {
    let Applying { world, second, .. } = applying();
    assert!(applied(&world).unwrap().applied);
    let [report] = <[Envelope; 1]>::try_from(reports_on(&world, &second)).unwrap();
    let claim = Claim::from_envelope(&report).unwrap();
    let app = timber_seams::Address::parse(crate::world::APP).unwrap();
    assert_eq!(claim.names(), timber_seams::NamedRepository::At(app));
    assert_eq!(claim.names_component(), Some(ComponentName::new("lib")));
}

// Requirement: A claim for another repository counts for nothing

/// Who built the version shows no builder whose record is another project's,
/// though the policy lets it claim one.
#[test]
fn names_of_another_repositorys_build_record_show_no_builder() {
    let Applying { world, second, .. } = applying();
    let store = &world.fakes.store;
    let Ok(timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta))) = store.read(&second)
    else {
        panic!("no index at {second}")
    };
    let studio = SignerId::new("studio");
    world.fakes.policy.signers_at(
        &world.head,
        &[
            builder(),
            named(GATE, &[ClaimKind::Promotion, ClaimKind::Report]),
            named("studio", &[ClaimKind::Provenance]),
        ],
    );
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&studio);
    theirs.naming(timber_fakes::Naming::Of(ComponentName::new("lib")));
    let built_at = |address: &str| {
        theirs.at(timber_seams::Address::parse(address));
        for artifact in meta.artifacts() {
            let record = store
                .claims_of(&artifact.digest)
                .unwrap()
                .iter()
                .filter_map(Claim::from_envelope)
                .find(|c| c.kind == ClaimKind::Provenance)
                .expect("0.2.0 carries a provenance");
            let signed = theirs.sign(&record, &studio).unwrap();
            store.attach(&artifact.digest, &signed).unwrap();
        }
        let mut built = vec![];
        let (answer, times) = asked_of(&world, |_, shown| {
            built = shown.built_by.iter().map(|by| by.signer.clone()).collect();
            None
        });
        assert_eq!(times, 1);
        assert!(matches!(answer, Ok(Answered::Declined(_))), "{answer:?}");
        built.sort_unstable();
        built
    };
    let host = SignerId::new(crate::world::HOST);
    assert_eq!(built_at(crate::world::SITE), std::slice::from_ref(&host));
    let mut both = [host, studio.clone()];
    both.sort_unstable();
    assert_eq!(built_at(crate::world::APP), both);
}

// Requirement: Another branch than the default one applies its own preview alone

/// A bolt, and the version of `lib` that it published in a run of its own.
pub(crate) struct Bolt {
    pub(crate) it: Applying,
    /// The target that the bolt's policy names for its preview.
    pub(crate) others: FakeTarget,
    pub(crate) ask: ApplyAsk,
    head: Revision,
    index: Digest,
}

/// The version of `lib` that the bolt published.
const BOLTS: &str = "0.3.0-bolt.x.1";

fn preview() -> InstallationName {
    InstallationName::new("preview")
}

/// `preview` following `channel` on the target `profile`, with `at` its place.
fn preview_on(channel: &str, profile: &str, at: &str) -> DeclaredInstallation {
    let mut declared = DeclaredInstallation {
        name: preview(),
        ..cache_on(of("lib", channel), Some(profile))
    };
    declared.target.as_mut().unwrap().settings = json!({ "at": at });
    declared
}

/// [`applying`], where the policy of `main` has `bolt/*` move `alpha/*`,
/// `cache` follow `stable` and `preview` follow `alpha/*`; and `bolt/x`, one
/// commit after `main`, published [`BOLTS`] and moved `alpha/x` to it. The bolt's
/// policy gives `preview` the target, the place and the store of another, and
/// has `cache` follow `alpha/x`.
pub(crate) fn bolt() -> Bolt {
    bolt_of("x")
}

/// [`bolt`], where the bolt is `bolt/<name>` and its channel `alpha/<name>`.
fn bolt_of(name: &str) -> Bolt {
    bolt_over(applying(), name)
}

/// [`bolt_of`], `it` in place of [`applying`].
fn bolt_over(mut it: Applying, name: &str) -> Bolt {
    let (own, version) = (
        format!("alpha/{name}"),
        BOLTS.replace(".x.", &format!(".{name}.")),
    );
    let others = it.world.fakes.target(&TargetProfile::new("others"));
    let (world, bolt) = (&it.world, Branch::new(format!("bolt/{name}")));
    let (policy, landing) = (&world.fakes.policy, &world.fakes.landing);
    policy.pattern(ChannelPattern {
        component: Some(ComponentName::new("lib")),
        name: "alpha/*".into(),
        branches: BranchPattern::new("bolt/*"),
    });
    policy.declares_at(&world.head, preview_on("alpha/*", "fake", "the previews"));
    let store = |of: &str| {
        let address = format!("vault://{of}.acme.dev/{{installation}}");
        Secrets::new(address, vec!["access_token".into()]).unwrap()
    };
    policy.names_secrets_at(&world.head, store("b"));

    world.repo.branch(bolt.as_str(), None);
    let config = git2::Repository::open(&world.repo.path).unwrap().config();
    let remote = format!("branch.{bolt}.remote");
    config.unwrap().set_str(&remote, "origin").unwrap();
    let head = world.repo.touch("feat: of the bolt", &["crates/lib"]);
    for landed in [&world.start, &world.head, &head] {
        landing.land(&bolt, landed);
    }
    for o in ["lib-pack", "lib-docs"] {
        let report = Report {
            build: build_of(o, &head),
            outcome: Outcome::Pass,
            files: vec![format!("dist/{o}.tar")],
        };
        world.fakes.build.made(&head, &OutputName::new(o), report);
    }
    policy.declares_at(&head, preview_on(&own, "others", "where cache is"));
    policy.declares_at(&head, cache_on(of("lib", &own), Some("fake")));
    policy.names_secrets_at(&head, store("others"));

    let host = SignerId::new(crate::world::HOST);
    // The bolt's own run publishes, so its identity is the one at hand.
    world.fakes.signer.hold(&host);
    world.fakes.signer.in_run(&host, Some(&bolt));
    let published = world.publish_one(&timber_core::Ask {
        branch: bolt.clone(),
        revision: head.clone(),
        ..world.ask_for("lib")
    });
    world.fakes.signer.hold(&SignerId::new(GATE));
    let index = index_of(&published.unwrap(), &version);
    crate::world::tested_by(world, &index, GATE);
    crate::world::rebuilt_by(world, &index, REBUILD, true);
    let own = of("lib", &own);
    policy.require(Audience::Channel(own.clone()), stable_policy(REBUILD));
    let promoted = world.chuck_moves(&PromoteAsk {
        branch: bolt.clone(),
        component: Some(ComponentName::new("lib")),
        channel: own.name,
        to: To::Version(Version::new(version)),
        from: None,
        at: AT,
    });
    assert!(promoted.is_ok(), "{promoted:?}");
    it.target.runs_nothing(&preview());
    let ask = ApplyAsk {
        branch: bolt,
        installation: preview(),
        ..ask()
    };
    Bolt {
        it,
        others,
        ask,
        head,
        index,
    }
}

impl Bolt {
    fn applied(&self, installation: InstallationName) -> SeamResult<Applied> {
        let ask = ApplyAsk {
            installation,
            ..self.ask.clone()
        };
        applied_over(&self.it.world, &self.it.world.fakes.seams(), &ask)
    }

    /// The words that an apply of `cache` is refused in, once nothing of it was
    /// asked: no key read, and no target asked anything.
    fn refuses_cache(&self) -> String {
        let fakes = &self.it.world.fakes;
        let asked = (ops(&self.it.target), ops(&self.others));
        let answer = self.applied(cache());
        let Err(SeamError::Refused(not)) = answer else {
            panic!("answered {answer:?}")
        };
        assert_eq!((ops(&self.it.target), ops(&self.others)), asked);
        assert_eq!(fakes.credentials.reads().len(), 0, "a key was read");
        assert_eq!(fakes.kept.calls().len(), 0, "a kept address was read");
        not.said.unwrap()
    }
}

const ONLY_ITS_OWN: &str = "cache follows main's stable. bolt/x may only put out its own preview.";

/// The bolt's policy, as `main`'s does, has `cache` follow `stable`.
#[test]
fn a_bolts_apply_of_an_installation_on_mains_channel_is_refused_before_a_key_is_read() {
    let bolt = bolt();
    let policy = &bolt.it.world.fakes.policy;
    policy.declares_at(&bolt.head, cache_on(stable(), Some("fake")));
    credentialed(&bolt.it.world, &bolt.it.target, &["CACHIX"], &["CACHIX"]);
    assert_eq!(bolt.refuses_cache(), ONLY_ITS_OWN);
}

/// The bolt's policy has `cache` follow the bolt's own channel, or the pattern
/// of every bolt's.
#[test]
fn a_bolts_policy_that_gives_mains_installation_its_own_channel_does_not_move_it() {
    let bolt = bolt();
    credentialed(&bolt.it.world, &bolt.it.target, &["CACHIX"], &["CACHIX"]);
    assert_eq!(bolt.refuses_cache(), ONLY_ITS_OWN);
    let policy = &bolt.it.world.fakes.policy;
    policy.declares_at(&bolt.head, cache_on(of("lib", "alpha/*"), Some("fake")));
    assert_eq!(bolt.refuses_cache(), ONLY_ITS_OWN);
}

/// The preview goes out at the bolt's own version, by the target, the place and
/// the store of keys that `main`'s policy gives it, whatever the bolt's says.
#[test]
fn a_bolts_preview_goes_out_where_mains_policy_puts_previews() {
    let bolt = bolt();
    let world = &bolt.it.world;
    bolt.it.target.credentials(&preview(), ["CACHIX"]);
    let (value, fingerprint) = credential("CACHIX");
    let name = CredentialName::of("CACHIX").unwrap();
    world.fakes.credentials.holds(&name, &value, &fingerprint);
    let mains = "vault://b.acme.dev/lib-preview";
    world.fakes.kept.keep("lib/preview", mains);

    let applied = bolt.applied(preview()).unwrap();
    assert!(applied.applied, "{applied:?}");
    assert_eq!(applied.index, bolt.index);
    assert_eq!(applied.channel.as_str(), "alpha/x");
    assert_eq!(ops(&bolt.others), [], "the bolt's target was asked");
    let calls = asked(&bolt.it.target);
    let apply = calls.iter().find(|c| c.op == TargetOp::Apply).unwrap();
    let handed = &apply.given["installation"];
    assert_eq!(handed["settings"], json!({ "at": "the previews" }));
    let reads = world.fakes.credentials.reads();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].place.as_ref().unwrap().address, mains);
}

/// The preview's programs are the bolt's, so its target is told each credential
/// that the policy of `main` names, for an installation or for a tool, and `cache`,
/// which runs `main`'s own version, is told none.
#[test]
fn a_bolts_programs_are_told_to_see_no_credential_that_the_policy_names() {
    let bolt = bolt();
    let world = &bolt.it.world;
    keyed(world, &bolt.it.target, &["CACHIX"], &["CACHIX"]);
    let applied = bolt.applied(preview()).unwrap();
    assert!(applied.applied, "{applied:?}");
    let names = std::collections::BTreeSet::from([CredentialName::of("CACHIX").unwrap()]);
    assert_eq!(bolt.it.target.withheld(), Some(names));

    applied_over(world, &world.fakes.seams(), &ask()).unwrap();
    assert_eq!(bolt.it.target.withheld(), None);
}

/// The program that tells of the preview's deploy is the bolt's too.
#[test]
fn a_bolts_tell_is_told_to_see_no_credential_that_the_policy_names() {
    let bolt = bolt();
    let world = &bolt.it.world;
    let tracker = ToolTold {
        installations: vec![InstallationId {
            component: Some(ComponentName::new("lib")),
            name: preview(),
        }],
        ..tool("tracker")
    };
    world.fakes.policy.tells_at(&world.head, vec![tracker]);
    keyed(world, &bolt.it.target, &["CACHIX"], &["CACHIX"]);
    assert!(bolt.applied(preview()).unwrap().applied);
    assert_eq!(told(world), ["started", "succeeded"]);
    let names = std::collections::BTreeSet::from([CredentialName::of("CACHIX").unwrap()]);
    assert_eq!(world.fakes.tools.withheld("tracker"), Some(names));
}

// Requirement: A CI job puts out no bolt's preview

/// In a job the preview is refused in one line, by the bolt's branch and by
/// `main`, which has it follow the pattern or the one channel, before a key is read
/// or the target asked anything. `main`'s own installation goes on.
#[test]
fn a_job_puts_out_no_preview_and_mains_own_installation() {
    let bolt = bolt();
    let world = &bolt.it.world;
    bolt.it.target.credentials(&preview(), ["CACHIX"]);
    world.fakes.kept.in_a_job("CI");
    for (follows, branch, by) in [
        ("alpha/*", &bolt.ask.branch, " --branch bolt/x"),
        ("alpha/*", &world.main, ""),
        ("alpha/x", &world.main, ""),
    ] {
        let declared = preview_on(follows, "fake", "the previews");
        world.fakes.policy.declares_at(&world.head, declared);
        let ask = ApplyAsk {
            branch: branch.clone(),
            ..bolt.ask.clone()
        };
        let answer = applied_over(world, &world.fakes.seams(), &ask);
        let Err(SeamError::Refused(not)) = answer else {
            panic!("{follows} by {branch}: answered {answer:?}, not a refusal")
        };
        let to_do = format!("run `timber apply preview{by} --again` from a computer");
        let said = not.said.unwrap();
        for words in ["lib/preview is a preview", "as CI says", to_do.as_str()] {
            assert!(said.contains(words), "{words} is not in {said}");
        }
        assert!(!said.contains('\n'), "{said}");
    }
    assert_eq!(ops(&bolt.it.target), [], "the target was asked");
    assert_eq!(world.fakes.credentials.reads().len(), 0, "a key was read");

    let answer = applied_over(world, &world.fakes.seams(), &ask());
    assert!(answer.is_ok(), "{answer:?}");
}

// Requirement: Apply by the default branch puts out each open branch's preview

/// What an apply of `installation` by `branch` is of: each branch and its own
/// channel, none where it is of that one installation.
fn previews_of(
    world: &World,
    branch: &Branch,
    installation: InstallationName,
) -> Option<SeamResult<Vec<(String, String)>>> {
    let (seams, history) = (world.fakes.seams(), world.history());
    let lib = ComponentName::new("lib");
    let found = timber_core::previews(&seams, &history, branch, Some(&lib), &installation)?;
    Some(found.map(|previews| {
        let each = previews.of.iter();
        each.map(|of| (of.branch.to_string(), of.channel.name.to_string()))
            .collect()
    }))
}

/// `bolt/y` is open and has no version, so it has no channel; once `bolt/x` is
/// deleted none is left, which is said and is no success.
#[test]
fn an_apply_by_main_is_of_each_open_bolt_that_has_a_version() {
    let bolt = bolt();
    let world = &bolt.it.world;
    let (main, landing) = (&world.main, &world.fakes.landing);
    landing.land(&Branch::new("bolt/y"), &bolt.head);
    let x = ("bolt/x".to_string(), "alpha/x".to_string());
    assert_eq!(previews_of(world, main, preview()), Some(Ok(vec![x])));
    assert_eq!(previews_of(world, main, cache()), None);
    assert_eq!(previews_of(world, &bolt.ask.branch, preview()), None);

    landing.delete(&bolt.ask.branch);
    let none = previews_of(world, main, preview()).unwrap();
    let Err(SeamError::Absent(not)) = none else {
        panic!("answered {none:?}")
    };
    assert!(not.what.contains("alpha/*"), "{}", not.what);
}

/// The pattern itself is no channel, so an apply of the one installation by
/// `main` puts nothing out.
#[test]
fn an_apply_of_the_pattern_itself_is_absent_and_asks_the_target_nothing() {
    let bolt = bolt();
    let world = &bolt.it.world;
    let ask = ApplyAsk {
        branch: world.main.clone(),
        ..bolt.ask.clone()
    };
    let not = absent(applied_over(world, &world.fakes.seams(), &ask));
    assert!(not.what.contains("alpha/*"), "{}", not.what);
    assert_eq!(ops(&bolt.it.target), []);
}

// Requirement: Apply sends no preview to a place that every channel shares

/// The bolt's preview, whose target puts every channel at one place, is refused
/// before a key is read or the target asked what it runs, by the bolt's branch.
#[test]
fn a_bolts_preview_at_a_place_that_every_channel_shares_is_not_applied() {
    let bolt = bolt();
    let world = &bolt.it.world;
    bolt.it.target.credentials(&preview(), ["CACHIX"]);
    bolt.it
        .target
        .puts_every_channel_at("the Worker site", None);
    let refused = |answer: SeamResult<Applied>| match answer {
        Err(SeamError::Refused(not)) => not.said.unwrap(),
        other => panic!("answered {other:?}, not a refusal"),
    };
    assert_eq!(
        refused(bolt.applied(preview())),
        "lib/preview follows alpha/*, and fake puts every channel at one place, the Worker site, \
         where one bolt's version would overwrite what runs: fake has no setting that gives each \
         channel a place of its own, so name an adapter whose setting for the place holds \
         {{channel_slug}}"
    );
    let stage = "the stage preview";
    bolt.it.target.puts_every_channel_at(stage, Some("stage"));
    let said = refused(bolt.applied(preview()));
    assert!(
        said.ends_with("write {{channel_slug}} in its stage"),
        "{said}"
    );
    assert_eq!(ops(&bolt.it.target), [], "the target was asked");
    assert_eq!(world.fakes.credentials.reads().len(), 0, "a key was read");
}

/// Two names whose channels end in one hash of 32 bits, found by trying some tens
/// of thousands: whoever may make a branch can find such a pair.
const OF_ONE_SLUG: [&str; 2] = ["reaDS-ITs-StoRe-Of-Every", "REAds-itS-StOrE-OF-Every"];

/// Another open bolt's channel has the slug of this one's, so the preview is
/// refused naming both, before a key is read or the target asked what it runs. It
/// goes out once the other is deleted.
#[test]
fn two_open_bolts_of_one_slug_are_refused_naming_both() {
    let [own, others] = OF_ONE_SLUG;
    let slugs = OF_ONE_SLUG.map(|name| ChannelName::new(format!("alpha/{name}")).slug());
    assert_eq!(slugs[0], slugs[1]);
    let bolt = bolt_of(own);
    let (world, other) = (&bolt.it.world, Branch::new(format!("bolt/{others}")));
    world.fakes.landing.land(&other, &bolt.head);
    let Err(SeamError::Refused(not)) = bolt.applied(preview()) else {
        panic!("one bolt's preview goes out over the other's")
    };
    let said = not.said.unwrap();
    for named in [own, others, slugs[0].as_str(), "rename one of the two"] {
        assert!(said.contains(named), "{named} is not in {said}");
    }
    assert_eq!(ops(&bolt.it.target), [], "the target was asked");
    assert_eq!(world.fakes.credentials.reads().len(), 0, "a key was read");

    world.fakes.landing.delete(&other);
    assert!(bolt.applied(preview()).unwrap().applied);
}

/// `main`'s policy writes the bolt's channel by hand and has `preview` follow it,
/// where `cache` is, which follows `stable`: the preview is refused, whichever
/// branch the apply goes by, before a key is read or the target asked what it
/// runs.
#[test]
fn a_preview_by_one_channel_never_goes_out_over_another_installation() {
    let bolt = bolt();
    let world = &bolt.it.world;
    let named = preview_on("alpha/x", "fake", "the previews");
    world.fakes.policy.declares_at(&world.head, named);
    bolt.it.target.credentials(&preview(), ["CACHIX"]);
    bolt.it
        .target
        .puts_every_channel_at("the Worker site", None);
    for branch in [&bolt.ask.branch, &world.main] {
        let ask = ApplyAsk {
            branch: branch.clone(),
            ..bolt.ask.clone()
        };
        let answer = applied_over(world, &world.fakes.seams(), &ask);
        let Err(SeamError::Refused(not)) = answer else {
            panic!("{branch}: answered {answer:?}, not a refusal")
        };
        let said = not.said.unwrap();
        for named in [
            "lib/preview follows alpha/x",
            "the Worker site",
            "lib/cache",
        ] {
            assert!(said.contains(named), "{branch}: {named} is not in {said}");
        }
        assert!(!said.contains("follow one channel"), "{said}");
    }
    assert_eq!(ops(&bolt.it.target), [], "the target was asked");
    assert_eq!(world.fakes.credentials.reads().len(), 0, "a key was read");
}

/// `cache` is at the very place that the preview's setting fills to for `bolt/x`,
/// which no reader of the two settings as written would see. At a place of its
/// own the preview goes out, by the pattern and by the one channel alike.
#[test]
fn a_preview_is_judged_by_the_place_that_its_settings_fill_to() {
    for follows in ["alpha/*", "alpha/x"] {
        let bolt = bolt();
        let policy = &bolt.it.world.fakes.policy;
        bolt.it.target.puts_each_at_its("at");
        let live_at = |at: &str| {
            let mut live = cache_on(stable(), Some("fake"));
            live.target.as_mut().unwrap().settings = json!({ "at": at });
            policy.declares_at(&bolt.it.world.head, live);
        };
        let previews = preview_on(follows, "fake", "site-{{channel_slug}}");
        policy.declares_at(&bolt.it.world.head, previews);

        live_at("site-alpha-x");
        let Err(SeamError::Refused(not)) = bolt.applied(preview()) else {
            panic!("{follows}: the preview went out over cache")
        };
        let said = not.said.unwrap();
        let where_it_is = "puts it at site-alpha-x, where lib/cache is";
        assert!(said.contains(where_it_is), "{said}");
        assert_eq!(ops(&bolt.it.target), [], "the target was asked");

        live_at("site");
        assert!(bolt.applied(preview()).unwrap().applied, "{follows}");
    }
}

/// `main`'s policy names the previews, so one that the bolt's alone declares is
/// none, and nothing is asked of its target.
#[test]
fn a_preview_that_the_bolts_policy_alone_declares_is_absent() {
    let bolt = bolt();
    let own = InstallationName::new("own");
    let declared = DeclaredInstallation {
        name: own.clone(),
        ..preview_on("alpha/x", "others", "anywhere")
    };
    bolt.it.world.fakes.policy.declares_at(&bolt.head, declared);
    let not = absent(bolt.applied(own));
    let to_land = "the policy of main, where a preview has to land";
    assert!(not.what.contains(to_land), "{}", not.what);
    assert_eq!(ops(&bolt.others), []);
}

/// The remote's default branch is `develop`: an apply for `main` is refused
/// with the branch that decides, and what makes `main` that branch.
#[test]
fn an_apply_for_a_branch_that_is_not_the_remotes_default_one_says_which_decides() {
    let bolt = bolt();
    let world = &bolt.it.world;
    let develop = Branch::new("develop");
    world.fakes.landing.land(&develop, &world.head);
    world.fakes.landing.defaults_to(&develop);
    let ask = ApplyAsk {
        branch: world.main.clone(),
        installation: cache(),
        ..bolt.ask.clone()
    };
    let answer = applied_over(world, &world.fakes.seams(), &ask);
    let Err(SeamError::Refused(not)) = answer else {
        panic!("answered {answer:?}")
    };
    let said = not.said.unwrap();
    for words in [
        "cache follows develop's stable.",
        "To release from main, make main the remote's default branch.",
    ] {
        assert!(said.contains(words), "{words} is not in {said}");
    }
}

/// What a bolt's version carries is the bolt's to say: each setting that names
/// outputs is read at the revision whose gate judged the bolt's landing, and
/// every other one at `main`'s
/// (the-policy-is-read-from-a-landed-revision).
#[test]
fn a_bolts_preview_takes_its_output_names_from_the_bolts_judging_revision() {
    let bolt = bolt_over(naming_outputs(), "x");
    let world = &bolt.it.world;
    let judging = Revision::new(JUDGING);
    let landing = &world.fakes.landing;
    landing.land_judged(&bolt.ask.branch, &bolt.head, &judging);
    for (revision, channel, at, file) in [
        (&world.head, "alpha/*", "the previews", "lib-new"),
        (&bolt.head, "alpha/x", "the bolt's", "lib-newer"),
        (&judging, "alpha/x", "the bolt's", "lib-pack"),
    ] {
        let mut declared = preview_on(channel, "fake", at);
        let settings = json!({ "at": at, "files": [file] });
        declared.target.as_mut().unwrap().settings = settings;
        world.fakes.policy.declares_at(revision, declared);
    }
    assert!(bolt.applied(preview()).unwrap().applied);
    let calls = bolt.it.target.calls();
    let handed = calls.iter().rfind(|c| c.op == TargetOp::Apply).unwrap();
    assert_eq!(
        handed.given["installation"]["settings"],
        json!({ "at": "the previews", "files": ["lib-pack"] })
    );
}

/// `main` lands another place for the previews while a person answers: nothing
/// goes to the place that its policy named before.
#[test]
fn a_bolts_apply_reads_mains_policy_again_where_main_lands_before_the_yes() {
    let bolt = bolt();
    let world = &bolt.it.world;
    let mut asked = 0;
    let mut question = |_: &ApplyShown| {
        asked += 1;
        if asked == 1 {
            world.repo.checkout("main");
            let next = world.next("chore: another place for the previews");
            world.repo.checkout("bolt/x");
            let placed = preview_on("alpha/*", "fake", "the new place");
            world.fakes.policy.declares_at(&next, placed);
        }
        Some(APPLIED_AT)
    };
    let seams = world.fakes.seams();
    let (history, yes) = (world.history(), Yes::Given);
    let answer = apply_asking(&seams, &history, &bolt.ask, yes, &mut None, &mut question);
    assert!(matches!(answer, Ok(Answered::Applied(_))), "{answer:?}");
    let calls = self::asked(&bolt.it.target);
    let apply = calls.iter().find(|c| c.op == TargetOp::Apply).unwrap();
    let settings = &apply.given["installation"]["settings"];
    assert_eq!(settings, &json!({ "at": "the new place" }));
}
