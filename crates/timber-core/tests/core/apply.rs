//! An installation applied, and its report: the installation `cache` of
//! `lib` converged on its channel's head over the fakes, two versions of
//! `lib` published in the test, each carrying the gate's acceptance and a
//! second signer's rebuild, `stable` promoted to the second, and the
//! report the deployer signs once it converged.

use crate::world::{acme, build_of, chuck, version_of, World, CHUCK, MEMBER};
use serde_json::{json, Value};
use timber_core::{answer_json, apply, Applied, ApplyAsk, PromoteAsk, Published, Reported, To};
use timber_fakes::{DriveStoreOp, FakeTarget, Fault, SignerOp, StoreOp, TargetOp, Times};
use timber_seams::{
    channel_name, AgentRules, Approvers, AskedOf, Audience, Branch, ChannelId, ChannelName, Claim,
    ClaimKind, ComponentName, CredentialName, DeclaredInstallation, Digest, DriveStore, Envelope,
    Given, Head, Installation, InstallationName, MemberId, NamedSigner, Outcome, OutputName,
    Report, Required, RequiredClaim, Root, Running, Seam, SeamError, SeamResult, Seams, Secrets,
    Signer, SignerId, Store, Target, TargetProfile, TargetTable, Verified, Version, Why,
};

/// The identity the host signs promotions and its reports as, which the
/// policy names for acceptance and promotion, and lets claim a report.
const GATE: &str = "gate";

/// The second signer, whose rebuild the policy for `stable` requires.
const REBUILD: &str = "rebuild";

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
        installation: None,
        suite: None,
        soak_time: None,
        signers,
        asked_of: AskedOf::Every,
    }
}

fn gate() -> NamedSigner {
    named(GATE, &[ClaimKind::Acceptance, ClaimKind::Promotion])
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
fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

fn stable() -> ChannelId {
    of("lib", "stable")
}

fn fake() -> TargetProfile {
    TargetProfile::new("fake")
}

fn cache() -> InstallationName {
    InstallationName::new("cache")
}

/// The target's own settings, as the installation's table writes them
/// (timber-keeps-no-credential).
fn settings() -> Value {
    json!({ "at": "a place of its own", "outputs": ["lib-pack"] })
}

/// `cache` following `channel`, its target the profile `profile` names
/// with the settings, or none.
fn cache_on(channel: ChannelId, profile: Option<&str>) -> DeclaredInstallation {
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
    applying_recorded_as(&crate::world::store().profile)
}

/// [`applying`], each publish recorded as made into the store `name`,
/// which the fakes open as their bound store, where the bytes went.
fn applying_recorded_as(name: &str) -> Applying {
    let mut world = World::new();
    world.fakes.stores.bind(name, world.fakes.store.clone());
    let recorded = timber_seams::Source::new(Seam::Store, name);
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
        .member(&SignerId::new(CHUCK), &MemberId::new(MEMBER), &acme());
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
        installation: cache(),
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
}

/// A target whose report answers `reports`, whatever it applied, and
/// asks the fake target everything else.
struct ReportsOther {
    inner: FakeTarget,
    reports: Digest,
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
        Ok(running)
    }

    fn credentials(&self, _installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        Ok(vec![])
    }
}

// Requirement: Apply finds the installation at the landed head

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
    assert!(target.calls().is_empty(), "the target was asked");
}

#[test]
fn the_installations_are_asked_of_the_policy_at_the_branchs_landed_head() {
    let Applying { world, .. } = applying();
    let before = world.fakes.policy.calls().len();
    assert!(applied(&world).is_ok());
    let asked: Vec<Value> = world.fakes.policy.calls()[before..]
        .iter()
        .filter(|c| c.op == timber_fakes::PolicyOp::Installations)
        .map(|c| c.given["revision"].clone())
        .collect();
    assert_eq!(asked, [json!(world.head)]);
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
    assert!(target.calls().is_empty(), "the target was asked");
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
    attach(&world, &index, GATE, ClaimKind::Acceptance, json!({}));
    world.fakes.signer.hold(&SignerId::new(GATE));
    world
        .fakes
        .signer
        .member(&SignerId::new(CHUCK), &MemberId::new(MEMBER), &acme());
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
        json!(Verified::new(
            index,
            Version::new("1.2.0"),
            "web-v1.2.0",
            crate::world::store()
        )),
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
            },
        })
    );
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
    let kept = world.fakes.drive_store.reports_recorded();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        kept[0].envelope, report,
        "the attach is not the drive store's report"
    );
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
fn promote_to(world: &World, to: To, at: u64) {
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
    (asker, cause): (Option<timber_seams::Asker>, Option<timber_seams::Cause>),
    from: (&str, &Digest),
    to: (&str, &Digest),
) {
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    theirs.in_run(&SignerId::new(signer), Some(run));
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
            bound_to: None,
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
            Some(timber_seams::Asker::Ci),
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

// Requirement: Apply verifies a person's head under the root at the
// landed head

#[test]
fn a_person_head_whose_members_root_no_longer_names_its_authority_is_refused() {
    let Applying { world, target, .. } = applying();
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
        asked_by: None,
        asker: Some(timber_seams::Asker::Person),
        cause: None,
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
                bound_to: None,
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
            Some(timber_seams::Asker::Ci),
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
fn bound_to(world: &World, bound: &timber_fakes::FakeStore) -> Seams {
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
    let answer = applied_over(&world, &bound_to(&world, &bound), &ask());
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
    let answer = applied_over(&world, &bound_to(&world, &bound), &ask()).unwrap();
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
                [TargetOp::Desired, TargetOp::Credentials, TargetOp::Current]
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

/// The address of the installation's place, held to the one kept where the
/// apply runs, after desired answered the head and before current.
mod place {
    use timber_fakes::{Fake, KeptOp, PolicyOp};
    use timber_seams::{AppliedBy, Place};

    use super::*;

    const ADDRESS: &str = "vault://b.acme.dev/lib-cache";
    const OLD: &str = "vault://a.acme.dev/lib-cache";

    /// `cache` on a target of `profile`, run by `applied_by`, whose target
    /// names `keys`, and a policy that names no store.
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
            },
        );
        it.target.at(CONVERGED);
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
        let answer = applied(&it.world).expect_err("it was applied");
        let after =
            |op: &TargetOp| matches!(op, TargetOp::Current | TargetOp::Apply | TargetOp::Report);
        let ops = ops(&it.target);
        assert!(ops.contains(&TargetOp::Desired), "{ops:?}");
        assert!(!ops.iter().any(after), "{ops:?}");
        let reads = it.world.fakes.credentials.reads();
        assert!(reads.is_empty(), "{reads:?}");
        assert!(signed(&it.world).is_empty());
        answer
    }

    fn said(answer: SeamError) -> String {
        match answer {
            SeamError::Refused(r) => {
                assert_eq!(r.why, Why::Said);
                r.said.expect("the words")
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
        let it = on("fake", by_github(), &["CACHIX"]);
        it.world.fakes.kept.keep("lib/cache", OLD);
        let said = said(stopped(&it));
        for named in ["lib/cache", ADDRESS, OLD, "timber init", "GitHub"] {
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
        let it = on("fake", by_github(), &["CACHIX"]);
        let in_a_job = said(stopped(&it));
        assert!(in_a_job.contains("GitHub keeps none"), "{in_a_job}");
        assert!(in_a_job.contains("signed in to GitHub"), "{in_a_job}");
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
        assert_eq!(asked(&it.world.fakes.policy, PolicyOp::Secrets), 0);
        assert_eq!(asked(&it.world.fakes.kept, KeptOp::Address), 0);
    }

    // Requirement: A GitHub release's credential in a job is the job's own
    // token

    #[test]
    fn a_release_in_a_job_takes_the_jobs_own_token_and_reports_no_credential() {
        let it = with_no_store("github_release", by_github(), &["GITHUB_TOKEN"]);
        let applied = applied(&it.world).unwrap();
        assert!(applied.applied && applied.report.is_ok(), "{applied:?}");
        assert_eq!(asked(&it.world.fakes.policy, PolicyOp::Secrets), 0);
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
        assert_eq!(ops(&it.target), [TargetOp::Desired, TargetOp::Credentials]);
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
        for applied_by in [by_a_kind(), by_github(), None] {
            let it = with_no_store("fake", applied_by, &["CACHIX"]);
            let said = said(stopped(&it));
            for named in ["lib/cache", "[secrets]", "store", "sign_in", "timber init"] {
                assert!(said.contains(named), "{said} does not name {named}");
            }
            assert_eq!(asked(&it.world.fakes.kept, KeptOp::Address), 0);
        }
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
fn keyed(world: &World, target: &FakeTarget, names: &[&str], held: &[&str]) {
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
    assert_eq!(ops(&target), [TargetOp::Desired, TargetOp::Credentials]);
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
    assert!(target.calls().is_empty(), "the target was asked");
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
        serde_json::to_string(envelope).unwrap(),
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
fn report_credentials_absent_from_a_report_of_before_leave_it_counted() {
    let Applying { world, target, .. } = applying();
    let before = applied(&world).unwrap().report.unwrap();
    assert_eq!(signed(&world).len(), 1);
    keyed(&world, &target, &["CF_PRODUCTION"], &["CF_PRODUCTION"]);
    let again = applied(&world).unwrap();
    assert!(!again.applied, "{again:?}");
    assert_eq!(
        again.report,
        Ok(before),
        "the report of before did not count"
    );
    assert_eq!(signed(&world).len(), 1, "a report was signed again");
}
