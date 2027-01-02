//! The policy in force, as `timber policy` asks it: what acceptance and a
//! layout require, every channel the policy lists and the givens it holds
//! off, asked of the core over the fakes at the branch's landed head,
//! each part and each channel its own answer.

use crate::world::World;
use timber_core::{
    answer_json, in_force, ChannelInForce, ChannelsInForce, Counted, InForce, InForceAsk,
};
use timber_fakes::{FakePolicy, Fault, PolicyOp, Times, PROFILE};
use timber_seams::{
    ActionCommit, Approvers, AskedOf, Audience, ChannelId, ChannelName, ClaimKind, ComponentName,
    DeclaredChannel, DeclaredInstallation, Digest, HeldChannel, InstallationName, Keeping,
    NamedSigner, PinnedDomain, Policy, PolicyChannels, PromotionPolicy, Required, RequiredClaim,
    Revision, Seam, SeamError, SeamResult, Seams, SignerId, Source, Why,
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
            suite: None,
            soak_time: None,
            signers: vec![],
            asked_of: AskedOf::Every,
        }],
    }
}

fn channel_policy(promotes_from: Option<&str>) -> Required {
    Required::Channel {
        claims: vec![],
        promotes_from: promotes_from.map(ChannelName::new),
        promoted_by: vec![],
        approvers: Approvers::NoneNamed(vec![]),
    }
}

/// The fake policy requiring an acceptance, holding `beta` of `lib`
/// auto, `edge` of `lib` manual and `stable` of `lib` manual and bound to
/// `beta`, and no layout.
fn declare(policy: &FakePolicy) {
    policy.require(Audience::Acceptance, acceptance());
    policy.require(Audience::Channel(of("lib", "beta")), channel_policy(None));
    policy.auto(&of("lib", "beta"), false);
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

/// `channel` of `policy`, bound to `promotes_from` where it names one, coming
/// after no installation, taking prereleases where `prereleases`.
fn gate(
    channel: ChannelId,
    policy: PromotionPolicy,
    promotes_from: Option<&str>,
    prereleases: bool,
) -> DeclaredChannel {
    DeclaredChannel {
        channel,
        policy,
        promotes_from: promotes_from.map(ChannelName::new),
        after: vec![],
        soak_time: None,
        prereleases,
        followers_see: vec![],
    }
}

/// `channel` listed under `required`, its counted approvers the head's,
/// with nothing waiting, where no first policy is set.
fn listed(
    head: &Revision,
    channel: DeclaredChannel,
    required: SeamResult<Required>,
) -> ChannelInForce {
    let head = head.clone();
    ChannelInForce {
        channel,
        counted: required.clone().map(|required| Counted {
            revision: head,
            approvers: required.approvers().cloned().unwrap(),
            waits: None,
            unknown_keys: vec![],
            rests_on: vec![],
        }),
        required,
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

/// The policy in force at the landed head, as `timber policy` reads it:
/// what acceptance requires, an absent layout, the keeping time of cache
/// entries asked at the head, each channel in force with how it moves and
/// its policy, and the givens held off apart, each part in the one form
/// of an answer.
#[test]
fn the_policy_in_force_at_the_landed_head_shows_each_part() {
    let world = World::new();
    declare(&world.fakes.policy);
    world.fakes.policy.keeps_at(&world.head, 604_800);
    let canary = of("lib", "canary");
    world.fakes.policy.holds(
        gate(canary.clone(), PromotionPolicy::Auto, None, true),
        "[channels.lib.canary]",
    );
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
        answer.cache,
        Ok(Keeping {
            seconds: 604_800,
            given: false
        }),
        "the keeping time was not asked at the landed head"
    );
    assert_eq!(
        answer.channels,
        Ok(ChannelsInForce {
            in_force: vec![
                listed(
                    &world.head,
                    gate(of("lib", "beta"), PromotionPolicy::Auto, None, false),
                    Ok(channel_policy(None))
                ),
                listed(
                    &world.head,
                    gate(of("lib", "edge"), PromotionPolicy::Manual, None, false),
                    Ok(channel_policy(None))
                ),
                listed(
                    &world.head,
                    gate(
                        of("lib", "stable"),
                        PromotionPolicy::Manual,
                        Some("beta"),
                        false
                    ),
                    Ok(channel_policy(Some("beta")))
                ),
            ],
            held: vec![HeldChannel {
                channel: gate(canary, PromotionPolicy::Auto, None, true),
                switch: "[channels.lib.canary]".into(),
            }],
        })
    );

    let json = answer_json(&Ok::<_, SeamError>(answer));
    let value = &json["value"];
    assert_eq!(value["acceptance"]["answer"], "ok", "{json}");
    assert_eq!(value["layout"]["error"]["kind"], "absent", "{json}");
    assert_eq!(
        value["cache"],
        serde_json::json!({ "answer": "ok", "value": { "seconds": 604_800, "given": false } }),
        "{json}"
    );
    let channels = &value["channels"]["value"];
    let first = &channels["in_force"][0];
    assert_eq!(first["channel"]["name"], "beta", "{json}");
    assert_eq!(first["channel"]["component"], "lib", "{json}");
    assert_eq!(first["policy"], "auto", "{json}");
    assert!(first.get("promotes_from").is_none(), "{json}");
    assert_eq!(first["required"]["answer"], "ok", "{json}");
    let stable = &channels["in_force"][2];
    assert_eq!(stable["policy"], "manual", "{json}");
    assert_eq!(stable["promotes_from"], "beta", "{json}");
    let held = &channels["held"][0];
    assert_eq!(held["channel"]["name"], "canary", "{json}");
    assert_eq!(held["switch"], "[channels.lib.canary]", "{json}");
}

/// The fake policy, answering the policy for `channel` unreadable with
/// `said`, as a profile whose one table cannot be read would.
struct OneUnreadable<'a> {
    inner: Box<dyn Policy + 'a>,
    channel: ChannelId,
    said: &'static str,
}

impl Policy for OneUnreadable<'_> {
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

    fn signers(&self, revision: &Revision) -> SeamResult<Vec<timber_seams::NamedSigner>> {
        self.inner.signers(revision)
    }

    fn signed_over(&self, revision: &Revision) -> SeamResult<timber_seams::SignedOver> {
        self.inner.signed_over(revision)
    }

    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        self.inner.first_counted(revision)
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.inner.workflow_action(revision)
    }

    fn secrets(&self, revision: &Revision) -> SeamResult<Option<timber_seams::Secrets>> {
        self.inner.secrets(revision)
    }

    fn release(&self, revision: &Revision) -> SeamResult<timber_seams::ReleaseBinding> {
        self.inner.release(revision)
    }

    fn tools_told(&self, revision: &Revision) -> SeamResult<Vec<timber_seams::ToolTold>> {
        self.inner.tools_told(revision)
    }

    fn written(&self, revision: &Revision) -> SeamResult<Option<String>> {
        self.inner.written(revision)
    }

    fn written_for(
        &self,
        revision: &Revision,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        self.inner.written_for(revision, channel, installation)
    }

    fn older(&self) -> Box<dyn Policy + '_> {
        Box::new(OneUnreadable {
            inner: self.inner.older(),
            channel: self.channel.clone(),
            said: self.said,
        })
    }

    fn unknown_keys(&self, revision: &Revision) -> SeamResult<Vec<timber_seams::UnknownKey>> {
        self.inner.unknown_keys(revision)
    }

    fn workflow(&self) -> SeamResult<timber_seams::WorkflowPolicy> {
        self.inner.workflow()
    }

    fn domains(&self, revision: &Revision) -> SeamResult<Vec<PinnedDomain>> {
        self.inner.domains(revision)
    }
}

fn layout() -> Required {
    Required::Layout {
        claims: vec![],
        given: false,
        signers: vec![],
    }
}

/// Each part of the policy in force is its own answer: one channel's
/// policy, the channels' answer or the keeping time that cannot be read
/// is unreadable in its words, and every other part stands
/// (absent-refused-and-unreadable-are-three-answers).
#[test]
fn a_part_that_cannot_be_read_leaves_the_rest_standing() {
    // One channel's policy.
    let world = World::new();
    declare(&world.fakes.policy);
    let mut seams = world.fakes.seams();
    seams.policy = Box::new(OneUnreadable {
        inner: Box::new(world.fakes.policy.clone()),
        channel: of("lib", "edge"),
        said: "edge's table cannot be read",
    });
    let answer = asked(&world, &seams).unwrap();
    assert_eq!(answer.acceptance, Ok(acceptance()));
    let channels = answer.channels.expect("the channels answered").in_force;
    let policies: Vec<(String, bool)> = channels
        .iter()
        .map(|c| (c.channel.channel.spelled(), c.required.is_ok()))
        .collect();
    assert_eq!(
        policies,
        [
            ("lib/beta".to_string(), true),
            ("lib/edge".to_string(), false),
            ("lib/stable".to_string(), true),
        ]
    );
    let Err(SeamError::Unreadable(u)) = &channels[1].required else {
        panic!("edge answered {:?}", channels[1].required)
    };
    assert_eq!(u.said.as_deref(), Some("edge's table cannot be read"));

    // The channels' answer, and the keeping time.
    for (op, words) in [
        (PolicyOp::Channels, "the channels cannot be read"),
        (PolicyOp::CacheKept, "[cache] names keep"),
    ] {
        let world = World::new();
        declare(&world.fakes.policy);
        world.fakes.policy.require(Audience::Layout, layout());
        world
            .fakes
            .policy
            .fault(op, Fault::Unreadable(words.into()), Times::Once);
        let answer = asked(&world, &world.fakes.seams()).unwrap();
        assert_eq!(answer.acceptance, Ok(acceptance()), "{op:?}");
        assert_eq!(answer.layout, Ok(layout()), "{op:?}");
        let (unreadable, standing) = match op {
            PolicyOp::Channels => (answer.channels.clone().err(), answer.cache.is_ok()),
            _ => (answer.cache.clone().err(), answer.channels.is_ok()),
        };
        assert!(
            matches!(&unreadable, Some(SeamError::Unreadable(u)) if u.said.as_deref() == Some(words)),
            "{op:?} answered {unreadable:?}"
        );
        assert!(standing, "{op:?} took another part with it: {answer:?}");
    }
}

// Requirement: Policy shows the trust domains it pins

/// The trust domains pinned are asked of the policy at the landed head,
/// and answered as the policy answers them there: a domain the fake sets
/// at the head's revision, and none where it sets one at another alone
/// (a-policy-pins-its-trust-domain-by-its-first-entry; seam-fakes: The
/// fake policy answers the domains a test sets).
#[test]
fn the_domains_pinned_are_asked_at_the_landed_head() {
    let local = Digest::of(b"local's first entry");
    let world = World::new();
    declare(&world.fakes.policy);
    world
        .fakes
        .policy
        .pins_at(&world.head, "local", local.clone());
    world
        .fakes
        .policy
        .pins_at(&world.start, "old", Digest::of(b"another first entry"));
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(
        answer.domains,
        Ok(vec![PinnedDomain {
            root: "local".into(),
            domain: local.clone(),
        }])
    );
    let asked_at: Vec<serde_json::Value> = world
        .fakes
        .policy
        .calls()
        .into_iter()
        .filter(|c| c.op == PolicyOp::Domains)
        .map(|c| c.given["revision"].clone())
        .collect();
    assert_eq!(asked_at, [serde_json::json!(world.head)]);
    let json = answer_json(&Ok::<_, SeamError>(answer));
    assert_eq!(
        json["value"]["domains"],
        serde_json::json!({ "answer": "ok", "value": [{ "root": "local", "domain": local }] }),
        "{json}"
    );

    let world = World::new();
    declare(&world.fakes.policy);
    world.fakes.policy.pins_at(&world.start, "local", local);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(answer.domains, Ok(vec![]));
    let json = answer_json(&Ok::<_, SeamError>(answer));
    assert_eq!(
        json["value"]["domains"],
        serde_json::json!({ "answer": "ok", "value": [] }),
        "{json}"
    );
}

/// The pinned domains that cannot be read are unreadable in their words,
/// and every other part stands
/// (absent-refused-and-unreadable-are-three-answers).
#[test]
fn pinned_domains_that_cannot_be_read_leave_the_rest_standing() {
    let world = World::new();
    declare(&world.fakes.policy);
    world.fakes.policy.fault(
        PolicyOp::Domains,
        Fault::Unreadable("[roots.local] names both".into()),
        Times::Once,
    );
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert!(
        matches!(&answer.domains, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("[roots.local] names both")),
        "{answer:?}"
    );
    assert_eq!(answer.acceptance, Ok(acceptance()));
    assert!(
        answer.cache.is_ok() && answer.channels.is_ok(),
        "{answer:?}"
    );
}

// Requirement: Policy shows the counted approvers and each change that waits

/// `stable`, whose counted approver is `casey`, at a head that adds
/// `alice` with no signed policy over it.
fn stable_waits(world: &World) {
    declare(&world.fakes.policy);
    let first = crate::world::naming(&channel_policy(Some("beta")), vec![crate::world::casey()]);
    world
        .fakes
        .policy
        .require(Audience::Channel(of("lib", "stable")), first.clone());
    world.approvers_change(&of("lib", "stable"), &first);
}

/// The policy in force names each channel's counted approvers, and for
/// `stable` the change that waits: the head, `alice` added, `casey` as who
/// may sign it, and the statement to sign; every other channel has the
/// head's approvers and nothing waiting.
#[test]
fn each_channel_shows_its_counted_approvers_and_the_change_that_waits() {
    let world = World::new();
    stable_waits(&world);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(answer.signed_policies, Ok(timber_seams::Read::Source));
    let channels = answer.channels.clone().unwrap().in_force;
    let stable = channels
        .iter()
        .find(|c| c.channel.channel == of("lib", "stable"))
        .unwrap();
    let counted = stable.counted.clone().unwrap();
    assert_eq!(counted.revision, world.start);
    assert_eq!(
        counted
            .approvers
            .signers()
            .iter()
            .map(|s| s.id.as_str())
            .collect::<Vec<_>>(),
        [crate::world::CASEY]
    );
    let waits = counted.waits.expect("stable's change waits");
    assert_eq!(waits.revision, world.head);
    assert_eq!(waits.adds, [crate::world::ALICE]);
    assert_eq!(
        waits.may_sign,
        [timber_seams::SignerId::new(crate::world::CASEY)]
    );
    for other in channels
        .iter()
        .filter(|c| c.channel.channel != of("lib", "stable"))
    {
        let counted = other.counted.clone().unwrap();
        assert_eq!(counted.waits, None, "{other:?}");
    }

    let json = answer_json(&Ok::<_, SeamError>(answer));
    let stable = json["value"]["channels"]["value"]["in_force"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["channel"]["name"] == "stable")
        .unwrap()
        .clone();
    let statement = &stable["counted"]["value"]["waits"]["statement"];
    assert_eq!(statement["payload_type"], timber_seams::IN_TOTO, "{json}");
    assert!(
        statement["payload"]
            .as_str()
            .is_some_and(|p| p.contains("policy_change")),
        "{json}"
    );
    assert_eq!(json["value"]["signed_policies"]["answer"], "ok", "{json}");
}

/// The drive store answers its signed policies as last read: the policy in
/// force says so, with when and the drive store's words, and still answers each
/// channel's counted approvers.
#[test]
fn signed_policies_read_as_last_read_are_shown_so() {
    let world = World::new();
    stable_waits(&world);
    timber_seams::DriveStore::read(&world.fakes.drive_store).unwrap();
    world
        .fakes
        .drive_store
        .unreachable("the sync is not connected");
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(
        answer.signed_policies,
        Ok(timber_seams::Read::Kept {
            at: timber_fakes::NOW,
            said: "the sync is not connected".into(),
        })
    );
    let stable = answer
        .channels
        .unwrap()
        .in_force
        .into_iter()
        .find(|c| c.channel.channel == of("lib", "stable"))
        .unwrap();
    assert!(stable.counted.unwrap().waits.is_some());
}

// Requirement: Policy shows the acceptance that judges the landed head's
// version

fn signer(id: &str) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Review],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

fn claim(kind: ClaimKind, signers: &[&str]) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: signers.iter().map(|id| signer(id)).collect(),
        asked_of: AskedOf::Every,
    }
}

/// The start requires `claims` of each version and judged the head, which
/// requires a review by `main` besides and lists `listed` alone.
fn judged_at_the_start(claims: Vec<RequiredClaim>, listed: &[&str]) -> World {
    let world = World::new();
    declare(&world.fakes.policy);
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
    let mut at_head = claims.clone();
    at_head.push(claim(ClaimKind::Review, &["main"]));
    for (at, claims) in [(&world.start, claims), (&world.head, at_head)] {
        world
            .fakes
            .policy
            .require_at(at, Audience::Acceptance, Required::Acceptance { claims });
    }
    let listed: Vec<NamedSigner> = listed.iter().map(|id| signer(id)).collect();
    world.fakes.policy.signers_at(&world.head, &listed);
    world
}

#[test]
fn a_landing_that_adds_a_claim_shows_the_acceptance_that_judged_it() {
    let provenance = claim(ClaimKind::Provenance, &["main"]);
    let world = judged_at_the_start(vec![provenance.clone()], &["main"]);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(
        (&answer.revision, &answer.acceptance_at),
        (&world.head, &world.start)
    );
    let claims = vec![provenance];
    assert_eq!(answer.acceptance, Ok(Required::Acceptance { claims }));
}

#[test]
fn a_head_that_names_no_judging_revision_shows_its_own_acceptance() {
    let world = World::new();
    declare(&world.fakes.policy);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(answer.acceptance_at, world.head);
    assert_eq!(answer.acceptance, Ok(acceptance()));
}

#[test]
fn a_signer_the_head_no_longer_lists_is_left_out() {
    let provenance = claim(ClaimKind::Provenance, &["laptop", "main"]);
    let world = judged_at_the_start(vec![provenance], &["main"]);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    let claims = vec![claim(ClaimKind::Provenance, &["main"])];
    assert_eq!(answer.acceptance, Ok(Required::Acceptance { claims }));
}

#[test]
fn a_claim_whose_every_signer_the_head_dropped_is_shown_with_none() {
    let provenance = claim(ClaimKind::Provenance, &["laptop"]);
    let world = judged_at_the_start(vec![provenance], &["main"]);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    let claims = vec![claim(ClaimKind::Provenance, &[])];
    assert_eq!(answer.acceptance, Ok(Required::Acceptance { claims }));
}

#[test]
fn a_judging_revision_with_no_acceptance_is_absent_naming_it() {
    let world = World::new();
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
    let own = acceptance();
    let policy = &world.fakes.policy;
    policy.require_at(&world.head, Audience::Acceptance, own);
    policy.require(Audience::Layout, layout());
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    let Err(SeamError::Absent(a)) = &answer.acceptance else {
        panic!("acceptance answered {:?}", answer.acceptance)
    };
    assert!(a.what.contains(world.start.as_str()), "{}", a.what);
    assert_eq!(answer.layout, Ok(layout()));
    assert!(answer.channels.is_ok());
}

/// The judging revision's policy holds a key that timber does not know:
/// acceptance is read without it, and the answer names it.
#[test]
fn unknown_key_at_the_judging_revision_is_named_beside_acceptance() {
    let provenance = claim(ClaimKind::Provenance, &["main"]);
    let world = judged_at_the_start(vec![provenance.clone()], &["main"]);
    let clean = asked(&world, &world.fakes.seams()).unwrap();
    assert_eq!(clean.unknown_keys, []);
    let keys = crate::world::misspelled(&world.fakes.policy, &world.start);
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    let claims = vec![provenance];
    assert_eq!(answer.acceptance, Ok(Required::Acceptance { claims }));
    assert_eq!(answer.unknown_keys, keys);
}

/// The head's signers cannot be read: acceptance alone is unreadable.
#[test]
fn signers_that_cannot_be_read_leave_the_other_parts_standing() {
    let provenance = claim(ClaimKind::Provenance, &["main"]);
    let world = judged_at_the_start(vec![provenance], &["main"]);
    world.fakes.policy.require(Audience::Layout, layout());
    let words = "[signers] cannot be read";
    world.fakes.policy.fault(
        PolicyOp::Signers,
        Fault::Unreadable(words.into()),
        Times::UntilHealed,
    );
    let answer = asked(&world, &world.fakes.seams()).unwrap();
    let Err(SeamError::Unreadable(u)) = &answer.acceptance else {
        panic!("acceptance answered {:?}", answer.acceptance)
    };
    assert_eq!(u.said.as_deref(), Some(words));
    assert_eq!(answer.layout, Ok(layout()));
    assert!(answer.cache.is_ok() && answer.channels.is_ok());
}
