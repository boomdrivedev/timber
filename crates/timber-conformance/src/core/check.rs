//! The checks' group: the one judgment each check of a move makes, which
//! the policy's move, a person's move and each apply call, over the fakes
//! (a-channel-move-is-signed-by-whoever-makes-it): the policy read at the
//! landed head, the version judged by its claims, the landing and the
//! policy alone, artifact by artifact against the claims each version
//! requires and then the channel's own, counted or refused whole; a
//! rebuild counted, never made; each move's signer held to the list its
//! kind names; and each move held to start where its predecessor moved
//! the channel to.
//!
//! The policies here ask the landing's verdict, a review and a rebuild of
//! built artifacts alone, so a version's notes, rendered with no build,
//! are asked the publisher's provenance and the claims about the version
//! (a-versions-notes-are-rendered-by-the-version-rules-tool).

use timber_core::check::{self, Asked, Count, Judging, Subject, WhyWanting};
use timber_core::{Landed, Published};
use timber_fakes::{DriveStoreOp, FakeLanding, FakeSigner, FakeStore, OneStore, PolicyOp, StoreOp};
use timber_seams::{
    Approvers, AskedOf, Asker, Audience, Cause, ChannelId, ChannelName, Check, Claim, ClaimKind,
    DeclaredChannel, Digest, Envelope, Held, InstallationName, Manifest, Moved, Name, NamedSigner,
    Outcome, Promotion, PromotionPolicy, Put, Required, RequiredClaim, Revision, Satisfied,
    SeamError, SeamResult, Seams, Signer, SignerId, Store, Version, Why,
};

use crate::core::apply::asked;
use crate::core::publish::{one, tasks_passed, version_of, VERSION};
use crate::world::{build_of, FakeWorld, HOST, LANDING, POLICY};
use crate::{ok, Scenario};

pub const GROUP: &str = "check";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "the policy at the landed head",
            plays: None,
            cites: &[107],
            run: the_policy_at_the_landed_head,
        },
        Scenario {
            name: "judged by the claims, the landing and the policy alone",
            plays: None,
            cites: &[29],
            run: judged_by_the_claims_the_landing_and_the_policy_alone,
        },
        Scenario {
            name: "one artifact wanting refuses the version",
            plays: None,
            cites: &[28],
            run: one_artifact_wanting_refuses_the_version,
        },
        Scenario {
            name: "the claims each version requires come before the channel's",
            plays: None,
            cites: &[28, 134],
            run: the_claims_each_version_requires_come_before_the_channels,
        },
        Scenario {
            name: "each artifact by its making",
            plays: None,
            cites: &[28, 134],
            run: each_artifact_by_its_making,
        },
        Scenario {
            name: "an independent rebuild",
            plays: None,
            cites: &[30],
            run: an_independent_rebuild,
        },
        Scenario {
            name: "each kind counted through its own list",
            plays: None,
            cites: &[9, 32],
            run: each_kind_counted_through_its_own_list,
        },
        Scenario {
            name: "a move that does not fit how the channel moves",
            plays: None,
            cites: &[9, 32],
            run: a_move_that_does_not_fit_how_the_channel_moves,
        },
        Scenario {
            name: "the policy's move of a manual channel",
            plays: None,
            cites: &[9, 32],
            run: the_policys_move_of_a_manual_channel,
        },
        Scenario {
            name: "where a move moves from",
            plays: None,
            cites: &[35, 105],
            run: where_a_move_moves_from,
        },
        Scenario {
            name: "one judgment for three callers",
            plays: None,
            cites: &[28, 42],
            run: one_judgment_for_three_callers,
        },
        Scenario {
            name: "a policy's move by a workflow in no run, or on another branch",
            plays: None,
            cites: &[9, 32],
            run: a_policys_move_by_a_key_or_on_another_branch,
        },
        Scenario {
            name: "a computer's key moves beta, and an apply runs it",
            plays: None,
            cites: &[9, 32],
            run: a_computers_key_moves_beta_and_an_apply_runs_it,
        },
        Scenario {
            name: "a key named for provenance alone",
            plays: None,
            cites: &[9, 32],
            run: a_key_named_for_provenance_alone_moves_nothing,
        },
        Scenario {
            name: "a key taken out of the policy",
            plays: None,
            cites: &[9, 32],
            run: a_key_taken_out_of_the_policy_moves_nothing,
        },
        Scenario {
            name: "a computer's version that never landed",
            plays: None,
            cites: &[9, 32],
            run: a_computers_version_that_never_landed_moves_nothing,
        },
        Scenario {
            name: "built by a computer and moved by a workflow",
            plays: None,
            cites: &[9, 32],
            run: a_computer_builds_and_a_workflow_moves,
        },
        Scenario {
            name: "a person's move that a key signs",
            plays: None,
            cites: &[9, 32],
            run: a_key_that_signs_a_persons_move_is_refused,
        },
        Scenario {
            name: "a version built elsewhere",
            plays: None,
            cites: &[13, 32],
            run: a_version_built_elsewhere,
        },
        Scenario {
            name: "a person's move by main's CI job",
            plays: None,
            cites: &[9, 32],
            run: a_persons_move_by_mains_ci_job,
        },
        Scenario {
            name: "a member's person's move made in a run",
            plays: None,
            cites: &[9, 32],
            run: a_members_person_move_made_in_a_run,
        },
        Scenario {
            name: "told before it is appended",
            plays: None,
            cites: &[32, 35],
            run: told_before_it_is_appended,
        },
        Scenario {
            name: "a promotion that names no kind, met by every check",
            plays: None,
            cites: &[9, 32, 47],
            run: a_promotion_that_names_no_kind_met_by_every_check,
        },
        Scenario {
            name: "one move answered alike by an apply and a layout",
            plays: None,
            cites: &[9, 47],
            run: one_move_answered_alike_by_an_apply_and_a_layout,
        },
        Scenario {
            name: "a failed test",
            plays: None,
            cites: &[9, 43, 91],
            run: a_failed_test,
        },
        Scenario {
            name: "a soak across three versions",
            plays: None,
            cites: &[9, 43, 91],
            run: a_soak_across_three_versions,
        },
        Scenario {
            name: "a failed apply ends a soak",
            plays: None,
            cites: &[9, 43, 91],
            run: a_failed_apply_ends_a_soak,
        },
        Scenario {
            name: "an apply's check as of the move's moment",
            plays: None,
            cites: &[9, 43, 91],
            run: an_applys_check_as_of_the_moves_moment,
        },
        Scenario {
            name: "a test of another suite or on another installation",
            plays: None,
            cites: &[9, 43, 91],
            run: a_test_of_another_suite_or_on_another_installation,
        },
        Scenario {
            name: "a move back ends a soak",
            plays: None,
            cites: &[9, 43, 91],
            run: a_move_back_ends_a_soak,
        },
        Scenario {
            name: "a required check",
            plays: None,
            cites: &[9, 43, 91],
            run: a_required_check,
        },
        Scenario {
            name: "an acceptance landed after the version",
            plays: None,
            cites: &[107],
            run: an_acceptance_landed_after_the_version,
        },
        Scenario {
            name: "a signer the head drops",
            plays: None,
            cites: &[107],
            run: a_signer_the_head_drops,
        },
        Scenario {
            name: "a claim of another project by a listed key",
            plays: None,
            cites: &[9, 28, 42],
            run: a_claim_of_another_project_by_a_listed_key,
        },
    ]
}

pub(crate) const BETA: &str = "beta";

pub(crate) fn beta() -> ChannelId {
    ChannelId::new(None, ChannelName::new(BETA))
}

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

pub(crate) fn provenance_from(signer: NamedSigner) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![signer],
        asked_of: AskedOf::Every,
    }
}

/// The landing's verdict of `test`, asked of built artifacts alone
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
pub(crate) fn test_from_the_landing() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new("test")),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named(LANDING, &[ClaimKind::Verdict], &["test"])],
        asked_of: AskedOf::Built,
    }
}

/// The reviewer's review, asked of built artifacts alone
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
pub(crate) fn review() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Review,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named("reviewer", &[ClaimKind::Review], &[])],
        asked_of: AskedOf::Built,
    }
}

/// The claims each version requires: the host's provenance and the
/// landing's verdict of `test`.
pub(crate) fn each_version() -> Vec<RequiredClaim> {
    vec![
        provenance_from(named(HOST, &[ClaimKind::Provenance], &[])),
        test_from_the_landing(),
    ]
}

/// `beta`'s policy requiring `claims`, `main` its promoter and `desk` its
/// one approver.
pub(crate) fn beta_requiring(claims: Vec<RequiredClaim>) -> Required {
    Required::Channel {
        claims,
        bound_to: None,
        promoted_by: vec![named("main", &[ClaimKind::Promotion], &[])],
        approvers: Approvers::NoneNamed(vec![named("desk", &[ClaimKind::Promotion], &[])]),
    }
}

/// The policy file landed, each output built and given `verdicts` at that
/// revision, the cache entries they pass on pushed, `each_version` the
/// claims each version requires and `beta` following each publish under
/// [`beta_requiring`] nothing more; and the revision published.
pub(crate) fn offered_with(
    world: &FakeWorld,
    each_version: Vec<RequiredClaim>,
    verdicts: impl Fn(&Revision) -> Vec<timber_seams::Verdict>,
) -> Published {
    offered_by(world, HOST, each_version, verdicts)
}

/// [`offered_with`], the version published by `by`, which signs as
/// main's CI job in a run on `main` ([`FakeWorld::in_run`]), or by its key
/// where it is listed by one ([`FakeWorld::by_key`]); the host's
/// signer holds the host's identity again after. Each output's task's
/// passing verdict is landed after `verdicts`, which a publish restores
/// the output by.
pub(crate) fn offered_by(
    world: &FakeWorld,
    by: &str,
    each_version: Vec<RequiredClaim>,
    verdicts: impl Fn(&Revision) -> Vec<timber_seams::Verdict>,
) -> Published {
    let revision = world.land_policy(POLICY);
    let mut verdicts = verdicts(&revision);
    verdicts.extend(tasks_passed(world, &revision));
    world.land(&revision, &verdicts);
    world.pushed(&verdicts);
    world.outputs(
        &revision,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    let policy = &world.fakes.policy;
    policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: each_version,
        },
    );
    policy.require(Audience::Channel(beta()), beta_requiring(vec![]));
    policy.auto(&beta(), false);
    if !world.is_by_key(by) {
        world.in_run(by);
    }
    world.fakes.signer.hold(&SignerId::new(by));
    let ask = timber_core::Ask {
        signer: SignerId::new(by),
        ..world.ask(&revision)
    };
    let published = ok(one(world.publish(&ask)), "the publish");
    world.fakes.signer.hold(&world.host);
    published
}

/// The version offered under `each_version`, the landing's passing
/// verdicts of `test` on each output's build.
pub(crate) fn offered_under(world: &FakeWorld, each_version: Vec<RequiredClaim>) -> Published {
    offered_with(world, each_version, |revision| {
        ["site", "server"]
            .iter()
            .map(|o| {
                world.verdict(
                    revision,
                    "test",
                    &build_of(o, revision),
                    Outcome::Pass,
                    LANDING,
                )
            })
            .collect()
    })
}

pub(crate) fn revision_of(published: &Published) -> Revision {
    match published {
        Published::Version { revision, .. } => revision.clone(),
        Published::Unchanged { .. } => panic!("unchanged: {published:?}"),
    }
}

/// Each artifact a published answer names, by digest and output.
pub(crate) fn artifacts(published: &Published) -> Vec<(Digest, String)> {
    match published {
        Published::Version { artifacts, .. } => artifacts
            .iter()
            .map(|a| (a.digest.clone(), a.output.to_string()))
            .collect(),
        Published::Unchanged { .. } => panic!("unchanged: {published:?}"),
    }
}

/// The notes a published answer names: their artifact's digest and the
/// envelope of the provenance the publisher attached to them
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
pub(crate) fn notes_of(published: &Published) -> (Digest, Digest) {
    match published {
        Published::Version {
            notes: Some(notes), ..
        } => (notes.digest.clone(), notes.claims[0].envelope.clone()),
        other => panic!("no notes: {other:?}"),
    }
}

/// The artifact a published answer names for `output`.
pub(crate) fn artifact_of(published: &Published, output: &str) -> Digest {
    artifacts(published)
        .into_iter()
        .find(|(_, o)| o == output)
        .map(|(d, _)| d)
        .unwrap_or_else(|| panic!("no {output} was offered"))
}

/// The check of a move of `beta`, under `required`, to [`VERSION`],
/// over `seams`, at the branch's landed head.
fn checked_over(
    world: &FakeWorld,
    seams: &Seams,
    required: &Required,
) -> SeamResult<(Judging, Count)> {
    checked_as_of(world, seams, required, timber_fakes::NOW)
}

/// [`checked_over`], judged as of `at`, by any check but the policy's
/// move.
fn checked_as_of(
    world: &FakeWorld,
    seams: &Seams,
    required: &Required,
    at: u64,
) -> SeamResult<(Judging, Count)> {
    let history = world.history();
    let head = history.head(&world.main)?;
    let at_head = Landed::check(seams.landing.as_ref(), &world.main, &head)?;
    let declarations = ok(
        timber_seams::Policy::declarations(&world.fakes.policy, &head),
        "the declarations",
    );
    let component = declarations.components[0].clone();
    check::judge(
        seams,
        &history,
        &Asked {
            branch: &world.main,
            at_head: &at_head,
            component: &component,
            subject: &Subject::Named(Version::new(VERSION)),
            counted: None,
            at,
            acted: false,
        },
        (&beta(), required),
    )
}

/// The check of a move of `beta`, under `required`, over the world's
/// seams.
pub(crate) fn checked(world: &FakeWorld, required: &Required) -> SeamResult<(Judging, Count)> {
    checked_over(world, &world.seams(), required)
}

pub(crate) fn wanting(answer: SeamResult<(Judging, Count)>) -> (Digest, RequiredClaim, WhyWanting) {
    match answer {
        Ok((
            _,
            Count::Wanting {
                artifact,
                wanting,
                why,
                ..
            },
        )) => (artifact, wanting, why),
        other => panic!("the version was not refused: {other:?}"),
    }
}

pub(crate) fn counted(answer: SeamResult<(Judging, Count)>) -> Vec<Digest> {
    match answer {
        Ok((_, Count::Counted { claims })) => claims,
        other => panic!("the version was not counted: {other:?}"),
    }
}

fn the_policy_at_the_landed_head(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let later = world.land_policy(POLICY);
    world.fakes.policy.require_at(
        &later,
        Audience::Channel(beta()),
        beta_requiring(vec![review()]),
    );
    let policy = world.fakes.policy.calls().len();
    let head = ok(world.history().head(&world.main), "main's head");
    let required = ok(
        timber_seams::Policy::policy_for(&world.fakes.policy, &head, &Audience::Channel(beta())),
        "beta's policy",
    );
    let answer = checked(world, &required);
    let Ok((judging, Count::Wanting { wanting, .. })) = &answer else {
        panic!("the version was not refused under the later policy: {answer:?}")
    };
    assert_eq!(judging.revision, revision_of(&published));
    assert_eq!(judging.policy_at, later, "the policy was read elsewhere");
    assert_eq!(wanting, &review());
    let own = judging.revision.as_str();
    let acceptance = serde_json::json!(Audience::Acceptance);
    let mut accepted = 0;
    for call in &world.fakes.policy.calls()[policy..] {
        let of_acceptance = call.given["audience"] == acceptance;
        accepted += usize::from(of_acceptance);
        // The declarations are asked at both, each side's claims by its own,
        // and the keys that the policy was read without, and the digest that
        // the version's provenances name, at the version's, which is below
        // the head.
        let at_own = call.given["revision"] == own;
        assert!(
            if of_acceptance {
                at_own
            } else {
                call.given["revision"] == later.as_str()
                    || (at_own
                        && matches!(
                            call.op,
                            PolicyOp::Declarations | PolicyOp::UnknownKeys | PolicyOp::SignedOver
                        ))
            },
            "the policy was asked {:?} at {}",
            call.op,
            call.given["revision"]
        );
    }
    assert_eq!(accepted, 1, "acceptance was not asked once");
}

/// A version whose landing names a judging revision, and an acceptance
/// landed after it that adds a review the version lacks: a move of `beta`
/// counts the version, acceptance and the declarations read at the judging
/// revision (each-check-of-a-move-works-out-the-acceptance).
fn an_acceptance_landed_after_the_version(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let revision = revision_of(&published);
    world
        .fakes
        .landing
        .land_judged(&world.main, &revision, &world.start);
    let later = world.land_policy(POLICY);
    let mut stricter = each_version();
    stricter.push(review());
    world.fakes.policy.require_at(
        &later,
        Audience::Acceptance,
        Required::Acceptance { claims: stricter },
    );
    let policy = world.fakes.policy.calls().len();
    let answer = checked(world, &beta_requiring(vec![]));
    let Ok((judging, Count::Counted { .. })) = &answer else {
        panic!("an acceptance landed later refused the version: {answer:?}")
    };
    assert_eq!(judging.acceptance_at, world.start);
    let calls = world.fakes.policy.calls();
    let at_the_start = |op: PolicyOp| {
        calls[policy..]
            .iter()
            .any(|c| c.op == op && c.given["revision"] == world.start.as_str())
    };
    assert!(at_the_start(PolicyOp::PolicyFor), "acceptance's reading");
    assert!(at_the_start(PolicyOp::Declarations), "the declarations'");
}

/// `beta` moved to the version counting its publisher's provenance, and the
/// head lists the publisher no more: a new move of `stable` is refused
/// naming the provenance, and an apply of an installation on `beta` hands
/// its target the version (each-check-of-a-move-works-out-the-acceptance).
fn a_signer_the_head_drops(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (version, index) = version_of(&published);
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    for channel in [beta(), stable.clone()] {
        world.fakes.policy.require(
            Audience::Channel(channel),
            Required::Channel {
                claims: vec![],
                bound_to: None,
                promoted_by: vec![named(HOST, &[ClaimKind::Promotion], &[])],
                approvers: Approvers::NoneNamed(vec![crate::world::chuck()]),
            },
        );
    }
    ok(
        world.promote(&world.promote_ask(BETA, timber_core::To::Version(version.clone()))),
        "beta's move",
    );

    let head = world.land_policy(POLICY);
    let landing = named(LANDING, &[ClaimKind::Verdict], &["test"]);
    world.fakes.policy.signers_at(&head, &[landing]);
    let to = timber_core::To::Version(version.clone());
    let (why, _) = refusal_of(
        world.promote(&world.promote_ask("stable", to)),
        "stable's move",
    );
    assert!(
        matches!(
            &why,
            Why::Wanting { kind: ClaimKind::Provenance, signers, .. }
                if *signers == [SignerId::new(HOST)]
        ),
        "stable's move was refused for another reason: {why:?}"
    );

    let (answer, asked) = applied_on(world, &beta());
    let applied = ok(answer, "the apply of beta's version");
    assert_eq!(applied.index, *index);
    assert!(asked, "the target was asked nothing");
}

fn judged_by_the_claims_the_landing_and_the_policy_alone(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (_, index) = version_of(&published);
    let revision = revision_of(&published);

    // A version whose revision the landing has not landed.
    let later = world.land_policy(POLICY);
    let landing = FakeLanding::new();
    landing.land(&world.main, &later);
    let mut seams = world.seams();
    seams.landing = Box::new(landing);
    let written = world.writes().len();
    let answer = checked_over(world, &seams, &beta_requiring(vec![]));
    let Err(SeamError::Refused(r)) = &answer else {
        panic!("a version whose revision did not land answered {answer:?}")
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: world.main.clone(),
            revision,
        }
    );
    assert_eq!(world.writes().len(), written);

    // A counted version: its record found, the index read, the claims of
    // each digest, and nothing of any artifact's bytes; the build and the
    // target asked nothing, the drive store asked for the version's record
    // alone, and nothing written.
    let (store, build, drive_store, target) = (
        world.fakes.store.calls().len(),
        world.build_calls().len(),
        world.drive_store_calls().len(),
        world.target_calls().len(),
    );
    counted(checked(world, &beta_requiring(vec![])));
    for call in &world.fakes.store.calls()[store..] {
        assert!(
            matches!(
                call.op,
                StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf
            ),
            "the check asked the store {:?}",
            call.op
        );
        if call.op == StoreOp::Read {
            assert_eq!(
                call.given["digest"],
                index.as_str(),
                "the check read the bytes of {}",
                call.given["digest"]
            );
        }
    }
    assert_eq!(
        world.build_calls().len(),
        build,
        "the check asked the build"
    );
    let asked = &world.drive_store_calls()[drive_store..];
    assert!(
        asked.iter().all(|op| *op == DriveStoreOp::Published),
        "the check asked the drive store {asked:?}"
    );
    assert_eq!(
        world.target_calls().len(),
        target,
        "the check asked a target"
    );
    assert_eq!(world.writes().len(), written, "the check wrote");
}

fn one_artifact_wanting_refuses_the_version(world: &FakeWorld) {
    let published = offered_with(world, each_version(), |revision| {
        [("site", "test"), ("server", "lint")]
            .iter()
            .map(|(o, check)| {
                world.verdict(
                    revision,
                    check,
                    &build_of(o, revision),
                    Outcome::Pass,
                    LANDING,
                )
            })
            .collect()
    });
    let (written, signed) = (world.writes().len(), world.signs());
    let (artifact, wanting, why) = wanting(checked(world, &beta_requiring(vec![])));
    assert_eq!(
        artifact,
        artifact_of(&published, "server"),
        "the refusal names another artifact"
    );
    assert_eq!(wanting, test_from_the_landing());
    assert_eq!(why, WhyWanting::Missing);
    assert_eq!(
        world.writes().len(),
        written,
        "part of the version was written"
    );
    assert_eq!(world.signs(), signed, "the check asked the signer to sign");
}

fn the_claims_each_version_requires_come_before_the_channels(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let mut each = each_version();
    each.push(review());
    world
        .fakes
        .policy
        .require(Audience::Acceptance, Required::Acceptance { claims: each });
    let rebuild = RequiredClaim {
        kind: ClaimKind::Rebuild,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named("verifier", &[ClaimKind::Rebuild], &[])],
        asked_of: AskedOf::Built,
    };
    let beta = beta_requiring(vec![rebuild.clone()]);
    let (_, first, _) = wanting(checked(world, &beta));
    assert_eq!(first, review(), "the channel's claim was asked first");

    for (artifact, _) in artifacts(&published) {
        world.attach_as(
            "reviewer",
            &artifact,
            ClaimKind::Review,
            &revision_of(&published),
            serde_json::json!({}),
        );
    }
    let (_, second, _) = wanting(checked(world, &beta));
    assert_eq!(second, rebuild, "the second check named another claim");
}

/// A store that hands every operation to the world's, but answers no
/// claim of `hidden`.
#[derive(Clone)]
pub(crate) struct Hiding {
    pub inner: FakeStore,
    pub hidden: Digest,
}

impl Store for Hiding {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.inner.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.inner.put_artifact(manifest)
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.inner.put_copy(manifest, digest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.inner.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        if *digest == self.hidden {
            return Ok(vec![]);
        }
        self.inner.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.inner.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.inner.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.inner.read(digest)
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.inner.bytes_of(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.inner.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.inner.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        at: &timber_seams::Digest,
    ) -> SeamResult<()> {
        self.inner.remove_cache_entry(build, at)
    }
}

fn each_artifact_by_its_making(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (notes, provenance) = notes_of(&published);
    let on_notes = ok(world.fakes.store.claims_of(&notes), "claims-of the notes");
    assert_eq!(
        Claim::from_envelope(&on_notes[0]).map(|c| c.build),
        Some(None),
        "the notes' provenance names a build"
    );
    let claims = counted(checked(world, &beta_requiring(vec![])));
    assert!(
        claims.contains(&provenance),
        "the check did not count the notes' provenance: {claims:?}"
    );

    // The notes' claims hidden in the store the version's record names,
    // where the check reads them (a-published-version-stays-where-it-was-published).
    let hiding = Hiding {
        inner: world.fakes.store.clone(),
        hidden: notes.clone(),
    };
    let mut seams = world.seams();
    seams.stores = Box::new(OneStore(hiding.clone()));
    seams.store = Box::new(hiding);
    let (artifact, wanting, why) = wanting(checked_over(world, &seams, &beta_requiring(vec![])));
    assert_eq!(artifact, notes, "the refusal names another artifact");
    assert_eq!(
        wanting,
        provenance_from(named(HOST, &[ClaimKind::Provenance], &[])),
        "the refusal names another claim"
    );
    assert_eq!(why, WhyWanting::Missing);
}

/// A rebuild of each artifact by `signer`, saying the digests `matched`
/// or did not.
fn rebuild_by(world: &FakeWorld, published: &Published, signer: &str, matched: bool) {
    let theirs = FakeSigner::new();
    let id = SignerId::new(signer);
    theirs.hold(&id);
    for (artifact, _) in artifacts(published) {
        let claim = Claim {
            subject: artifact.clone(),
            kind: ClaimKind::Rebuild,
            revision: revision_of(published),
            build: None,
            body: serde_json::json!({ "matched": matched }),
        };
        let envelope = ok(theirs.sign(&claim, &id), "the rebuild's sign");
        ok(world.fakes.store.attach(&artifact, &envelope), "attach");
    }
}

fn an_independent_rebuild(world: &FakeWorld) {
    let rebuild = RequiredClaim {
        kind: ClaimKind::Rebuild,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![
            named(HOST, &[ClaimKind::Provenance, ClaimKind::Rebuild], &[]),
            named("verifier", &[ClaimKind::Rebuild], &[]),
        ],
        asked_of: AskedOf::Built,
    };
    let published = offered_under(world, each_version());
    let beta = beta_requiring(vec![rebuild.clone()]);
    let signed = world.signs();

    rebuild_by(world, &published, HOST, true);
    let (_, wanting_first, why) = wanting(checked(world, &beta));
    assert_eq!(
        wanting_first, rebuild,
        "the offering host's rebuild counted"
    );
    assert_eq!(
        why,
        WhyWanting::Unmatched {
            signer: SignerId::new(HOST)
        }
    );

    rebuild_by(world, &published, "verifier", true);
    counted(checked(world, &beta));
    assert_eq!(world.signs(), signed, "a check made a claim");
}

/// `beta`, auto, its promoter `ci`, naming no approvers, since only a
/// manual channel waits for an approval, and `desk` the one member that
/// may sign a person's move of it
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
fn beta_of_ci_and_desk() -> (DeclaredChannel, Required) {
    (
        DeclaredChannel {
            channel: beta(),
            policy: PromotionPolicy::Auto,
            bound_to: None,
            after: vec![],
            soak_time: None,
            prereleases: false,
            followers_see: vec![],
        },
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![named("ci", &[ClaimKind::Promotion], &[])],
            approvers: Approvers::NoneNamed(vec![named("desk", &[ClaimKind::Promotion], &[])]),
        },
    )
}

fn a_publish() -> Cause {
    Cause::Publish {
        revision: Revision::new("4f2a9c1"),
        index: Digest::of(b"the index"),
    }
}

fn refusal(answer: SeamResult<()>) -> Why {
    match answer {
        Err(SeamError::Refused(r)) => r.why,
        other => panic!("the move's signer was not refused: {other:?}"),
    }
}

fn each_kind_counted_through_its_own_list(world: &FakeWorld) {
    let (beta, policy) = beta_of_ci_and_desk();
    let publish = a_publish();
    let sign = |signer: &str, asker: Asker, cause: Option<&Cause>| {
        check::may_sign(&beta, &policy, &SignerId::new(signer), asker, cause)
    };
    assert_eq!(sign("ci", Asker::Ci, Some(&publish)), Ok(()));
    assert_eq!(sign("desk", Asker::Person, None), Ok(()));
    let to = Moved {
        version: Version::new(VERSION),
        index: Digest::of(b"the index"),
    };
    let (head, promotion) = kindless(&beta.channel, "ci", to, &Revision::new("4f2a9c1"));
    assert_eq!(
        refusal(check::signed(&world.seams(), &beta, &policy, &head, &promotion, None).map(|_| ())),
        Why::NoAskersKind {
            channel: beta.channel.clone(),
            claim: head.digest(),
            signer: Some(SignerId::new("ci")),
        },
        "a head by ci naming no asker counted through a list"
    );
    assert_eq!(
        refusal(sign("ci", Asker::Person, None)),
        Why::NotApprover {
            channel: beta.channel.clone(),
            asker: SignerId::new("ci"),
            approvers: vec![SignerId::new("desk")],
            waits: None,
        }
    );
    assert_eq!(
        refusal(sign("desk", Asker::Ci, Some(&publish))),
        Why::NotPromoter {
            channel: beta.channel.clone(),
            signer: SignerId::new("desk"),
            promoters: vec![SignerId::new("ci")],
        }
    );
}

/// A head of `stable`, manual and bound to `beta`, signed by one of its
/// promoters asking `ci` for a publish, is refused naming its cause and
/// that `stable` is manual: a person's move alone moves a manual channel
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
fn the_policys_move_of_a_manual_channel(_: &FakeWorld) {
    let (beta, policy) = beta_of_ci_and_desk();
    let stable = DeclaredChannel {
        channel: ChannelId::new(None, ChannelName::new("stable")),
        policy: PromotionPolicy::Manual,
        bound_to: Some(ChannelName::new(BETA)),
        ..beta
    };
    let policy = match policy {
        Required::Channel {
            claims,
            promoted_by,
            approvers,
            ..
        } => Required::Channel {
            claims,
            bound_to: Some(ChannelName::new(BETA)),
            promoted_by,
            approvers,
        },
        other => other,
    };
    let publish = a_publish();
    let Err(SeamError::Refused(r)) = check::may_sign(
        &stable,
        &policy,
        &SignerId::new("ci"),
        Asker::Ci,
        Some(&publish),
    ) else {
        panic!("the policy's move of a manual channel counted")
    };
    assert_eq!(
        r.why,
        Why::CauseUnfit {
            channel: stable.channel.clone(),
            cause: Some(publish),
            policy: PromotionPolicy::Manual,
            after: vec![],
        }
    );
    let words = r.why.to_string();
    assert!(
        words.contains("the publish of") && words.contains("stable is manual"),
        "the refusal names neither the cause nor that stable is manual: {words}"
    );
}

fn a_move_that_does_not_fit_how_the_channel_moves(_: &FakeWorld) {
    let (beta, policy) = beta_of_ci_and_desk();
    let reports = Cause::Reports(vec![Digest::of(b"first's report")]);
    assert_eq!(
        refusal(check::may_sign(
            &beta,
            &policy,
            &SignerId::new("ci"),
            Asker::Ci,
            Some(&reports)
        )),
        Why::CauseUnfit {
            channel: beta.channel.clone(),
            cause: Some(reports),
            policy: beta.policy,
            after: vec![],
        }
    );

    let second = DeclaredChannel {
        channel: ChannelId::new(None, ChannelName::new("second")),
        policy: PromotionPolicy::Auto,
        bound_to: Some(ChannelName::new("first")),
        after: vec![InstallationName::new("first")],
        soak_time: None,
        prereleases: false,
        followers_see: vec![],
    };
    let Err(SeamError::Refused(r)) =
        check::may_sign(&second, &policy, &SignerId::new("ci"), Asker::Person, None)
    else {
        panic!("a person's move of a channel an after makes counted")
    };
    assert_eq!(
        r.why,
        Why::MovesOnReports {
            channel: second.channel.clone(),
            after: vec![InstallationName::new("first")],
        }
    );
    assert!(
        r.said.as_deref().is_some_and(|said| said.contains("ci")),
        "the refusal does not name the signer: {:?}",
        r.said
    );
}

fn where_a_move_moves_from(_: &FakeWorld) {
    let moved = |version: &str| Moved {
        version: Version::new(version),
        index: Digest::of(version.as_bytes()),
    };
    let a_move = |from: Option<&str>, to: &str| Promotion {
        channel: ChannelName::new("stable"),
        component: timber_seams::ComponentName::new("repository"),
        to: moved(to),
        from: from.map(moved),
        predecessor: None,
        asked_by: Some(SignerId::new("desk")),
        asker: Some(Asker::Person),
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: Revision::new("4f2a9c1"),
            claims: vec![],
        },
        at: 0,
    };
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let first = a_move(None, "0.1.0");
    let Err(SeamError::Refused(r)) =
        check::moves_from(&stable, Some(&first), &a_move(Some("0.3.0"), "0.4.0"))
    else {
        panic!("a head moving from elsewhere counted")
    };
    assert_eq!(
        r.why,
        Why::MovesFrom {
            channel: stable.clone(),
            should: Some(Digest::of(b"0.1.0")),
            names: Some(Digest::of(b"0.3.0")),
        }
    );

    let other = ChannelId::new(None, ChannelName::new("edge"));
    let Err(SeamError::Refused(r)) =
        check::moves_from(&other, None, &a_move(Some("0.1.0"), "0.2.0"))
    else {
        panic!("a first move naming a version it moved from counted")
    };
    assert_eq!(
        r.why,
        Why::MovesFrom {
            channel: other,
            should: None,
            names: Some(Digest::of(b"0.1.0")),
        }
    );
    assert_eq!(
        check::moves_from(&stable, Some(&first), &a_move(Some("0.1.0"), "0.2.0")),
        Ok(())
    );
}

/// The refusal `answer` is, its why and its words.
fn refusal_of<T: std::fmt::Debug>(answer: SeamResult<T>, asked: &str) -> (Why, String) {
    match answer {
        Err(SeamError::Refused(r)) => (r.why, r.said.unwrap_or_default()),
        other => panic!("{asked} answered {other:?}, not refused"),
    }
}

fn one_judgment_for_three_callers(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (_, index) = version_of(&published);
    let revision = revision_of(&published);
    let host = named(HOST, &[ClaimKind::Provenance, ClaimKind::Promotion], &[]);
    world.fakes.policy.require(
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![review()],
            bound_to: None,
            promoted_by: vec![host],
            approvers: Approvers::NoneNamed(vec![named("desk", &[ClaimKind::Promotion], &[])]),
        },
    );
    let wanting = Why::Wanting {
        kind: ClaimKind::Review,
        check: None,
        installation: None,
        signers: vec![SignerId::new("reviewer")],
        suite: None,
        soak_time: None,
        ran: None,
    };
    let signed = world.signs();

    // The policy's move.
    let followed = ok(
        world.follow(&world.follow_ask(VERSION, None)),
        "the policy's move",
    );
    let [(_, followed)] = <[_; 1]>::try_from(followed.channels).expect("beta alone follows");
    let (why, by_follow) = refusal_of(followed, "the policy's move of beta");
    assert_eq!(
        why, wanting,
        "the policy's move was refused for another claim"
    );

    // A person's move of beta, asked for its approver to sign.
    let (why, by_promote) = refusal_of(
        world.ask_move(&world.promote_ask(BETA, timber_core::To::Version(Version::new(VERSION)))),
        "a person's move of beta",
    );
    assert_eq!(
        why, wanting,
        "the person's move was refused for another claim"
    );
    assert_eq!(world.signs(), signed, "a refused move signed");

    // An apply of an installation on beta whose head names the version,
    // the policy's move made before the review was required.
    let promotion = Promotion {
        channel: ChannelName::new(BETA),
        component: timber_seams::ComponentName::new("repository"),
        to: Moved {
            version: Version::new(VERSION),
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asked_by: Some(SignerId::new(HOST)),
        asker: Some(Asker::Ci),
        cause: Some(Cause::Publish {
            revision: revision.clone(),
            index: index.clone(),
        }),
        executor: None,
        policy: Satisfied {
            revision: revision.clone(),
            claims: vec![],
        },
        at: crate::world::WHEN,
    };
    let envelope = ok(
        world
            .fakes
            .signer
            .sign(&promotion.claim(revision.clone()), &SignerId::new(HOST)),
        "the head's sign",
    );
    ok(
        timber_seams::DriveStore::append(&world.fakes.drive_store, &beta(), &envelope, None),
        "the head's append",
    );
    let head = ok(world.history().head(&world.main), "main's head");
    world.fakes.policy.declares_at(
        &head,
        timber_seams::DeclaredInstallation {
            name: InstallationName::new("cache"),
            channel: beta(),
            waits: false,
            approvers: vec![],
            target: Some(timber_seams::TargetTable {
                profile: timber_seams::TargetProfile::new(crate::world::TARGET),
                settings: serde_json::json!({}),
                definition: None,
            }),
            applied_by: None,
            setup: vec![],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
    let target =
        world.fakes.targets[&timber_seams::TargetProfile::new(crate::world::TARGET)].clone();
    let (why, by_apply) = refusal_of(
        timber_core::apply(
            &world.seams(),
            &world.history(),
            &timber_core::ApplyAsk {
                branch: world.main.clone(),
                component: None,
                installation: InstallationName::new("cache"),
                signer: SignerId::new(HOST),
                at: crate::world::WHEN,
            },
        ),
        "the apply of beta's head",
    );
    assert_eq!(why, wanting, "the apply was refused for another claim");
    assert!(asked(&target).is_empty(), "the target was asked");

    let first = &artifacts(&published)[0].0;
    for (caller, words) in [
        ("the policy's move", &by_follow),
        ("the person's move", &by_promote),
        ("the apply", &by_apply),
    ] {
        assert!(
            words.contains(first.as_str()),
            "{caller}'s refusal names another artifact: {words}"
        );
    }
    assert_eq!(
        (&by_follow, &by_promote),
        (&by_apply, &by_apply),
        "the three callers' refusals differ"
    );
}

/// The key, or main's CI job's identity, that promotes `beta` here.
const CI: &str = "ci";

/// A build host's key, which the policy lets claim provenance alone.
const BOX: &str = "box";

/// A laptop's key, which the policy lets claim provenance alone.
const LAPTOP: &str = "laptop";

/// The claims each version requires where `ci` or `box` publishes:
/// either's provenance, and the landing's verdict of `test`.
fn built_by_ci_or_box() -> Vec<RequiredClaim> {
    built_by_ci_or(BOX)
}

/// The claims each version requires where `ci` or `other` publishes:
/// either's provenance, and the landing's verdict of `test`.
fn built_by_ci_or(other: &str) -> Vec<RequiredClaim> {
    vec![
        RequiredClaim {
            signers: vec![
                named(CI, &[ClaimKind::Provenance], &[]),
                named(other, &[ClaimKind::Provenance], &[]),
            ],
            ..provenance_from(named(CI, &[ClaimKind::Provenance], &[]))
        },
        test_from_the_landing(),
    ]
}

/// The version `by` published, the landing's passing verdicts of `test`
/// on each output's build, `ci` signing as main's CI job in a run on
/// `main`; `channel` promoted by `ci` alone, following each publish where
/// `follows`, naming no approvers.
fn offered_for_ci(world: &FakeWorld, by: &str, channel: &ChannelId, follows: bool) -> Published {
    offered_for_ci_under(world, by, built_by_ci_or_box(), channel, follows)
}

/// [`offered_for_ci`], the claims each version requires being
/// `each_version`.
fn offered_for_ci_under(
    world: &FakeWorld,
    by: &str,
    each_version: Vec<RequiredClaim>,
    channel: &ChannelId,
    follows: bool,
) -> Published {
    let published = offered_by(world, by, each_version, |revision| {
        ["site", "server"]
            .iter()
            .map(|o| {
                world.verdict(
                    revision,
                    "test",
                    &build_of(o, revision),
                    Outcome::Pass,
                    LANDING,
                )
            })
            .collect()
    });
    world.in_run(CI);
    let ci = named(CI, &[ClaimKind::Promotion], &[]);
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![ci.clone()],
            approvers: Approvers::NoneNamed(vec![ci]),
        },
    );
    if follows {
        world.fakes.policy.auto(channel, false);
    }
    published
}

/// A move of `channel` to `published`'s version, of `asker`'s kind,
/// after `predecessor`, signed by the host's signer holding `ci`, as the
/// fake signer scripts it, and appended at the head of its chain; its
/// envelope.
fn ci_head(
    world: &FakeWorld,
    channel: &ChannelId,
    published: &Published,
    asker: Asker,
    predecessor: Option<(&Envelope, &Promotion)>,
) -> (Envelope, Promotion) {
    head_signed_as(world, CI, channel, published, asker, predecessor)
}

/// [`ci_head`], signed by the host's signer holding `signer`.
fn head_signed_as(
    world: &FakeWorld,
    signer: &str,
    channel: &ChannelId,
    published: &Published,
    asker: Asker,
    predecessor: Option<(&Envelope, &Promotion)>,
) -> (Envelope, Promotion) {
    let (version, index) = version_of(published);
    let revision = revision_of(published);
    let to = Moved {
        version: version.clone(),
        index: index.clone(),
    };
    let promotion = Promotion {
        channel: channel.name.clone(),
        component: timber_seams::ComponentName::new("repository"),
        to: to.clone(),
        from: predecessor.map(|(_, p)| p.to.clone()),
        predecessor: predecessor.map(|(e, _)| e.digest()),
        asked_by: (asker == Asker::Ci).then(|| SignerId::new(signer)),
        asker: Some(asker),
        cause: (asker == Asker::Ci).then(|| Cause::Publish {
            revision: revision.clone(),
            index: index.clone(),
        }),
        executor: None,
        policy: Satisfied {
            revision: revision.clone(),
            claims: vec![],
        },
        at: crate::world::WHEN,
    };
    world.fakes.signer.hold(&SignerId::new(signer));
    let envelope = ok(
        world
            .fakes
            .signer
            .sign(&promotion.claim(revision), &SignerId::new(signer)),
        "the head's sign",
    );
    world.fakes.signer.hold(&world.host);
    ok(
        timber_seams::DriveStore::append(
            &world.fakes.drive_store,
            channel,
            &envelope,
            promotion.predecessor.as_ref(),
        ),
        "the head's append",
    );
    (envelope, promotion)
}

/// An apply of `cache`, an installation on `channel` declared at main's
/// head, over the world's seams; what it answered and whether the target
/// was asked anything.
fn applied_on(world: &FakeWorld, channel: &ChannelId) -> (SeamResult<timber_core::Applied>, bool) {
    applied_at(world, channel, crate::world::WHEN)
}

/// [`applied_on`], the apply asked at `at`.
fn applied_at(
    world: &FakeWorld,
    channel: &ChannelId,
    at: u64,
) -> (SeamResult<timber_core::Applied>, bool) {
    applied_over(world, &world.seams(), channel, at)
}

/// [`applied_at`], over `seams`.
fn applied_over(
    world: &FakeWorld,
    seams: &timber_seams::Seams,
    channel: &ChannelId,
    at: u64,
) -> (SeamResult<timber_core::Applied>, bool) {
    let head = ok(world.history().head(&world.main), "main's head");
    world.fakes.policy.declares_at(
        &head,
        timber_seams::DeclaredInstallation {
            name: InstallationName::new("cache"),
            channel: channel.clone(),
            waits: false,
            approvers: vec![],
            target: Some(timber_seams::TargetTable {
                profile: timber_seams::TargetProfile::new(crate::world::TARGET),
                settings: serde_json::json!({}),
                definition: None,
            }),
            applied_by: None,
            setup: vec![],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
    let target =
        world.fakes.targets[&timber_seams::TargetProfile::new(crate::world::TARGET)].clone();
    let answer = timber_core::apply(
        seams,
        &world.history(),
        &timber_core::ApplyAsk {
            branch: world.main.clone(),
            component: None,
            installation: InstallationName::new("cache"),
            signer: world.host.clone(),
            at,
        },
    );
    (answer, !asked(&target).is_empty())
}

fn a_policys_move_by_a_key_or_on_another_branch(world: &FakeWorld) {
    let published = offered_for_ci(world, CI, &beta(), true);
    let ci = SignerId::new(CI);

    world.fakes.signer.in_no_run(&ci);
    let first = ci_head(world, &beta(), &published, Asker::Ci, None);
    let (answer, asked) = applied_on(world, &beta());
    assert_eq!(
        refusal_of(answer, "the apply of a workflow's head made in no run").0,
        Why::MoveRun {
            signer: ci.clone(),
            branch: world.main.clone(),
            ran: None,
        },
        "a policy's move made in no run was refused for another reason"
    );
    assert!(
        !asked,
        "the target was asked of a workflow's head made in no run"
    );

    let dev = timber_seams::Branch::new("dev");
    world.fakes.signer.in_run(&ci, Some(&dev));
    ci_head(
        world,
        &beta(),
        &published,
        Asker::Ci,
        Some((&first.0, &first.1)),
    );
    let (answer, asked) = applied_on(world, &beta());
    let (why, _) = refusal_of(answer, "the apply of a head made on another branch");
    let Why::MoveRun {
        signer,
        branch,
        ran: Some(ran),
    } = why
    else {
        panic!("a policy's move made on another branch was refused as {why:?}")
    };
    assert_eq!(
        (signer, branch, ran.branch),
        (ci, world.main.clone(), Some(dev))
    );
    assert!(
        !asked,
        "the target was asked of a head made on another branch"
    );
}

/// A computer, which signs with a key of its own wherever it runs.
const STUDIO: &str = "studio";

/// The version `by` published, `beta` following each publish and moved by
/// `promoters` alone.
fn offered_to(world: &FakeWorld, by: &str, promoters: &[&str]) -> Published {
    let published = offered_for_ci_under(world, by, built_by_ci_or(by), &beta(), true);
    beta_moved_by(world, promoters);
    published
}

/// `beta`'s policy at the landed head: `promoters` its promoters, and
/// `desk` its one approver.
fn beta_moved_by(world: &FakeWorld, promoters: &[&str]) {
    world.fakes.policy.require(
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: promoters
                .iter()
                .map(|id| named(id, &[ClaimKind::Promotion], &[]))
                .collect(),
            approvers: Approvers::NoneNamed(vec![named("desk", &[ClaimKind::Promotion], &[])]),
        },
    );
}

/// `timber follow` of `published`'s version on a host signing as `id`:
/// `beta`'s answer.
fn beta_followed_as(
    world: &FakeWorld,
    id: &str,
    published: &Published,
) -> SeamResult<timber_core::After> {
    let (version, _) = version_of(published);
    let followed = ok(
        timber_core::follow_publish(
            &world.seams_signing_as(id),
            &world.history(),
            &timber_core::FollowPublish {
                signer: SignerId::new(id),
                ..world.follow_ask(version.as_str(), None)
            },
        ),
        "the policy's move",
    );
    let [(_, answer)] = <[_; 1]>::try_from(followed.channels).expect("beta alone follows");
    answer
}

/// `beta` moved to `published`'s version by `id`, and an apply of an
/// installation on it run: the one move of `beta`'s chain.
fn moved_and_applied(world: &FakeWorld, id: &str, published: &Published) -> Promotion {
    let answer = beta_followed_as(world, id, published);
    assert!(
        matches!(
            answer,
            Ok(timber_core::After::Promoted(
                timber_core::Promoted::Moved { .. }
            ))
        ),
        "beta did not move by {id}: {answer:?}"
    );
    let chain = ok(
        timber_seams::DriveStore::chain(&world.fakes.drive_store, &beta()),
        "beta's chain",
    );
    let [head] = chain.claims.as_slice() else {
        panic!("beta's chain holds other than one move: {:?}", chain.claims)
    };
    assert_eq!(
        head.sole().map(|s| s.signer.clone()),
        Some(SignerId::new(id))
    );
    let (answer, asked) = applied_on(world, &beta());
    assert!(
        answer.is_ok(),
        "the apply of {id}'s move answered {answer:?}"
    );
    assert!(asked, "the target was asked nothing");
    let claim = Claim::from_envelope(head).expect("the head reads as a claim");
    Promotion::of(&claim).expect("the head is a promotion")
}

/// An apply of an installation on `beta` refused as `studio`'s move, which
/// is none of `ci`'s, `beta`'s one promoter, with the target asked nothing.
fn studio_is_no_promoter(world: &FakeWorld) {
    let (answer, asked) = applied_on(world, &beta());
    assert_eq!(
        refusal_of(answer, "the apply of a move by no promoter").0,
        Why::NotPromoter {
            channel: beta(),
            signer: SignerId::new(STUDIO),
            promoters: vec![SignerId::new(CI)],
        }
    );
    assert!(!asked, "the target was asked of a move by no promoter");
}

/// One computer that the policy lists by its key builds a version and moves
/// `beta` to it, and an apply runs it: the move is the policy's, by `studio`,
/// stating it as an open executor
/// (a-policys-move-counts-only-for-a-version-that-landed-on-its-branch,
/// a-channels-policy-says-which-executors-it-trusts).
fn a_computers_key_moves_beta_and_an_apply_runs_it(world: &FakeWorld) {
    world.by_key(STUDIO);
    let published = offered_to(world, STUDIO, &[STUDIO]);
    let made = moved_and_applied(world, STUDIO, &published);
    let studio = SignerId::new(STUDIO);
    assert_eq!(made.asker, Some(Asker::Ci));
    assert!(matches!(made.cause, Some(Cause::Publish { .. })));
    assert_eq!(
        made.executor,
        Some(timber_seams::Executor::open(&studio)),
        "the move states another executor"
    );
}

/// `studio` may claim provenance and no promotion: `timber follow` as it
/// moves nothing, and a move that it signs all the same counts at no apply.
fn a_key_named_for_provenance_alone_moves_nothing(world: &FakeWorld) {
    world.by_key(STUDIO);
    let published = offered_to(world, STUDIO, &[CI]);
    let appends = world.drive_store_calls().len();
    let (why, _) = refusal_of(
        beta_followed_as(world, STUDIO, &published),
        "beta's move by a key named for provenance alone",
    );
    assert!(matches!(why, Why::NotPromoter { .. }), "{why:?}");
    assert!(
        !world.drive_store_calls()[appends..].contains(&timber_fakes::DriveStoreOp::Append),
        "a refused move was appended"
    );
    head_signed_as(world, STUDIO, &beta(), &published, Asker::Ci, None);
    studio_is_no_promoter(world);
}

/// `studio` moved `beta` while the policy listed it, and the landed head
/// lists it no more: the head of the chain counts at no apply.
fn a_key_taken_out_of_the_policy_moves_nothing(world: &FakeWorld) {
    world.by_key(STUDIO);
    let published = offered_to(world, STUDIO, &[STUDIO]);
    moved_and_applied(world, STUDIO, &published);
    beta_moved_by(world, &[CI]);
    let (answer, _) = applied_on(world, &beta());
    let (why, _) = refusal_of(answer, "the apply of a move by a key taken out");
    assert_eq!(
        why,
        Why::NotPromoter {
            channel: beta(),
            signer: SignerId::new(STUDIO),
            promoters: vec![SignerId::new(CI)],
        }
    );
}

/// `studio`, a promoter, built a version of a revision that `main` has not
/// landed, and signed `beta`'s move to it: an apply is refused naming both.
fn a_computers_version_that_never_landed_moves_nothing(world: &FakeWorld) {
    world.by_key(STUDIO);
    let published = offered_to(world, STUDIO, &[STUDIO]);
    head_signed_as(world, STUDIO, &beta(), &published, Asker::Ci, None);
    let landing = timber_fakes::FakeLanding::new();
    landing.land(&world.main, &world.grow());
    let mut seams = world.seams();
    seams.landing = Box::new(landing);
    let (answer, asked) = applied_over(world, &seams, &beta(), crate::world::WHEN);
    assert_eq!(
        refusal_of(answer, "the apply of a version that never landed").0,
        Why::NotLanded {
            branch: world.main.clone(),
            revision: revision_of(&published),
        }
    );
    assert!(
        !asked,
        "the target was asked of a version that never landed"
    );
}

/// `studio` and `ci`, a workflow, are both `beta`'s promoters: the version
/// that the one built is moved by the other, and an apply runs it.
fn a_computer_builds_and_a_workflow_moves(world: &FakeWorld) {
    world.by_key(STUDIO);
    let published = offered_to(world, STUDIO, &[STUDIO, CI]);
    moved_and_applied(world, CI, &published);
}

/// A move that names `person` and that a computer's key signed counts at no
/// apply, though the policy lets the key claim a promotion, since a person's
/// move counts only through a member's signature
/// (a-channel-move-is-signed-by-whoever-makes-it).
fn a_key_that_signs_a_persons_move_is_refused(world: &FakeWorld) {
    world.by_key(STUDIO);
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let published = offered_for_ci_under(world, STUDIO, built_by_ci_or(STUDIO), &stable, false);
    let studio = named(STUDIO, &[ClaimKind::Promotion], &[]);
    world.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![studio.clone()],
            approvers: Approvers::NoneNamed(vec![studio, crate::world::chuck()]),
        },
    );
    head_signed_as(world, STUDIO, &stable, &published, Asker::Person, None);
    let (answer, asked) = applied_on(world, &stable);
    let (why, _) = refusal_of(answer, "the apply of a person's move a key signed");
    let words = why.to_string();
    assert_eq!(
        why,
        Why::NotAMember {
            channel: stable,
            signer: SignerId::new(STUDIO),
        }
    );
    assert!(words.contains("member"), "{words}");
    assert!(
        !asked,
        "the target was asked of a person's move a key signed"
    );
}

/// `published`'s outputs each carrying `ci`'s provenance of the version
/// made in a run on `main` at `at`, and its notes too where `notes`.
fn built_by_ci(world: &FakeWorld, published: &Published, at: &Revision, notes: bool) {
    let mut subjects: Vec<Digest> = artifacts(published).into_iter().map(|(d, _)| d).collect();
    if notes {
        subjects.push(notes_of(published).0);
    }
    let ci = FakeSigner::new();
    ci.hold(&SignerId::new(CI));
    for subject in subjects {
        let provenance = ok(world.fakes.store.claims_of(&subject), "claims-of")
            .iter()
            .filter_map(Claim::from_envelope)
            .find(|c| c.kind == ClaimKind::Provenance)
            .expect("the publisher's provenance");
        let envelope = ok(ci.sign(&provenance, &SignerId::new(CI)), "ci's sign");
        let ran = timber_seams::Ran {
            branch: Some(world.main.clone()),
            revision: at.clone(),
        };
        let envelope = FakeSigner::forge_run(&envelope, Some(&ran));
        ok(world.fakes.store.attach(&subject, &envelope), "the attach");
    }
}

/// `timber follow` of `published`'s version on a host signing as `ci`:
/// `beta`'s refusal, once it is refused, and the signs and appends it
/// made.
fn followed_by_ci(world: &FakeWorld, published: &Published) -> (Why, usize, usize) {
    let (version, _) = version_of(published);
    let (signs, appends) = (world.signs(), world.drive_store_calls().len());
    let followed = ok(
        timber_core::follow_publish(
            &world.seams_signing_as(CI),
            &world.history(),
            &timber_core::FollowPublish {
                signer: SignerId::new(CI),
                ..world.follow_ask(version.as_str(), None)
            },
        ),
        "the policy's move",
    );
    let [(_, answer)] = <[_; 1]>::try_from(followed.channels).expect("beta alone follows");
    let (why, _) = refusal_of(answer, "beta's move");
    let appended = world.drive_store_calls()[appends..]
        .iter()
        .filter(|op| **op == timber_fakes::DriveStoreOp::Append)
        .count();
    (why, world.signs() - signs, appended)
}

fn a_version_built_elsewhere(world: &FakeWorld) {
    let published = offered_for_ci(world, BOX, &beta(), true);
    let revision = revision_of(&published);
    built_by_ci(world, &published, &revision, false);
    let (why, signed, appended) = followed_by_ci(world, &published);
    assert_eq!(
        why,
        Why::BuildRecord {
            artifact: notes_of(&published).0,
            branch: world.main.clone(),
            revision: revision.clone(),
            why: timber_seams::Unbuilt::NoProvenance,
        },
        "a version whose notes box built was refused for another reason"
    );
    assert_eq!(
        (signed, appended),
        (0, 0),
        "a refused move signed or appended"
    );

    let other = FakeWorld::new();
    let published = offered_for_ci(&other, BOX, &beta(), true);
    let revision = revision_of(&published);
    built_by_ci(&other, &published, &other.start, true);
    let (why, signed, appended) = followed_by_ci(&other, &published);
    assert_eq!(
        why,
        Why::BuildRecord {
            artifact: artifacts(&published)[0].0.clone(),
            branch: other.main.clone(),
            revision,
            why: timber_seams::Unbuilt::OtherRevision {
                signer: SignerId::new(CI),
                ran: timber_seams::Ran {
                    branch: Some(other.main.clone()),
                    revision: other.start.clone(),
                },
            },
        },
        "a version ci built at another revision was refused for another reason"
    );
    assert_eq!(
        (signed, appended),
        (0, 0),
        "a refused move signed or appended"
    );
}

/// `stable`'s policy as [`offered_for_ci`] writes it, naming no
/// approvers and letting `chuck`, a member, alone claim a person's move.
fn stable_moved_by_chuck(world: &FakeWorld, stable: &ChannelId) {
    world.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![named(CI, &[ClaimKind::Promotion], &[])],
            approvers: Approvers::NoneNamed(vec![crate::world::chuck()]),
        },
    );
}

fn a_persons_move_by_mains_ci_job(world: &FakeWorld) {
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let published = offered_for_ci(world, CI, &stable, false);
    stable_moved_by_chuck(world, &stable);
    ci_head(world, &stable, &published, Asker::Person, None);
    let (answer, asked) = applied_on(world, &stable);
    let (why, _) = refusal_of(answer, "the apply of a person's head main's CI job signed");
    assert_eq!(
        why,
        Why::NotApprover {
            channel: stable.clone(),
            asker: SignerId::new(CI),
            approvers: vec![SignerId::new(crate::world::CHUCK)],
            waits: None,
        },
        "a person's move main's CI job signed was refused for another reason"
    );
    assert!(
        !asked,
        "the target was asked of a person's head main's CI job signed"
    );
}

fn a_members_person_move_made_in_a_run(world: &FakeWorld) {
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let published = offered_for_ci(world, CI, &stable, false);
    stable_moved_by_chuck(world, &stable);
    world.in_run(crate::world::CHUCK);
    head_signed_as(
        world,
        crate::world::CHUCK,
        &stable,
        &published,
        Asker::Person,
        None,
    );
    let (answer, asked) = applied_on(world, &stable);
    let (why, _) = refusal_of(
        answer,
        "the apply of a member's person's head made in a run",
    );
    let Why::PersonInRun { signer, ran } = why else {
        panic!("a member's person's move made in a run was refused as {why:?}")
    };
    assert_eq!(
        (signer, ran.branch),
        (SignerId::new(crate::world::CHUCK), Some(world.main.clone()))
    );
    assert!(
        !asked,
        "the target was asked of a person's head made in a run"
    );
}

fn told_before_it_is_appended(world: &FakeWorld) {
    let published = offered_for_ci(world, CI, &beta(), true);
    let (version, _) = version_of(&published);
    let ci = SignerId::new(CI);
    world.fakes.signer.hold(&ci);
    world
        .fakes
        .signer
        .in_run(&ci, Some(&timber_seams::Branch::new("dev")));
    let (signs, calls) = (world.signs(), world.drive_store_calls().len());
    let followed = ok(
        world.follow(&timber_core::FollowPublish {
            signer: ci.clone(),
            ..world.follow_ask(version.as_str(), None)
        }),
        "the policy's move",
    );
    let [(_, answer)] = <[_; 1]>::try_from(followed.channels).expect("beta alone follows");
    let (why, _) = refusal_of(answer, "beta's move signed on another branch");
    assert!(
        matches!(&why, Why::MoveRun { signer, ran: Some(_), .. } if *signer == ci),
        "beta's move signed on another branch was refused as {why:?}"
    );
    assert_eq!(world.signs(), signs + 1, "the move was not signed once");
    assert!(
        !world.drive_store_calls()[calls..].contains(&timber_fakes::DriveStoreOp::Append),
        "the drive store was asked to append a move told refused"
    );
    assert!(
        world
            .fakes
            .store
            .resolve(&crate::core::check::beta_name())
            .is_err(),
        "the store's name beta moved"
    );
    let refusals = ok(
        timber_seams::DriveStore::refusals(&world.fakes.drive_store),
        "the refusals",
    );
    assert!(
        refusals.iter().any(|r| r.act == timber_seams::Act::Promote
            && r.channel.as_ref().is_some_and(|c| c.as_str() == BETA)),
        "the drive store recorded no refusal of beta's move: {refusals:?}"
    );
}

/// `beta`'s name in the store.
pub(crate) fn beta_name() -> Name {
    timber_seams::channel_name(&beta())
}

/// A promotion of `channel` to `to`, made at `revision`, naming no
/// asker's kind, signed by `signer` holding its identity: as a host
/// signed one before the kinds were named.
fn kindless(
    channel: &ChannelId,
    signer: &str,
    to: Moved,
    revision: &Revision,
) -> (Envelope, Promotion) {
    let promotion = Promotion {
        channel: channel.name.clone(),
        component: channel.component_name(),
        to,
        from: None,
        predecessor: None,
        asked_by: Some(SignerId::new(signer)),
        asker: None,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: revision.clone(),
            claims: vec![],
        },
        at: crate::world::WHEN,
    };
    let theirs = FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let envelope = ok(
        theirs.sign(&promotion.claim(revision.clone()), &SignerId::new(signer)),
        "the kindless promotion's sign",
    );
    (envelope, promotion)
}

/// The refusal of `claim`, a promotion of `channel` by `ci` naming no
/// asker's kind.
fn names_no_kind(channel: &ChannelId, claim: &Envelope) -> Why {
    Why::NoAskersKind {
        channel: channel.clone(),
        claim: claim.digest(),
        signer: Some(SignerId::new(CI)),
    }
}

/// `published`'s version as `channel`'s attached chain: a promotion of it
/// by `ci` naming no asker's kind attached to its index, and the
/// channel's name in the store at that index, the drive store holding none of
/// `channel`; that promotion.
fn attached_kindless(world: &FakeWorld, channel: &ChannelId, published: &Published) -> Envelope {
    let (version, index) = version_of(published);
    let to = Moved {
        version: version.clone(),
        index: index.clone(),
    };
    let (attached, _) = kindless(channel, CI, to, &revision_of(published));
    ok(world.fakes.store.attach(index, &attached), "the attach");
    ok(
        world
            .fakes
            .store
            .name(&timber_seams::channel_name(channel), index, None),
        "the channel's name",
    );
    attached
}

fn a_promotion_that_names_no_kind_met_by_every_check(world: &FakeWorld) {
    let stable = ChannelId::new(None, ChannelName::new(crate::world::STABLE));

    // The head of the drive store's chain of stable, which an apply checks.
    let published = offered_for_ci(world, CI, &stable, false);
    let (version, index) = version_of(&published);
    let to = Moved {
        version: version.clone(),
        index: index.clone(),
    };
    let (head, _) = kindless(&stable, CI, to, &revision_of(&published));
    ok(
        timber_seams::DriveStore::append(&world.fakes.drive_store, &stable, &head, None),
        "the head's append",
    );
    let signs = world.signs();
    let (answer, asked) = applied_on(world, &stable);
    let (why, _) = refusal_of(answer, "the apply of a head that names no kind");
    assert_eq!(
        why,
        names_no_kind(&stable, &head),
        "the apply of a head that names no kind was refused for another reason"
    );
    assert!(
        why.to_string().contains("names no asker's kind"),
        "the apply's refusal does not say the head names no kind: {why}"
    );
    assert!(!asked, "the target was asked of a head that names no kind");
    assert_eq!(world.signs(), signs, "the refused apply signed");

    // The walk of timber promote through stable's attached chain.
    let promoting = FakeWorld::new();
    let published = offered_for_ci(&promoting, CI, &stable, false);
    let (version, _) = version_of(&published);
    let attached = attached_kindless(&promoting, &stable, &published);
    let (signs, calls) = (promoting.signs(), promoting.drive_store_calls().len());
    let answer = promoting.ask_move(&promoting.promote_ask(
        crate::world::STABLE,
        timber_core::To::Version(version.clone()),
    ));
    assert_eq!(
        refusal_of(
            answer,
            "a promote whose walk meets a claim that names no kind"
        )
        .0,
        names_no_kind(&stable, &attached),
        "the promote was refused for another reason"
    );
    assert_eq!(promoting.signs(), signs, "the refused promote signed");
    assert!(
        !promoting.drive_store_calls()[calls..].contains(&timber_fakes::DriveStoreOp::Append),
        "the refused promote appended"
    );

    // The walk of timber follow through beta's attached chain.
    let following = FakeWorld::new();
    let published = offered_for_ci(&following, CI, &beta(), true);
    let attached = attached_kindless(&following, &beta(), &published);
    let (why, signed, appended) = followed_by_ci(&following, &published);
    assert_eq!(
        why,
        names_no_kind(&beta(), &attached),
        "the follow was refused for another reason"
    );
    assert_eq!(
        (signed, appended),
        (0, 0),
        "the refused follow signed or appended"
    );

    // A layout's admission under a consumer's given requiring ci's
    // promotion.
    let consuming = FakeWorld::new();
    consuming.land(&consuming.head, &[]);
    let ci = named(CI, &[ClaimKind::Promotion], &[]);
    let by_ci = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![ci.clone()],
        asked_of: AskedOf::Every,
    };
    consuming.fakes.policy.require_at(
        &consuming.head,
        Audience::Layout,
        Required::Layout {
            claims: vec![by_ci.clone()],
            given: true,
            signers: vec![ci],
        },
    );
    let (index, artifact) = consuming.artifact(crate::world::FILE, "site", "1.0.0");
    let promotion = consuming.attach_promotion(&index, "1.0.0", None, CI);
    consuming.lockfile(crate::world::FILE, &[("site", "1.0.0")]);
    let synced = ok(consuming.sync_checkout(&consuming.head, 1, &[]), "the sync");
    let [(_, Ok(timber_core::Refresh::Refreshed(layout)))] = synced.layouts.as_slice() else {
        panic!(
            "the sync answered {:?}, not one layout rendered",
            synced.layouts
        )
    };
    let pin = layout
        .pins
        .iter()
        .find(|p| p.pin.version.as_str() == "1.0.0")
        .expect("the layout names the pin");
    let (why, words) = refusal_of(
        pin.answer.clone(),
        "the version a kindless promotion reached",
    );
    assert_eq!(
        why,
        Why::VersionWanting {
            version: artifact.meta.clone(),
            index,
            wanting: by_ci,
            checked: vec![SignerId::new(CI)],
        },
        "the version a kindless promotion reached was refused naming another claim"
    );
    assert!(
        words.contains(promotion.digest().as_str()) && words.contains("names no asker's kind"),
        "the layout's refusal does not name the kindless promotion: {words}"
    );
    let renders =
        consuming.fakes.projections[&timber_seams::Ecosystem::new(crate::world::FILE)].renders();
    assert!(
        renders
            .last()
            .is_none_or(|(_, artifacts)| artifacts.is_empty()),
        "the layout holds the version a kindless promotion reached: {renders:?}"
    );
}

/// `published`'s site, pinned by a consumer in `world` whose file at the
/// published revision writes no layout line and names `ci` for a
/// promotion, so its given requires one by `ci`, `moves` attached to the
/// version's index: the pin's refusal, its why and its words
/// (a-given-layout-admits-what-a-counted-move-reached).
fn laid_out_by(world: &FakeWorld, published: &Published, moves: &Envelope) -> (Why, String) {
    let pin = laid_out(world, published, moves, CI);
    refusal_of(pin.answer, "the consumer's layout of the version")
}

/// [`laid_out_by`], the consumer's file naming `promoter` for promotion: the
/// layout's one pin.
fn laid_out(
    world: &FakeWorld,
    published: &Published,
    moves: &Envelope,
    promoter: &str,
) -> timber_core::PinAnswer {
    let revision = revision_of(published);
    let (version, index) = version_of(published);
    ok(world.fakes.store.attach(index, moves), "the move's attach");
    let promoter = named(promoter, &[ClaimKind::Promotion], &[]);
    world.fakes.policy.require_at(
        &revision,
        Audience::Layout,
        Required::Layout {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Promotion,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![promoter.clone()],
                asked_of: AskedOf::Every,
            }],
            given: true,
            signers: vec![promoter],
        },
    );
    let site = match published {
        Published::Version { artifacts, .. } => artifacts
            .iter()
            .find(|a| a.ecosystem.as_str() == crate::world::FILE)
            .expect("the site's artifact")
            .name
            .clone(),
        Published::Unchanged { .. } => panic!("unchanged: {published:?}"),
    };
    world.lockfile(crate::world::FILE, &[(site.as_str(), version.as_str())]);
    let synced = ok(
        world.sync_checkout(&revision, 1, &[]),
        "the consumer's sync",
    );
    let [(_, Ok(timber_core::Refresh::Refreshed(layout)))] = synced.layouts.as_slice() else {
        panic!(
            "the sync answered {:?}, not one layout rendered",
            synced.layouts
        )
    };
    let [pin] = layout.pins.as_slice() else {
        panic!("the layout answered {:?}, not the one pin", layout.pins)
    };
    pin.clone()
}

fn one_move_answered_alike_by_an_apply_and_a_layout(world: &FakeWorld) {
    // beta's head, a ci move signed by ci in a run on dev, met by an
    // apply and by a layout.
    let published = offered_for_ci(world, CI, &beta(), true);
    let ci = SignerId::new(CI);
    let dev = timber_seams::Branch::new("dev");
    world.fakes.signer.in_run(&ci, Some(&dev));
    let (head, _) = ci_head(world, &beta(), &published, Asker::Ci, None);
    let (answer, asked) = applied_on(world, &beta());
    let (applied, _) = refusal_of(answer, "the apply of a head made on another branch");
    let Why::MoveRun {
        signer,
        branch,
        ran: Some(ran),
    } = &applied
    else {
        panic!("the apply of a head made on dev was refused as {applied:?}")
    };
    assert_eq!(
        (signer, branch, &ran.branch),
        (&ci, &world.main, &Some(dev))
    );
    assert!(
        !asked,
        "the target was asked of a head made on another branch"
    );
    let (laid, words) = laid_out_by(world, &published, &head);
    assert!(
        matches!(&laid, Why::VersionWanting { wanting, .. } if wanting.kind == ClaimKind::Promotion),
        "the layout refused the version naming another claim: {laid:?}"
    );
    assert_eq!(
        words,
        applied.to_string(),
        "the layout's words do not hold the apply's refusal"
    );

    // A version whose notes carry laptop's provenance alone, met by
    // beta's follow and by a layout.
    let other = FakeWorld::new();
    let published = offered_for_ci_under(&other, LAPTOP, built_by_ci_or(LAPTOP), &beta(), true);
    let revision = revision_of(&published);
    built_by_ci(&other, &published, &revision, false);
    let (followed, signed, appended) = followed_by_ci(&other, &published);
    assert_eq!(
        followed,
        Why::BuildRecord {
            artifact: notes_of(&published).0,
            branch: other.main.clone(),
            revision: revision.clone(),
            why: timber_seams::Unbuilt::NoProvenance,
        },
        "beta's follow of a version whose notes laptop built was refused for another reason"
    );
    assert_eq!(
        (signed, appended),
        (0, 0),
        "a refused move signed or appended"
    );
    let (moves, _) = ci_head(&other, &beta(), &published, Asker::Ci, None);
    let (laid, words) = laid_out_by(&other, &published, &moves);
    assert!(
        matches!(&laid, Why::VersionWanting { wanting, .. } if wanting.kind == ClaimKind::Promotion),
        "the layout refused the version naming another claim: {laid:?}"
    );
    assert_eq!(
        words,
        followed.to_string(),
        "the layout's words do not name the notes, the branch and the revision as the follow's"
    );

    // beta's head by studio, a computer that built the version: an apply and
    // a layout that name it both count the move, and neither counts it where
    // it names another promoter.
    let computers = FakeWorld::new();
    computers.by_key(STUDIO);
    let published = offered_to(&computers, STUDIO, &[STUDIO]);
    let (head, _) = head_signed_as(&computers, STUDIO, &beta(), &published, Asker::Ci, None);
    let (applied, asked) = applied_on(&computers, &beta());
    assert!(
        applied.is_ok() && asked,
        "studio's move answered {applied:?}"
    );
    let laid = laid_out(&computers, &published, &head, STUDIO);
    assert!(
        laid.answer.is_ok(),
        "the layout of studio's version answered {:?}",
        laid.answer
    );

    let unnamed = FakeWorld::new();
    unnamed.by_key(STUDIO);
    let published = offered_to(&unnamed, STUDIO, &[CI]);
    let (head, _) = head_signed_as(&unnamed, STUDIO, &beta(), &published, Asker::Ci, None);
    studio_is_no_promoter(&unnamed);
    let (laid, _) = laid_out_by(&unnamed, &published, &head);
    assert!(
        matches!(&laid, Why::VersionWanting { wanting, .. } if wanting.kind == ClaimKind::Promotion),
        "the layout refused the version naming another claim: {laid:?}"
    );
}

/// A test of `e2e` on `staging` by `qa`, asked of built artifacts alone
/// (stable-moves-once-every-requirement-of-its-policy-holds).
fn e2e_on_staging() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Test,
        check: None,
        installation: Some(InstallationName::new("staging")),
        suite: Some(timber_seams::Suite::new("e2e")),
        soak_time: None,
        signers: vec![named("qa", &[ClaimKind::Test], &[])],
        asked_of: AskedOf::Built,
    }
}

/// The version's index carries a test of `e2e` on `staging` that failed,
/// and `beta` requires a test of `e2e` on `staging`: the check refuses the
/// move naming the required test, and a passed one counts.
fn a_failed_test(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (_, index) = version_of(&published);
    // A test qa signed of the version's revision about its index, saying
    // `result` of e2e on staging.
    let tested = |result| {
        let qa = SignerId::new("qa");
        let theirs = FakeSigner::new();
        theirs.hold(&qa);
        let claim = timber_seams::TestResult {
            result,
            suite: Some(timber_seams::Suite::new("e2e")),
            installation: Some(InstallationName::new("staging")),
        }
        .claim(index.clone(), revision_of(&published), None);
        let envelope = ok(theirs.sign(&claim, &qa), "the test's sign");
        ok(
            world.fakes.store.attach(index, &envelope),
            "the test's attach",
        );
        envelope
    };
    tested(timber_seams::TestOutcome::Failed);
    let required = beta_requiring(vec![e2e_on_staging()]);
    let (_, wanting, why) = wanting(checked(world, &required));
    assert_eq!(
        (wanting, why),
        (e2e_on_staging(), WhyWanting::Missing),
        "a failed test counted for the required test of e2e on staging"
    );
    let refused = checked(world, &required).map(|(_, count)| count.counted(&beta()));
    let words = match refused {
        Ok(Err(SeamError::Refused(r))) => r.said.unwrap_or_default(),
        other => panic!("the move on a failed test answered {other:?}"),
    };
    assert!(
        words.contains("test of e2e on staging"),
        "the refusal names another claim: {words}"
    );
    let passed = tested(timber_seams::TestOutcome::Passed);
    assert!(
        counted(checked(world, &required)).contains(&passed.digest()),
        "a passed test of e2e on staging was not counted"
    );
}

const HOUR: u64 = 3_600;
const DAY: u64 = 24 * HOUR;

/// `staging`, of the world's one component, following `beta`, declared at
/// main's head.
pub(crate) fn staging_on_beta(world: &FakeWorld) {
    let head = ok(world.history().head(&world.main), "main's head");
    world.fakes.policy.declares_at(
        &head,
        timber_seams::DeclaredInstallation {
            name: InstallationName::new("staging"),
            channel: beta(),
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

/// A soak of `staging` for `soak_time` by `deployer`, which may claim a
/// report.
pub(crate) fn soak_of_staging(soak_time: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Report,
        check: None,
        installation: Some(InstallationName::new("staging")),
        suite: None,
        soak_time: Some(timber_seams::SoakTime::parse(soak_time).expect("a soak time")),
        signers: vec![named("deployer", &[ClaimKind::Report], &[])],
        asked_of: AskedOf::Every,
    }
}

/// `staging`'s report of `version` at `index`, its target converged at
/// `converged` and its apply five minutes before, signed by `deployer`
/// and recorded through the drive store as an apply records it; its
/// envelope.
pub(crate) fn staging_reported(
    world: &FakeWorld,
    version: &str,
    index: &Digest,
    converged: u64,
) -> Envelope {
    staging_reported_by(world, "deployer", (version, index), converged)
}

/// The same report, signed by `signer`.
fn staging_reported_by(
    world: &FakeWorld,
    signer: &str,
    (version, index): (&str, &Digest),
    converged: u64,
) -> Envelope {
    let report = timber_core::Reported {
        installation: InstallationName::new("staging"),
        component: timber_seams::ComponentName::new("repository"),
        channel: ChannelName::new(BETA),
        version: Version::new(version),
        index: index.clone(),
        runs: index.clone(),
        converged_at: timber_seams::utc(converged),
        at: converged - 300,
        credentials: Default::default(),
    };
    let deployer = SignerId::new(signer);
    let theirs = FakeSigner::new();
    let address = timber_seams::Roots::address(&world.fakes.roots);
    theirs.at(ok(address, "the repository's address"));
    theirs.hold(&deployer);
    let envelope = ok(
        theirs.sign(&report.claim(world.start.clone()), &deployer),
        "the report's sign",
    );
    ok(
        timber_seams::DriveStore::record(
            &world.fakes.drive_store,
            &timber_seams::Record::Report(timber_seams::InstallationReport {
                installation: InstallationName::new("staging"),
                component: timber_seams::ComponentName::new("repository"),
                channel: ChannelName::new(BETA),
                index: index.clone(),
                envelope: envelope.clone(),
            }),
        ),
        "the report's record",
    );
    envelope
}

/// `staging`'s target refused an apply at `at`, recorded through the
/// drive store as an apply records its refusal.
fn staging_refused(world: &FakeWorld, at: u64) {
    ok(
        timber_seams::DriveStore::record(
            &world.fakes.drive_store,
            &timber_seams::Record::Refusal(timber_seams::ActRefused {
                act: timber_seams::Act::Apply,
                branch: Some(world.main.clone()),
                revision: None,
                component: Some(timber_seams::ComponentName::new("repository")),
                version: None,
                channel: Some(ChannelName::new(BETA)),
                installation: Some(InstallationName::new("staging")),
                index: None,
                source: timber_seams::Source::new(timber_seams::Seam::Target, crate::world::TARGET),
                words: "the apply did not converge".into(),
                at,
            }),
        ),
        "the refusal's record",
    );
}

/// The soak of `staging` for `soak_time` of `version`, judged as of `at`
/// through the one reading of a soak, as any check but the policy's move
/// judges it.
fn soak_of(world: &FakeWorld, version: &str, soak_time: &str, at: u64) -> timber_core::Soak {
    let soak = soak_of_staging(soak_time);
    let seams = world.seams();
    let head = &world.head;
    ok(
        timber_core::soak::judged(
            &check::Chained(seams.drive_store.as_ref()),
            &seams.signers,
            &timber_core::names::own(&seams),
            &timber_core::Soaking {
                installation: &InstallationName::new("staging"),
                component: &timber_seams::ComponentName::new("repository"),
                follows: &beta(),
                reporters: timber_core::Names {
                    signers: &soak.signers,
                    read_at: head,
                },
                entries: &ok(
                    timber_core::SignerEntries::at_head(seams.policy.as_ref(), head, head),
                    "the signers' entries",
                ),
                version: &Version::new(version),
                soak_time: soak.soak_time.as_ref().expect("a soak"),
                at,
                acted: false,
            },
        ),
        "the soak",
    )
}

/// `staging` reported the version, then two later ones, a day apart; as
/// of the third report a soak of 48h of the version counts, met by its
/// own report, and the next version's has run 24h
/// (a-soak-counts-the-versions-after-it).
fn a_soak_across_three_versions(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (_, index) = version_of(&published);
    staging_on_beta(world);
    let start = crate::world::WHEN;
    let first = staging_reported(world, VERSION, index, start);
    staging_reported(world, "0.2.1", &Digest::of(b"0.2.1's index"), start + DAY);
    staging_reported(
        world,
        "0.2.2",
        &Digest::of(b"0.2.2's index"),
        start + 2 * DAY,
    );
    let required = beta_requiring(vec![soak_of_staging("48h")]);
    assert!(
        counted(checked_as_of(
            world,
            &world.seams(),
            &required,
            start + 2 * DAY
        ))
        .contains(&first.digest()),
        "the soak of the version was not met by its own report"
    );
    assert_eq!(
        soak_of(world, "0.2.1", "48h", start + 2 * DAY),
        timber_core::Soak::Wanting { ran: Some(DAY) },
        "the next version's soak did not run 24h"
    );
    let (_, wanting, why) = wanting(checked_as_of(world, &world.seams(), &required, start + DAY));
    assert_eq!(
        (wanting, why),
        (
            soak_of_staging("48h"),
            WhyWanting::Soaking { ran: Some(DAY) }
        ),
        "the soak as of the second report was not wanting naming 24h"
    );
}

/// `staging`'s target refused an apply after it reported the version, and
/// it reported a later one after that: the version's soak runs from the
/// later report (a-soak-counts-the-versions-after-it).
fn a_failed_apply_ends_a_soak(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (_, index) = version_of(&published);
    staging_on_beta(world);
    let start = crate::world::WHEN;
    staging_reported(world, VERSION, index, start);
    staging_refused(world, start + DAY - HOUR);
    staging_reported(world, "0.2.1", &Digest::of(b"0.2.1's index"), start + DAY);
    assert_eq!(
        soak_of(world, VERSION, "48h", start + 2 * DAY),
        timber_core::Soak::Wanting { ran: Some(DAY) },
        "the soak did not run from the report after the failed apply"
    );
}

/// `beta` moved on a soak of `staging` that held, `staging`'s target then
/// refused an apply, and `cache`, an installation on `beta`, is applied
/// after: the apply's check judges as of the moment the move names, counts
/// it, and the target is asked to apply its version.
fn an_applys_check_as_of_the_moves_moment(world: &FakeWorld) {
    let published = offered_for_ci(world, CI, &beta(), true);
    let (_, index) = version_of(&published);
    staging_on_beta(world);
    let ci = named(CI, &[ClaimKind::Promotion], &[]);
    world.fakes.policy.require(
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![soak_of_staging("1h")],
            bound_to: None,
            promoted_by: vec![ci.clone()],
            approvers: Approvers::NoneNamed(vec![ci]),
        },
    );
    let moved = crate::world::WHEN;
    staging_reported(world, VERSION, index, moved - 2 * HOUR);
    ci_head(world, &beta(), &published, Asker::Ci, None);
    staging_refused(world, moved + HOUR);
    let required = beta_requiring(vec![soak_of_staging("1h")]);
    let (_, _, why) = wanting(checked_as_of(
        world,
        &world.seams(),
        &required,
        moved + 2 * HOUR,
    ));
    assert_eq!(
        why,
        WhyWanting::Soaking { ran: None },
        "the failed apply did not end the soak as of a later moment"
    );
    let (answer, asked) = applied_at(world, &beta(), moved + 2 * HOUR);
    assert!(
        answer.is_ok(),
        "the apply's check did not count the soak as of the move's moment: {answer:?}"
    );
    assert!(asked, "the target was asked nothing");
}

/// The version's index carries a passed test of `smoke` on `staging` and
/// a passed test of `e2e` on `qa-eu`, and `beta` requires a test of `e2e`
/// on `staging`: neither counts, and the check refuses the move naming the
/// required test (stable-moves-once-every-requirement-of-its-policy-holds).
fn a_test_of_another_suite_or_on_another_installation(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (_, index) = version_of(&published);
    for (suite, installation) in [("smoke", "staging"), ("e2e", "qa-eu")] {
        let qa = SignerId::new("qa");
        let theirs = FakeSigner::new();
        theirs.hold(&qa);
        let claim = timber_seams::TestResult {
            result: timber_seams::TestOutcome::Passed,
            suite: Some(timber_seams::Suite::new(suite)),
            installation: Some(InstallationName::new(installation)),
        }
        .claim(index.clone(), revision_of(&published), None);
        let envelope = ok(theirs.sign(&claim, &qa), "the test's sign");
        ok(
            world.fakes.store.attach(index, &envelope),
            "the test's attach",
        );
    }
    let required = beta_requiring(vec![e2e_on_staging()]);
    let (_, wanting, why) = wanting(checked(world, &required));
    assert_eq!(
        (wanting, why),
        (e2e_on_staging(), WhyWanting::Missing),
        "a test of another suite or on another installation counted for the required test of e2e on staging"
    );
    let refused = checked(world, &required).map(|(_, count)| count.counted(&beta()));
    let words = match refused {
        Ok(Err(SeamError::Refused(r))) => r.said.unwrap_or_default(),
        other => panic!("the move on another suite's or installation's test answered {other:?}"),
    };
    assert!(
        words.contains("test of e2e on staging"),
        "the refusal names another claim: {words}"
    );
}

/// `beta` moved from `from`, or from nothing, to `to` at `at`, appended to
/// its chain after `predecessor`, as a host holding the drive store's
/// credential appends it; its envelope.
fn beta_moved(
    world: &FakeWorld,
    from: Option<Moved>,
    to: Moved,
    at: u64,
    predecessor: Option<&Envelope>,
) -> Envelope {
    let revision = world.start.clone();
    let promotion = Promotion {
        channel: ChannelName::new(BETA),
        component: timber_seams::ComponentName::new("repository"),
        to,
        from,
        predecessor: predecessor.map(Envelope::digest),
        asked_by: Some(SignerId::new(HOST)),
        asker: Some(Asker::Ci),
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: revision.clone(),
            claims: vec![],
        },
        at,
    };
    let envelope = ok(
        world
            .fakes
            .signer
            .sign(&promotion.claim(revision), &SignerId::new(HOST)),
        "the move's sign",
    );
    ok(
        timber_seams::DriveStore::append(
            &world.fakes.drive_store,
            &beta(),
            &envelope,
            predecessor.map(Envelope::digest).as_ref(),
        ),
        "the move's append",
    );
    envelope
}

/// `staging` follows `beta` and reported a later version, `beta` was then
/// moved back to the version, and `staging` reported the version after
/// that: the version's soak runs from the report after the move back
/// (a-soak-counts-the-versions-after-it).
fn a_move_back_ends_a_soak(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let (_, index) = version_of(&published);
    staging_on_beta(world);
    let start = crate::world::WHEN;
    let version = Moved {
        version: Version::new(VERSION),
        index: index.clone(),
    };
    let later = Moved {
        version: Version::new("0.2.1"),
        index: Digest::of(b"0.2.1's index"),
    };
    let first = beta_moved(world, None, version.clone(), start - DAY, None);
    let on = beta_moved(
        world,
        Some(version.clone()),
        later.clone(),
        start - HOUR,
        Some(&first),
    );
    staging_reported(world, "0.2.1", &later.index, start);
    beta_moved(world, Some(later), version, start + DAY, Some(&on));
    staging_reported(world, VERSION, index, start + DAY + HOUR);
    assert_eq!(
        soak_of(world, VERSION, "48h", start + 2 * DAY),
        timber_core::Soak::Wanting {
            ran: Some(DAY - HOUR)
        },
        "the soak did not run from the report after the move back"
    );
    assert_eq!(
        soak_of(world, VERSION, "48h", start + DAY - 1),
        timber_core::Soak::Wanting { ran: Some(DAY - 1) },
        "the later version's report did not start the version's soak before the move back"
    );
}

/// The build pool's signer, which passes and fails the checks a channel
/// requires.
pub(crate) const FORGE: &str = "forge";

/// `check` required of the version itself, from [`FORGE`].
pub(crate) fn required_check(check: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Check,
        check: Some(Check::new(check)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named(FORGE, &[ClaimKind::Verdict], &[check])],
        asked_of: AskedOf::Version,
    }
}

/// `check`'s result at `revision` itself, recorded there by [`FORGE`]; its
/// envelope's digest.
pub(crate) fn recorded_at(
    world: &FakeWorld,
    revision: &Revision,
    check: &str,
    outcome: Outcome,
) -> Digest {
    let system = timber_seams::BuildId::new(format!("{check} on x86_64-linux"));
    let result = world.verdict(revision, check, &system, outcome, FORGE);
    world.fakes.landing.check(revision, result.clone());
    result.envelope.digest()
}

/// `stable` requires `cli:test-tools` and `canary` `cli:test-e2e`, of a version
/// published before either ran: a person's move of `stable` is refused
/// naming the check, and moves it once a pass is recorded at the version's
/// revision, naming that pass; `canary`, whose check passed and failed
/// there, is refused; and an apply of an installation on `stable` counts
/// the version though a failure followed the move
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
fn a_required_check(world: &FakeWorld) {
    const TOOLS: &str = "cli:test-tools";
    const E2E: &str = "cli:test-e2e";
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let canary = ChannelId::new(None, ChannelName::new("canary"));
    let published = offered_for_ci(world, CI, &stable, false);
    let revision = revision_of(&published);
    for (channel, check) in [(&stable, TOOLS), (&canary, E2E)] {
        world.fakes.policy.require(
            Audience::Channel(channel.clone()),
            Required::Channel {
                claims: vec![required_check(check)],
                bound_to: None,
                promoted_by: vec![named(CI, &[ClaimKind::Promotion], &[])],
                approvers: Approvers::NoneNamed(vec![crate::world::chuck()]),
            },
        );
    }
    let ask = |channel: &ChannelId| {
        world.promote(&world.promote_ask(
            channel.name.as_str(),
            timber_core::To::Version(Version::new(VERSION)),
        ))
    };
    let named_wanting = |why: &Why| match why {
        Why::ChecksWanting { checks, .. } => {
            checks.iter().map(ToString::to_string).collect::<Vec<_>>()
        }
        other => panic!("a version wanting a check was refused as {other:?}"),
    };

    let (why, _) = refusal_of(ask(&stable), "the move before the check ran");
    assert_eq!(
        named_wanting(&why),
        ["check cli:test-tools missing (counted from forge)"]
    );

    let pass = recorded_at(world, &revision, TOOLS, Outcome::Pass);
    match ok(ask(&stable), "the move on the later pass") {
        timber_core::Promoted::Moved { policy, .. } => assert_eq!(
            policy.claims.first(),
            Some(&pass),
            "the move does not name the result it counted first"
        ),
        other => panic!("stable did not move on the later pass: {other:?}"),
    }

    recorded_at(world, &revision, E2E, Outcome::Pass);
    recorded_at(world, &revision, E2E, Outcome::Fail);
    let (why, _) = refusal_of(ask(&canary), "the move of a check that failed too");
    assert_eq!(named_wanting(&why), ["check cli:test-e2e failed by forge"]);

    recorded_at(world, &revision, TOOLS, Outcome::Fail);
    let (answer, asked) = applied_on(world, &stable);
    assert!(
        answer.is_ok(),
        "a failure recorded after the move undid it: {answer:?}"
    );
    assert!(asked, "the target was asked nothing");
}

/// The policies of two projects list the same keys. Each reader counts what
/// they signed for the other project for nothing, and says so where it
/// refuses: a move, an apply, an installation's newest report, a layout and
/// verify
/// (each-claim-that-timber-signs-names-its-repository-and-its-component).
fn a_claim_of_another_project_by_a_listed_key(world: &FakeWorld) {
    let ours = timber_fakes::address();
    let site = timber_seams::Address::parse("https://github.com/acme/site").expect("an address");
    let both = |words: &str| words.contains(ours.as_str()) && words.contains(site.as_str());
    let of_site = timber_seams::Misnamed::Repository {
        named: site.clone(),
        read_for: ours.to_string(),
    };

    // An apply, a layout and the policy's move of beta, whose head is a move
    // that ci signed for the other project.
    let published = offered_for_ci(world, CI, &beta(), true);
    world.fakes.signer.at(Some(site.clone()));
    let (head, _) = ci_head(world, &beta(), &published, Asker::Ci, None);
    world.fakes.signer.at(Some(ours.clone()));
    let (answer, asked) = applied_on(world, &beta());
    match refusal_of(answer, "the apply of another project's move").0 {
        Why::Misnamed(claim) => assert_eq!((claim.claim, claim.why), (head.digest(), of_site)),
        why => panic!("the apply of another project's move was refused as {why:?}"),
    }
    assert!(!asked, "the target was asked of another project's move");
    let (laid, words) = laid_out_by(world, &published, &head);
    assert!(
        matches!(&laid, Why::VersionWanting { wanting, .. } if wanting.kind == ClaimKind::Promotion),
        "the layout refused the version naming another claim: {laid:?}"
    );
    assert!(both(&words), "the layout names no two projects: {words}");
    let followed = beta_followed_as(world, CI, &published);
    assert!(
        matches!(
            followed,
            Ok(timber_core::After::Promoted(
                timber_core::Promoted::Moved { .. }
            ))
        ),
        "beta was not moved anew from another project's move: {followed:?}"
    );
    let (answer, asked) = applied_on(world, &beta());
    assert!(
        answer.is_ok() && asked,
        "beta's own move answered {answer:?}"
    );

    // An installation's newest report, the other project's converged later.
    let (version, index) = version_of(&published);
    let to = (version.as_str(), index);
    let report = staging_reported_by(world, HOST, to, crate::world::WHEN);
    world.is_at(&site);
    staging_reported_by(world, HOST, to, crate::world::WHEN + 3_600);
    world.is_at(&ours);
    let newest = ok(
        super::after::newest_of(world, "staging", &beta()),
        "staging's newest report",
    );
    assert_eq!(newest.claim, report.digest());

    // Verify, of a version that was built for the other project.
    let other = FakeWorld::new();
    other.is_at(&site);
    offered_under(&other, each_version());
    other.is_at(&ours);
    let verified = ok(
        other.verify(&other.verify_ask(VERSION, Audience::Acceptance)),
        "the version's verify",
    );
    let records = verified.claims.iter();
    let records: Vec<_> = records
        .filter(|told| told.kind == Some(ClaimKind::Provenance))
        .collect();
    assert!(!records.is_empty(), "the version carries no build record");
    for told in records {
        let why = told.is_misnamed().map(|claim| claim.to_string());
        assert!(!told.counts && why.is_some_and(|w| both(&w)), "{told:?}");
    }
}
