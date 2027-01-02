//! A person's move of a channel to a version that it held before, over the
//! fakes: taken on their approval alone, and applied, where an earlier move of
//! the channel's own chain counted
//! (stable-moves-once-every-requirement-of-its-policy-holds,
//! each-apply-checks-the-whole-move-it-runs).

use timber_core::{promote, Applied, ApplyAsk, Asked, PromoteAsk, Promoted, To};
use timber_fakes::{Fault, KeysOp, Times};
use timber_seams::{
    catalogue, Act, ActRefused, Approvers, Audience, ChannelName, Claim, ClaimKind, ComponentName,
    DeclaredInstallation, Digest, DriveStore, InstallationName, NamedSigner, Outcome, Record,
    Required, RequiredClaim, Revision, Seam, SeamError, SeamResult, SignerId, Source, Suite,
    TargetProfile, TargetTable, TestOutcome, TestResult, Version, Why,
};
use timber_verify::checking::HeldBefore;

use crate::check::{
    e2e_on_staging, soak_of_staging_for_48h, staging_declared, staging_reported_of, HOUR, MONDAY,
};
use crate::moves::{appended, host, keyed, promoter, refusal, STUDIO};
use crate::promotion::{stable, Two};
use crate::world::{self, World};

/// When `stable` first moved to each version, and when `staging`'s apply of
/// 0.2.0 then failed.
const FIRST_AT: u64 = MONDAY + 48 * HOUR;
const SECOND_AT: u64 = MONDAY + 72 * HOUR;
const FAILED_AT: u64 = MONDAY + 73 * HOUR;

/// `stable`'s policy at `revision`, or at every one: what it asks, and its
/// promoters.
fn asks(
    world: &World,
    revision: Option<&Revision>,
    claims: Vec<RequiredClaim>,
    promoted_by: Vec<NamedSigner>,
) {
    let of = Audience::Channel(stable());
    let required = Required::Channel {
        claims,
        promotes_from: None,
        promoted_by,
        approvers: Approvers::NoneNamed(vec![world::casey()]),
    };
    match revision {
        Some(revision) => world.fakes.policy.require_at(revision, of, required),
        None => world.fakes.policy.require(of, required),
    }
}

/// `casey`'s ask of `stable`, made at `at`.
fn ask(world: &World, to: To, at: u64) -> PromoteAsk {
    PromoteAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        channel: stable().name,
        to,
        from: None,
        at,
    }
}

fn version(version: &str) -> To {
    To::Version(Version::new(version))
}

/// `stable` moved `to` by `casey` at `at`; the move's claim.
fn moved(world: &World, to: To, at: u64) -> Digest {
    match world.casey_moves(&ask(world, to, at)) {
        Ok(Promoted::Moved { claim, .. }) => claim,
        other => panic!("stable answered {other:?}, not a move"),
    }
}

/// The earlier move that `stable`'s move `to` goes back to, and the claims
/// that the move names.
fn held(world: &World, to: To, at: u64) -> (Option<HeldBefore>, Vec<Digest>) {
    let ask = ask(world, to, at);
    match promote(&world.fakes.seams(), &world.history(), &ask) {
        Ok(Asked::Move {
            held_before,
            policy,
            ..
        }) => (held_before, policy.claims),
        other => panic!("the ask answered {other:?}, not a move"),
    }
}

/// `stable` asks for a soak of `staging` for 48h, which ran 0.1.0 from
/// Monday and 0.2.0 from Tuesday.
fn soaked() -> Two {
    let two = keyed();
    let world = &two.world;
    let promoters = vec![promoter(STUDIO), host()];
    asks(world, None, vec![soak_of_staging_for_48h()], promoters);
    staging_declared(world);
    staging_reported_of(world, "0.1.0", &two.first, MONDAY);
    staging_reported_of(world, "0.2.0", &two.second, MONDAY + 24 * HOUR);
    two
}

/// `staging`'s target refused an apply at [`FAILED_AT`], which ends each soak
/// on it.
fn staging_failed(world: &World) {
    let refused = ActRefused {
        act: Act::Apply,
        branch: None,
        revision: None,
        component: Some(ComponentName::new("lib")),
        version: Some(Version::new("0.2.0")),
        channel: Some(ChannelName::new("beta")),
        installation: Some(InstallationName::new("staging")),
        index: None,
        source: Source::new(Seam::Target, "fake"),
        words: "the apply did not converge".into(),
        at: FAILED_AT,
    };
    let store = &world.fakes.drive_store;
    store.record(&Record::Refusal(refused)).unwrap();
}

/// [`soaked`], `stable` moved to 0.1.0 and to 0.2.0 on the soaks that held,
/// and the apply of 0.2.0 failed since; the claims of the two moves.
fn failed() -> (Two, Digest, Digest) {
    let two = soaked();
    let first = moved(&two.world, version("0.1.0"), FIRST_AT);
    let second = moved(&two.world, version("0.2.0"), SECOND_AT);
    staging_failed(&two.world);
    (two, first, second)
}

/// What `edge`, an installation on `stable` that the policy at `head`
/// declares, answered an apply.
fn applied(world: &mut World, head: &Revision) -> SeamResult<Applied> {
    let edge = InstallationName::new("edge");
    let profile = TargetProfile::new("fake");
    world.fakes.policy.declares_at(
        head,
        DeclaredInstallation {
            name: edge.clone(),
            channel: stable(),
            waits: false,
            approvers: vec![],
            target: Some(TargetTable {
                profile: profile.clone(),
                settings: serde_json::json!({}),
                definition: None,
            }),
            applied_by: None,
            setup: vec![],
            address: None,
            agents: Default::default(),
        },
    );
    world.fakes.target(&profile).runs_nothing(&edge);
    world.fakes.signer.hold(&SignerId::new(STUDIO));
    timber_core::apply(
        &world.fakes.seams(),
        &world.history(),
        &ApplyAsk {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            installation: edge,
            signer: SignerId::new(STUDIO),
            at: FAILED_AT + 2 * HOUR,
        },
    )
}

/// The apply handed the target `version`.
fn gives(answer: SeamResult<Applied>, version: &str) {
    match answer {
        Ok(applied) => assert!(
            applied.applied && applied.version.as_str() == version,
            "{applied:?}"
        ),
        Err(not) => panic!("the apply answered {not:?}"),
    }
}

/// The soak of `staging` is why `answer` is refused; its words.
fn wants_the_soak(answer: SeamResult<impl std::fmt::Debug>) -> String {
    let refused = refusal(answer);
    assert!(
        matches!(&refused.why, Why::Wanting { soak_time: Some(_), installation: Some(i), .. }
            if i.as_str() == "staging"),
        "{refused:?}"
    );
    refused.said.unwrap_or_default()
}

// Requirement: A person's move back asks for their approval alone

/// The failed apply ended the soak of 0.1.0, and the move back is taken a
/// minute later and applied. Back and the version by its name ask the same.
#[test]
fn a_move_back_after_a_failed_apply_is_taken_at_once_and_applied() {
    let (mut two, first, _) = failed();
    let world = &mut two.world;
    let at = FAILED_AT + 60;
    let before = HeldBefore {
        claim: first,
        at: FIRST_AT,
    };
    for to in [To::Back, version("0.1.0")] {
        assert_eq!(held(world, to, at), (Some(before.clone()), vec![]));
    }
    moved(world, To::Back, at);
    let head = world.head.clone();
    gives(applied(world, &head), "0.1.0");
}

/// A test of `suite` on `staging` at `index`, a version of `revision`, that
/// came out as `result`.
fn tested(
    world: &World,
    (index, revision): (&Digest, &Revision),
    suite: &str,
    result: TestOutcome,
) {
    let result = TestResult {
        result,
        suite: Some(Suite::new(suite)),
        installation: Some(InstallationName::new("staging")),
    };
    let claim = Claim {
        subject: index.clone(),
        kind: ClaimKind::Test,
        revision: revision.clone(),
        build: None,
        body: catalogue::test(&result, revision, None),
    };
    world::attached(world, "qa", &claim);
}

/// `stable` asks for the suite `e2e` and the check `lint`, which passed at
/// both versions. It is at 0.2.0, and held 0.1.0 before where `held`. Since
/// then `lint` failed at 0.1.0, and the landed head asks for the suite `smoke`
/// too, which failed there; that head.
fn failing_today(held: bool) -> (Two, Revision) {
    let two = keyed();
    let world = &two.world;
    let promoters = || vec![promoter(STUDIO), host()];
    let required = || vec![e2e_on_staging(), world::required_check("lint")];
    asks(world, None, required(), promoters());
    let versions = [(&two.first, &world.start), (&two.second, &world.head)];
    for (index, revision) in versions {
        tested(world, (index, revision), "e2e", TestOutcome::Passed);
        world.checked(revision, "lint", Outcome::Pass, world::FORGE);
    }
    if held {
        moved(world, version("0.1.0"), FIRST_AT);
    }
    moved(world, version("0.2.0"), SECOND_AT);

    world.checked(&world.start, "lint", Outcome::Fail, world::FORGE);
    tested(world, versions[0], "smoke", TestOutcome::Failed);
    let next = world.next("chore: stable asks for the smoke suite");
    let smoke = RequiredClaim {
        suite: Some(Suite::new("smoke")),
        ..e2e_on_staging()
    };
    let more = [required(), vec![smoke]].concat();
    asks(world, Some(&next), more, promoters());
    (two, next)
}

#[test]
fn a_move_back_asks_for_no_suite_and_no_check_that_fails_today() {
    let (two, _) = failing_today(false);
    let to = ask(&two.world, version("0.1.0"), FAILED_AT);
    let refused = refusal(two.world.casey_moves(&to));
    assert!(
        matches!(refused.why, Why::ChecksWanting { .. }),
        "{refused:?}"
    );

    let (mut two, head) = failing_today(true);
    moved(&two.world, To::Back, FAILED_AT);
    gives(applied(&mut two.world, &head), "0.1.0");
}

/// From 0.1.0 forward again to 0.2.0, which it held: the same rule.
#[test]
fn a_move_forward_to_a_version_held_before_is_taken_on_the_approval_alone() {
    let (mut two, _, second) = failed();
    let world = &mut two.world;
    moved(world, To::Back, FAILED_AT + 60);
    let (before, _) = held(world, version("0.2.0"), FAILED_AT + 120);
    assert_eq!(before.map(|held| held.claim), Some(second));
    moved(world, version("0.2.0"), FAILED_AT + 120);
    let head = world.head.clone();
    gives(applied(world, &head), "0.2.0");
}

// Requirement: Only an earlier move that counted opens a way back

#[test]
fn a_move_to_an_older_version_never_held_is_refused_naming_the_soak() {
    let Two { world, .. } = soaked();
    moved(&world, version("0.2.0"), SECOND_AT);
    staging_failed(&world);
    wants_the_soak(world.casey_moves(&ask(&world, version("0.1.0"), FAILED_AT + 60)));
    assert_eq!(chain_len(&world), 1);
}

fn chain_len(world: &World) -> usize {
    let chain = world.fakes.drive_store.chain(&stable()).unwrap();
    chain.claims.len()
}

/// A move that no promoter signed, and one that a promoter signed with no
/// soak: neither counted, and the refusal names each that it read.
#[test]
fn an_earlier_move_that_did_not_count_opens_no_way_back() {
    for signer in ["stranger", STUDIO] {
        let Two { world, first, .. } = soaked();
        let uncounted = appended(&world, &stable(), signer, ("0.1.0", &first));
        moved(&world, version("0.2.0"), SECOND_AT);
        staging_failed(&world);
        let back = ask(&world, To::Back, FAILED_AT + 60);
        let said = wants_the_soak(world.casey_moves(&back));
        assert!(said.contains(uncounted.digest().as_str()), "{said}");
        assert_eq!(chain_len(&world), 2, "{signer}");
    }
}

/// `studio` alone moved `stable` to 0.1.0, and the head lists it no more.
#[test]
fn a_dropped_promoters_earlier_move_opens_no_way_back() {
    let Two { world, first, .. } = keyed();
    let earlier = appended(&world, &stable(), STUDIO, ("0.1.0", &first));
    moved(&world, version("0.2.0"), SECOND_AT);
    let back = ask(&world, To::Back, FAILED_AT);
    let (before, _) = held(&world, To::Back, FAILED_AT);
    assert_eq!(before.map(|held| held.claim), Some(earlier.digest()));

    let next = world.next("chore: studio is gone");
    let suite = vec![e2e_on_staging()];
    asks(&world, Some(&next), suite, vec![host()]);
    let refused = refusal(world.casey_moves(&back));
    assert!(matches!(refused.why, Why::Wanting { .. }), "{refused:?}");
    let said = refused.said.unwrap_or_default();
    assert!(said.contains(earlier.digest().as_str()), "{said}");
}

/// How the earlier move stands cannot be read: the move back is unreadable and
/// never refused, and nothing is appended.
#[test]
fn an_earlier_move_that_cannot_be_read_leaves_the_move_back_unreadable() {
    let (Two { world, .. }, ..) = failed();
    world.fakes.keys.fault(
        KeysOp::Standing,
        Fault::Unreadable("the ledger's head was refused".into()),
        Times::UntilHealed,
    );
    let back = ask(&world, To::Back, FAILED_AT + 60);
    let answer = promote(&world.fakes.seams(), &world.history(), &back);
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    assert_eq!(chain_len(&world), 2);
}

/// Two moves back, the first of them between: both name the first move that
/// counted, and none rests on another move back.
#[test]
fn two_moves_back_are_both_judged_by_the_first_move_that_counted() {
    let (mut two, first, _) = failed();
    let world = &mut two.world;
    for at in [FAILED_AT + 60, FAILED_AT + 180] {
        let (before, _) = held(world, To::Back, at);
        assert_eq!(before.map(|held| held.claim), Some(first.clone()));
        moved(world, To::Back, at);
        moved(world, version("0.2.0"), at + 60);
    }
    moved(world, To::Back, FAILED_AT + 300);
    let head = world.head.clone();
    gives(applied(world, &head), "0.1.0");
}

// Requirement: The policy's own move back meets each requirement

/// `studio`, a promoter, moves `stable` back to 0.1.0, which it held: an
/// apply still asks for the soak.
#[test]
fn the_policys_own_move_back_still_meets_each_requirement() {
    let (mut two, ..) = failed();
    appended(&two.world, &stable(), STUDIO, ("0.1.0", &two.first));
    let head = two.world.head.clone();
    wants_the_soak(applied(&mut two.world, &head));
}

// Requirement: A move back asks for the version's own proof

/// The head lists main's CI job, which built each version, for nothing: no
/// build record of 0.1.0 counts, whether or not `stable` held it.
#[test]
fn a_version_without_its_build_record_is_refused_held_before_or_not() {
    for held in [true, false] {
        let Two { world, .. } = soaked();
        if held {
            moved(&world, version("0.1.0"), FIRST_AT);
        }
        moved(&world, version("0.2.0"), SECOND_AT);
        let next = world.next("chore: another builder");
        asks(&world, Some(&next), vec![], vec![promoter(STUDIO)]);
        let to = ask(&world, version("0.1.0"), FAILED_AT);
        let refused = refusal(world.casey_moves(&to));
        assert!(
            matches!(refused.why, Why::BuildRecord { .. }),
            "held {held}: {refused:?}"
        );
    }
}
