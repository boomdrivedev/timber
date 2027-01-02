//! The apply group: one installation converged on its channel's head over
//! the fakes, a scenario for each case of an apply: the head applied once
//! its claims are judged, a wanting claim, a head whose signer its kind
//! does not name, a head that moves from elsewhere, a head its bound
//! channel never held, an empty channel, an unbound profile, and an
//! installation already at the head
//! (a-channel-moves-only-from-the-version-it-is-at,
//! a-reconciler-verifies-before-every-apply,
//! a-channel-is-its-component-and-its-name,
//! the-host-binds-its-seams-in-one-file); below the marker, the target
//! made from the repository's definition of the installation's adapter
//! before any bound by its name, a definition the maker cannot read
//! (timber-meets-each-system-through-an-adapter), and an installation
//! applied by CI, applied as one naming nothing that runs its apply
//! (an-apply-runs-wherever-the-operator-binds-it), and each setting that
//! names an output read at the revision whose gate judged the version's
//! landing (the-policy-is-read-from-a-landed-revision); and each tool that
//! the policy turned on told of the deploy in order, of one that fails too,
//! with one answer whether or not a tool takes anything
//! (a-forges-entry-of-a-deploy-decides-nothing); and the issues that the
//! version's commits name handed to the target and to each tool, or the
//! unread answer in their place; and the version's proof, handed over and
//! answered as its issues are; and each apply held to its start: its begin
//! before any key is read, one end on its way out, and nothing read, handed or
//! recorded under a start that does not count
//! (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).

use std::cell::Cell;
use std::rc::Rc;

use serde_json::json;
use timber_core::runs::{self, Goes, Host, Reached, Went};
use timber_core::{apply, Applied, ApplyAsk, Promoted, Published, To};
use timber_fakes::{
    Call, DriveStoreOp, FakeStore, FakeTarget, Fault, StoreOp, TargetOp, Times, ToolsOp,
};
use timber_seams::{
    ActId, AgentRules, AppliedBy, AppliedTo, ApplyAnswer, ApplyRecord, ApplyStart, Approvers,
    AskedOf, Asker, Audience, ChannelId, ChannelName, Claim, ClaimKind, ComponentName,
    CredentialName, DeclaredInstallation, Digest, DriveStore, EndsWith, Given, Head, Installation,
    InstallationId, InstallationName, IntegrationName, IssueKey, Moved, NamedSigner, NotesFrom,
    OutputSetting, Promotion, Required, RequiredClaim, Revision, Running, Seam, SeamError,
    SeamResult, SignerId, Store, Target, TargetPlace, TargetProfile, TargetTable, ToolTold,
    Verified, Version, Why,
};

use crate::core::publish::{one, passing};
use crate::world::{FakeWorld, Write, CASEY, GATE, HOST, MEMBER, REBUILDER, STABLE, TARGET, WHEN};
use crate::{ok, Scenario};

pub const GROUP: &str = "apply";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        Scenario {
            name: "the head applied after its claims are judged",
            plays: None,
            cites: &[40, 42, 88, 90, 136],
            run: the_head_applied_after_its_claims_are_judged,
        },
        Scenario {
            name: "a wanting claim stops the apply",
            plays: None,
            cites: &[42, 58],
            run: a_wanting_claim_stops_the_apply,
        },
        Scenario {
            name: "an empty channel",
            plays: None,
            cites: &[31, 88],
            run: an_empty_channel,
        },
        Scenario {
            name: "an unbound profile",
            plays: None,
            cites: &[92, 136],
            run: an_unbound_profile,
        },
        Scenario {
            name: "an installation already at the head",
            plays: None,
            cites: &[40, 89, 90],
            run: an_installation_already_at_the_head,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "a stolen build key's move stops the apply",
            plays: Some("S9"),
            cites: &[9],
            run: a_stolen_build_keys_move_stops_the_apply,
        },
        Scenario {
            name: "a head that moves from elsewhere stops the apply",
            plays: None,
            cites: &[35],
            run: a_head_that_moves_from_elsewhere_stops_the_apply,
        },
        Scenario {
            name: "a head its bound channel never held stops the apply",
            plays: None,
            cites: &[37],
            run: a_head_its_bound_channel_never_held_stops_the_apply,
        },
        Scenario {
            name: "the repository's definition first",
            plays: None,
            cites: &[92],
            run: the_repositorys_definition_first,
        },
        Scenario {
            name: "a definition the maker cannot read",
            plays: None,
            cites: &[92],
            run: a_definition_the_maker_cannot_read,
        },
        Scenario {
            name: "an installation applied by CI",
            plays: None,
            cites: &[88, 136],
            run: an_installation_applied_by_ci,
        },
        Scenario {
            name: "a key's person's move at an apply",
            plays: None,
            cites: &[9, 32],
            run: a_keys_persons_move_at_an_apply,
        },
        Scenario {
            name: "a change that waits at an apply",
            plays: None,
            cites: &[9, 143],
            run: a_change_that_waits_at_an_apply,
        },
        Scenario {
            name: "a setting changed after the judging revision",
            plays: None,
            cites: &[88, 143],
            run: a_setting_changed_after_the_judging_revision,
        },
        Scenario {
            name: "an installation the judging revision lacks",
            plays: None,
            cites: &[88, 143],
            run: an_installation_the_judging_revision_lacks,
        },
        Scenario {
            name: "an output the version lacks",
            plays: None,
            cites: &[88],
            run: an_output_the_version_lacks,
        },
        Scenario {
            name: "a deploy told in order",
            plays: None,
            cites: &[88],
            run: a_deploy_told_in_order,
        },
        Scenario {
            name: "a deploy that fails told",
            plays: None,
            cites: &[88],
            run: a_deploy_that_fails_told,
        },
        Scenario {
            name: "a tool that takes nothing",
            plays: None,
            cites: &[88],
            run: a_tool_that_takes_nothing,
        },
        Scenario {
            name: "the issues of a version handed over",
            plays: None,
            cites: &[88],
            run: the_issues_of_a_version_handed_over,
        },
        Scenario {
            name: "issues of a commit that the history lacks",
            plays: None,
            cites: &[88],
            run: issues_of_a_commit_that_the_history_lacks,
        },
        Scenario {
            name: "the version before told as inactive",
            plays: None,
            cites: &[88],
            run: the_version_before_told_as_inactive,
        },
        Scenario {
            name: "the proof of a version handed over",
            plays: None,
            cites: &[88],
            run: the_proof_of_a_version_handed_over,
        },
        Scenario {
            name: "a proof that cannot be read",
            plays: None,
            cites: &[88],
            run: a_proof_that_cannot_be_read,
        },
        Scenario {
            name: "a run that converged under its start",
            plays: None,
            cites: &[88, 90],
            run: a_run_that_converged_under_its_start,
        },
        Scenario {
            name: "an apply that can't read its key",
            plays: None,
            cites: &[58, 88],
            run: an_apply_that_cant_read_its_key,
        },
        Scenario {
            name: "a start that does not count",
            plays: None,
            cites: &[88],
            run: a_start_that_does_not_count,
        },
    ]
}

/// The one component of the world, `repository`.
const COMPONENT: &str = "repository";

/// The installation the group applies.
const CACHE: &str = "cache";

/// When the fake target's apply converges.
const CONVERGED: &str = "2026-11-05T09:00:00Z";

fn cache() -> InstallationName {
    InstallationName::new(CACHE)
}

fn channel(name: &str) -> ChannelId {
    ChannelId::new(None, ChannelName::new(name))
}

/// How the person's move that `answer` applied stands: for good, as a gate
/// counts it.
fn for_good(answer: &SeamResult<Applied>) -> timber_core::Stands {
    let stands = match answer {
        Ok(applied) => applied.stands.clone(),
        Err(not) => panic!("the apply answered {not}"),
    };
    let stands = stands.expect("a person's move applied names how it stands");
    ok(stands.for_good(), "the move's standing");
    stands
}

/// The target's own settings, as the installation's table writes them
/// (timber-keeps-no-credential).
fn settings() -> serde_json::Value {
    json!({ "at": "a place of its own" })
}

/// `cache` following `channel`, its target the profile `profile` names
/// with the settings.
fn cache_on(channel: ChannelId, profile: &str) -> DeclaredInstallation {
    DeclaredInstallation {
        name: cache(),
        channel,
        waits: false,
        approvers: vec![],
        target: Some(TargetTable {
            profile: TargetProfile::new(profile),
            settings: settings(),
            definition: None,
        }),
        applied_by: None,
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// The world's fake target, bound under [`TARGET`].
fn target(world: &FakeWorld) -> FakeTarget {
    world.fakes.targets[&TargetProfile::new(TARGET)].clone()
}

/// The world's one component published at `start` as 0.1.0 and at
/// `head` as 0.2.0, each index carrying the rebuild signer's matching
/// rebuild; `stable`'s policy requiring it, and `stable` moved to 0.2.0 by
/// `casey`, the member the policy lets claim a promotion; `cache` declared at the
/// head following `stable` on the fake target, which runs 0.1.0. The two
/// indexes.
fn applying(world: &FakeWorld) -> (Digest, Digest) {
    let mut indexes = Vec::new();
    for revision in [&world.start, &world.head] {
        passing(world, revision);
        let published = ok(one(world.publish(&world.ask(revision))), "the publish");
        let Published::Version { index, .. } = published else {
            panic!("{revision} was not published: {published:?}")
        };
        world.attach_rebuild(REBUILDER, &index, revision, true);
        indexes.push(index);
    }
    world.channel_policy(STABLE, true, None);
    let promoted = world.promote(&world.promote_ask(STABLE, To::Version(Version::new("0.2.0"))));
    assert!(
        matches!(promoted, Ok(Promoted::Moved { .. })),
        "stable to 0.2.0 answered {promoted:?}"
    );
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_on(channel(STABLE), TARGET));
    let target = target(world);
    target.runs(
        &cache(),
        Running {
            digest: indexes[0].clone(),
            converged_at: "2026-01-01T00:00:00Z".into(),
            note: None,
        },
    );
    target.at(CONVERGED);
    (indexes[0].clone(), indexes[1].clone())
}

fn ask(world: &FakeWorld) -> ApplyAsk {
    ApplyAsk {
        branch: world.main.clone(),
        component: None,
        installation: cache(),
        signer: SignerId::new(HOST),
        at: WHEN,
    }
}

fn applied(world: &FakeWorld) -> SeamResult<Applied> {
    apply(&world.seams(), &world.history(), &ask(world))
}

/// What the fake target was asked of what it runs, or to apply, in order:
/// every operation but the settings it is to be handed and the credentials
/// they name, by which the reading of the policy judges those settings,
/// whether what runs an installation gives them, and which settings name
/// outputs.
pub(super) fn asked(target: &FakeTarget) -> Vec<Call<TargetOp>> {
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
fn ops(target: &FakeTarget) -> Vec<TargetOp> {
    asked(target).into_iter().map(|c| c.op).collect()
}

fn absent(answer: SeamResult<Applied>, asked: &str) -> timber_seams::Absent {
    match answer {
        Err(SeamError::Absent(a)) => a,
        other => panic!("{asked} answered {other:?}, not absent"),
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
        self.at.set(Some(self.store.calls().len()));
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
        Target::outputs(&self.inner, installation)
    }

    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        self.inner.place(installation)
    }
}

fn the_head_applied_after_its_claims_are_judged(world: &FakeWorld) {
    let (first, second) = applying(world);
    let target = target(world);
    let at = Rc::new(Cell::new(None));
    let mut seams = world.seams();
    seams.targets.insert(
        TargetProfile::new(TARGET),
        Box::new(Watched {
            inner: target.clone(),
            store: world.fakes.store.clone(),
            at: at.clone(),
        }),
    );
    let (before, writes) = (world.fakes.store.calls().len(), world.writes().len());
    let answer = apply(&seams, &world.history(), &ask(world));
    let written = world.writes()[writes..].to_vec();
    let report = match written.as_slice() {
        [Write::Attach { subject, envelope }] if *subject == second => envelope.digest(),
        other => panic!("the apply wrote other than one claim beside the index: {other:?}"),
    };
    let stands = for_good(&answer);
    assert_eq!(
        answer,
        Ok(Applied {
            installation: cache(),
            component: ComponentName::new(COMPONENT),
            channel: ChannelName::new(STABLE),
            version: Version::new("0.2.0"),
            index: second.clone(),
            asker: Asker::Person,
            signer: SignerId::new(CASEY),
            member: Some(timber_fakes::person(MEMBER).principal),
            applied: true,
            current: Ok(first),
            running: Ok(Running {
                digest: second.clone(),
                converged_at: CONVERGED.into(),
                note: None,
            }),
            report: Ok(report),
            unattached: None,
            uncounted: Some(Ok(SignerId::new(HOST))),
            waits: None,
            unknown_keys: vec![],
            stands: Some(stands),
        }),
        "the apply named another installation, channel, version or report"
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
    let calls = asked(&target);
    assert_eq!(
        calls[0].answer,
        Ok(json!(second)),
        "desired was not handed the chain's head"
    );
    assert_eq!(
        calls[2].given["installation"],
        json!(Installation {
            name: cache(),
            channel: channel(STABLE),
            waits: false,
            settings: settings(),
        }),
        "the target was handed another installation"
    );
    handed_the_head(world, &calls[2], &second);
    let at = at.get().expect("the target was asked to apply");
    let read = |range: &[Call<StoreOp>]| {
        range
            .iter()
            .any(|c| c.op == StoreOp::ClaimsOf && c.given["digest"] == json!(second))
    };
    let store = world.fakes.store.calls();
    assert!(
        read(&store[before..at]),
        "the target was handed the version before its claims were read"
    );
    assert!(!read(&store[at..]), "the claims were read after the apply");
    assert_eq!(
        world.files_beside_git(),
        Vec::<std::path::PathBuf>::new(),
        "a record or copy file was written beside git"
    );
}

fn a_wanting_claim_stops_the_apply(world: &FakeWorld) {
    let named = |id: &str, kinds: &[ClaimKind]| NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let wanted = |kind: ClaimKind, signer: NamedSigner| RequiredClaim {
        kind,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![signer],
        asked_of: AskedOf::Every,
    };
    let refused_for = |world: &FakeWorld, claim: Why, words: &str| {
        let target = target(world);
        match applied(world) {
            Err(SeamError::Refused(r)) => assert_eq!(r.why, claim, "{words}"),
            other => panic!("an apply of a head wanting a claim answered {other:?}"),
        }
        assert!(
            !ops(&target).contains(&TargetOp::Apply),
            "the target was asked to apply: {:?}",
            ops(&target)
        );
    };

    // A claim the channel requires.
    applying(world);
    let gate = named(GATE, &[ClaimKind::Promotion]);
    world.fakes.policy.require(
        Audience::Channel(channel(STABLE)),
        Required::Channel {
            claims: vec![wanted(
                ClaimKind::Rebuild,
                named("box", &[ClaimKind::Rebuild]),
            )],
            promotes_from: None,
            promoted_by: vec![gate, crate::world::builder()],
            approvers: Approvers::NoneNamed(vec![crate::world::casey()]),
        },
    );
    refused_for(
        world,
        Why::Wanting {
            kind: ClaimKind::Rebuild,
            check: None,
            installation: None,
            signers: vec![SignerId::new("box")],
            suite: None,
            soak_time: None,
            ran: None,
        },
        "the apply was refused for another claim than the rebuild by box",
    );

    // A claim each version requires.
    let other = FakeWorld::new();
    applying(&other);
    other.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![wanted(
                ClaimKind::Review,
                named("reviewer", &[ClaimKind::Review]),
            )],
        },
    );
    refused_for(
        &other,
        Why::Wanting {
            kind: ClaimKind::Review,
            check: None,
            installation: None,
            signers: vec![SignerId::new("reviewer")],
            suite: None,
            soak_time: None,
            ran: None,
        },
        "the apply was refused for another claim than the review each version requires",
    );
}

/// A move of `stable` appended at the head of its chain, signed by
/// `signer` naming `asker` and `cause`, from `from` to the index `to`
/// of 0.1.0.
fn head_moved(
    world: &FakeWorld,
    signer: &str,
    (asker, cause): (timber_seams::Asker, Option<timber_seams::Cause>),
    from: Option<&Digest>,
    to: &Digest,
) {
    let chain = ok(
        timber_seams::DriveStore::chain(&world.fakes.drive_store, &channel(STABLE)),
        "stable's chain",
    )
    .claims;
    let predecessor = chain.last().map(timber_seams::Envelope::digest);
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let promotion = timber_seams::Promotion {
        channel: ChannelName::new(STABLE),
        component: ComponentName::new("repository"),
        to: timber_seams::Moved {
            version: Version::new("0.1.0"),
            index: to.clone(),
        },
        from: from.map(|index| timber_seams::Moved {
            version: Version::new(if index == to { "0.1.0" } else { "0.2.0" }),
            index: index.clone(),
        }),
        predecessor: predecessor.clone(),
        asker,
        cause,
        executor: None,
        policy: timber_seams::Satisfied {
            revision: world.start.clone(),
            claims: vec![],
        },
        at: WHEN + 60,
    };
    let envelope = ok(
        timber_seams::Signer::sign(
            &theirs,
            &promotion.claim(world.start.clone()),
            &SignerId::new(signer),
        ),
        "the head's sign",
    );
    ok(
        timber_seams::DriveStore::append(
            &world.fakes.drive_store,
            &channel(STABLE),
            &envelope,
            predecessor.as_ref(),
        ),
        "the head's append",
    );
}

/// That the apply was refused for `why`, the target asked nothing and
/// the drive store recording a refusal of the act `apply`.
fn stopped(world: &FakeWorld, why: Why) {
    let target = target(world);
    let asked = ops(&target).len();
    match applied(world) {
        Err(SeamError::Refused(r)) => assert_eq!(r.why, why),
        other => panic!("the apply answered {other:?}, not refused"),
    }
    assert_eq!(ops(&target).len(), asked, "the target was asked");
    let refusals = ok(
        timber_seams::DriveStore::refusals(&world.fakes.drive_store),
        "the refusals",
    );
    assert_eq!(
        refusals.last().map(|r| r.act),
        Some(timber_seams::Act::Apply),
        "the drive store recorded no refusal of the apply: {refusals:?}"
    );
}

fn a_stolen_build_keys_move_stops_the_apply(world: &FakeWorld) {
    let (first, second) = applying(world);
    world.fakes.policy.auto(&channel(STABLE), false);
    let cause = timber_seams::Cause::Publish {
        revision: world.start.clone(),
        index: first.clone(),
    };
    head_moved(
        world,
        "box",
        (timber_seams::Asker::Ci, Some(cause)),
        Some(&second),
        &first,
    );
    stopped(
        world,
        Why::NotPromoter {
            channel: channel(STABLE),
            signer: SignerId::new("box"),
            promoters: vec![SignerId::new(GATE), SignerId::new(crate::world::HOST)],
        },
    );
}

fn a_head_that_moves_from_elsewhere_stops_the_apply(world: &FakeWorld) {
    let (first, second) = applying(world);
    head_moved(
        world,
        crate::world::CASEY,
        (timber_seams::Asker::Person, None),
        Some(&first),
        &first,
    );
    stopped(
        world,
        Why::MovesFrom {
            channel: channel(STABLE),
            should: Some(second),
            names: Some(first),
        },
    );
}

/// `stable` bound to `beta`, which a person's move took to 0.2.0 alone,
/// and the head of `stable`'s chain, a person's move casey signed from
/// where its predecessor moved it, moving it to 0.1.0, which `beta`
/// never held (a-channel-is-its-component-and-its-name).
fn a_head_its_bound_channel_never_held_stops_the_apply(world: &FakeWorld) {
    let (first, second) = applying(world);
    world.channel_policy("beta", true, None);
    let promoted = world.promote(&world.promote_ask("beta", To::Version(Version::new("0.2.0"))));
    assert!(
        matches!(promoted, Ok(Promoted::Moved { .. })),
        "beta to 0.2.0 answered {promoted:?}"
    );
    world.channel_policy(STABLE, true, Some("beta"));
    head_moved(
        world,
        crate::world::CASEY,
        (timber_seams::Asker::Person, None),
        Some(&second),
        &first,
    );
    stopped(
        world,
        Why::NeverHeld {
            channel: channel(STABLE),
            promotes_from: channel("beta"),
        },
    );
}

fn an_empty_channel(world: &FakeWorld) {
    applying(world);
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_on(channel("beta"), TARGET));
    let a = absent(applied(world), "an apply of an installation following beta");
    assert_eq!(a.source.seam, Seam::DriveStore, "{a:?}");
    assert!(
        a.what.contains("beta"),
        "the answer did not name beta: {a:?}"
    );
    assert_eq!(ops(&target(world)), [], "the target was asked");
}

fn an_unbound_profile(world: &FakeWorld) {
    applying(world);
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_on(channel(STABLE), "bucket"));
    let a = absent(applied(world), "an apply of an installation on bucket");
    assert_eq!(a.source.seam, Seam::Target, "{a:?}");
    assert!(
        a.what.contains("bucket"),
        "the answer did not name bucket: {a:?}"
    );
    assert_eq!(world.target_calls(), [], "a target was asked");
}

fn an_installation_already_at_the_head(world: &FakeWorld) {
    let (_, second) = applying(world);
    let target = target(world);
    target.runs(
        &cache(),
        Running {
            digest: second.clone(),
            converged_at: "2026-02-01T00:00:00Z".into(),
            note: None,
        },
    );
    let answer = ok(applied(world), "an apply of an installation at the head");
    assert!(!answer.applied, "the answer says it applied: {answer:?}");
    assert_eq!(answer.current, Ok(second.clone()), "{answer:?}");
    assert_eq!(
        (answer.version.as_str(), &answer.index),
        ("0.2.0", &second),
        "{answer:?}"
    );
    assert_eq!(
        ops(&target),
        [TargetOp::Desired, TargetOp::Current, TargetOp::Report],
        "the target was asked to apply what it runs"
    );
}

/// `cache` following `stable`, its target the adapter `adapter` with the
/// settings and the repository's definition of it.
fn cache_defined(adapter: &str, definition: serde_json::Value) -> DeclaredInstallation {
    DeclaredInstallation {
        target: Some(TargetTable {
            profile: TargetProfile::new(adapter),
            settings: settings(),
            definition: Some(definition),
        }),
        ..cache_on(channel(STABLE), adapter)
    }
}

fn the_repositorys_definition_first(world: &FakeWorld) {
    let (_, second) = applying(world);
    let adapter = TargetProfile::new(TARGET);
    let definition = json!({ "apply": [["deploy", "{{index}}"]] });
    let made = FakeTarget::new();
    made.at(CONVERGED);
    world.fakes.adapters.makes(&adapter, &made);
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_defined(TARGET, definition.clone()));
    let answer = ok(
        applied(world),
        "an apply of an installation whose adapter the repository defines",
    );
    assert!(
        answer.applied,
        "the answer says it applied nothing: {answer:?}"
    );
    assert_eq!(
        world.fakes.adapters.handed(),
        [(adapter, definition)],
        "the maker was handed another adapter or definition"
    );
    assert_eq!(
        ops(&made),
        [
            TargetOp::Desired,
            TargetOp::Current,
            TargetOp::Apply,
            TargetOp::Report
        ],
        "the target made was not the one applied"
    );
    assert_eq!(
        asked(&made)[2].given["version"]["index"],
        json!(second),
        "the target made was handed another index than the head's"
    );
    assert_eq!(
        world.target_calls(),
        [],
        "the target bound by the adapter's name was asked"
    );
}

fn a_definition_the_maker_cannot_read(world: &FakeWorld) {
    applying(world);
    let fly = TargetProfile::new("fly");
    let words = "[adapters.fly] holds the key command, which no definition holds";
    world.fakes.adapters.refuses(&fly, words);
    let definition = json!({ "command": "flyctl deploy", "apply": [["flyctl", "deploy"]] });
    world
        .fakes
        .policy
        .declares_at(&world.head, cache_defined("fly", definition.clone()));
    match applied(world) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Target, "{u:?}");
            assert!(u.what.contains("[adapters.fly]"), "{u:?}");
            assert_eq!(
                u.said.as_deref(),
                Some(words),
                "the maker's words were not carried unchanged: {u:?}"
            );
        }
        other => panic!("an apply of a definition the maker cannot read answered {other:?}"),
    }
    assert_eq!(world.fakes.adapters.handed(), [(fly, definition)]);
    assert_eq!(world.target_calls(), [], "a target was asked");
}

/// `cache` applied by the CI service `github-actions` is applied as one
/// naming nothing that runs its apply: the target is asked the same
/// operations in the same order, applies the head's index once, and the
/// answer names them; the apply reads nothing of what runs it
/// (an-apply-runs-wherever-the-operator-binds-it).
fn an_installation_applied_by_ci(world: &FakeWorld) {
    let (first, second) = applying(world);
    world.fakes.policy.declares_at(
        &world.head,
        DeclaredInstallation {
            applied_by: Some(AppliedBy::Ci("github-actions".into())),
            ..cache_on(channel(STABLE), TARGET)
        },
    );
    let target = target(world);
    let writes = world.writes().len();
    let answer = applied(world);
    let written = world.writes()[writes..].to_vec();
    let report = match written.as_slice() {
        [Write::Attach { subject, envelope }] if *subject == second => envelope.digest(),
        other => panic!("the apply wrote other than one claim beside the index: {other:?}"),
    };
    let stands = for_good(&answer);
    assert_eq!(
        answer,
        Ok(Applied {
            installation: cache(),
            component: ComponentName::new(COMPONENT),
            channel: ChannelName::new(STABLE),
            version: Version::new("0.2.0"),
            index: second.clone(),
            asker: Asker::Person,
            signer: SignerId::new(CASEY),
            member: Some(timber_fakes::person(MEMBER).principal),
            applied: true,
            current: Ok(first),
            running: Ok(Running {
                digest: second.clone(),
                converged_at: CONVERGED.into(),
                note: None,
            }),
            report: Ok(report),
            unattached: None,
            uncounted: Some(Ok(SignerId::new(HOST))),
            waits: None,
            unknown_keys: vec![],
            stands: Some(stands),
        }),
        "an installation applied by CI was applied otherwise than one naming nothing"
    );
    assert_eq!(
        ops(&target),
        [
            TargetOp::Desired,
            TargetOp::Current,
            TargetOp::Apply,
            TargetOp::Report
        ],
        "the target was asked otherwise than for an installation naming nothing"
    );
    handed_the_head(world, &asked(&target)[2], &second);
}

/// `apply` was handed 0.2.0 at `second`, with a proof of that index and the
/// one move that [`applying`] made, `stable`'s to that version.
fn handed_the_head(world: &FakeWorld, apply: &Call<TargetOp>, second: &Digest) {
    let handed: Verified =
        serde_json::from_value(apply.given["version"].clone()).expect("a verified version");
    let proof = handed.proof().expect("a proof beside the version");
    let proof = ok(proof.cloned(), "the proof");
    let indexes: Vec<&Digest> = proof.indexes.keys().collect();
    assert_eq!(indexes, [second], "the proof is of another index");
    let (version, store) = (Version::new("0.2.0"), world.store());
    let chain = world.fakes.drive_store.chain(&channel(STABLE));
    let moves = ok(chain, "stable's chain").claims;
    let [made] = &moves[..] else {
        panic!("stable holds other than one move: {moves:?}")
    };
    let made = Claim::from_envelope(made).and_then(|claim| Promotion::of(&claim));
    let to = Moved {
        version: version.clone(),
        index: second.clone(),
    };
    assert_eq!(
        made.map(|promotion| promotion.to),
        Some(to),
        "stable's one move is to another version"
    );
    assert_eq!(
        handed,
        Verified::new(second.clone(), version, "v0.2.0", store)
            .with_proof(Ok(proof))
            .with_moves(moves),
        "the target was handed another version than the head's"
    );
}

fn a_keys_persons_move_at_an_apply(world: &FakeWorld) {
    let (first, second) = applying(world);
    crate::core::promotion::desk_approves_stable(world);
    head_moved(
        world,
        "desk",
        (timber_seams::Asker::Person, None),
        Some(&second),
        &first,
    );
    stopped(
        world,
        Why::NotAMember {
            channel: channel(STABLE),
            signer: SignerId::new("desk"),
        },
    );
}

/// `stable`'s counted approver `casey`, the head adding `alice` with no
/// signed policy over it, and `stable`'s head a move `alice` signed: the
/// apply is refused naming her, `casey` and the head's revision, and the
/// fake target is asked nothing
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
fn a_change_that_waits_at_an_apply(world: &FakeWorld) {
    let (first, second) = applying(world);
    world.approvers_change(STABLE);
    head_moved(
        world,
        crate::world::ALICE,
        (Asker::Person, None),
        Some(&second),
        &first,
    );
    stopped(
        world,
        Why::NotApprover {
            channel: channel(STABLE),
            asker: SignerId::new(crate::world::ALICE),
            approvers: vec![SignerId::new(CASEY)],
            waits: Some(world.head.clone()),
        },
    );
}

/// [`applying`], the landing of `head` judged by the gate of `start`, the
/// fake target's `files` naming outputs, and `cache` declared at the head
/// with the settings `head`, and at `start` with `judged` where it is
/// given.
fn naming_outputs(world: &FakeWorld, head: serde_json::Value, judged: Option<serde_json::Value>) {
    applying(world);
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
    target(world).names_outputs("files", false);
    let declared = |settings: serde_json::Value| {
        let mut cache = cache_on(channel(STABLE), TARGET);
        cache.target.as_mut().expect("cache has a target").settings = settings;
        cache
    };
    world.fakes.policy.declares_at(&world.head, declared(head));
    if let Some(judged) = judged {
        world
            .fakes
            .policy
            .declares_at(&world.start, declared(judged));
    }
}

/// Every table [`asked`] of the target names is `settings`, the apply's
/// among them.
fn handed_alone(target: &FakeTarget, settings: &serde_json::Value) {
    assert!(
        ops(target).contains(&TargetOp::Apply),
        "nothing was applied"
    );
    for call in asked(target) {
        assert_eq!(
            call.given["installation"]["settings"], *settings,
            "{:?} was handed other settings",
            call.op
        );
    }
}

fn a_setting_changed_after_the_judging_revision(world: &FakeWorld) {
    naming_outputs(
        world,
        json!({ "at": "new", "files": ["later", "site"] }),
        Some(json!({ "at": "old", "files": ["site"] })),
    );
    ok(applied(world), "the apply");
    handed_alone(&target(world), &json!({ "at": "new", "files": ["site"] }));
}

fn an_installation_the_judging_revision_lacks(world: &FakeWorld) {
    let head = json!({ "at": "new", "files": ["site"] });
    naming_outputs(world, head.clone(), None);
    ok(applied(world), "the apply");
    handed_alone(&target(world), &head);
}

fn an_output_the_version_lacks(world: &FakeWorld) {
    let later = json!({ "files": ["site", "later"] });
    naming_outputs(world, later.clone(), Some(later));
    let what = absent(applied(world), "an apply of an output the version lacks").what;
    for named in ["later", CACHE, world.start.as_str()] {
        assert!(what.contains(named), "{what:?} names no {named}");
    }
    assert!(
        !ops(&target(world)).contains(&TargetOp::Apply),
        "the target was asked to apply"
    );
}

/// [`applying`], the policy at the head telling `tracker` of `cache`'s
/// deploys. The index of the head's version.
fn applying_told(world: &FakeWorld) -> Digest {
    let (_, second) = applying(world);
    let tracker = ToolTold {
        integration: IntegrationName::new("tracker"),
        adapter: TargetProfile::new("tracker"),
        credential: None,
        definition: Some(json!({ "program": ["tracker"] })),
        settings: Default::default(),
        pass_env: Vec::new(),
        installations: vec![InstallationId {
            component: None,
            name: cache(),
        }],
    };
    world.fakes.policy.tells_at(&world.head, vec![tracker]);
    second
}

/// The states that `tracker` was told, in order.
fn told(world: &FakeWorld) -> Vec<String> {
    let told = world.fakes.tools.told();
    told.into_iter().map(|(_, state)| state).collect()
}

fn a_deploy_told_in_order(world: &FakeWorld) {
    applying_told(world);
    let answer = ok(applied(world), "the apply");
    assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
    let mut all: Vec<(u64, String)> = Vec::new();
    for (at, call) in world.fakes.tools.in_order() {
        if call.op == ToolsOp::Tell {
            all.push((at, call.given["state"]["state"].to_string()));
        }
    }
    for (at, call) in target(world).in_order() {
        if call.op == TargetOp::Apply {
            all.push((at, "the target's apply".into()));
        }
    }
    let recorded = world.fakes.drive_store.in_order();
    let recorded = recorded.iter().rfind(|(_, c)| c.op == DriveStoreOp::Record);
    if let Some((at, _)) = recorded {
        all.push((*at, "the report's record".into()));
    }
    all.sort();
    let order: Vec<&str> = all.iter().map(|(_, what)| what.as_str()).collect();
    assert_eq!(
        order,
        [
            "\"started\"",
            "the target's apply",
            "the report's record",
            "\"succeeded\"",
        ],
        "the deploy was told in another order"
    );
}

fn a_deploy_that_fails_told(world: &FakeWorld) {
    applying_told(world);
    let fault = Fault::Unreadable("no such stage".into());
    target(world).fault(TargetOp::Apply, fault, Times::Once);
    let answer = applied(world);
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("no such stage")),
        "the answer is not the target's: {answer:?}"
    );
    assert_eq!(told(world), ["started", "failed"]);
}

fn a_tool_that_takes_nothing(world: &FakeWorld) {
    let another = FakeWorld::new();
    applying_told(&another);
    let quiet = (applied(&another), another.writes().last().cloned());
    applying_told(world);
    world.fakes.tools.takes_nothing("tracker", "503");
    let loud = (applied(world), world.writes().last().cloned());
    assert_eq!(loud, quiet, "a tool changed the answer or the report");
    assert_eq!(told(world), ["started", "succeeded"]);
    assert_eq!(world.fakes.tools.untold_lines().len(), 2);
}

/// The version applied, its publish recorded with `commits` as those of its
/// notes: the issues with the version that the target was asked to apply,
/// and with the one of each state that `tracker` was told.
fn issues_handed(world: &FakeWorld, second: &Digest, commits: Vec<Revision>) -> Vec<Verified> {
    let noted = NotesFrom {
        last: Some("v0.1.0".into()),
        commits,
    };
    world.fakes.drive_store.noted_from(second, Some(noted));
    versions_handed(world)
}

/// The version applied: the one that the target was asked to apply, and the
/// one of each state that `tracker` was told.
fn versions_handed(world: &FakeWorld) -> Vec<Verified> {
    let answer = ok(applied(world), "the apply");
    assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
    let applies = asked(&target(world)).into_iter();
    let applies = applies.filter(|c| c.op == TargetOp::Apply);
    let mut handed: Vec<_> = applies.map(|c| c.given["version"].clone()).collect();
    let tells = world.fakes.tools.calls().into_iter();
    let tells = tells.filter(|c| c.op == ToolsOp::Tell);
    handed.extend(tells.map(|c| c.given["deploy"]["version"].clone()));
    assert_eq!(handed.len(), 3, "one apply and two states: {handed:?}");
    let read = |v| serde_json::from_value(v).expect("a verified version");
    handed.into_iter().map(read).collect()
}

fn the_issues_of_a_version_handed_over(world: &FakeWorld) {
    let second = applying_told(world);
    let named = world.repo().commit_unnamed("feat: pay by card (SHOP-142)");
    let issue: IssueKey = "SHOP-142".parse().expect("a key");
    for version in issues_handed(world, &second, vec![named, world.head.clone()]) {
        assert_eq!(version.issues(), Ok(&[issue.clone()][..]));
    }
}

/// The target runs 0.1.0, which `stable` came back to before the head: the
/// move to it and the head's own are in the one proof, and none before.
fn the_proof_of_a_version_handed_over(world: &FakeWorld) {
    let second = applying_told(world);
    for version in ["0.1.0", "0.2.0"] {
        let to = To::Version(Version::new(version));
        let moved = world.promote(&world.promote_ask(STABLE, to));
        assert!(
            matches!(moved, Ok(Promoted::Moved { .. })),
            "stable to {version} answered {moved:?}"
        );
    }
    let claims = ok(world.fakes.store.claims_of(&second), "the head's claims");
    let chain = ok(
        world.fakes.drive_store.chain(&channel(STABLE)),
        "stable's chain",
    );
    for version in versions_handed(world) {
        let proof = version.proof().expect("a proof beside the version");
        let proof = ok(proof, "the proof");
        let indexes: Vec<&Digest> = proof.indexes.keys().collect();
        assert_eq!(indexes, [&second], "the proof is of another index");
        assert_eq!(Digest::of(&proof.indexes[&second].0), second);
        assert_eq!(
            proof.claims[..claims.len()],
            claims,
            "the index's claims are not the first"
        );
        assert_eq!(proof.moves, chain.claims[1..], "the proof has other moves");
    }
}

fn a_proof_that_cannot_be_read(world: &FakeWorld) {
    applying_told(world);
    let fault = Fault::Unreadable("503".into());
    let store = &world.fakes.store;
    store.fault(StoreOp::BytesOf, fault, Times::Once);
    for version in versions_handed(world) {
        let Some(Err(SeamError::Unreadable(not))) = version.proof() else {
            panic!("handed over with {:?}", version.proof())
        };
        assert_eq!(not.said.as_deref(), Some("503"));
    }
}

/// None at the first deploy; at the move back, of the version that ran.
fn the_version_before_told_as_inactive(world: &FakeWorld) {
    applying_told(world);
    let reporter = NamedSigner {
        id: SignerId::new(HOST),
        verified_by: format!("{HOST}'s key"),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let layout = Required::Layout {
        claims: vec![],
        given: false,
        signers: vec![reporter],
    };
    world.fakes.policy.require(Audience::Layout, layout);
    ok(applied(world), "the first apply");
    assert_eq!(told(world), ["started", "succeeded"]);
    let back = world.promote(&world.promote_ask(STABLE, To::Version(Version::new("0.1.0"))));
    assert!(
        matches!(back, Ok(Promoted::Moved { .. })),
        "stable back to 0.1.0 answered {back:?}"
    );
    let answer = ok(applied(world), "the apply of the move back");
    assert!(answer.applied && answer.report.is_ok(), "{answer:?}");
    assert_eq!(
        told(world)[2..],
        ["started", "succeeded", "inactive"].map(String::from)
    );
    let calls = world.fakes.tools.calls();
    let last = calls.iter().rfind(|c| c.op == ToolsOp::Tell);
    let last = &last.expect("a state told").given;
    assert_eq!(last["state"]["before"]["version"], "0.2.0");
    assert_eq!(last["deploy"]["version"]["version"], "0.1.0");
}

fn issues_of_a_commit_that_the_history_lacks(world: &FakeWorld) {
    let second = applying_told(world);
    let lacks = Revision::new("0123456789abcdef0123456789abcdef01234567");
    for version in issues_handed(world, &second, vec![world.head.clone(), lacks.clone()]) {
        let issues = version.issues();
        let Err(SeamError::Unreadable(unread)) = &issues else {
            panic!("a commit that the history lacks answered {issues:?}")
        };
        let said = unread.said.as_deref().unwrap_or_default();
        assert!(said.contains(lacks.as_str()), "{unread:?} names no commit");
    }
}

/// The computer that the group's runs are on, its ids from 1.
struct Computer(Cell<u64>);

fn id(n: u64) -> ActId {
    ActId::parse(&format!("019b2f1e-7c40-7a11-9e2d-{n:012x}")).expect("a UUID version 7")
}

impl Host for Computer {
    fn id(&self) -> SeamResult<ActId> {
        self.0.set(self.0.get() + 1);
        Ok(id(self.0.get()))
    }
    fn now(&self) -> u64 {
        WHEN
    }
    fn waits(&self, _: u32) -> bool {
        false
    }
    fn tries_again(&self, _: u32, _: &Reached, _: &SeamError) -> bool {
        false
    }
    fn loses_its_copy(&self) -> bool {
        false
    }
    fn waits_for_its_end(&self, _: u32, _: &Reached, _: &str) -> bool {
        false
    }
    fn begins(&self) {}
    fn stands(&self) -> SeamResult<()> {
        Ok(())
    }
    fn is_over(&self) -> bool {
        false
    }
    fn since_begin(&self) -> std::time::Duration {
        std::time::Duration::ZERO
    }
    fn version(&self) -> Option<String> {
        None
    }
}

/// [`applying`], the store holding the policy that has `cache` follow
/// `stable`.
fn declared(world: &FakeWorld) -> (Digest, Digest) {
    let indexes = applying(world);
    let (component, stable) = (ComponentName::new(COMPONENT), ChannelName::new(STABLE));
    let follows = [(&component, &cache(), &stable)];
    world.fakes.drive_store.declares(&follows);
    indexes
}

fn went(world: &FakeWorld, goes: Goes<'_>) -> Went {
    let computer = Computer(Cell::new(0));
    let (seams, history) = (world.seams(), world.history());
    runs::run(&seams, &history, &ask(world), goes, None, &computer)
}

fn a_run_that_converged_under_its_start(world: &FakeWorld) {
    let (_, second) = declared(world);
    let went = went(world, Goes::ByTheRule);
    let under = went.under.as_ref().expect("a run began");
    assert_eq!((under.version.as_str(), under.try_), ("0.2.0", 1));
    let records = world.fakes.drive_store.applies_recorded();
    let [ApplyRecord::Start(start), ApplyRecord::Begin(begin), ApplyRecord::End { end, with }] =
        records.as_slice()
    else {
        panic!("recorded {records:?}")
    };
    assert_eq!(start.index, second);
    assert_eq!(under.run.as_ref(), Some(&begin.run));
    assert_eq!(begin.start, start.id);
    assert_eq!((&end.start, &end.run), (&start.id, &begin.run));
    assert_eq!(end.answer, ApplyAnswer::Converged { index: second });
    assert!(
        matches!(with.as_deref(), Some(EndsWith::Report(_))),
        "the end is held without its report"
    );
}

/// The start, a begin and an end `unreadable` are held, and no report.
fn an_apply_that_cant_read_its_key(world: &FakeWorld) {
    declared(world);
    let target = target(world);
    target.credentials(&cache(), ["CF_PRODUCTION"]);
    target.credentials_given_by(AppliedBy::Ci("github-actions".into()));
    let mut given = cache_on(channel(STABLE), TARGET);
    given.applied_by = Some(AppliedBy::Ci("github-actions".into()));
    world.fakes.policy.declares_at(&world.head, given);
    let went = went(world, Goes::ByTheRule);
    assert!(
        matches!(went.answer, Err(SeamError::Unreadable(_))),
        "answered {went:?}"
    );
    let records = world.fakes.drive_store.applies_recorded();
    let [ApplyRecord::Start(_), ApplyRecord::Begin(_), ApplyRecord::End { end, with }] =
        records.as_slice()
    else {
        panic!("recorded {records:?}")
    };
    assert!(
        matches!(&end.answer, ApplyAnswer::Unreadable { words, .. } if words.contains("CF_PRODUCTION")),
        "ended {:?}",
        end.answer
    );
    assert!(with.is_none(), "a report is held with it");
    assert!(world.fakes.drive_store.reports_recorded().is_empty());
    assert!(!ops(&target).contains(&TargetOp::Apply));
}

/// The start was replaced by one of a later move: no key is read, the target
/// is asked nothing, and no event is written.
fn a_start_that_does_not_count(world: &FakeWorld) {
    let (first, second) = declared(world);
    let store = &world.fakes.drive_store;
    let start = |n: u64, index: &Digest, replaces: Option<ActId>| ApplyStart {
        of: AppliedTo {
            component: ComponentName::new(COMPONENT),
            installation: cache(),
        },
        id: id(n),
        channel: ChannelName::new(STABLE),
        index: index.clone(),
        try_: 1,
        wait_until: WHEN + 900,
        replaces,
        asked: None,
        at: WHEN,
    };
    store.place_apply(&ApplyRecord::Start(start(90, &second, None)));
    let back = world.promote(&world.promote_ask(STABLE, To::Version(Version::new("0.1.0"))));
    assert!(matches!(back, Ok(Promoted::Moved { .. })), "{back:?}");
    store.place_apply(&ApplyRecord::Start(start(91, &first, Some(id(90)))));
    let went = went(world, Goes::Under(&id(90)));
    let why = went.nothing.as_deref().unwrap_or_default();
    assert!(why.contains(id(91).as_str()), "answered {went:?}");
    assert!(world.fakes.credentials.reads().is_empty());
    assert!(ops(&target(world)).is_empty(), "the target was asked");
    assert!(store.applies_recorded().is_empty());
}
