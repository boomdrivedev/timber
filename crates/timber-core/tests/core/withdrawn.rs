//! No channel moves to a version that the default branch's policy withdraws,
//! over the fakes: a person's move and the policy's, forward and back, and an
//! apply of a move made while the version was withdrawn
//! (a-withdrawn-version-stays-published-and-no-channel-moves-to-it).

use std::collections::BTreeMap;

use timber_core::check::{self, Gathered, Subject};
use timber_core::{
    promote, record_signed, Applied, ApplyAsk, Asked, Landed, PromoteAsk, Promoted, RecordAsk, To,
};
use timber_seams::{
    ComponentName, Declarations, DeclaredInstallation, DriveStore, InstallationName, Refusal,
    Revision, SeamResult, SignerId, TargetProfile, TargetTable, Version, Why, Withdrawn,
};

use crate::moves::{appended, follow, keyed, refusal, STUDIO};
use crate::promotion::{stable, Two, AT};
use crate::world::{self, World};

const REASON: &str = "It lost what people typed.";

/// `world`'s declarations with `version` of `lib` withdrawn.
pub(crate) fn withdrawing(version: &str) -> Declarations {
    let entry = Withdrawn {
        version: Version::new(version),
        reason: REASON.into(),
    };
    Declarations {
        withdrawn: BTreeMap::from([(ComponentName::new("lib"), vec![entry])]),
        ..world::two_components()
    }
}

/// A landing of `main` whose policy withdraws `version` of `lib`.
fn withdrawn(world: &World, version: &str) -> Revision {
    let next = world.next("fix: a version is withdrawn");
    let policy = &world.fakes.policy;
    policy.declares_at_revision(&next, withdrawing(version));
    next
}

fn ask(world: &World, to: To) -> PromoteAsk {
    PromoteAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        channel: stable().name,
        to,
        from: None,
        at: AT,
    }
}

fn to(version: &str) -> To {
    To::Version(Version::new(version))
}

fn moved(world: &World, version: &str) {
    let answer = world.chuck_moves(&ask(world, to(version)));
    assert!(matches!(answer, Ok(Promoted::Moved { .. })), "{answer:?}");
}

fn chain_len(world: &World) -> usize {
    let chain = world.fakes.drive_store.chain(&stable());
    chain.map_or(0, |chain| chain.claims.len())
}

/// `refused` names `stable`, `version`, the policy at `revision` and why.
fn names(refused: &Refusal, version: &str, revision: &Revision) {
    let withdrawn = Why::Withdrawn {
        channel: stable(),
        version: Version::new(version),
        revision: revision.clone(),
        reason: REASON.into(),
    };
    assert_eq!(refused.why, withdrawn);
}

/// An installation on `stable`, declared at `head`, applied.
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
            at: AT,
        },
    )
}

// Requirement: No channel moves to a withdrawn version

#[test]
fn a_persons_move_to_a_withdrawn_version_is_refused_forward_and_back() {
    let Two { world, .. } = keyed();
    moved(&world, "0.1.0");
    let head = withdrawn(&world, "0.2.0");
    let before = world.fakes.drive_store.refusals_recorded().len();
    let refused = refusal(promote(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, to("0.2.0")),
    ));
    names(&refused, "0.2.0", &head);
    let recorded = world.fakes.drive_store.refusals_recorded();
    assert_eq!(recorded.len(), before + 1);
    assert!(recorded[before].words.contains(REASON), "{recorded:?}");
    assert_eq!(chain_len(&world), 1);

    // Held before, so the approval alone would be enough.
    let Two { world, .. } = keyed();
    moved(&world, "0.1.0");
    moved(&world, "0.2.0");
    let head = withdrawn(&world, "0.1.0");
    for to in [To::Back, to("0.1.0")] {
        let refused = refusal(world.chuck_moves(&ask(&world, to)));
        names(&refused, "0.1.0", &head);
    }
    assert_eq!(chain_len(&world), 2);
}

/// Asked and signed before the landing that withdraws the version, and handed
/// over after it.
#[test]
fn a_move_signed_before_the_withdrawal_is_not_recorded_after_it() {
    let Two { world, .. } = keyed();
    let asked = promote(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, to("0.2.0")),
    );
    let asked: Asked = asked.unwrap();
    let envelope = world::signed_move(&asked, world::CHUCK);
    let head = withdrawn(&world, "0.2.0");
    let answer = record_signed(
        &world.fakes.seams(),
        &world.history(),
        &RecordAsk {
            branch: world.main.clone(),
            envelope,
            at: AT,
        },
    );
    names(&refusal(answer), "0.2.0", &head);
    assert_eq!(chain_len(&world), 0);
}

#[test]
fn the_policys_move_to_a_withdrawn_version_is_refused_forward_and_back() {
    for (at, version) in [("0.1.0", "0.2.0"), ("0.2.0", "0.1.0")] {
        let Two { world, .. } = keyed();
        moved(&world, at);
        let head = withdrawn(&world, version);
        let answer = follow(&world.fakes.seams(), &world, STUDIO, version);
        names(&refusal(answer), version, &head);
        assert_eq!(chain_len(&world), 1);
    }
}

/// A channel at a version that a later landing withdraws stays there, and its
/// installations go on with it.
#[test]
fn a_channel_at_a_version_withdrawn_since_stays_there_and_is_applied() {
    let Two { mut world, .. } = keyed();
    moved(&world, "0.2.0");
    let head = withdrawn(&world, "0.2.0");
    let asked = ask(&world, to("0.2.0"));
    let there = promote(&world.fakes.seams(), &world.history(), &asked);
    assert!(matches!(there, Ok(Asked::There { .. })), "{there:?}");
    let applied = applied(&mut world, &head).unwrap();
    assert!(applied.applied && applied.version.as_str() == "0.2.0");
}

/// A program that checks nothing appended the move, naming the policy that
/// withdraws the version.
#[test]
fn an_apply_refuses_a_move_made_while_its_version_was_withdrawn() {
    let mut two = keyed();
    let head = withdrawn(&two.world, "0.1.0");
    two.world.head = head.clone();
    appended(&two.world, &stable(), STUDIO, ("0.1.0", &two.first));
    names(&refusal(applied(&mut two.world, &head)), "0.1.0", &head);

    // The withdrawal ended since; the move was made under it all the same.
    let next = two.world.next("fix: the version is back");
    names(&refusal(applied(&mut two.world, &next)), "0.1.0", &head);
}

#[test]
fn a_landing_that_leaves_the_version_out_ends_its_withdrawal() {
    let Two { world, .. } = keyed();
    withdrawn(&world, "0.2.0");
    world.next("fix: the version is back");
    moved(&world, "0.2.0");
}

/// `web` withdraws the version of its own that has the same number.
#[test]
fn another_components_withdrawal_holds_no_move_back() {
    let Two { world, .. } = keyed();
    let next = world.next("fix: a version of web is withdrawn");
    let mut declared = withdrawing("0.2.0");
    let of_lib = declared.withdrawn.remove(&ComponentName::new("lib"));
    let of_web = (ComponentName::new("web"), of_lib.unwrap());
    declared.withdrawn.extend([of_web]);
    world.fakes.policy.declares_at_revision(&next, declared);
    moved(&world, "0.2.0");
}

/// `main`'s policy withdraws the version of a bolt, so a new move of the bolt's
/// own channel to it is refused, and one that the channel took before stands.
/// The bolt's own file withdraws none.
#[test]
fn a_bolts_channel_goes_by_what_mains_policy_withdraws() {
    for by_main in [true, false] {
        let bolt = crate::apply::bolt();
        let world = &bolt.it.world;
        let at = if by_main { &world.head } else { &bolt.head };
        let declared = withdrawing(crate::apply::BOLTS);
        world.fakes.policy.declares_at_revision(at, declared);

        let (seams, history) = (world.fakes.seams(), world.history());
        let branch = &bolt.ask.branch;
        let at_head = Landed::check(seams.landing.as_ref(), branch, &bolt.head).unwrap();
        let (component, subject) = (
            &world::two_components().components[0],
            Subject::Named(Version::new(crate::apply::BOLTS)),
        );
        let gathered = Gathered::of(
            &seams,
            &history,
            &check::Asked {
                branch,
                at_head: &at_head,
                component,
                subject: &subject,
                counted: None,
                at: AT,
                acted: false,
            },
        );
        let judging = gathered.read().unwrap();
        let asked = |named| judging.not_withdrawn(&gathered.checking(), &stable(), named);
        match asked(None) {
            Ok(()) => assert!(!by_main),
            not => {
                assert!(by_main);
                names(&refusal(not), crate::apply::BOLTS, &world.head);
            }
        }
        assert_eq!(asked(Some(&bolt.head)), Ok(()));
    }
}
