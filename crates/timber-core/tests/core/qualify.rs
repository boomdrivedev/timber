//! `timber qualify`, over the fakes: which version's checks are read, which
//! of them the landing is asked for, and what is answered where none can be
//! asked
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).

use crate::status::{self, moved, moved_by};
use crate::world::{self, World, POLICY, UNDECLARED};
use serde_json::json;
use timber_core::{qualify, Qualified, QualifyAsk, Which};
use timber_fakes::{DriveStoreOp, LandingOp, SignerOp};
use timber_seams::{
    Approvers, AskState, Audience, Branch, ChannelId, ChannelName, Check, ClaimKind, Component,
    ComponentName, Declarations, Digest, DriveStore, NamedSigner, NoAsk, Outcome, Publish, Record,
    Required, RequiredClaim, Revision, Seam, SeamError, SeamResult, SignerId, Version, Why,
};

const LOAD: &str = "shop:load-test";
const ACCESSIBILITY: &str = "shop:accessibility";
const CI: &str = "ci";

fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

fn live() -> ChannelId {
    of("shop", "live")
}

fn beta() -> ChannelId {
    of("shop", "beta")
}

/// A world whose policy declares each of `components`.
fn declaring(components: &[&str]) -> World {
    let one = |name: &&str| Component {
        name: ComponentName::new(*name),
        outputs: vec![],
        paths: vec![format!("{name}/**")],
        prefix: format!("{name}-v"),
    };
    let declared = Declarations {
        components: components.iter().map(one).collect(),
        ..Declarations::one_component()
    };
    World::with_declared(POLICY, declared)
}

/// `check` required of the version itself, from `ci`.
fn from_ci(check: &str) -> RequiredClaim {
    RequiredClaim {
        signers: vec![NamedSigner {
            id: SignerId::new(CI),
            verified_by: format!("{CI}'s key"),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![Check::new(check)],
            root: None,
            installations: None,
            machines: None,
        }],
        ..world::required_check(check)
    }
}

/// `channel`, moved by `chuck`, requiring each of `checks` from `ci`.
fn requires(world: &World, channel: &ChannelId, promotes_from: Option<&str>, checks: &[&str]) {
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims: checks.iter().map(|c| from_ci(c)).collect(),
            promotes_from: promotes_from.map(ChannelName::new),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
}

/// The publish of `version` of `component` at `revision`, recorded.
fn recorded(world: &World, component: &str, version: &str, revision: &Revision) {
    let publish = Publish {
        index: moved(version).index,
        ..status::entry(component, version, revision.as_str())
    };
    world
        .fakes
        .drive_store
        .record(&Record::Publish(publish))
        .unwrap();
}

/// `shop`, whose `live` is bound to `beta` and requires `checks`: `beta`
/// moved to 2.3.0, published at the world's start, and on to 2.4.0,
/// published at its head.
fn shop(checks: &[&str]) -> World {
    let world = declaring(&["shop"]);
    published(&world, checks);
    status::promoted(&world, &beta(), &["2.3.0", "2.4.0"]);
    world
}

/// [`shop`] with nothing moved yet, over the components of `world`.
fn published(world: &World, checks: &[&str]) {
    requires(world, &beta(), None, &[]);
    requires(world, &live(), Some("beta"), checks);
    recorded(world, "shop", "2.3.0", &world.start);
    recorded(world, "shop", "2.4.0", &world.head);
}

fn passed(world: &World, check: &str) -> Digest {
    world.checked(&world.head, check, Outcome::Pass, CI)
}

fn failed(world: &World, check: &str) -> Digest {
    world.checked(&world.head, check, Outcome::Fail, CI)
}

fn the(version: &str) -> Which {
    Which::Version(Version::new(version))
}

fn ask(component: Option<&str>, channel: &str, which: Which) -> QualifyAsk {
    QualifyAsk {
        branch: Branch::new("main"),
        component: component.map(ComponentName::new),
        channel: ChannelName::new(channel),
        which,
    }
}

/// What `ask` answers, having appended, recorded and signed nothing and
/// asked the bound store nothing.
fn asked(world: &World, ask: &QualifyAsk) -> SeamResult<Qualified> {
    let fakes = &world.fakes;
    let written = || {
        let kept = fakes.drive_store.calls();
        let signed = fakes.signer.calls();
        (
            kept.iter()
                .filter(|c| matches!(c.op, DriveStoreOp::Append | DriveStoreOp::Record))
                .count(),
            signed.iter().filter(|c| c.op == SignerOp::Sign).count(),
            fakes.store.calls().len(),
            fakes.drive_store.refusals_recorded().len(),
        )
    };
    let before = written();
    let answer = qualify(&fakes.seams(), &world.history(), ask);
    assert_eq!(written(), before, "timber qualify wrote something");
    answer
}

/// The checks of 2.4.0 for `live`, asked for by its name.
fn named(world: &World) -> SeamResult<Qualified> {
    asked(world, &ask(None, "live", the("2.4.0")))
}

/// The checks of what is due on `live`.
fn due(world: &World) -> SeamResult<Qualified> {
    asked(world, &ask(None, "live", Which::Due))
}

/// Each ask that the landing was handed, as it was handed it.
fn asks(world: &World) -> Vec<serde_json::Value> {
    world
        .fakes
        .landing
        .calls()
        .into_iter()
        .filter(|call| call.op == LandingOp::AskChecks)
        .map(|call| call.given)
        .collect()
}

/// How many times the landing was asked for the results at a revision.
fn results_asked(world: &World) -> usize {
    let calls = world.fakes.landing.calls();
    calls.iter().filter(|c| c.op == LandingOp::ChecksAt).count()
}

/// One ask for `checks` at the revision of 2.4.0, the world's head.
fn one_ask(world: &World, checks: &[&str]) -> Vec<serde_json::Value> {
    vec![json!({ "branch": "main", "revision": world.head, "checks": checks })]
}

/// Each check of `answer` in words, and the state the landing answered for
/// one it was asked for.
fn each(answer: &Qualified) -> Vec<(String, Option<AskState>)> {
    let one = |c: &timber_core::QualifiedCheck| {
        let says = c.asked.as_ref();
        (c.standing.to_string(), says.map(|says| says.state.clone()))
    };
    answer.checks.iter().map(one).collect()
}

const WAITING: AskState = AskState::Waiting { why: None };

fn words(check: &str, standing: &str) -> String {
    format!("check {check} {standing}")
}

fn missing(check: &str) -> String {
    words(check, "missing (counted from ci)")
}

fn absent_naming(answer: SeamResult<Qualified>, names: &[&str]) {
    match answer {
        Err(SeamError::Absent(absent)) => {
            for name in names {
                assert!(absent.what.contains(name), "{name}: {}", absent.what);
            }
        }
        other => panic!("answered {other:?}, not absent"),
    }
}

// Requirement: timber qualify asks for what a version lacks

#[test]
fn a_named_version_is_asked_for_its_missing_check_alone() {
    let world = shop(&[LOAD, ACCESSIBILITY]);
    passed(&world, LOAD);
    let check = Check::new(ACCESSIBILITY);
    world.fakes.landing.asked(&check, AskState::Running);
    let answer = named(&world).unwrap();
    assert_eq!(asks(&world), one_ask(&world, &[ACCESSIBILITY]));
    assert_eq!(answer.component, ComponentName::new("shop"));
    assert_eq!(answer.version, Version::new("2.4.0"));
    assert_eq!(answer.revision, world.head);
    assert_eq!(
        each(&answer),
        [
            (words(LOAD, "passed by ci"), None),
            (missing(ACCESSIBILITY), Some(AskState::Running)),
        ]
    );
    let json = serde_json::to_value(&answer).unwrap();
    assert!(json["checks"][0].get("asked").is_none(), "{json}");
    assert_eq!(json["checks"][1]["standing"], "missing", "{json}");
    assert_eq!(json["checks"][1]["asked"]["state"], "running", "{json}");
    assert_eq!(
        json["checks"][1]["asked"]["by"]["seam"], "landing",
        "{json}"
    );
}

#[test]
fn a_named_version_lacking_two_checks_is_asked_for_both_at_once() {
    let world = shop(&[LOAD, ACCESSIBILITY]);
    named(&world).unwrap();
    assert_eq!(asks(&world), one_ask(&world, &[LOAD, ACCESSIBILITY]));
}

/// `live` is `main`'s, so a bolt has none of its checks run
/// (the-policy-is-read-from-a-landed-revision).
#[test]
fn a_bolts_ask_for_the_checks_of_mains_channel_is_refused_and_asks_for_none() {
    let world = shop(&[LOAD]);
    let bolt = Branch::new("bolt/x");
    world.repo.branch(bolt.as_str(), None);
    for landed in [&world.start, &world.head] {
        world.fakes.landing.land(&bolt, landed);
    }
    for which in [the("2.4.0"), Which::Due] {
        let of_the_bolt = QualifyAsk {
            branch: bolt.clone(),
            ..ask(None, "live", which)
        };
        match asked(&world, &of_the_bolt) {
            Err(SeamError::Refused(not)) => assert_eq!(
                not.said.as_deref(),
                Some("live is main's channel. bolt/x may only put out its own preview.")
            ),
            other => panic!("answered {other:?}"),
        }
    }
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

/// A pass by a signer the policy does not name for the check leaves it
/// missing.
#[test]
fn a_named_version_that_a_stranger_passed_is_asked_for_the_check() {
    let world = shop(&[ACCESSIBILITY]);
    world.checked(&world.head, ACCESSIBILITY, Outcome::Pass, "box");
    let answer = named(&world).unwrap();
    assert_eq!(each(&answer), [(missing(ACCESSIBILITY), Some(WAITING))]);
    assert_eq!(asks(&world), one_ask(&world, &[ACCESSIBILITY]));
}

#[test]
fn a_named_version_with_every_check_passed_is_asked_for_nothing() {
    let world = shop(&[LOAD, ACCESSIBILITY]);
    passed(&world, LOAD);
    passed(&world, ACCESSIBILITY);
    let answer = named(&world).unwrap();
    assert_eq!(answer.checks.len(), 2);
    assert!(answer.checks.iter().all(|c| c.asked.is_none()));
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

// Requirement: A failed check is not asked for

#[test]
fn a_named_version_with_a_failure_is_asked_for_the_missing_check_alone() {
    let world = shop(&[LOAD, ACCESSIBILITY]);
    failed(&world, LOAD);
    let answer = named(&world).unwrap();
    assert_eq!(
        each(&answer),
        [
            (words(LOAD, "failed by ci"), None),
            (missing(ACCESSIBILITY), Some(WAITING)),
        ]
    );
    assert_eq!(asks(&world), one_ask(&world, &[ACCESSIBILITY]));
}

#[test]
fn a_named_version_that_failed_alone_is_asked_for_nothing() {
    let world = shop(&[LOAD]);
    failed(&world, LOAD);
    let answer = named(&world).unwrap();
    assert_eq!(each(&answer), [(words(LOAD, "failed by ci"), None)]);
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

// Requirement: A channel that requires no check asks for nothing

#[test]
fn a_named_version_for_a_channel_requiring_no_check_asks_the_landing_nothing() {
    let world = shop(&[LOAD]);
    let answer = asked(&world, &ask(None, "beta", the("2.4.0"))).unwrap();
    assert_eq!(answer.checks, []);
    assert_eq!(results_asked(&world), 0);
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

// Requirement: --component names the component

#[test]
fn a_named_version_needs_no_component_where_the_repository_declares_none() {
    let world = World::with_policy(UNDECLARED);
    let live = ChannelId::new(None, ChannelName::new("live"));
    requires(&world, &live, None, &[LOAD]);
    recorded(&world, "repository", "2.4.0", &world.head);
    let answer = named(&world).unwrap();
    assert_eq!(answer.component, ComponentName::new("repository"));
    assert_eq!(asks(&world), one_ask(&world, &[LOAD]));
}

#[test]
fn a_named_version_needs_its_component_where_several_are_declared() {
    let world = declaring(&["shop", "site"]);
    published(&world, &[LOAD]);
    requires(&world, &of("site", "live"), None, &[ACCESSIBILITY]);
    recorded(&world, "site", "2.4.0", &world.start);
    match named(&world) {
        Err(SeamError::Refused(refused)) => assert_eq!(
            refused.why,
            Why::WhichComponent {
                declared: vec![ComponentName::new("shop"), ComponentName::new("site")]
            }
        ),
        other => panic!("answered {other:?}, not refused"),
    }
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
    let answer = asked(&world, &ask(Some("shop"), "live", the("2.4.0"))).unwrap();
    assert_eq!(answer.component, ComponentName::new("shop"));
    assert_eq!(asks(&world), one_ask(&world, &[LOAD]));
}

#[test]
fn a_named_version_not_recorded_is_absent_naming_it_and_its_component() {
    let world = shop(&[LOAD]);
    absent_naming(
        asked(&world, &ask(None, "live", the("9.9.9"))),
        &["shop", "9.9.9"],
    );
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

#[test]
fn a_named_version_for_a_channel_not_listed_is_absent_naming_both() {
    let world = shop(&[LOAD]);
    absent_naming(
        asked(&world, &ask(None, "edge", the("2.4.0"))),
        &["edge", "shop"],
    );
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

// Requirement: A copy as last fetched asks for nothing

/// The landing out of reach, once it has answered what it holds.
fn out_of_reach(world: &World) {
    status::asked(world, &status::ask(world));
    world.fakes.landing.unreachable("no route");
}

#[test]
fn a_named_version_read_as_last_fetched_is_unreadable_and_asked_for_nothing() {
    let world = shop(&[ACCESSIBILITY]);
    out_of_reach(&world);
    match named(&world) {
        Err(SeamError::Unreadable(unreadable)) => {
            assert_eq!(unreadable.source.seam, Seam::Landing);
            assert_eq!(unreadable.said.as_deref(), Some("no route"));
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

/// Each check that the channel's own move counted holds, whatever the
/// landing can be asked.
#[test]
fn a_named_version_that_the_channels_move_counted_answers_as_last_fetched() {
    let world = declaring(&["shop"]);
    published(&world, &[LOAD]);
    let pass = passed(&world, LOAD);
    // A move of `beta` that counts took it to the version first.
    for channel in [beta(), live()] {
        moved_by(&world, &channel, world::CHUCK, None, &moved("2.4.0"), &pass);
    }
    out_of_reach(&world);
    let answer = named(&world).unwrap();
    assert_eq!(each(&answer), [(words(LOAD, "passed by ci"), None)]);
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

/// A head that no one the policy names signed counts no pass, so the
/// failure beside it stands, as status shows it
/// (offering-is-never-trusting).
#[test]
fn a_named_version_counts_no_pass_that_a_forged_head_names() {
    let world = shop(&[LOAD]);
    let pass = passed(&world, LOAD);
    moved_by(&world, &live(), "stranger", None, &moved("2.4.0"), &pass);
    failed(&world, LOAD);
    let answer = named(&world).unwrap();
    assert_eq!(each(&answer), [(words(LOAD, "failed by ci"), None)]);
}

// Requirement: The answer gives each check and what the landing said

/// What the landing says of a run changes no standing: the check whose
/// signer expired stays missing beside the landing's own pass.
#[test]
fn a_named_version_stays_without_a_check_that_the_landing_says_passed() {
    let world = shop(&[ACCESSIBILITY]);
    passed(&world, ACCESSIBILITY);
    world.fakes.signer.expire(&SignerId::new(CI));
    let check = Check::new(ACCESSIBILITY);
    world.fakes.landing.asked(&check, AskState::Passed);
    let answer = named(&world).unwrap();
    let expired = "missing (counted from ci; ci passed it, and its identity has expired)";
    assert_eq!(
        each(&answer),
        [(words(ACCESSIBILITY, expired), Some(AskState::Passed))]
    );
}

// Requirement: A landing that cannot run a check refuses

#[test]
fn a_named_version_is_refused_as_the_landing_refuses_the_ask() {
    let world = shop(&[LOAD, ACCESSIBILITY]);
    passed(&world, LOAD);
    let landing = &world.fakes.landing;
    landing.refuse_asks(NoAsk::Refused, Some("no task of it is shop:accessibility"));
    match named(&world) {
        Err(SeamError::Refused(refused)) => {
            assert_eq!(
                refused.why,
                Why::NotAsked {
                    revision: world.head.clone(),
                    checks: vec![Check::new(ACCESSIBILITY)],
                    because: NoAsk::Refused,
                }
            );
            assert_eq!(refused.source.seam, Seam::Landing);
            assert_eq!(
                refused.said.as_deref(),
                Some("no task of it is shop:accessibility")
            );
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

// Requirement: What is due is the newest version

/// The version whose checks status shows for `channel`, or its answer.
fn shown(world: &World, channel: &ChannelId) -> SeamResult<Version> {
    let overview = status::asked(world, &status::ask(world));
    let checks = status::channels_of(&overview)
        .iter()
        .find(|c| c.declared.channel == *channel)
        .and_then(|c| c.checks.clone())
        .expect("status shows the channel's checks");
    checks.map(|checks| checks.version)
}

#[test]
fn what_is_due_is_the_newest_version_that_beta_moved_to() {
    let world = shop(&[LOAD]);
    let answer = due(&world).unwrap();
    assert_eq!(answer.version, Version::new("2.4.0"));
    assert_eq!(shown(&world, &live()), Ok(answer.version));
    assert_eq!(asks(&world), one_ask(&world, &[LOAD]));
}

#[test]
fn what_is_due_stays_the_newest_once_beta_moved_back() {
    let world = declaring(&["shop"]);
    published(&world, &[LOAD]);
    status::promoted(&world, &beta(), &["2.3.0", "2.4.0", "2.3.0"]);
    let answer = due(&world).unwrap();
    assert_eq!(answer.version, Version::new("2.4.0"));
    assert_eq!(shown(&world, &live()), Ok(answer.version));
}

#[test]
fn what_is_due_is_absent_naming_beta_where_it_is_empty() {
    let world = declaring(&["shop"]);
    published(&world, &[LOAD]);
    let answer = due(&world);
    assert_eq!(
        shown(&world, &live()).unwrap_err(),
        answer.clone().unwrap_err()
    );
    absent_naming(answer, &["beta"]);
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

#[test]
fn what_is_due_on_a_channel_bound_to_none_is_the_newest_published() {
    let world = declaring(&["shop"]);
    requires(&world, &live(), None, &[LOAD]);
    absent_naming(due(&world), &["shop"]);
    recorded(&world, "shop", "2.10.0", &world.head);
    recorded(&world, "shop", "2.9.0", &world.start);
    let answer = due(&world).unwrap();
    assert_eq!(answer.version, Version::new("2.10.0"));
    assert_eq!(shown(&world, &live()), Ok(answer.version));
}

#[test]
fn what_is_due_is_never_a_bolts_version() {
    let world = declaring(&["shop"]);
    requires(&world, &live(), None, &[LOAD]);
    recorded(&world, "shop", "2.4.0-alpha.1", &world.head);
    for bolts in ["2.4.0-bolt.x.1", "2.5.0-bolt.x.1"] {
        recorded(&world, "shop", bolts, &world.start);
        let answer = due(&world).unwrap();
        assert_eq!(answer.version, Version::new("2.4.0-alpha.1"), "{bolts}");
        assert_eq!(shown(&world, &live()), Ok(answer.version), "{bolts}");
    }
}

#[test]
fn what_is_due_takes_the_component_named_where_several_are_declared() {
    let world = declaring(&["shop", "site"]);
    published(&world, &[LOAD]);
    status::promoted(&world, &beta(), &["2.4.0"]);
    requires(&world, &of("site", "live"), None, &[ACCESSIBILITY]);
    recorded(&world, "site", "1.0.0", &world.start);
    assert!(matches!(due(&world), Err(SeamError::Refused(_))));
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
    for (component, version) in [("shop", "2.4.0"), ("site", "1.0.0")] {
        let answer = asked(&world, &ask(Some(component), "live", Which::Due)).unwrap();
        assert_eq!(answer.version, Version::new(version));
        assert_eq!(shown(&world, &of(component, "live")), Ok(answer.version));
    }
}

// Requirement: What is due asks for nothing after a failure

#[test]
fn what_is_due_and_failed_a_check_is_asked_for_nothing() {
    let world = shop(&[LOAD, ACCESSIBILITY]);
    failed(&world, LOAD);
    let answer = due(&world).unwrap();
    assert_eq!(
        each(&answer),
        [
            (words(LOAD, "failed by ci"), None),
            (missing(ACCESSIBILITY), None),
        ]
    );
    assert_eq!(shown(&world, &live()), Ok(answer.version));
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());
}

#[test]
fn what_is_due_is_asked_for_nothing_once_every_check_passed() {
    let world = shop(&[LOAD, ACCESSIBILITY]);
    passed(&world, LOAD);
    due(&world).unwrap();
    assert_eq!(asks(&world), one_ask(&world, &[ACCESSIBILITY]));
    passed(&world, ACCESSIBILITY);
    let again = due(&world).unwrap();
    assert!(again.checks.iter().all(|c| c.asked.is_none()));
    assert_eq!(shown(&world, &live()), Ok(again.version));
    assert_eq!(asks(&world).len(), 1);
}

// Requirement: timber holds no clock for the checks

/// A publish, a follow of it and one on reports, a promote and a status,
/// over a version that lacks a required check, ask the landing to run none.
#[test]
fn only_qualify_asks_the_landing_for_a_check() {
    use crate::follow::on_requirements::{grown, moved_on, stable_on, Held};
    use crate::follow::{followed, AT, GATE};
    use timber_core::{follow_publish, promote, FollowPublish, PromoteAsk, To};

    let (world, _) = grown(0);
    stable_on(&world, vec![from_ci(LOAD)], true);
    let revision = world.next("feat: lib grows again");
    world.made_at(&revision, &["lib-pack", "lib-docs"]);
    let publish = timber_core::Ask {
        revision: revision.clone(),
        signer: SignerId::new(GATE),
        ..world.ask_for("lib")
    };
    let published = world.publish_one(&publish).unwrap();
    let (version, index) = world::version_of(&published);
    let newest = Held {
        version: version.to_string(),
        index: index.clone(),
        revision,
    };
    moved_on(&world, "beta", &newest, AT);
    let (seams, history) = (world.fakes.seams(), world.history());
    let lib = Some(ComponentName::new("lib"));

    let publish = FollowPublish {
        branch: world.main.clone(),
        component: lib.clone(),
        version: version.clone(),
        signer: SignerId::new(GATE),
        at: AT + 10,
    };
    follow_publish(&seams, &history, &publish).unwrap();
    followed(&world, AT + 20).unwrap();
    let move_to = PromoteAsk {
        branch: world.main.clone(),
        component: lib.clone(),
        channel: ChannelName::new("stable"),
        to: To::Version(version.clone()),
        from: None,
        at: AT + 30,
    };
    match promote(&seams, &history, &move_to) {
        Err(SeamError::Refused(refused)) => {
            assert!(
                matches!(refused.why, Why::ChecksWanting { .. }),
                "{refused:?}"
            );
        }
        other => panic!("the promote answered {other:?}, not refused"),
    }
    let shown = shown(&world, &of("lib", "stable")).unwrap();
    assert_eq!(asks(&world), Vec::<serde_json::Value>::new());

    let due = ask(Some("lib"), "stable", Which::Due);
    let answer = qualify(&seams, &history, &due).unwrap();
    assert_eq!(answer.version, shown);
    assert_eq!(asks(&world).len(), 1);
}
