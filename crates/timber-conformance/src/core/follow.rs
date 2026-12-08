//! The policy's move's group: `timber follow`, which main's CI job runs
//! as a step of its own after its publish, over the fakes
//! (a-channel-move-is-signed-by-whoever-makes-it): each channel of the
//! version's component that follows each publish moved by the host's
//! signer as one of its promoters, a prerelease moving only those that
//! take one, and nothing moved by a publish alone.

use timber_core::{After, Promoted};
use timber_seams::{
    channel_name, Approvers, AskedOf, Audience, ChannelId, ChannelName, ClaimKind, ComponentName,
    Ledger, NamedSigner, Outcome, Required, RequiredClaim, Revision, SeamError, Store,
};

use crate::core::check::{named, provenance_from};
use crate::core::publish::version_of;
use crate::world::{FakeWorld, HOST};
use crate::{ok, Scenario};

pub const GROUP: &str = "follow";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        // Below this line a later unit adds its scenarios; nothing above it changes.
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
    ]
}

/// The channel that follows each publish.
const BETA: &str = "beta";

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
    world.fakes.policy.follows(channel, prereleases);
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
        ok(world.fakes.ledger.chain(&beta("lib")), "lib's beta's chain")
            .claims
            .len(),
        1
    );
    assert!(
        matches!(
            world.fakes.ledger.chain(&beta("app")),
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
                .ledger
                .chain(&ChannelId::new(None, ChannelName::new(BETA))),
            Err(SeamError::Absent(_))
        ),
        "beta's chain was appended to by a prerelease"
    );
}
