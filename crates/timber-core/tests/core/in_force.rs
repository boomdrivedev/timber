//! The policy in force, as `timber policy` asks it: what acceptance and a
//! layout require, every channel the policy lists and the givens it holds
//! off, asked of the core over the fakes at the branch's landed head,
//! each part and each channel its own answer.

use crate::world::World;
use timber_core::{answer_json, in_force, ChannelInForce, ChannelsInForce, InForce, InForceAsk};
use timber_fakes::{FakePolicy, LandingOp, PolicyOp, PROFILE};
use timber_seams::{
    Approvers, AskedOf, Audience, ChannelId, ChannelName, ClaimKind, ComponentName,
    DeclaredChannel, DeclaredInstallation, HeldChannel, Keeping, Moves, Policy, PolicyChannels,
    Required, RequiredClaim, Revision, Seam, SeamError, SeamResult, Seams, Source, TargetProfile,
    Why,
};

/// The channel `name` of `component`, as the world declares components
/// (a-channel-is-its-component-and-its-name).
fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

fn acceptance() -> Required {
    Required::Acceptance {
        claims: vec![RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            installation: None,
            signers: vec![],
            asked_of: AskedOf::Every,
        }],
    }
}

fn channel_policy(bound_to: Option<&str>) -> Required {
    Required::Channel {
        claims: vec![],
        bound_to: bound_to.map(ChannelName::new),
        promoted_by: vec![],
        approvers: Approvers::NoneNamed(vec![]),
    }
}

/// The fake policy requiring an acceptance, holding `beta` of `lib`
/// moving on each publish, `edge` of `lib` by a promotion alone and
/// `stable` of `lib` bound to `beta`, and no layout.
fn declare(policy: &FakePolicy) {
    policy.require(Audience::Acceptance, acceptance());
    policy.require(Audience::Channel(of("lib", "beta")), channel_policy(None));
    policy.follows(&of("lib", "beta"), false);
    policy.require(Audience::Channel(of("lib", "edge")), channel_policy(None));
    policy.require(
        Audience::Channel(of("lib", "stable")),
        channel_policy(Some("beta")),
    );
}

fn ask(world: &World) -> InForceAsk {
    InForceAsk {
        branch: world.main.clone(),
    }
}

fn asked(world: &World, seams: &Seams) -> SeamResult<InForce> {
    in_force(seams, &world.history(), &ask(world))
}

fn listed(channel: ChannelId, moves: Moves, policy: SeamResult<Required>) -> ChannelInForce {
    ChannelInForce {
        channel: DeclaredChannel { channel, moves },
        policy,
    }
}

// Requirement: Policy shows the policy in force

#[test]
fn a_head_not_landed_is_refused_before_the_policy_is_asked() {
    let world = World::new();
    declare(&world.fakes.policy);
    let unlanded = world.repo.touch("feat: lib grows again", &["crates/lib"]);
    let Err(SeamError::Refused(r)) = asked(&world, &world.fakes.seams()) else {
        panic!("a head not landed was answered")
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: world.main.clone(),
            revision: Revision::new(unlanded.as_str()),
        }
    );
    assert!(
        world.fakes.policy.calls().is_empty(),
        "the policy was asked before the landing said yes"
    );
}

#[test]
fn the_keeping_time_is_in_force() {
    let world = World::new();
    declare(&world.fakes.policy);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(
        answer.cache,
        Ok(Keeping {
            days: 30,
            given: true
        })
    );

    world.fakes.policy.keeps_at(&world.head, 7);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(
        answer.cache,
        Ok(Keeping {
            days: 7,
            given: false
        }),
        "asked at the landed head"
    );
    let asked_at: Vec<_> = world
        .fakes
        .policy
        .calls()
        .into_iter()
        .filter(|c| c.op == PolicyOp::CacheKept)
        .map(|c| c.given["revision"].clone())
        .collect();
    assert_eq!(
        asked_at,
        [serde_json::json!(world.head), serde_json::json!(world.head)]
    );

    let json = answer_json(&Ok::<_, SeamError>(answer));
    assert_eq!(json["value"]["cache"]["answer"], "ok", "{json}");
    assert_eq!(
        json["value"]["cache"]["value"],
        serde_json::json!({ "days": 7, "given": false }),
        "{json}"
    );

    world.fakes.policy.fault(
        PolicyOp::CacheKept,
        timber_fakes::Fault::Unreadable("[cache] names keep".into()),
        timber_fakes::Times::Once,
    );
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert!(
        matches!(&answer.cache, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("[cache] names keep")),
        "{:?}",
        answer.cache
    );
    assert_eq!(answer.acceptance, Ok(acceptance()), "the rest stands");
}

#[test]
fn an_absent_layout_is_shown_beside_the_channels() {
    let world = World::new();
    declare(&world.fakes.policy);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(
        (&answer.branch, &answer.revision),
        (&world.main, &world.head)
    );
    assert_eq!(answer.acceptance, Ok(acceptance()));
    let Err(SeamError::Absent(a)) = &answer.layout else {
        panic!("the layout answered {:?}", answer.layout)
    };
    assert!(a.what.contains("layout"), "{a:?}");
    assert_eq!(
        answer.channels.clone().map(|c| c.in_force),
        Ok(vec![
            listed(
                of("lib", "beta"),
                Moves::EachPublish { prereleases: false },
                Ok(channel_policy(None))
            ),
            listed(
                of("lib", "edge"),
                Moves::Promotion,
                Ok(channel_policy(None))
            ),
            listed(
                of("lib", "stable"),
                Moves::Bound {
                    to: ChannelName::new("beta"),
                    after: vec![],
                },
                Ok(channel_policy(Some("beta")))
            ),
        ])
    );

    // Each part carries its own answer in the one form.
    let json = answer_json(&Ok::<_, SeamError>(answer));
    let value = &json["value"];
    assert_eq!(value["acceptance"]["answer"], "ok", "{json}");
    assert_eq!(value["layout"]["answer"], "absent", "{json}");
    let first = &value["channels"]["value"]["in_force"][0];
    assert_eq!(first["channel"]["name"], "beta", "{json}");
    assert_eq!(first["channel"]["component"], "lib", "{json}");
    assert_eq!(first["moves"]["by"], "each_publish", "{json}");
    assert_eq!(first["policy"]["answer"], "ok", "{json}");
}

/// The fake policy, answering the policy for `channel` unreadable with
/// `said`, as a profile whose one table cannot be read would.
struct OneUnreadable {
    inner: FakePolicy,
    channel: ChannelId,
    said: &'static str,
}

impl Policy for OneUnreadable {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        if *audience == Audience::Channel(self.channel.clone()) {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Policy, PROFILE),
                format!("the policy for {}", self.channel),
                Some(self.said.into()),
            ));
        }
        self.inner.policy_for(revision, audience)
    }

    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        self.inner.channels(revision)
    }

    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        self.inner.installations(revision)
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<timber_seams::Keeping> {
        self.inner.cache_kept(revision)
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<timber_seams::Declarations> {
        self.inner.declarations(revision)
    }
}

#[test]
fn one_channels_policy_unreadable_leaves_the_rest_standing() {
    let world = World::new();
    declare(&world.fakes.policy);
    let mut seams = world.fakes.seams();
    seams.policy = Box::new(OneUnreadable {
        inner: world.fakes.policy.clone(),
        channel: of("lib", "edge"),
        said: "edge's table cannot be read",
    });
    let answer = asked(&world, &seams).unwrap();
    assert_eq!(answer.acceptance, Ok(acceptance()));
    let channels = answer.channels.expect("the channels answered").in_force;
    let policies: Vec<(String, bool)> = channels
        .iter()
        .map(|c| (c.channel.channel.spelled(), c.policy.is_ok()))
        .collect();
    assert_eq!(
        policies,
        [
            ("lib/beta".to_string(), true),
            ("lib/edge".to_string(), false),
            ("lib/stable".to_string(), true),
        ]
    );
    let Err(SeamError::Unreadable(u)) = &channels[1].policy else {
        panic!("edge answered {:?}", channels[1].policy)
    };
    assert_eq!(u.said.as_deref(), Some("edge's table cannot be read"));
}

#[test]
fn the_policy_in_force_asks_the_landing_and_the_policy_alone_and_writes_nothing() {
    let mut world = World::new();
    let production = world.fakes.target(&TargetProfile::new("fake"));
    declare(&world.fakes.policy);
    let others = || {
        (
            world.fakes.store.calls().len(),
            world.fakes.build.calls().len(),
            world.fakes.signer.calls().len(),
            world.fakes.ledger.calls().len(),
            production.calls().len(),
            world
                .fakes
                .projections
                .values()
                .map(|p| p.calls().len())
                .sum::<usize>(),
        )
    };
    let (before, landing, policy) = (
        others(),
        world.fakes.landing.calls().len(),
        world.fakes.policy.calls().len(),
    );
    assert!(asked(&world, &world.fakes.seams()).is_ok());
    assert_eq!(
        others(),
        before,
        "the policy in force asked the store, the build, a signer, the ledger, a target or a projection"
    );
    let landing: Vec<LandingOp> = world.fakes.landing.calls()[landing..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert_eq!(landing, [LandingOp::Landed]);
    let asked_of_policy = &world.fakes.policy.calls()[policy..];
    assert!(
        asked_of_policy.iter().all(|c| matches!(
            c.op,
            PolicyOp::PolicyFor | PolicyOp::Channels | PolicyOp::CacheKept
        )),
        "the policy was asked to do other than answer"
    );
    // Acceptance, a layout, the keeping time of cache entries, the
    // channels and each of the three channels.
    assert_eq!(asked_of_policy.len(), 7);
}

#[test]
fn the_givens_held_off_are_shown_beside_the_channels_from_one_answer() {
    let world = World::new();
    declare(&world.fakes.policy);
    let canary = of("lib", "canary");
    world.fakes.policy.holds(
        &canary,
        Moves::EachPublish { prereleases: true },
        "[channels.lib.canary]",
    );
    let before = world.fakes.policy.calls().len();
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    let Ok(ChannelsInForce { in_force, held }) = &answer.channels else {
        panic!("the channels answered {:?}", answer.channels)
    };
    assert_eq!(
        held,
        &[HeldChannel {
            channel: DeclaredChannel {
                channel: canary.clone(),
                moves: Moves::EachPublish { prereleases: true },
            },
            switch: "[channels.lib.canary]".into(),
        }]
    );
    assert!(
        !in_force.iter().any(|c| c.channel.channel == canary),
        "a held given is among the channels in force"
    );
    let channels_asked = world.fakes.policy.calls()[before..]
        .iter()
        .filter(|c| c.op == PolicyOp::Channels)
        .count();
    assert_eq!(channels_asked, 1, "the channels were asked more than once");

    let json = answer_json(&Ok::<_, SeamError>(answer));
    let held = &json["value"]["channels"]["value"]["held"][0];
    assert_eq!(held["channel"]["name"], "canary", "{json}");
    assert_eq!(held["switch"], "[channels.lib.canary]", "{json}");
}

fn layout() -> Required {
    Required::Layout {
        claims: vec![],
        given: false,
        signers: vec![],
    }
}

#[test]
fn an_unreadable_channels_answer_leaves_the_acceptance_and_the_layout_shown() {
    let world = World::new();
    declare(&world.fakes.policy);
    world.fakes.policy.require(Audience::Layout, layout());
    world.fakes.policy.fault(
        PolicyOp::Channels,
        timber_fakes::Fault::Unreadable("the channels cannot be read".into()),
        timber_fakes::Times::Once,
    );
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(answer.acceptance, Ok(acceptance()));
    assert_eq!(answer.layout, Ok(layout()));
    let Err(SeamError::Unreadable(u)) = &answer.channels else {
        panic!("the channels answered {:?}", answer.channels)
    };
    assert_eq!(u.said.as_deref(), Some("the channels cannot be read"));
}
