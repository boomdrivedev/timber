//! The policy's move's group: `timber follow`, which a host that signs as
//! one of a channel's promoters runs after a publish, over the fakes
//! (a-channel-move-is-signed-by-whoever-makes-it): each auto channel of
//! the version's component moved by the host's signer as one of its
//! promoters, one bound to another after it and only to what it held, a
//! prerelease moving only those that take one, and nothing moved by a
//! publish alone.

use timber_core::{follow_publish, After, FollowPublish, Promoted, PublishFollowed, Published};
use timber_fakes::DriveStoreOp;
use timber_seams::{
    channel_name, Act, Approvers, AskedOf, Asker, Audience, Cause, ChannelId, ChannelName, Claim,
    ClaimKind, ComponentName, Digest, DriveStore, Envelope, NamedSigner, Outcome, Promotion,
    Required, RequiredClaim, Revision, SeamError, SeamResult, SignerId, Store, Why,
};

use crate::core::check::{
    artifacts, beta, each_version, named, offered_by, offered_under, provenance_from, revision_of,
    test_from_the_landing,
};
use crate::core::publish::version_of;
use crate::world::{build_of, FakeWorld, Write, HOST};
use crate::{ok, Scenario};

/// The key that stands for main's CI job, `beta`'s one promoter.
const CI: &str = "ci";

/// A build host's key, which the policy lets claim provenance alone.
const BOX: &str = "box";

pub const GROUP: &str = "follow";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "a channel waits on its checks, then moves by itself",
            plays: None,
            cites: &[33, 37, 39, 43],
            run: a_channel_waits_on_its_checks,
        },
        Scenario {
            name: "beta of one component",
            plays: None,
            cites: &[125, 131],
            run: beta_of_one_component,
        },
        Scenario {
            name: "a prerelease and the channels that follow",
            plays: None,
            cites: &[131],
            run: a_prerelease_and_the_channels_that_follow,
        },
        Scenario {
            name: "nothing moves before the policy's move",
            plays: None,
            cites: &[20],
            run: nothing_moves_before_the_policys_move,
        },
        Scenario {
            name: "a version a publish offered moves beta",
            plays: Some("S3"),
            cites: &[32, 33, 39, 125, 131],
            run: a_version_a_publish_offered_moves_beta,
        },
        Scenario {
            name: "a version wanting a claim each version requires",
            plays: Some("S5"),
            cites: &[9, 28],
            run: a_version_wanting_a_claim_each_version_requires,
        },
        Scenario {
            name: "a publish alone",
            plays: Some("S9"),
            cites: &[9, 20],
            run: a_publish_alone,
        },
        Scenario {
            name: "a build host's key runs the policy's move",
            plays: Some("S9"),
            cites: &[9, 32],
            run: a_build_hosts_key_runs_the_policys_move,
        },
        Scenario {
            name: "a build host's key asks a person's move",
            plays: Some("S9"),
            cites: &[9, 32],
            run: a_build_hosts_key_asks_a_persons_move,
        },
        Scenario {
            name: "an auto channel bound to another",
            plays: None,
            cites: &[37, 131],
            run: an_auto_channel_bound_to_another,
        },
        Scenario {
            name: "stable one soak behind beta",
            plays: None,
            cites: &[32, 33, 37, 39],
            run: stable_one_soak_behind_beta,
        },
        Scenario {
            name: "stable waits",
            plays: None,
            cites: &[32, 33, 37, 39],
            run: stable_waits,
        },
        Scenario {
            name: "eu after us's soak",
            plays: None,
            cites: &[32, 33, 37, 39],
            run: eu_after_uss_soak,
        },
        Scenario {
            name: "a version older than stable's head",
            plays: None,
            cites: &[32, 33, 37, 39],
            run: a_version_older_than_stables_head,
        },
    ]
}

/// The channel that follows each publish.
const BETA: &str = "beta";

/// The claims each version requires where `ci` publishes: its provenance
/// and the landing's verdict of `test`.
fn ci_each_version() -> Vec<RequiredClaim> {
    vec![
        provenance_from(named(CI, &[ClaimKind::Provenance], &[])),
        test_from_the_landing(),
    ]
}

/// The version `ci` published in a run on `main`, the landing's verdicts
/// of each output's build given by `signer`.
fn offered_by_ci(world: &FakeWorld, signer: &'static str) -> Published {
    offered_by(world, CI, ci_each_version(), |revision| {
        ["site", "server"]
            .iter()
            .map(|o| {
                world.verdict(
                    revision,
                    "test",
                    &build_of(o, revision),
                    Outcome::Pass,
                    signer,
                )
            })
            .collect()
    })
}

/// The host, whose key stands for main's CI job, as a promoter.
pub(crate) fn host() -> NamedSigner {
    named(HOST, &[ClaimKind::Provenance, ClaimKind::Promotion], &[])
}

/// `channel` follows each publish, taking prereleases where
/// `prereleases`, requires `claims` and is promoted by the host.
pub(crate) fn follows(
    world: &FakeWorld,
    channel: &ChannelId,
    prereleases: bool,
    claims: Vec<RequiredClaim>,
) {
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims,
            bound_to: None,
            promoted_by: vec![host()],
            approvers: Approvers::NoneNamed(vec![host()]),
        },
    );
    world.fakes.policy.auto(channel, prereleases);
}

/// The claims each version requires: the host's provenance of every
/// artifact.
fn provenance_alone(world: &FakeWorld) {
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![RequiredClaim {
                asked_of: AskedOf::Every,
                ..provenance_from(named(HOST, &[ClaimKind::Provenance], &[]))
            }],
        },
    );
}

fn beta_of_one_component(_: &FakeWorld) {
    let world = FakeWorld::two_components();
    let head = world.head.clone();
    world.land(&head, &[]);
    world.outputs(
        &head,
        &[("library", Outcome::Pass), ("server", Outcome::Pass)],
    );
    provenance_alone(&world);
    let beta = |component: &str| {
        ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(BETA))
    };
    for channel in [beta("lib"), beta("app")] {
        follows(&world, &channel, false, vec![]);
    }
    let publish = ok(world.publish(&world.ask(&head)), "the publish");
    let (_, published) = publish
        .components
        .iter()
        .find(|(c, _)| c.as_str() == "lib")
        .expect("the publish answered lib");
    let published = ok(published.clone(), "lib's publish");
    let (version, index) = version_of(&published);

    let followed = ok(
        world.follow(&world.follow_ask(version.as_str(), Some("lib"))),
        "the policy's move",
    );
    let [(channel, Ok(After::Promoted(Promoted::Moved { to, .. })))] = followed.channels.as_slice()
    else {
        panic!("lib's beta alone was not moved: {:?}", followed.channels)
    };
    assert_eq!(
        channel,
        &beta("lib"),
        "another channel than lib's beta moved"
    );
    assert_eq!(&to.index, index);
    assert_eq!(
        world
            .fakes
            .store
            .resolve(&channel_name(&beta("lib")))
            .as_ref(),
        Ok(index),
        "lib's beta does not name the version"
    );
    assert!(
        world
            .fakes
            .store
            .resolve(&channel_name(&beta("app")))
            .is_err(),
        "app's beta names a version"
    );
    assert_eq!(
        ok(
            world.fakes.drive_store.chain(&beta("lib")),
            "lib's beta's chain"
        )
        .claims
        .len(),
        1
    );
    assert!(
        matches!(
            world.fakes.drive_store.chain(&beta("app")),
            Err(SeamError::Absent(_))
        ),
        "app's beta has a chain"
    );
}

/// `alpha`, which takes prereleases, and `beta`, which takes releases
/// alone, follow each publish of the world's one component; then
/// `revision` landed, built, published and followed: each channel moved,
/// by name (a-channel-is-its-component-and-its-name).
fn followed_on_publish(world: &FakeWorld, revision: &Revision) -> Vec<(String, bool)> {
    world.land(revision, &[]);
    world.outputs(
        revision,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    provenance_alone(world);
    for (name, prereleases) in [("alpha", true), (BETA, false)] {
        follows(
            world,
            &ChannelId::new(None, ChannelName::new(name)),
            prereleases,
            vec![],
        );
    }
    let publish = ok(world.publish(&world.ask(revision)), "the publish");
    let published = ok(publish.components[0].1.clone(), "the publish's version");
    let (version, _) = version_of(&published);
    let followed = ok(
        world.follow(&world.follow_ask(version.as_str(), None)),
        "the policy's move",
    );
    followed
        .channels
        .into_iter()
        .map(|(c, moved)| {
            (
                c.name.to_string(),
                matches!(moved, Ok(After::Promoted(Promoted::Moved { .. }))),
            )
        })
        .collect()
}

/// `beta` auto, `next` auto and bound to `beta`, and `stable` manual and
/// bound to `beta`: `timber follow` moves `beta`, then `next` to the same
/// index, and leaves `stable`, which a person's move alone moves,
/// unmoved and unanswered
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
/// a-channel-is-its-component-and-its-name).
fn an_auto_channel_bound_to_another(world: &FakeWorld) {
    let revision = world.head.clone();
    world.land(&revision, &[]);
    world.outputs(
        &revision,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    provenance_alone(world);
    let channel = |name: &str| ChannelId::new(None, ChannelName::new(name));
    follows(world, &channel(BETA), false, vec![]);
    for (name, auto) in [("next", true), ("stable", false)] {
        world.fakes.policy.require(
            Audience::Channel(channel(name)),
            Required::Channel {
                claims: vec![],
                bound_to: Some(ChannelName::new(BETA)),
                promoted_by: vec![host()],
                approvers: Approvers::NoneNamed(vec![host()]),
            },
        );
        if auto {
            world.fakes.policy.auto(&channel(name), false);
        }
    }
    let publish = ok(world.publish(&world.ask(&revision)), "the publish");
    let published = ok(publish.components[0].1.clone(), "the publish's version");
    let (version, index) = version_of(&published);
    let followed = ok(
        world.follow(&world.follow_ask(version.as_str(), None)),
        "the policy's move",
    );
    let moved: Vec<(String, Option<Digest>)> = followed
        .channels
        .iter()
        .map(|(c, answer)| {
            let to = match answer {
                Ok(After::Promoted(Promoted::Moved { to, .. })) => Some(to.index.clone()),
                _ => None,
            };
            (c.name.to_string(), to)
        })
        .collect();
    assert_eq!(
        moved,
        [
            (BETA.to_string(), Some(index.clone())),
            ("next".to_string(), Some(index.clone()))
        ],
        "the policy's move did not move beta and then next to the same index alone"
    );
    assert!(
        matches!(
            world.fakes.drive_store.chain(&channel("stable")),
            Err(SeamError::Absent(_))
        ),
        "the manual stable's chain was appended to"
    );
}

fn a_prerelease_and_the_channels_that_follow(world: &FakeWorld) {
    assert_eq!(
        followed_on_publish(world, &world.head),
        [("alpha".to_string(), true), (BETA.to_string(), true)],
        "a release did not move both following channels"
    );

    let other = FakeWorld::new();
    let repo = other.repo();
    repo.tag("v0.2.0", &other.head);
    let tidied = repo.commit(
        &[("server/main.txt", "the server tidied")],
        "chore: the server tidied",
    );
    repo.push();
    assert_eq!(
        followed_on_publish(&other, &tidied),
        [("alpha".to_string(), true)],
        "a prerelease moved another channel than the one that takes prereleases"
    );
    assert!(
        matches!(
            other
                .fakes
                .drive_store
                .chain(&ChannelId::new(None, ChannelName::new(BETA))),
            Err(SeamError::Absent(_))
        ),
        "beta's chain was appended to by a prerelease"
    );
}

/// `beta` follows each publish, requiring nothing of its own, `ci` its
/// one promoter and `desk` its one approver.
fn beta_promoted_by_ci(world: &FakeWorld) {
    world.fakes.policy.require(
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![named(CI, &[ClaimKind::Promotion], &[])],
            approvers: Approvers::NoneNamed(vec![named("desk", &[ClaimKind::Promotion], &[])]),
        },
    );
    world.fakes.policy.auto(&beta(), false);
}

/// The policy's move on `published`'s version, signed as `id`.
fn followed_as(world: &FakeWorld, id: &str, published: &Published) -> SeamResult<PublishFollowed> {
    let (version, _) = version_of(published);
    follow_publish(
        &world.seams_signing_as(id),
        &world.history(),
        &FollowPublish {
            signer: SignerId::new(id),
            ..world.follow_ask(version.as_str(), None)
        },
    )
}

/// The claims each digest of `published` holds, the index first.
fn held(world: &FakeWorld, published: &Published) -> Vec<Vec<Envelope>> {
    let (_, index) = version_of(published);
    std::iter::once(index.clone())
        .chain(artifacts(published).into_iter().map(|(d, _)| d))
        .map(|d| ok(world.fakes.store.claims_of(&d), "claims-of"))
        .collect()
}

/// Whether any claim of `published`'s digests is an acceptance.
fn holds_an_acceptance(world: &FakeWorld, published: &Published) -> bool {
    held(world, published)
        .iter()
        .flatten()
        .filter_map(Claim::from_envelope)
        .any(|c| c.kind == ClaimKind::Acceptance)
}

fn beta_unmoved(world: &FakeWorld) {
    assert!(
        world.fakes.store.resolve(&channel_name(&beta())).is_err(),
        "beta names a version"
    );
    assert!(
        !world.drive_store_calls().contains(&DriveStoreOp::Append),
        "a chain was appended to"
    );
}

fn nothing_moves_before_the_policys_move(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    beta_unmoved(world);
    assert!(
        !holds_an_acceptance(world, &published),
        "the publish attached an acceptance"
    );
    let promotions = world
        .writes()
        .into_iter()
        .filter_map(|w| match w {
            Write::Attach { envelope, .. } => Claim::from_envelope(&envelope),
            _ => None,
        })
        .filter(|c| c.kind == ClaimKind::Promotion)
        .count();
    assert_eq!(promotions, 0, "the publish attached a promotion");
}

fn a_version_a_publish_offered_moves_beta(world: &FakeWorld) {
    let published = offered_by_ci(world, crate::world::LANDING);
    beta_promoted_by_ci(world);
    let (_, index) = version_of(&published);
    let revision = revision_of(&published);
    let before = held(world, &published);
    let signs = world.signs();
    let followed = ok(followed_as(world, CI, &published), "the policy's move");
    assert_eq!(&followed.index, index, "the move names another index");
    assert_eq!(
        world.signs(),
        signs + 1,
        "the move was signed other than once"
    );
    let [(channel, Ok(After::Promoted(Promoted::Moved { claim, .. })))] =
        followed.channels.as_slice()
    else {
        panic!("beta was not moved: {:?}", followed.channels)
    };
    assert_eq!(channel, &beta());
    let chain = ok(world.fakes.drive_store.chain(&beta()), "beta's chain").claims;
    assert_eq!(chain.len(), 1, "beta's chain holds other than one move");
    assert_eq!(&chain[0].digest(), claim);
    assert_eq!(
        chain[0].sole().map(|s| s.signer.clone()),
        Some(SignerId::new(CI)),
        "beta's move is signed by another than ci"
    );
    let promotion =
        Promotion::of(&Claim::from_envelope(&chain[0]).expect("a claim")).expect("a promotion");
    assert_eq!(promotion.asker, Some(Asker::Ci));
    assert_eq!(
        promotion.cause,
        Some(Cause::Publish {
            revision,
            index: index.clone(),
        })
    );
    assert_eq!(
        world.fakes.store.resolve(&channel_name(&beta())).as_ref(),
        Ok(index),
        "beta does not name the version"
    );
    let now = held(world, &published);
    assert!(
        now[0].contains(&chain[0]),
        "the promotion is not attached to the index"
    );
    assert_eq!(now[1..], before[1..], "an artifact's claims changed");
    assert!(
        !holds_an_acceptance(world, &published),
        "an acceptance was attached"
    );
    let appended = world
        .drive_store_calls()
        .iter()
        .filter(|op| **op == DriveStoreOp::Append)
        .count();
    assert_eq!(
        appended, 1,
        "the drive store was asked other than one append"
    );
}

fn a_version_wanting_a_claim_each_version_requires(world: &FakeWorld) {
    let published = offered_by_ci(world, "stranger");
    beta_promoted_by_ci(world);
    let before = held(world, &published);
    let (writes, signs) = (world.writes().len(), world.signs());
    let followed = ok(followed_as(world, CI, &published), "the policy's move");
    let [(_, Err(SeamError::Refused(r)))] = followed.channels.as_slice() else {
        panic!("beta was not refused: {:?}", followed.channels)
    };
    assert!(
        matches!(&r.why, Why::Wanting { kind: ClaimKind::Verdict, check: Some(c), .. } if c.as_str() == "test"),
        "the refusal names another claim: {r:?}"
    );
    let first = &artifacts(&published)[0].0;
    assert!(
        r.said
            .as_deref()
            .is_some_and(|s| s.contains(first.as_str())),
        "the refusal does not name the first artifact: {r:?}"
    );
    assert_eq!(world.writes().len(), writes, "a refusal wrote to the store");
    assert_eq!(world.signs(), signs, "a refusal signed");
    beta_unmoved(world);
    assert_eq!(
        held(world, &published),
        before,
        "the version's claims changed"
    );
    let refusals = ok(world.fakes.drive_store.refusals(), "the refusals");
    assert!(
        refusals.iter().any(
            |r| r.act == Act::Promote && r.channel.as_ref().is_some_and(|c| c.as_str() == BETA)
        ),
        "the drive store recorded no refusal of beta's move: {refusals:?}"
    );
}

fn a_publish_alone(world: &FakeWorld) {
    let revision = world.land_policy(crate::world::POLICY);
    world.land(&revision, &[]);
    world.outputs(
        &revision,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    provenance_alone(world);
    beta_promoted_by_ci(world);
    let publish = ok(world.publish(&world.ask(&revision)), "the publish");
    let value = serde_json::to_value(&publish).expect("the answer reads as JSON");
    assert!(
        value["components"][0].get("gate").is_none(),
        "the publish names a gate: {value}"
    );
    ok(publish.components[0].1.clone(), "the version offered");
    beta_unmoved(world);
}

fn a_build_hosts_key_runs_the_policys_move(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    beta_promoted_by_ci(world);
    let before = held(world, &published);
    let (writes, signs) = (world.writes().len(), world.signs());
    let followed = ok(followed_as(world, BOX, &published), "the policy's move");
    let [(_, Err(SeamError::Refused(r)))] = followed.channels.as_slice() else {
        panic!("beta was not refused: {:?}", followed.channels)
    };
    assert_eq!(
        r.why,
        Why::NotPromoter {
            channel: beta(),
            signer: SignerId::new(BOX),
            promoters: vec![SignerId::new(CI)],
        }
    );
    assert_eq!(world.writes().len(), writes, "a refusal wrote to the store");
    assert_eq!(world.signs(), signs, "a refusal signed");
    beta_unmoved(world);
    assert_eq!(
        held(world, &published),
        before,
        "the version's claims changed"
    );
    let refusals = ok(world.fakes.drive_store.refusals(), "the refusals");
    assert!(
        refusals.iter().any(
            |r| r.act == Act::Promote && r.channel.as_ref().is_some_and(|c| c.as_str() == BETA)
        ),
        "the drive store recorded no refusal of beta's move: {refusals:?}"
    );
}

fn a_build_hosts_key_asks_a_persons_move(world: &FakeWorld) {
    let published = offered_under(world, each_version());
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    world.fakes.policy.require(
        Audience::Channel(stable),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![
                named(CI, &[ClaimKind::Promotion], &[]),
                crate::world::builder(),
            ],
            approvers: Approvers::NoneNamed(vec![crate::world::chuck()]),
        },
    );
    let (version, _) = version_of(&published);
    let before = held(world, &published);
    let signs = world.signs();
    let answer = world.moved_by(
        &world.promote_ask("stable", timber_core::To::Version(version.clone())),
        BOX,
    );
    let Err(SeamError::Refused(r)) = &answer else {
        panic!("a build host's person's move answered {answer:?}")
    };
    assert_eq!(
        r.why,
        Why::NotApprover {
            channel: ChannelId::new(None, ChannelName::new("stable")),
            asker: SignerId::new(BOX),
            approvers: vec![SignerId::new(crate::world::CHUCK)],
            waits: None,
        }
    );
    assert_eq!(world.signs(), signs, "a refusal signed");
    assert!(
        !world.drive_store_calls().contains(&DriveStoreOp::Append),
        "a chain was appended to"
    );
    assert_eq!(
        held(world, &published),
        before,
        "the version's claims changed"
    );
}

const HOUR: u64 = 3_600;
const DAY: u64 = 24 * HOUR;

/// The policy's move on reports and requirements, `timber follow` with no
/// version, the host asking at `at`.
fn followed_at(world: &FakeWorld, at: u64) -> timber_core::Follows {
    ok(
        timber_core::after::follow(
            &world.seams(),
            &world.history(),
            &timber_core::FollowAsk {
                branch: world.main.clone(),
                component: None,
                signer: SignerId::new(HOST),
                at,
            },
        ),
        "the policy's move on requirements",
    )
}

/// The answer `follows` gives `channel`.
fn answer_of(follows: &timber_core::Follows, channel: &ChannelId) -> SeamResult<After> {
    follows
        .channels
        .iter()
        .find(|(c, _)| c == channel)
        .unwrap_or_else(|| panic!("{channel} is not answered: {:?}", follows.channels))
        .1
        .clone()
}

/// The digest of the promotion of `channel`'s chain that moved it to
/// `index`.
fn promotion_to(world: &FakeWorld, channel: &ChannelId, index: &Digest) -> Digest {
    let chain = ok(world.fakes.drive_store.chain(channel), "the chain");
    chain
        .claims
        .iter()
        .find(|e| {
            Claim::from_envelope(e)
                .and_then(|c| Promotion::of(&c))
                .is_some_and(|p| p.to.index == *index)
        })
        .map(Envelope::digest)
        .unwrap_or_else(|| panic!("{channel} never moved to {index}"))
}

/// The world's version published at `start`, at `head` and at one more
/// feature, each landed first, and each followed by `beta`, which the host
/// promotes: each version and its index, oldest first.
fn three_on_beta(world: &FakeWorld) -> Vec<(String, Digest)> {
    follows(world, &beta(), false, vec![]);
    let grown = world.grow();
    let revisions = [world.start.clone(), world.head.clone(), grown];
    // Each landed first, main's head among them, which every move reads
    // the policy at.
    for revision in &revisions {
        crate::core::publish::passing(world, revision);
    }
    let mut held = Vec::new();
    for revision in revisions {
        let published = ok(
            crate::core::publish::one(world.publish(&world.ask(&revision))),
            "the publish",
        );
        let (version, index) = version_of(&published);
        let followed = ok(
            world.follow(&world.follow_ask(version.as_str(), None)),
            "beta's move",
        );
        assert!(
            matches!(
                followed.channels.as_slice(),
                [(_, Ok(After::Promoted(Promoted::Moved { .. })))]
            ),
            "beta did not follow {version}: {:?}",
            followed.channels
        );
        held.push((version.to_string(), index.clone()));
    }
    held
}

/// `stable`, auto, bound to `beta`, requiring a soak of `staging` for
/// 48h and promoted by the host; `staging` declared on `beta`, reporting
/// each of `held` a day apart from [`crate::world::WHEN`]: the reports.
fn stable_soaking(world: &FakeWorld, held: &[(String, Digest)]) -> Vec<Envelope> {
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    world.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: vec![crate::core::check::soak_of_staging("48h")],
            bound_to: Some(ChannelName::new(BETA)),
            promoted_by: vec![host()],
            approvers: Approvers::NoneNamed(vec![host()]),
        },
    );
    world.fakes.policy.auto(&stable, false);
    crate::core::check::staging_on_beta(world);
    held.iter()
        .enumerate()
        .map(|(day, (version, index))| {
            crate::core::check::staging_reported(
                world,
                version,
                index,
                crate::world::WHEN + day as u64 * DAY,
            )
        })
        .collect()
}

/// `beta` held three versions a day apart, each reported by `staging`:
/// `stable`, requiring a soak of `staging` for 48h, moves to the oldest
/// on the third day, its promotion naming `ci` and as its cause `beta`'s
/// promotion and the report that started the soak
/// (stable-moves-once-every-requirement-of-its-policy-holds).
fn stable_one_soak_behind_beta(world: &FakeWorld) {
    let held = three_on_beta(world);
    let reports = stable_soaking(world, &held);
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let follows = followed_at(world, crate::world::WHEN + 2 * DAY);
    let Ok(After::Promoted(Promoted::Moved { to, claim, .. })) = answer_of(&follows, &stable)
    else {
        panic!("stable did not move: {follows:?}")
    };
    assert_eq!(
        (to.version.as_str(), &to.index),
        (held[0].0.as_str(), &held[0].1),
        "stable moved to another version than the oldest, whose soak holds"
    );
    let chain = ok(world.fakes.drive_store.chain(&stable), "stable's chain");
    let made = chain
        .claims
        .iter()
        .find(|e| e.digest() == claim)
        .and_then(Claim::from_envelope)
        .and_then(|c| Promotion::of(&c))
        .expect("stable's move is its chain's");
    assert_eq!(
        made.asker,
        Some(Asker::Ci),
        "stable's move names another kind"
    );
    assert_eq!(
        made.cause,
        Some(Cause::Requirements(vec![
            promotion_to(world, &beta(), &held[0].1),
            reports[0].digest()
        ])),
        "stable's move names another cause than beta's promotion and the report"
    );
}

/// The same `stable`, asked again before any soak of a newer version
/// holds, waits naming the newest version and the soak, nothing is
/// signed, and the drive store records no refusal and appends nothing.
fn stable_waits(world: &FakeWorld) {
    let held = three_on_beta(world);
    stable_soaking(world, &held);
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let moment = crate::world::WHEN + 2 * DAY;
    followed_at(world, moment);
    let before = world.fakes.drive_store.calls().len();
    let signed = world.signs();
    let follows = followed_at(world, moment + HOUR);
    assert_eq!(
        answer_of(&follows, &stable),
        Ok(After::Waits {
            waits: timber_seams::Waits {
                version: timber_seams::Version::new(&held[2].0),
                index: held[2].1.clone(),
                wanting: crate::core::check::soak_of_staging("48h"),
                ran: Some(HOUR),
                checks: vec![],
            },
            unknown_keys: vec![]
        }),
        "stable did not wait naming the newest version and the soak"
    );
    assert!(
        !world.fakes.drive_store.calls()[before..]
            .iter()
            .any(|c| matches!(c.op, DriveStoreOp::Append | DriveStoreOp::Record)),
        "a wait appended or recorded"
    );
    assert_eq!(world.signs(), signed, "a wait signed");
}

/// `eu`, made by an `after` of `us` naming a soak time of 1h, moves to the
/// version `us` has run for two hours, its cause naming `stable`'s
/// promotion to it and `us`'s report that started the soak
/// (a-canary-waits-for-the-first-installations-smoke-check-and-soak).
fn eu_after_uss_soak(world: &FakeWorld) {
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let mut indexes = Vec::new();
    for revision in [world.start.clone(), world.head.clone()] {
        crate::core::publish::passing(world, &revision);
        let published = ok(
            crate::core::publish::one(world.publish(&world.ask(&revision))),
            "the publish",
        );
        indexes.push(version_of(&published).1.clone());
    }
    world.channel_policy("stable", false, None);
    let moved = world.promote(&world.promote_ask(
        "stable",
        timber_core::To::Version(timber_seams::Version::new("0.2.0")),
    ));
    assert!(
        matches!(moved, Ok(Promoted::Moved { .. })),
        "stable did not move: {moved:?}"
    );
    let head = ok(world.history().head(&world.main), "main's head");
    world.fakes.policy.declares_at(
        &head,
        timber_seams::DeclaredInstallation {
            name: timber_seams::InstallationName::new("us"),
            channel: stable.clone(),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
    let reporter = named(HOST, &[ClaimKind::Report], &[]);
    let eu = ChannelId::new(None, ChannelName::new("eu"));
    world.fakes.policy.after_soaking(
        &eu,
        &[timber_seams::InstallationName::new("us")],
        &timber_seams::SoakTime::parse("1h").expect("a soak time"),
        &[reporter],
        Required::Channel {
            claims: vec![],
            bound_to: Some(ChannelName::new("stable")),
            promoted_by: vec![host()],
            approvers: Approvers::NoneNamed(vec![host()]),
        },
    );
    let report = timber_core::Reported {
        installation: timber_seams::InstallationName::new("us"),
        component: ComponentName::new("repository"),
        channel: ChannelName::new("stable"),
        version: timber_seams::Version::new("0.2.0"),
        index: indexes[1].clone(),
        runs: indexes[1].clone(),
        converged_at: timber_seams::utc(crate::world::WHEN),
        at: crate::world::WHEN - 300,
        credentials: Default::default(),
    };
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(HOST));
    let envelope = ok(
        timber_seams::Signer::sign(
            &theirs,
            &report.claim(world.head.clone()),
            &SignerId::new(HOST),
        ),
        "us's report's sign",
    );
    ok(
        world
            .fakes
            .drive_store
            .record(&timber_seams::Record::Report(
                timber_seams::InstallationReport {
                    installation: timber_seams::InstallationName::new("us"),
                    component: ComponentName::new("repository"),
                    channel: ChannelName::new("stable"),
                    index: indexes[1].clone(),
                    envelope: envelope.clone(),
                },
            )),
        "us's report's record",
    );
    let follows = followed_at(world, crate::world::WHEN + 2 * HOUR);
    let Ok(After::Promoted(Promoted::Moved { to, claim, .. })) = answer_of(&follows, &eu) else {
        panic!("eu did not move on us's soak: {follows:?}")
    };
    assert_eq!(&to.index, &indexes[1], "eu moved to another version");
    let made = ok(world.fakes.drive_store.chain(&eu), "eu's chain")
        .claims
        .iter()
        .find(|e| e.digest() == claim)
        .and_then(Claim::from_envelope)
        .and_then(|c| Promotion::of(&c))
        .expect("eu's move is its chain's");
    assert_eq!(
        made.cause,
        Some(Cause::Requirements(vec![
            promotion_to(world, &stable, &indexes[1]),
            envelope.digest()
        ])),
        "eu's move names another cause than stable's promotion and us's report"
    );
}

/// `stable` at the newest version `beta` held, whose soak held, and
/// `beta` then moved back to the version before it, whose soak holds
/// again, holding nothing newer than `stable`'s head: `stable` is there
/// already, never moved back on its requirements, and nothing is signed,
/// appended or recorded (stable-moves-once-every-requirement-of-its-policy-holds).
fn a_version_older_than_stables_head(world: &FakeWorld) {
    let held = three_on_beta(world);
    stable_soaking(world, &held);
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let follows = followed_at(world, crate::world::WHEN + 4 * DAY);
    let Ok(After::Promoted(Promoted::Moved { to, .. })) = answer_of(&follows, &stable) else {
        panic!("stable did not move to the newest version: {follows:?}")
    };
    assert_eq!(&to.index, &held[2].1, "stable moved to another version");

    // beta moved back to the version before, as a host holding the drive
    // store's credential appends it, which staging then reports.
    let chain = ok(world.fakes.drive_store.chain(&beta()), "beta's chain");
    let head = chain.claims.last().expect("beta's head").clone();
    let at = Claim::from_envelope(&head)
        .and_then(|c| Promotion::of(&c))
        .expect("beta's head is a promotion")
        .to;
    let moment = crate::world::WHEN + 4 * DAY + HOUR;
    let back = Promotion {
        channel: ChannelName::new(BETA),
        component: ComponentName::new("repository"),
        to: timber_seams::Moved {
            version: timber_seams::Version::new(&held[1].0),
            index: held[1].1.clone(),
        },
        from: Some(at),
        predecessor: Some(head.digest()),
        asked_by: Some(SignerId::new(HOST)),
        asker: Some(Asker::Ci),
        cause: None,
        executor: None,
        policy: timber_seams::Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: moment,
    };
    let envelope = ok(
        timber_seams::Signer::sign(
            &world.fakes.signer,
            &back.claim(world.head.clone()),
            &SignerId::new(HOST),
        ),
        "beta's move back's sign",
    );
    ok(
        world
            .fakes
            .drive_store
            .append(&beta(), &envelope, Some(&head.digest())),
        "beta's move back's append",
    );
    crate::core::check::staging_reported(world, &held[1].0, &held[1].1, moment + HOUR);

    let before = world.fakes.drive_store.calls().len();
    let signed = world.signs();
    let follows = followed_at(world, moment + 3 * DAY);
    assert!(
        matches!(
            answer_of(&follows, &stable),
            Ok(After::Promoted(Promoted::There { .. }))
        ),
        "stable was not there already: {follows:?}"
    );
    assert!(
        !world.fakes.drive_store.calls()[before..]
            .iter()
            .any(|c| matches!(c.op, DriveStoreOp::Append | DriveStoreOp::Record)),
        "stable's answer appended or recorded"
    );
    assert_eq!(world.signs(), signed, "stable's answer signed");
}

/// `stable`, auto, bound to `beta` and requiring one check of a version
/// alone, waits as `beta` moves on a publish, naming the check, with
/// nothing signed for it and no refusal recorded; once the check passed at
/// the version's revision, the policy's move with no version moves it to
/// that version, naming `ci` and as its cause `beta`'s promotion and the
/// signed pass
/// (stable-moves-once-every-requirement-of-its-policy-holds,
/// timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
fn a_channel_waits_on_its_checks(world: &FakeWorld) {
    const TOOLS: &str = "cli:test-tools";
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    let revision = world.head.clone();
    crate::core::publish::passing(world, &revision);
    follows(world, &beta(), false, vec![]);
    world.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: vec![crate::core::check::required_check(TOOLS)],
            bound_to: Some(ChannelName::new(BETA)),
            promoted_by: vec![host()],
            approvers: Approvers::NoneNamed(vec![host()]),
        },
    );
    world.fakes.policy.auto(&stable, false);
    let published = ok(
        crate::core::publish::one(world.publish(&world.ask(&revision))),
        "the publish",
    );
    let (version, index) = version_of(&published);
    let followed = ok(
        world.follow(&world.follow_ask(version.as_str(), None)),
        "the policy's move on a publish",
    );
    let [(first, moved), (second, waits)] = followed.channels.as_slice() else {
        panic!("beta and stable were not answered: {followed:?}")
    };
    assert_eq!((first, second), (&beta(), &stable));
    assert!(
        matches!(moved, Ok(After::Promoted(Promoted::Moved { .. }))),
        "beta did not move: {moved:?}"
    );
    let Ok(After::Waits { waits, .. }) = waits else {
        panic!("stable did not wait on its check: {waits:?}")
    };
    assert_eq!((&waits.version, &waits.index), (version, index));
    let wanted: Vec<&str> = waits.checks.iter().map(|c| c.check.as_str()).collect();
    assert_eq!(wanted, [TOOLS], "stable waits on another check");
    assert!(
        world.fakes.drive_store.refusals_recorded().is_empty(),
        "a wait was recorded as a refusal"
    );

    let pass = crate::core::check::recorded_at(world, &revision, TOOLS, Outcome::Pass);
    let follows = followed_at(world, crate::world::WHEN + DAY);
    let Ok(After::Promoted(Promoted::Moved { to, .. })) = answer_of(&follows, &stable) else {
        panic!("stable did not move once its check passed: {follows:?}")
    };
    assert_eq!((&to.version, &to.index), (version, index));
    let chain = ok(world.fakes.drive_store.chain(&stable), "stable's chain");
    let made = chain
        .claims
        .last()
        .and_then(Claim::from_envelope)
        .and_then(|c| Promotion::of(&c))
        .expect("stable's move is its chain's");
    assert_eq!(made.asker, Some(Asker::Ci), "a person moved stable");
    assert_eq!(
        made.cause,
        Some(Cause::Requirements(vec![
            promotion_to(world, &beta(), index),
            pass
        ])),
        "stable's move names another cause than beta's promotion and the pass"
    );
}
