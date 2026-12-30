//! Which signer the policy names made each attestation on a version, over
//! a version published in the test.

use std::collections::BTreeSet;

use serde_json::json;

use crate::computer::{self, Computer, STUDIO};
use crate::world;

use crate::world::{build_of, World, FORGE, HOST, LANDING, TOOLS};
use timber_core::checks::{self, Requiring};
use timber_core::SignerEntries;
use timber_core::{verify, Published, Told, Verified, VerifiedNotes, VerifyAsk, NOTES};
use timber_fakes::{DriveStoreOp, FakeSigner, Fault, LandingOp, PolicyOp, SignerOp, Times};
use timber_seams::{
    Approvers, AskedOf, Asker, Audience, Cause, ChannelId, ChannelName, Check, Claim, ClaimKind,
    ComponentName, DeclaredInstallation, Digest, DriveStore, Envelope, Held, IndexMeta,
    InstallationName, Manifest, Moved, Name, NamedSigner, Outcome, Promotion, Required,
    RequiredClaim, Revision, Satisfied, Seam, SeamError, SeamResult, SignedAs, Signer, SignerId,
    Standing, Store, TargetProfile, TargetTable, Verdict, Version, Why,
};
use timber_verify::profiles::signer::host_key::{NAMESPACE, RESULT_NAMESPACE};

fn named(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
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

/// Acceptance requires the host's provenance and the landing's verdict
/// of `test`.
fn acceptance() -> Required {
    Required::Acceptance {
        claims: vec![
            RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![named(HOST, &[ClaimKind::Provenance], &[])],
                asked_of: AskedOf::Every,
            },
            RequiredClaim {
                kind: ClaimKind::Verdict,
                check: Some(Check::new("test")),
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![named(LANDING, &[ClaimKind::Verdict], &["test"])],
                asked_of: AskedOf::Every,
            },
        ],
    }
}

/// A world whose `lib` was published at its head with three verdicts of
/// the landing's on each output's build, `test`, `lint` and its task's,
/// under the acceptance policy.
fn published() -> (World, Published) {
    published_recorded_as(&world::store().profile)
}

/// [`published`], the publish recorded as made into the store `name`,
/// which the fakes open as their bound store, where the bytes went.
fn published_recorded_as(name: &str) -> (World, Published) {
    published_after(name, |_| {})
}

/// [`published_recorded_as`], `before` changing the world ahead of the
/// publish.
fn published_after(name: &str, before: impl FnOnce(&World)) -> (World, Published) {
    let world = World::new();
    before(&world);
    world.fakes.stores.bind(name, world.fakes.store.clone());
    for o in ["lib-pack", "lib-docs"] {
        let build = build_of(o, &world.head);
        world.verdict("test", &build, Outcome::Pass, LANDING);
        world.verdict("lint", &build, Outcome::Pass, LANDING);
    }
    world.tasks_passed(&["lib-pack", "lib-docs"]);
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    world.pushed(&["lib-pack", "lib-docs"]);
    let recorded = timber_core::Ask {
        store: timber_seams::Source::new(Seam::Store, name),
        ..world.ask_for("lib")
    };
    let published = world.publish_one(&recorded).unwrap();
    (world, published)
}

fn ask(version: &str) -> VerifyAsk {
    VerifyAsk {
        branch: timber_seams::Branch::new("main"),
        component: Some(ComponentName::new("lib")),
        version: Version::new(version),
        audience: Audience::Acceptance,
    }
}

fn verified(world: &World, ask: &VerifyAsk) -> SeamResult<Verified> {
    verify(&world.fakes.seams(), &world.history(), ask)
}

fn provenances(verified: &Verified) -> Vec<&Told> {
    verified
        .claims
        .iter()
        .filter(|t| t.kind == Some(ClaimKind::Provenance))
        .collect()
}

fn carried(verified: &Verified) -> Vec<&Told> {
    verified
        .claims
        .iter()
        .filter(|t| t.carried_in.is_some())
        .collect()
}

// Requirement: Verify finds the version's index by its record first

#[test]
fn a_declared_components_version_is_verified_by_its_component_and_tag() {
    let (world, published) = published();
    let (_, index) = world::version_of(&published);
    let before = world.fakes.store.calls().len();
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(&verified.index, index);
    assert_eq!(verified.tag, "lib-v0.2.0");
    assert_eq!(
        world::resolved_since(&world.fakes.store, before),
        Vec::<String>::new(),
        "a recorded version's name was resolved"
    );
}

#[test]
fn a_published_version_names_its_index_and_every_artifact() {
    let (world, published) = published();
    let Published::Version {
        index, artifacts, ..
    } = &published
    else {
        unreachable!()
    };
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(&verified.index, index);
    assert_eq!(verified.tag, "lib-v0.2.0");
    assert_eq!(verified.revision, world.head);
    assert_eq!(
        verified.artifacts[..2]
            .iter()
            .map(|a| &a.digest)
            .collect::<Vec<_>>(),
        artifacts.iter().map(|a| &a.digest).collect::<Vec<_>>()
    );
    let [.., notes] = verified.artifacts.as_slice() else {
        unreachable!()
    };
    assert_eq!(verified.artifacts.len(), 3);
    assert_eq!(notes.meta.ecosystem().as_str(), NOTES);
}

#[test]
fn a_version_never_published_is_absent_naming_its_name() {
    let (world, _) = published();
    let Err(SeamError::Absent(a)) = verified(&world, &ask("9.9.9")) else {
        panic!("a version never published was verified")
    };
    assert!(a.what.contains("lib-v9.9.9"), "{}", a.what);
    assert_eq!(a.source.seam, Seam::Store);
}

#[test]
fn several_components_and_none_named_is_refused_naming_them() {
    let (world, _) = published();
    let Err(SeamError::Refused(r)) = verified(
        &world,
        &VerifyAsk {
            component: None,
            ..ask("0.2.0")
        },
    ) else {
        panic!("a version of no component was verified")
    };
    assert_eq!(
        r.why,
        Why::WhichComponent {
            declared: vec![ComponentName::new("lib"), ComponentName::new("web")]
        }
    );
}

// Requirement: Verify reads each audience's policy at the revision that
// judges the version

#[test]
fn no_policy_for_the_audience_is_absent_naming_it_and_the_revision() {
    let (world, _) = published();
    let later = world.next("chore: change the policy");
    let Err(SeamError::Absent(a)) = verified(
        &world,
        &VerifyAsk {
            audience: Audience::Channel(ChannelId::new(None, ChannelName::new("beta"))),
            ..ask("0.2.0")
        },
    ) else {
        panic!("a version was verified under no policy")
    };
    assert!(a.what.contains("beta"), "{}", a.what);
    assert!(a.what.contains(later.as_str()), "{}", a.what);
    assert_eq!(a.source.seam, Seam::Policy);
}

/// `0.2.0`'s landing names a judging revision: acceptance is asked once,
/// there, and the answer names it.
#[test]
fn acceptance_is_read_at_the_judging_revision_the_landing_names() {
    let (world, _) = published();
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
    let before = world.fakes.policy.calls().len();
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(verified.revision, world.head);
    assert_eq!(verified.policy_at, world.start);
    let asked: Vec<_> = world.fakes.policy.calls()[before..]
        .iter()
        .filter(|c| c.op == PolicyOp::PolicyFor)
        .map(|c| (c.given["audience"].clone(), c.given["revision"].clone()))
        .collect();
    assert_eq!(asked, [(json!(Audience::Acceptance), json!(world.start))]);
    assert!(provenances(&verified).iter().all(|told| told.counts));
}

/// `beta`'s own claims are read at the head, though `0.2.0`'s landing names
/// a judging revision.
#[test]
fn a_channels_policy_is_read_at_the_landed_head() {
    let (world, _) = published();
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
    let later = world.next("chore: beta is declared");
    let of = Audience::Channel(lib("beta"));
    world
        .fakes
        .policy
        .require_at(&later, of.clone(), moved_by_host());
    let ask = VerifyAsk {
        audience: Audience::Channel(ChannelId::new(None, ChannelName::new("beta"))),
        ..ask("0.2.0")
    };
    let verified = verified(&world, &ask).unwrap();
    assert_eq!((verified.policy_at, verified.audience), (later, of));
}

#[test]
fn a_channel_named_alone_is_the_versions_components() {
    let (world, _) = published();
    let libs = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"));
    world.fakes.policy.require(
        Audience::Channel(libs.clone()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    let verified = verified(
        &world,
        &VerifyAsk {
            audience: Audience::Channel(ChannelId::new(None, ChannelName::new("beta"))),
            ..ask("0.2.0")
        },
    )
    .unwrap();
    assert_eq!(verified.audience, Audience::Channel(libs.clone()));
    assert_eq!(verified.policy_at, world.head);
    let of_libs = json!(Audience::Channel(libs));
    let asked = world.fakes.policy.calls();
    let channels = asked
        .iter()
        .filter(|c| c.op == PolicyOp::PolicyFor && c.given["audience"] == of_libs);
    assert_eq!(channels.count(), 1, "the policy for the channel was asked");
}

// Requirement: Verify counts a claim through the entry of the move that
// counted it
// Requirement: Verify takes a counting revision only from a move that counts

/// `lib`'s channel `name`.
fn lib(name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new(name))
}

/// A channel that asks no claim of its own, moved by the host in main's CI
/// job's run, and by `chuck` as a person.
fn moved_by_host() -> Required {
    Required::Channel {
        claims: vec![],
        promotes_from: None,
        promoted_by: vec![named(HOST, &[ClaimKind::Promotion], &[])],
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    }
}

/// The publisher, listed under `key`.
fn publisher(key: &str) -> NamedSigner {
    NamedSigner {
        verified_by: key.into(),
        ..named(HOST, &[ClaimKind::Provenance], &[])
    }
}

/// `lib`'s channel `name` moved to `published`'s version at `at` by
/// `signer`, in a run on main, its move counting `claims` under the policy
/// at `policy`, appended with no check of it.
fn moved(
    world: &World,
    (name, signer): (&str, &str),
    published: &Published,
    (policy, claims): (&Revision, &[Digest]),
    at: u64,
) {
    let (version, index) = world::version_of(published);
    let promotion = Promotion {
        channel: ChannelName::new(name),
        component: ComponentName::new("lib"),
        to: Moved {
            version: version.clone(),
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asker: Asker::Ci,
        cause: Some(Cause::Publish {
            revision: world.head.clone(),
            index: index.clone(),
        }),
        executor: None,
        policy: Satisfied {
            revision: policy.clone(),
            claims: claims.to_vec(),
        },
        at,
    };
    let signer = SignerId::new(signer);
    let theirs = FakeSigner::new();
    theirs.hold(&signer);
    theirs.in_run(&signer, Some(&world.main));
    let claim = promotion.claim(world.head.clone());
    let envelope = theirs.sign(&claim, &signer).unwrap();
    let drive_store = &world.fakes.drive_store;
    drive_store.append(&lib(name), &envelope, None).unwrap();
}

/// `0.2.0` published, `beta` and `stable` declared, no channel moved, and
/// each provenance's envelope.
fn unmoved() -> (World, Published, Vec<Digest>) {
    let (world, published) = published();
    for name in ["beta", "stable"] {
        let of = Audience::Channel(lib(name));
        world.fakes.policy.require(of, moved_by_host());
        world.fakes.policy.auto(&lib(name), false);
    }
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let claims = provenances(&verified)
        .iter()
        .map(|told| told.envelope.clone())
        .collect();
    (world, published, claims)
}

/// A policy landed after the moves that lists the publisher no more.
fn publisher_dropped(world: &World) {
    let later = world.next("chore: drop the publisher");
    let landing = named(LANDING, &[ClaimKind::Verdict], &["test"]);
    world.fakes.policy.signers_at(&later, &[landing]);
}

/// Whether the provenances of `0.2.0` count, all alike, each then made by
/// the publisher and by no named signer otherwise; told over `seams`.
fn provenance_counts(world: &World, seams: &timber_seams::Seams) -> bool {
    let verified = verify(seams, &world.history(), &ask("0.2.0")).unwrap();
    let provenances = provenances(&verified);
    let counts = provenances[0].counts;
    for told in provenances {
        let made_by = counts.then(|| SignerId::new(HOST));
        assert_eq!((told.counts, &told.made_by), (counts, &made_by), "{told:?}");
    }
    counts
}

#[test]
fn a_dropped_signers_claim_a_move_counted_counts() {
    let (world, published, claims) = unmoved();
    moved(
        &world,
        ("beta", HOST),
        &published,
        (&world.head, &claims),
        1,
    );
    publisher_dropped(&world);
    assert!(provenance_counts(&world, &world.fakes.seams()));
}

#[test]
fn a_dropped_signers_claim_no_move_counted_does_not() {
    let (world, _, _) = unmoved();
    publisher_dropped(&world);
    assert!(!provenance_counts(&world, &world.fakes.seams()));
}

// Requirement: A move that was made keeps the results it names

/// `beta`, which requires [`TOOLS`] from [`FORGE`], moved to 0.2.0 on a
/// pass that the version carries too, and a policy landed since that lists
/// `forge` no more, or under another key: an apply, status and verify each
/// count the pass that the move counted through `forge`'s entry at the
/// revision the move names, and none counts it where no move did. The fake
/// policy's requirement names `forge` still, which a policy file that lists
/// no `forge` cannot.
#[test]
fn a_required_checks_result_a_move_counted_counts_once_its_signer_is_gone() {
    let edge = InstallationName::new("edge");
    let requires = |key: &str| {
        let mut check = world::required_check(TOOLS);
        check.signers[0].verified_by = key.into();
        let listed = check.signers[0].clone();
        let Required::Channel {
            promotes_from,
            promoted_by,
            approvers,
            ..
        } = moved_by_host()
        else {
            unreachable!("beta's policy is a channel's")
        };
        let required = Required::Channel {
            claims: vec![check],
            promotes_from,
            promoted_by,
            approvers,
        };
        (listed, required)
    };
    let landing = || named(LANDING, &[ClaimKind::Verdict], &["test"]);
    for (listed_since, counted) in [(false, true), (true, true), (false, false)] {
        let mut pass = None;
        let (mut world, published) = published_after(&world::store().profile, |world| {
            let build = build_of("lib-pack", &world.head);
            let result = world.verdict(TOOLS, &build, Outcome::Pass, FORGE);
            world.fakes.landing.check(&world.head, result.clone());
            pass = Some(result.envelope.digest());
        });
        let pass = pass.expect("the result is recorded");
        let nothing = Required::Acceptance { claims: vec![] };
        world.fakes.policy.require(Audience::Acceptance, nothing);
        let of = Audience::Channel(lib("beta"));
        let (then, required) = requires("forge's key");
        world.fakes.policy.require(of.clone(), required);
        world.fakes.policy.auto(&lib("beta"), false);
        world
            .fakes
            .policy
            .signers_at(&world.head, &[publisher("host's key"), landing(), then]);
        let claims = if counted { vec![pass.clone()] } else { vec![] };
        moved(
            &world,
            ("beta", HOST),
            &published,
            (&world.head, &claims),
            1,
        );

        let later = world.next("chore: change the policy");
        let (since, required) = requires("forge's new key");
        world.fakes.policy.require_at(&later, of.clone(), required);
        let mut listed = vec![publisher("host's key"), landing()];
        listed.extend(listed_since.then_some(since));
        world.fakes.policy.signers_at(&later, &listed);
        world.fakes.policy.declares_at(
            &later,
            DeclaredInstallation {
                name: edge.clone(),
                channel: lib("beta"),
                waits: false,
                approvers: vec![],
                target: Some(TargetTable {
                    profile: TargetProfile::new("fake"),
                    settings: json!({}),
                    definition: None,
                }),
                applied_by: None,
                setup: vec![],
                address: None,
                agents: Default::default(),
            },
        );
        world.fakes.target(&TargetProfile::new("fake"));
        let seams = world::seams_keyed(&world, &[(pass.clone(), "forge's key")]);
        let history = world.history();

        let applied = timber_core::apply(
            &seams,
            &history,
            &timber_core::ApplyAsk {
                branch: world.main.clone(),
                component: Some(ComponentName::new("lib")),
                installation: edge.clone(),
                signer: SignerId::new(HOST),
                at: timber_fakes::NOW,
            },
        );
        match (counted, applied) {
            (true, answer) => assert!(answer.is_ok(), "{answer:?}"),
            (false, Err(SeamError::Refused(r))) => {
                assert!(matches!(r.why, Why::ChecksWanting { .. }), "{r:?}");
            }
            (false, other) => panic!("{other:?}"),
        }

        let shown = timber_core::overview(
            &seams,
            &history,
            &timber_core::OverviewAsk {
                branch: world.main.clone(),
                component: None,
                revision: None,
                at: timber_fakes::NOW,
            },
        );
        let channels = shown.channels.expect("the channels are read").channels;
        let beta = channels.iter().find(|c| c.name().as_str() == "beta");
        let checks = beta.and_then(|c| c.checks.clone()).expect("beta's checks");
        let standing = checks.unwrap().checks.remove(0).standing;
        let passed = matches!(&standing, Standing::Passed { envelope, .. } if *envelope == pass);
        assert_eq!(passed, counted, "{standing:?}");

        let ask = VerifyAsk {
            audience: of,
            ..ask("0.2.0")
        };
        let verified = verify(&seams, &history, &ask).unwrap();
        let told = carried(&verified);
        let told: Vec<_> = told.iter().filter(|t| t.envelope == pass).collect();
        assert!(!told.is_empty(), "the version carries the result");
        assert!(told.iter().all(|t| t.counts == counted), "{told:?}");
    }
}

/// `beta` counted the provenance under one key of the publisher's and
/// `stable` under another: the entry of whichever moved last tells it.
#[test]
fn the_newest_move_that_counted_a_claim_names_its_entry() {
    for (beta_at, stable_at) in [(1, 2), (2, 1)] {
        let (world, published, claims) = unmoved();
        let first = world.next("chore: a key");
        let second = world.next("chore: another key");
        for (at, key) in [(&first, "beta's key"), (&second, "stable's key")] {
            world.fakes.policy.signers_at(at, &[publisher(key)]);
        }
        moved(
            &world,
            ("beta", HOST),
            &published,
            (&first, &claims),
            beta_at,
        );
        moved(
            &world,
            ("stable", HOST),
            &published,
            (&second, &claims),
            stable_at,
        );
        publisher_dropped(&world);
        let under = |key| {
            let under: Vec<(Digest, &str)> = claims.iter().map(|c| (c.clone(), key)).collect();
            provenance_counts(&world, &world::seams_keyed(&world, &under))
        };
        let stable_last = stable_at > beta_at;
        assert_eq!(under("stable's key"), stable_last);
        assert_eq!(under("beta's key"), !stable_last);
    }
}

/// A promotion by none of `beta`'s promoters names a revision that listed
/// the publisher still: it is passed over.
#[test]
fn a_forged_move_revives_no_dropped_signer() {
    let (world, published, claims) = unmoved();
    let head = (&world.head, &claims[..]);
    moved(&world, ("beta", "stranger"), &published, head, 1);
    publisher_dropped(&world);
    assert!(!provenance_counts(&world, &world.fakes.seams()));
}

/// `beta`'s promoter is listed by a key, which the pinned domain holds: its
/// move counts a claim while the key stands for a machine, and no more once
/// it is revoked with no head before, or where it is a person's.
#[test]
fn a_move_by_a_key_that_does_not_stand_revives_no_dropped_signer() {
    use timber_seams::keys::PrincipalKind;
    for (kind, revoked, counts) in [
        (PrincipalKind::Machine, false, true),
        (PrincipalKind::Machine, true, false),
        (PrincipalKind::Member, false, false),
    ] {
        let (world, published, claims) = unmoved();
        let head = (&world.head, &claims[..]);
        moved(&world, ("beta", HOST), &published, head, 1);
        publisher_dropped(&world);
        world.fakes.signer.by_key(&SignerId::new(HOST));
        let held = timber_seams::Member {
            key: timber_seams::domain::KeyLine::new(format!("the key of {HOST}")),
            ..timber_fakes::person(world::MEMBER)
        };
        let domain = world::acme().domain;
        world.fakes.policy.pins("acme", domain.clone());
        world.fakes.keys.holds_as(&domain, &held, kind, 12);
        if revoked {
            world.fakes.keys.revokes(&domain, &held.key, 28);
        }
        assert_eq!(
            provenance_counts(&world, &world.fakes.seams()),
            counts,
            "{kind}, revoked: {revoked}"
        );
    }
}

/// `alice` moved `stable` as an approver whom a signed change brought: her
/// move counts a claim once that change counts for good, and not while it
/// waits for its store's head.
#[test]
fn a_persons_move_counts_a_claim_once_the_change_that_brought_them_counts_for_good() {
    use timber_seams::keys::Standing;
    for (standing, counts) in [
        (Standing::ForGood { entry: 30 }, true),
        (Standing::Waits, false),
    ] {
        let (world, _, _) = unmoved();
        let provenance = acceptance().claims()[..1].to_vec();
        let acceptance = Required::Acceptance { claims: provenance };
        world.fakes.policy.require(Audience::Acceptance, acceptance);
        world.approvers_change(&lib("stable"), &moved_by_host());
        let signed = world.policy_signed(&world.head, world::CHUCK);
        world.fakes.keys.stands(&signed.envelope.digest(), standing);
        world
            .fakes
            .drive_store
            .record(&timber_seams::Record::SignedPolicy(signed))
            .unwrap();
        world::person_moves(
            &world.fakes.seams(),
            &world.history(),
            &timber_core::PromoteAsk {
                branch: world.main.clone(),
                component: Some(ComponentName::new("lib")),
                channel: ChannelName::new("stable"),
                to: timber_core::To::Version(Version::new("0.2.0")),
                from: None,
                at: timber_fakes::NOW,
            },
            world::ALICE,
        )
        .unwrap();
        publisher_dropped(&world);
        assert_eq!(
            provenance_counts(&world, &world.fakes.seams()),
            counts,
            "{standing:?}"
        );
    }
}

/// `stable` moved by a member's signature, as a person's move is made.
#[test]
fn a_persons_move_that_counted_a_claim_names_its_entry() {
    let (world, _, _) = unmoved();
    let provenance = acceptance().claims()[..1].to_vec();
    let acceptance = Required::Acceptance { claims: provenance };
    world.fakes.policy.require(Audience::Acceptance, acceptance);
    world
        .chuck_moves(&timber_core::PromoteAsk {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            channel: ChannelName::new("stable"),
            to: timber_core::To::Version(Version::new("0.2.0")),
            from: None,
            at: timber_fakes::NOW,
        })
        .unwrap();
    publisher_dropped(&world);
    assert!(provenance_counts(&world, &world.fakes.seams()));
}

#[test]
fn a_chain_that_cannot_be_read_is_unreadable() {
    let (world, _, _) = unmoved();
    world.fakes.drive_store.fault(
        DriveStoreOp::Chain,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    match verified(&world, &ask("0.2.0")) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::DriveStore);
            assert_eq!(u.said.as_deref(), Some("connection refused"));
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: Each attestation is told by the signer that made it

#[test]
fn a_provenance_and_its_carried_verdicts_are_told_by_their_signers() {
    let (world, published) = published();
    let Published::Version { artifacts, .. } = &published else {
        unreachable!()
    };
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let provenances = provenances(&verified);
    assert_eq!(provenances.len(), 3, "two outputs' and the notes'");
    for (told, artifact) in provenances.iter().zip(artifacts) {
        assert_eq!(told.on, artifact.digest);
        assert_eq!(told.envelope, artifact.claims[0].envelope);
        assert_eq!(told.made_by, Some(SignerId::new(HOST)));
        assert!(told.counts && !told.expired);
    }
    let notes = &provenances[2];
    assert_eq!(notes.on, verified.artifacts[2].digest);
    assert_eq!(notes.made_by, Some(SignerId::new(HOST)));
    assert!(notes.counts && !notes.expired);
    let carried = carried(&verified);
    assert_eq!(
        carried.len(),
        6,
        "test, lint and the task's, of each output"
    );
    for told in &carried {
        assert_eq!(told.kind, Some(ClaimKind::Verdict));
        let check = told.check.as_ref().unwrap().as_str();
        // The acceptance names no signer of the tasks' results.
        let named = matches!(check, "test" | "lint").then(|| SignerId::new(LANDING));
        assert_eq!(told.made_by, named, "{told:?}");
        assert_eq!(told.counts, check == "test", "{told:?}");
    }
    assert_eq!(carried[0].carried_in, Some(provenances[0].envelope.clone()));
    // The publish's link, the one claim on the index, told with the rest.
    let Published::Version { index, link, .. } = &published else {
        unreachable!()
    };
    let links: Vec<&Told> = verified
        .claims
        .iter()
        .filter(|t| t.kind == Some(ClaimKind::Link))
        .collect();
    assert_eq!(links.len(), 1, "{:?}", verified.claims);
    assert_eq!(links[0].on, *index);
    assert_eq!(links[0].envelope, link.envelope);
}

// Requirement: A report counts only through a signer the policy lets
// claim one

/// `job` may claim a report of `staging` of `lib` alone: of its three
/// reports beside the version's index, verify counts the one of `staging`
/// of `lib`, and lists the others, of `production` and of another
/// component's `staging`, as made by it and not counted, as it does one
/// whose body is no report's.
#[test]
fn a_report_of_an_installation_its_signer_does_not_name() {
    let (world, published) = published();
    let (_, index) = world::version_of(&published);
    let job = NamedSigner {
        installations: Some(vec!["lib.staging".into()]),
        ..named("job", &[ClaimKind::Report], &[])
    };
    let Required::Acceptance { mut claims } = acceptance() else {
        unreachable!("acceptance's policy")
    };
    claims.push(RequiredClaim {
        kind: ClaimKind::Report,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![job],
        asked_of: AskedOf::Every,
    });
    world
        .fakes
        .policy
        .require(Audience::Acceptance, Required::Acceptance { claims });

    let signer = timber_fakes::FakeSigner::new();
    let id = SignerId::new("job");
    signer.hold(&id);
    let attached = |body: serde_json::Value| {
        let claim = timber_seams::Claim {
            subject: index.clone(),
            kind: ClaimKind::Report,
            revision: world.head.clone(),
            build: None,
            body,
        };
        let envelope = signer.sign(&claim, &id).unwrap();
        world.fakes.store.attach(index, &envelope).unwrap();
        envelope.digest()
    };
    let report = |component: &str, installation: &str| {
        attached(serde_json::json!({
            "installation": installation,
            "component": component,
            "channel": "stable",
            "version": "0.2.0",
            "index": index,
            "runs": index,
            "converged_at": "2026-12-22T09:00:00Z",
            "at": timber_seams::utc(1_796_029_200),
        }))
    };
    let made = [
        (report("lib", "staging"), Some("staging"), true),
        (report("lib", "production"), Some("production"), false),
        (report("api", "staging"), Some("staging"), false),
        (attached(serde_json::json!({ "of": index })), None, false),
    ];

    let verified = verified(&world, &ask("0.2.0")).unwrap();
    for (envelope, installation, counts) in made {
        let told = verified
            .claims
            .iter()
            .find(|t| t.envelope == envelope)
            .unwrap_or_else(|| panic!("no report {envelope}: {:?}", verified.claims));
        assert_eq!(told.made_by, Some(id.clone()));
        assert_eq!(
            told.installation,
            installation.map(timber_seams::InstallationName::new)
        );
        assert_eq!(told.counts, counts, "{told:?}");
    }
}

// Requirement: A listing that no bound signer profile reads is unreadable

/// Acceptance requiring the host's provenance and the provenance of `x`,
/// whom the policy lists by the key `hello`.
fn acceptance_with_hello() -> Required {
    let mut x = named("x", &[ClaimKind::Provenance], &[]);
    x.verified_by = "hello".into();
    Required::Acceptance {
        claims: vec![RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![named(HOST, &[ClaimKind::Provenance], &[]), x],
            asked_of: AskedOf::Every,
        }],
    }
}

fn verifies(calls: &[timber_fakes::Call<SignerOp>]) -> usize {
    calls.iter().filter(|c| c.op == SignerOp::Verify).count()
}

#[test]
fn a_listing_no_bound_signer_profile_reads_is_unreadable() {
    let (world, _) = published();
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance_with_hello());
    world.fakes.signer.not_read("hello");
    let before = verifies(&world.fakes.signer.calls());

    let answer = verified(&world, &ask("0.2.0"));
    let Err(SeamError::Unreadable(u)) = &answer else {
        panic!("{answer:?}")
    };
    assert_eq!(u.source.seam, Seam::Signer);
    assert!(
        u.what.contains("hello") && u.what.contains('x'),
        "{}",
        u.what
    );
    assert_eq!(
        verifies(&world.fakes.signer.calls()),
        before,
        "a signer profile was asked to verify"
    );
}

#[test]
fn a_listing_one_of_two_bound_profiles_reads_is_told() {
    let (world, _) = published();
    let first = timber_fakes::FakeSigner::new();
    for listing in [format!("{HOST}'s key"), format!("{LANDING}'s key")] {
        first.not_read(&listing);
    }
    first.fault(
        SignerOp::Verify,
        Fault::Refused("none of mine".into()),
        Times::UntilHealed,
    );
    let mut seams = world.fakes.seams();
    seams.signers.insert(0, Box::new(first.clone()));

    let verified = verify(&seams, &world.history(), &ask("0.2.0")).unwrap();
    let provenances = provenances(&verified);
    assert_eq!(provenances.len(), 3);
    for told in provenances {
        assert_eq!(told.made_by, Some(SignerId::new(HOST)));
        assert!(told.counts);
    }
    assert!(first.calls().iter().any(|c| c.op == SignerOp::Reads));
}

// Requirement: Verify shows the notes the index names

/// The digest of the notes' artifact `published`'s index names, and the
/// text of the bytes the fake store holds under its one layer.
fn notes_held(world: &World, published: &Published) -> (Digest, String) {
    let Published::Version { index, .. } = published else {
        unreachable!()
    };
    let held = world.fakes.store.contents().held;
    let Held::Manifest(Manifest::Index(meta)) = &held[index] else {
        panic!("no index under {index}")
    };
    let notes = meta
        .artifacts()
        .iter()
        .find(|a| a.meta.ecosystem().as_str() == NOTES)
        .expect("the index names notes");
    let Held::Manifest(Manifest::Artifact { layers, .. }) = &held[&notes.digest] else {
        panic!("no artifact under {}", notes.digest)
    };
    let Held::Bytes(bytes) = &held[&layers[0]] else {
        panic!("no bytes under {}", layers[0])
    };
    (
        notes.digest.clone(),
        String::from_utf8(bytes.clone()).unwrap(),
    )
}

#[test]
fn a_published_versions_notes_are_shown_with_their_digest_and_their_claim_told() {
    let (world, published) = published();
    let (digest, text) = notes_held(&world, &published);
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(
        verified.notes,
        Some(Ok(VerifiedNotes {
            digest: digest.clone(),
            text: text.clone(),
        }))
    );
    let on_notes: Vec<&Told> = verified.claims.iter().filter(|t| t.on == digest).collect();
    assert_eq!(on_notes.len(), 1, "{on_notes:?}");
    assert_eq!(on_notes[0].kind, Some(ClaimKind::Provenance));
    assert_eq!(on_notes[0].made_by, Some(SignerId::new(HOST)));

    let json = serde_json::to_value(&verified).unwrap();
    assert_eq!(json["notes"]["answer"], "ok");
    assert_eq!(json["notes"]["value"]["digest"], digest.as_str());
    assert_eq!(json["notes"]["value"]["text"], text.as_str());
}

#[test]
fn a_version_whose_index_names_no_notes_shows_none_and_tells_every_claim() {
    let world = World::new();
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    world.made_at(&world.head, &["lib-pack", "lib-docs"]);
    world::published_before_notes(&world);
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(verified.notes, None);
    assert_eq!(verified.artifacts.len(), 2);
    let on: Vec<&Digest> = provenances(&verified).iter().map(|t| &t.on).collect();
    assert_eq!(
        on,
        verified
            .artifacts
            .iter()
            .map(|a| &a.digest)
            .collect::<Vec<_>>()
    );
    let json = serde_json::to_value(&verified).unwrap();
    assert!(json.get("notes").is_none(), "{json}");
}

#[test]
fn notes_whose_bytes_are_not_text_are_unreadable_naming_the_digest() {
    let (world, published) = published();
    let Published::Version { index, .. } = &published else {
        unreachable!()
    };
    let store = &world.fakes.store;
    let Held::Manifest(Manifest::Index(meta)) = store.read(index).unwrap() else {
        panic!("no index under {index}")
    };
    // The name moved to an index whose notes are bytes that are not text.
    let bytes = store.put_bytes(&[0xff, 0xfe, 0x00]).unwrap().digest;
    let mut artifacts = meta.artifacts().to_vec();
    let last = artifacts.last_mut().unwrap();
    last.digest = store
        .put_artifact(&Manifest::Artifact {
            meta: last.meta.clone(),
            layers: vec![bytes.clone()],
        })
        .unwrap()
        .digest;
    let notes = last.digest.clone();
    let other =
        IndexMeta::new(meta.component().clone(), meta.version().clone(), artifacts).unwrap();
    let other = store.put_artifact(&Manifest::Index(other)).unwrap().digest;
    store
        .name(&Name::new("lib:lib-v0.2.0"), &other, Some(index))
        .unwrap();

    // No record names the version, so its name is read in the store.
    let mut seams = world.fakes.seams();
    seams.drive_store = Box::new(timber_fakes::FakeDriveStore::new());
    let verified = verify(&seams, &world.history(), &ask("0.2.0")).unwrap();
    assert_eq!(verified.index, other);
    let Some(Err(SeamError::Unreadable(u))) = &verified.notes else {
        panic!("bytes that are not text were shown: {:?}", verified.notes)
    };
    assert!(u.what.contains(notes.as_str()), "{u:?}");
    assert!(u.said.as_deref().unwrap().contains(bytes.as_str()), "{u:?}");
    let json = serde_json::to_value(&verified).unwrap();
    assert_eq!(json["notes"]["error"]["kind"], "unreadable");
}

// Requirement: Verify finds the version's index by its record first
// Requirement: A version with no record is read as its drive allows

#[test]
fn a_version_recorded_in_first_names_its_index_and_reads_its_artifacts_there() {
    let (world, published) = published_recorded_as("first");
    let Published::Version {
        index, artifacts, ..
    } = &published
    else {
        unreachable!()
    };
    let second = timber_fakes::FakeStore::named("second");
    let mut seams = world.fakes.seams();
    seams.store = Box::new(second.clone());
    let before = world.fakes.store.calls().len();
    let verified = verify(&seams, &world.history(), &ask("0.2.0")).unwrap();
    assert_eq!(&verified.index, index);
    let asked: Vec<serde_json::Value> = world.fakes.store.calls()[before..]
        .iter()
        .filter(|c| c.op == timber_fakes::StoreOp::ClaimsOf)
        .map(|c| c.given["digest"].clone())
        .collect();
    for artifact in artifacts {
        assert!(
            asked.contains(&serde_json::json!(artifact.digest)),
            "{} was not read in first",
            artifact.digest
        );
    }
    assert!(
        second.calls().is_empty(),
        "second was asked: {:?}",
        second.calls()
    );
}

#[test]
fn a_version_with_no_record_reads_the_bound_store_as_before() {
    let (world, published) = published();
    let Published::Version { index, .. } = &published else {
        unreachable!()
    };
    let mut seams = world.fakes.seams();
    seams.drive_store = Box::new(timber_fakes::FakeDriveStore::new());
    let before = world.fakes.store.calls().len();
    let verified = verify(&seams, &world.history(), &ask("0.2.0")).unwrap();
    assert_eq!(&verified.index, index);
    assert_eq!(
        world::resolved_since(&world.fakes.store, before),
        vec!["lib:lib-v0.2.0".to_string()]
    );
}

// Requirement: An older policy is read without the keys that timber does
// not know

/// A version whose own revision's policy holds a key that timber does not
/// know is verified under a clean head, and the answer names the key.
#[test]
fn unknown_key_version_is_verified_under_a_clean_head_and_named() {
    let (world, _) = published();
    let clean = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(clean.unknown_keys, []);
    let json = serde_json::to_value(&clean).unwrap();
    assert_eq!(json.get("unknown_keys"), None, "{json}");

    let keys = world::misspelled(&world.fakes.policy, &world.head);
    world.next("fix: the key");
    let older = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(older.unknown_keys, keys);
    assert_eq!(older.claims, clean.claims);
    let json = serde_json::to_value(&older).unwrap();
    assert_eq!(json["unknown_keys"][0]["key"], "aprovers", "{json}");
}

/// A head whose policy holds such a key makes the verify unreadable,
/// whatever the version's own revision holds.
#[test]
fn unknown_key_version_at_a_head_with_one_is_unreadable() {
    let (world, _) = published();
    let head = world.next("feat: lib grows more");
    world::misspelled(&world.fakes.policy, &head);
    match verified(&world, &ask("0.2.0")) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.said.is_some_and(|s| s.contains("aprovers")))
        }
        other => panic!("the verify answered {other:?}"),
    }
}

/// `0.2.0`'s judging revision holds such a key: acceptance is read there
/// without it, and the answer names it.
#[test]
fn unknown_key_at_the_judging_revision_is_named_by_verify() {
    let (world, _) = published();
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &world.head, &world.start);
    let keys = world::misspelled(&world.fakes.policy, &world.start);
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(verified.policy_at, world.start);
    assert_eq!(verified.unknown_keys, keys);
    assert!(provenances(&verified).iter().all(|told| told.counts));
}

/// The revision that a move names holds such a key: the signers' entries
/// are read there without it, and the answer names it.
#[test]
fn unknown_key_at_a_moves_revision_is_named_by_verify() {
    let (world, published, claims) = unmoved();
    let at = world.next("chore: a key");
    world
        .fakes
        .policy
        .signers_at(&at, &[publisher("beta's key")]);
    let keys = world::misspelled(&world.fakes.policy, &at);
    moved(&world, ("beta", HOST), &published, (&at, &claims), 1);
    publisher_dropped(&world);
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(verified.unknown_keys, keys);
    assert!(provenances(&verified).iter().all(|told| told.counts));
}

/// One version's claims are told each by its own signature: its provenances
/// and the verdicts of `test` that they carry count.
#[test]
fn claim_form_verifies_a_versions_provenances_and_what_they_carry() {
    let (world, _) = published();
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    for told in &verified.claims {
        let tested = told.check == Some(Check::new("test"));
        if tested || told.kind == Some(ClaimKind::Provenance) {
            assert!(told.counts, "{told:?}");
        }
    }
    assert!(!provenances(&verified).is_empty());
    assert!(!carried(&verified).is_empty());
}

// Requirement: A named result is carried as its signer wrote it

#[test]
fn a_version_made_from_a_named_result_meets_its_acceptance() {
    let world = World::new();
    let outputs = ["lib-pack", "lib-docs"];
    let lines = world.results_in(&world.fakes.store, &outputs);
    world.names(&lines);
    let Required::Acceptance { mut claims } = acceptance() else {
        unreachable!("acceptance's policy")
    };
    let checks = ["lib-pack:make", "lib-docs:make"];
    let signer = named(LANDING, &[ClaimKind::Verdict], &checks);
    let of = claims.pop().expect("the verdict required");
    claims.extend(checks.map(|check| RequiredClaim {
        check: Some(Check::new(check)),
        signers: vec![signer.clone()],
        ..of.clone()
    }));
    let acceptance = Required::Acceptance { claims };
    world.fakes.policy.require(Audience::Acceptance, acceptance);
    world.publish_one(&world.ask_for("lib")).unwrap();

    // The landing says nothing of results any more, and they are gone.
    let landing = &world.fakes.landing;
    landing.results(&world.head, timber_seams::LandedResults::Before);
    for line in &lines {
        let name = timber_seams::result_name(&line.digest);
        world.fakes.store.forget(&name);
    }
    let (asked, since) = (landing.calls().len(), world.fakes.store.calls().len());
    let verified = verified(&world, &ask("0.2.0")).unwrap();

    let told = carried(&verified);
    let of: Vec<_> = told.iter().map(|t| t.check.clone().unwrap()).collect();
    assert_eq!(of, checks.map(Check::new));
    for told in told {
        assert!(told.counts, "{told:?}");
        assert_eq!(told.made_by, Some(SignerId::new(LANDING)));
    }
    let asked = landing.calls().split_off(asked);
    assert!(
        asked.iter().all(|call| call.op == LandingOp::Landed),
        "{asked:?}"
    );
    let resolved = world::resolved_since(&world.fakes.store, since);
    assert!(
        !resolved.iter().any(|name| name.starts_with("cache/")),
        "{resolved:?}"
    );
}

// Requirement: verify is asked of a claim of timber's or of a merge queue's
// result

/// Each envelope that `calls` ask verify of, with what it was told as, once
/// each.
fn told_as(calls: &[timber_fakes::Call<SignerOp>]) -> BTreeSet<(Digest, SignedAs)> {
    calls
        .iter()
        .filter(|call| call.op == SignerOp::Verify)
        .map(|call| {
            let envelope: Envelope = call.given["attestation"].as_str().unwrap().parse().unwrap();
            let told: SignedAs = serde_json::from_value(call.given["signed_as"].clone()).unwrap();
            (envelope.digest(), told)
        })
        .collect()
}

#[test]
fn told_as_a_claim_the_provenance_and_as_a_result_what_it_carries() {
    let (world, _) = published();
    let before = world.fakes.signer.calls().len();
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let expected: BTreeSet<(Digest, SignedAs)> = verified
        .claims
        .iter()
        .map(|told| {
            let signed_as = match told.carried_in {
                Some(_) => SignedAs::Result,
                None => SignedAs::Claim,
            };
            (told.envelope.clone(), signed_as)
        })
        .collect();
    assert!(!carried(&verified).is_empty());
    assert!(!provenances(&verified).is_empty());
    assert_eq!(told_as(&world.fakes.signer.calls()[before..]), expected);
}

#[test]
fn told_as_a_result_what_the_landing_answers() {
    let world = World::new();
    let envelope = world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
    let required = [RequiredClaim {
        kind: ClaimKind::Check,
        check: Some(Check::new(TOOLS)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named(FORGE, &[ClaimKind::Verdict], &[TOOLS])],
        asked_of: AskedOf::Version,
    }];
    let seams = world.fakes.seams();
    let requiring = Requiring {
        signers: &seams.signers,
        entries: &SignerEntries::at_head(seams.policy.as_ref(), &world.head, &world.head).unwrap(),
        policy: seams.policy.as_ref(),
        repository: &timber_core::names::own(&seams),
        required: &required,
        read_at: &world.head,
        revision: &world.head,
        counted: &[],
    };
    let judged = checks::judged(&requiring, |_| seams.landing.checks_at(&world.head));
    let standing = judged.unwrap().unwrap().standings.remove(0).standing;
    assert!(matches!(standing, Standing::Passed { .. }), "{standing:?}");
    assert_eq!(
        told_as(&world.fakes.signer.calls()),
        BTreeSet::from([(envelope, SignedAs::Result)])
    );
}

/// A move that a key listed for a verdict of `test` signed for timber, put
/// in a provenance as a verdict of `test`, is asked as a result and counts
/// for nothing, where the same key's real result counts.
#[test]
fn told_as_a_result_a_move_carried_as_a_verdict_does_not_count() {
    let studio = Computer::new();
    let mut results = Vec::new();
    let (world, _) = published_after(&world::store().profile, |world| {
        let build = build_of("lib-pack", &world.head);
        let pass = studio.pass(RESULT_NAMESPACE, &world.head, "test", build.as_str());
        let promotion = Claim {
            subject: Digest::of(b"an index"),
            kind: ClaimKind::Promotion,
            revision: world.head.clone(),
            build: None,
            body: json!({}),
        };
        let moved = Verdict {
            envelope: studio.signed(NAMESPACE, &promotion),
            ..pass.clone()
        };
        results = vec![pass.envelope.digest(), moved.envelope.digest()];
        for result in [pass, moved] {
            world.fakes.landing.verdict(&world.head, result);
        }
    });
    let mut required = acceptance();
    let Required::Acceptance { claims } = &mut required else {
        unreachable!()
    };
    claims[1].signers = vec![studio.listed(&[ClaimKind::Verdict], &["test"])];
    world.fakes.policy.require(Audience::Acceptance, required);
    let verified = verify(
        &computer::seams(&world.fakes),
        &world.history(),
        &ask("0.2.0"),
    )
    .unwrap();
    let told = |envelope: &Digest| {
        let mut of_it = verified.claims.iter().filter(|t| t.envelope == *envelope);
        let told = of_it.next().expect("the result is carried");
        (told.made_by.clone(), told.counts)
    };
    assert_eq!(told(&results[0]), (Some(SignerId::new(STUDIO)), true));
    assert_eq!(told(&results[1]), (None, false));
}

// Requirement: Verify counts a result as a new move would

/// The landing of `0.2.0` lists another key for the landing's signer, whose
/// results on it are by that key: none counts, where the judging revision
/// lists the older one, and each does where it lists the same.
#[test]
fn own_key_is_not_counted_by_verify() {
    let landing = |key: &str| NamedSigner {
        verified_by: key.into(),
        ..named(LANDING, &[ClaimKind::Verdict], &["test"])
    };
    for (judged_by, counts) in [("k1", false), ("k2", true)] {
        let (world, _) = published();
        let fakes = &world.fakes;
        fakes
            .landing
            .land_judged(&world.main, &world.head, &world.start);
        for (at, key) in [(&world.start, judged_by), (&world.head, "k2")] {
            let mut required = acceptance();
            let Required::Acceptance { claims } = &mut required else {
                unreachable!()
            };
            claims[1].signers = vec![landing(key)];
            fakes.policy.require_at(at, Audience::Acceptance, required);
            let signers = [publisher("host's key"), landing(key)];
            fakes.policy.signers_at(at, &signers);
        }
        let results: Vec<Digest> = carried(&verified(&world, &ask("0.2.0")).unwrap())
            .into_iter()
            .map(|told| told.envelope.clone())
            .collect();
        let under: Vec<(Digest, &str)> = results.into_iter().map(|e| (e, "k2")).collect();
        let seams = world::seams_keyed(&world, &under);
        let verified = verify(&seams, &world.history(), &ask("0.2.0")).unwrap();
        assert_eq!(verified.policy_at, world.start);
        let tests: Vec<&Told> = carried(&verified)
            .into_iter()
            .filter(|told| told.check == Some(Check::new("test")))
            .collect();
        assert!(!tests.is_empty());
        for told in tests {
            assert_eq!(told.counts, counts, "{judged_by}: {told:?}");
        }
    }
}

// Requirement: Verify says why a claim's names count for nothing

/// The provenances of a version that was built for another project: none
/// counts, and the answer says which repository each names and which it was
/// read for. One that counts says nothing of its names.
#[test]
fn names_of_another_repository_are_told_with_both_in_the_answer() {
    let (world, _) = published_after(&world::store().profile, |world| {
        world.is_at(Some(world::SITE));
    });
    let misnamed = || {
        let verified = verified(&world, &ask("0.2.0")).unwrap();
        let provenances = provenances(&verified);
        assert!(!provenances.is_empty());
        for told in &provenances {
            assert_eq!(told.counts, told.misnamed.is_none(), "{told:?}");
        }
        let json = serde_json::to_value(provenances).unwrap();
        let claims = json.as_array().unwrap().clone();
        claims
            .into_iter()
            .map(|claim| claim.get("misnamed").cloned())
            .collect::<Vec<_>>()
    };
    assert!(misnamed().iter().all(Option::is_none));

    world.is_at(Some(world::APP));
    let both = json!({
        "repository": { "named": world::SITE, "read_for": world::APP }
    });
    for why in misnamed() {
        assert_eq!(why, Some(both.clone()));
    }
}
