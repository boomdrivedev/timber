//! A publish of a branch over the fakes and a shared history: the newest
//! landing published, and then the policy's moves, each an act of its own.
//! What a publish and a move do is their own tests'; these hold what the one
//! command makes of them, a start again at one commit among it.

use std::cell::{Cell, RefCell};

use timber_core::release::{run, Acting, Caller, Follow, Followed, ReleaseAsk, Released};
use timber_core::{answer_json, After, PromoteAsk, Promoted, Published, To};
use timber_seams::{
    channel_name, Act, Approvers, Audience, Branch, ChannelId, ChannelName, Claim, ComponentName,
    Digest, DriveStore, Landing, Outcome, Promotion, Publish, Report, Required, Revision, Seam,
    SeamError, SeamResult, SignerId, Source, Store, Version, Why, BOUND,
};

use crate::follow::on_publish::{follows, host, of};
use crate::world::{self, build_of, output, version_of, World, HOST};

/// The landing's own words, carried verbatim
/// (absent-refused-and-unreadable-are-three-answers).
const WORDS: &str = "ssh: connect to host git.acme.example port 22: Operation timed out";

/// A caller that notes each act that it is asked before, with how many moves
/// `beta` of `lib` had and how many versions were recorded then, and refuses
/// the act that `refuses` names.
struct Noting<'a> {
    world: &'a World,
    asked: RefCell<Vec<(String, usize, usize)>>,
    refuses: Option<&'static str>,
    clock: Cell<u64>,
    /// The revision whose policy each move was asked under.
    policies: RefCell<Vec<Revision>>,
}

impl<'a> Noting<'a> {
    fn over(world: &'a World) -> Noting<'a> {
        Noting {
            world,
            asked: RefCell::default(),
            refuses: None,
            clock: Cell::new(timber_fakes::NOW),
            policies: RefCell::default(),
        }
    }

    fn acts(&self) -> Vec<String> {
        let asked = self.asked.borrow();
        asked.iter().map(|(act, ..)| act.clone()).collect()
    }
}

impl Caller for Noting<'_> {
    fn now(&self) -> u64 {
        self.clock.set(self.clock.get() + 1);
        self.clock.get()
    }

    fn before(&self, act: Acting<'_>) -> SeamResult<()> {
        let act = match act {
            Acting::Publish(revision) => format!("publish {revision}"),
            Acting::Move {
                policy_at,
                component,
                version,
            } => {
                self.policies.borrow_mut().push(policy_at.clone());
                format!(
                    "move {} {}",
                    component.map_or("none", ComponentName::as_str),
                    version.map_or("none", Version::as_str)
                )
            }
        };
        let refused = self.refuses.is_some_and(|start| act.starts_with(start));
        let recorded = recorded(self.world).len();
        let moves = chain(self.world).len();
        self.asked.borrow_mut().push((act, moves, recorded));
        if refused {
            return Err(SeamError::refused(
                &Source::new(Seam::Policy, BOUND),
                Why::Said,
                Some("no landing gives it".into()),
            ));
        }
        Ok(())
    }
}

/// Each publish that the drive store holds; none where it answers absent, as
/// it does until a first one is recorded.
fn recorded(world: &World) -> Vec<Publish> {
    match world.fakes.drive_store.published(None) {
        Err(SeamError::Absent(_)) => Vec::new(),
        held => held.unwrap(),
    }
}

fn lib() -> ComponentName {
    ComponentName::new("lib")
}

fn beta() -> ChannelId {
    of("lib", "beta")
}

/// Each move that `beta`'s chain holds, in order.
fn chain(world: &World) -> Vec<Promotion> {
    let claims = world.fakes.drive_store.chain(&beta()).map(|c| c.claims);
    let claims = claims.unwrap_or_default();
    let promotion = |envelope| Promotion::of(&Claim::from_envelope(envelope)?);
    claims.iter().filter_map(promotion).collect()
}

/// The world, `beta` of `lib` following each publish, promoted by the host.
fn beta_world() -> World {
    let world = World::new();
    follows(&world, &beta(), false, vec![], vec![host()]);
    world
}

fn asked(world: &World, branch: &str) -> ReleaseAsk {
    let ask = world.ask();
    ReleaseAsk {
        branch: Branch::new(branch),
        component: None,
        signer: SignerId::new(HOST),
        store: ask.store,
        tree: ask.tree,
        drive: None,
        fresh_mark: ask.fresh_mark,
        visibility: ask.visibility,
    }
}

fn released_by(world: &World, caller: &Noting<'_>) -> Released {
    let ask = asked(world, "main");
    run(&world.fakes.seams(), &world.history(), &ask, caller)
}

fn released(world: &World) -> Released {
    released_by(world, &Noting::over(world))
}

/// `component`'s answer of the publish.
fn answer<'r>(released: &'r Released, component: &str) -> &'r SeamResult<Published> {
    let publish = released.publish.as_ref().expect("the publish answered");
    let mut components = publish.components.iter();
    let found = components.find(|(name, _)| name.as_str() == component);
    &found.expect("the component is answered").1
}

/// Whose moves were asked for, and to which version, in order.
fn asked_for(follow: &[Follow]) -> Vec<(Option<&str>, Option<&str>)> {
    follow
        .iter()
        .map(|one| {
            (
                one.component.as_ref().map(ComponentName::as_str),
                one.version.as_ref().map(Version::as_str),
            )
        })
        .collect()
}

/// `channel`'s answer of the first move, which names a version; none where
/// the answer leaves the channel out.
fn on_version<'r>(released: &'r Released, channel: &ChannelId) -> Option<&'r SeamResult<After>> {
    match &released
        .follow
        .first()
        .expect("a move was asked for")
        .answer
    {
        Ok(Followed::Publish(publish)) => {
            let mut channels = publish.channels.iter();
            channels.find(|(c, _)| c == channel).map(|(_, a)| a)
        }
        other => panic!("the first move is not on a version: {other:?}"),
    }
}

fn moved(answer: Option<&SeamResult<After>>) -> bool {
    matches!(answer, Some(Ok(After::Promoted(Promoted::Moved { .. }))))
}

/// `beta`'s index in the store.
fn named(world: &World) -> Option<Digest> {
    world.fakes.store.resolve(&channel_name(&beta())).ok()
}

// Requirement: A publish with no revision takes the newest merged commit

#[test]
fn release_takes_the_newest_landing_and_the_changes_of_each_before_it() {
    let world = beta_world();
    let newest = world.next("fix: lib holds");
    let released = released(&world);
    let Ok(Published::Version {
        revision, notes, ..
    }) = answer(&released, "lib")
    else {
        panic!("lib was not published: {released:?}")
    };
    assert_eq!(*revision, newest);
    let notes = &notes.as_ref().unwrap().text;
    assert!(notes.contains("lib grows"), "{notes}");
    assert!(notes.contains("lib holds"), "{notes}");
}

/// A page of documents merged after `lib`'s change, whose own start never ran:
/// the version is the change's, and `beta` moves to it.
#[test]
fn release_after_a_page_publishes_the_change_before_it_and_moves_its_channel() {
    let world = beta_world();
    world.next_touching("docs: a page", &["docs"]);
    let released = released(&world);
    let Ok(Published::Version { revision, .. }) = answer(&released, "lib") else {
        panic!("lib was not published: {released:?}")
    };
    assert_eq!(*revision, world.head);
    assert!(moved(on_version(&released, &beta())), "{released:?}");
}

#[test]
fn release_of_a_landing_as_last_fetched_is_unreadable_in_its_words() {
    let world = beta_world();
    world.fakes.landing.newest().unwrap();
    world.fakes.landing.unreachable(WORDS);
    let caller = Noting::over(&world);
    let released = released_by(&world, &caller);
    let Err(SeamError::Unreadable(not)) = &released.publish else {
        panic!("not unreadable: {released:?}")
    };
    assert_eq!(not.source.seam, Seam::Landing);
    assert_eq!(not.said.as_deref(), Some(WORDS));
    assert!(not.what.contains("the newest landing of main"), "{not:?}");
    let unknown = "a newer one may have landed, whose policy is not known here";
    assert!(not.what.contains(unknown), "{not:?}");
    assert_eq!(released.follow, []);
    assert_eq!(caller.acts(), [""; 0], "an act was begun");
    assert_eq!(recorded(&world), []);
}

#[test]
fn release_of_a_branch_with_no_landing_is_absent_naming_it() {
    let world = beta_world();
    let ask = asked(&world, "bolt/x");
    let caller = Noting::over(&world);
    let released = run(&world.fakes.seams(), &world.history(), &ask, &caller);
    let Err(SeamError::Absent(not)) = &released.publish else {
        panic!("not absent: {released:?}")
    };
    assert!(not.what.contains("bolt/x"), "{not:?}");
    assert_eq!(released.follow, []);
}

// Requirement: A publish with no revision then makes the policy's moves

/// Each act in its order, `beta` moved only once the publish is recorded.
#[test]
fn release_moves_the_channel_once_the_publish_is_recorded() {
    let world = beta_world();
    let caller = Noting::over(&world);
    let released = released_by(&world, &caller);
    let (version, index) = version_of(answer(&released, "lib").as_ref().unwrap());
    assert_eq!(version.as_str(), "0.2.0");
    assert!(moved(on_version(&released, &beta())), "{released:?}");
    assert_eq!(named(&world).as_ref(), Some(index));

    let publish = format!("publish {}", world.head);
    let acts: Vec<(&str, usize, usize)> = vec![
        (&publish, 0, 0),
        ("move lib 0.2.0", 0, 1),
        ("move lib none", 1, 1),
        ("move web none", 1, 1),
    ];
    let noted = caller.asked.borrow();
    let noted: Vec<_> = noted.iter().map(|(a, m, r)| (a.as_str(), *m, *r)).collect();
    assert_eq!(noted, acts);
    let [promotion] = <[_; 1]>::try_from(chain(&world)).unwrap();
    assert!(
        promotion.at > timber_fakes::NOW + 1,
        "the move is dated as the publish"
    );
}

#[test]
fn release_of_one_component_moves_its_channels_alone() {
    let world = beta_world();
    let ask = ReleaseAsk {
        component: Some(lib()),
        ..asked(&world, "main")
    };
    let caller = Noting::over(&world);
    let released = run(&world.fakes.seams(), &world.history(), &ask, &caller);
    let lib = Some("lib");
    let moves = [(lib, Some("0.2.0")), (lib, None)];
    assert_eq!(asked_for(&released.follow), moves);
}

/// The first start's move fails after its publish; the next, at the same
/// commit, offers nothing new and makes it.
#[test]
fn release_started_again_makes_the_move_that_failed() {
    let world = beta_world();
    let failing = Noting {
        refuses: Some("move lib 0.2.0"),
        ..Noting::over(&world)
    };
    let first = released_by(&world, &failing);
    assert!(first.follow[0].answer.is_err(), "{first:?}");
    assert_eq!(chain(&world), []);
    let acts = failing.acts();
    assert!(acts.contains(&"move web none".to_string()), "{acts:?}");

    let second = released(&world);
    assert_eq!(answer(&second, "lib"), answer(&first, "lib"));
    assert_eq!(recorded(&world).len(), 1);
    assert!(moved(on_version(&second, &beta())), "{second:?}");
    let (_, index) = version_of(answer(&second, "lib").as_ref().unwrap());
    assert_eq!(named(&world).as_ref(), Some(index));
}

/// A component that a later landing touched and left as its newest tag has
/// it, whose move to that version failed.
#[test]
fn release_with_each_component_unchanged_makes_the_move_that_failed() {
    let world = beta_world();
    let failing = Noting {
        refuses: Some("move lib 0.2.0"),
        ..Noting::over(&world)
    };
    released_by(&world, &failing);
    world.next("chore: lib tries a word");
    world.next("feat: lib grows");

    let released = released(&world);
    let last = Some("lib-v0.2.0".to_string());
    assert_eq!(
        *answer(&released, "lib"),
        Ok(Published::Unchanged {
            component: lib(),
            last
        })
    );
    assert!(moved(on_version(&released, &beta())), "{released:?}");
}

#[test]
fn release_started_twice_publishes_and_moves_once() {
    let world = beta_world();
    let first = released(&world);
    let tags = world.shared.tags(None);
    let second = released(&world);
    assert_eq!(answer(&second, "lib"), answer(&first, "lib"));
    let there = on_version(&second, &beta());
    assert!(
        matches!(there, Some(Ok(After::Promoted(Promoted::There { .. })))),
        "{second:?}"
    );
    assert_eq!(world.shared.tags(None), tags);
    assert_eq!(recorded(&world).len(), 1);
    assert_eq!(chain(&world).len(), 1);
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
}

/// A clock starts the publish again after a person moved `beta` back.
#[test]
fn release_started_again_undoes_no_persons_move() {
    let world = beta_world();
    released(&world);
    world.next("feat: lib grows again");
    released(&world);
    world.fakes.policy.require(
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![host()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    let back = world.chuck_moves(&PromoteAsk {
        branch: Branch::new("main"),
        component: Some(lib()),
        channel: ChannelName::new("beta"),
        to: To::Back,
        from: None,
        at: timber_fakes::NOW + 100,
    });
    assert!(back.is_ok(), "{back:?}");
    let before = chain(&world);
    assert_eq!(before.last().unwrap().to.version.as_str(), "0.2.0");

    let again = released(&world);
    let (version, _) = version_of(answer(&again, "lib").as_ref().unwrap());
    assert_eq!(version.as_str(), "0.3.0");
    assert_eq!(on_version(&again, &beta()), None);
    assert_eq!(chain(&world), before);
}

// Requirement: The moves of a publish are made by the newest landing's policy

/// One landing more, `subject`, that the checkout's `main` does not hold.
fn behind(world: &World, subject: &str) -> Revision {
    let newest = world.next(subject);
    world
        .repo
        .update_ref("refs/heads/main", world.head.as_str());
    assert_eq!(world.repo.head(), world.head, "the checkout is not behind");
    newest
}

/// The older policy lets the host move `beta`, and the newest does not.
#[test]
fn release_behind_a_landing_that_forbids_the_move_moves_nothing() {
    let world = beta_world();
    let newest = behind(&world, "feat: lib grows again");
    let mut other = host();
    other.id = SignerId::new("another");
    world.fakes.policy.require_at(
        &newest,
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![other.clone()],
            approvers: Approvers::NoneNamed(vec![other]),
        },
    );
    let released = released(&world);
    let Ok(Published::Version { revision, .. }) = answer(&released, "lib") else {
        panic!("lib was not published: {released:?}")
    };
    assert_eq!(*revision, newest);
    let refused = on_version(&released, &beta());
    assert!(
        matches!(refused, Some(Err(SeamError::Refused(_)))),
        "{released:?}"
    );
    assert_eq!(chain(&world), []);
    assert_eq!(named(&world), None);
    let refusals = world.fakes.drive_store.refusals_recorded();
    let [refusal] = <[_; 1]>::try_from(refusals).unwrap();
    assert_eq!(
        (refusal.act, refusal.revision),
        (Act::Promote, Some(newest))
    );
}

/// The same policy at both landings: the move is made, and names the newest
/// as the revision that its policy was read at.
#[test]
fn release_behind_a_landing_of_the_same_policy_moves_by_the_newest() {
    let world = beta_world();
    let newest = behind(&world, "feat: lib grows again");
    let caller = Noting::over(&world);
    let released = released_by(&world, &caller);
    assert!(moved(on_version(&released, &beta())), "{released:?}");
    let [promotion] = <[_; 1]>::try_from(chain(&world)).unwrap();
    assert_eq!(promotion.policy.revision, newest);
    let policies = caller.policies.borrow();
    assert!(!policies.is_empty());
    assert!(policies.iter().all(|at| *at == newest), "{policies:?}");
    assert_eq!(world.repo.head(), world.head, "the checkout was moved");
}

// Requirement: A publish that can't know the newest landing moves nothing

/// The landing answers from its copy, so the checkout can't know whether it is
/// behind.
#[test]
fn release_behind_and_out_of_reach_of_the_remote_moves_nothing() {
    let world = beta_world();
    behind(&world, "feat: lib grows again");
    world.fakes.landing.newest().unwrap();
    world.fakes.landing.unreachable(WORDS);
    let released = released(&world);
    let Err(SeamError::Unreadable(not)) = &released.publish else {
        panic!("not unreadable: {released:?}")
    };
    assert_eq!(not.said.as_deref(), Some(WORDS));
    assert_eq!(released.follow, []);
    assert_eq!(recorded(&world), []);
    assert_eq!(chain(&world), []);
}

/// The landing answers as its newest a landing that lacks what the checkout's
/// `main` landed.
#[test]
fn release_whose_newest_landing_lacks_the_checkouts_is_refused_saying_what_to_do() {
    let world = beta_world();
    world.fakes.landing.land(&world.main, &world.start);
    let caller = Noting::over(&world);
    let released = released_by(&world, &caller);
    let Err(SeamError::Refused(not)) = &released.publish else {
        panic!("not refused: {released:?}")
    };
    let said = not.said.as_deref().unwrap_or_default();
    for words in [
        world.head.as_str(),
        world.start.as_str(),
        "bring the checkout's main to the landing's",
    ] {
        assert!(said.contains(words), "{words} is not in {said}");
    }
    assert_eq!(released.follow, []);
    assert_eq!(caller.acts(), [""; 0], "an act was begun");
    assert_eq!(recorded(&world), []);
}

// Requirement: The moves of a publish are made beside its answer

#[test]
fn release_of_one_component_refused_moves_the_other_alone() {
    let world = beta_world();
    let revision = world.next_touching("feat: both grow", &["crates/lib", "site"]);
    world.fakes.build.made(
        &revision,
        &output("site"),
        Report {
            build: build_of("site", &revision),
            outcome: Outcome::Fail,
            files: vec![],
        },
    );
    let released = released(&world);
    assert!(answer(&released, "lib").is_ok(), "{released:?}");
    assert!(answer(&released, "web").is_err(), "{released:?}");
    let (lib, web) = (Some("lib"), Some("web"));
    let moves = [(lib, Some("0.2.0")), (lib, None), (web, None)];
    assert_eq!(asked_for(&released.follow), moves);
    assert!(moved(on_version(&released, &beta())), "{released:?}");

    let json = serde_json::to_value(&released).unwrap();
    assert_eq!(json["publish"], answer_json(&released.publish));
    let follow = json["follow"].as_array().unwrap();
    assert_eq!(follow.len(), 3);
    assert_eq!(follow[0]["answer"], "ok");
    assert_eq!(follow[0]["component"], "lib");
    assert_eq!(follow[0]["version"], "0.2.0");
    assert_eq!(follow[0]["value"]["channels"][0]["answer"], "ok");
    assert_eq!(follow[2]["component"], "web");
    assert_eq!(follow[2].get("version"), None);
}

/// The branch's head is a commit that nobody landed: its policy judges no
/// move, so nothing is published either.
#[test]
fn release_of_a_head_that_did_not_land_is_refused_and_moves_nothing() {
    let world = beta_world();
    let head: Revision = world.repo.touch("feat: lib by hand", &["crates/lib"]);
    let caller = Noting::over(&world);
    let released = released_by(&world, &caller);
    assert!(
        matches!(released.publish, Err(SeamError::Refused(_))),
        "{released:?}"
    );
    assert_eq!(released.follow, []);
    assert_eq!(caller.acts(), [""; 0], "an act was begun");
    let refusals = world.fakes.drive_store.refusals_recorded();
    let [refused] = <[_; 1]>::try_from(refusals).unwrap();
    assert_eq!((refused.act, refused.revision), (Act::Publish, Some(head)));
    let json = serde_json::to_value(&released).unwrap();
    assert_eq!(json["publish"]["error"]["kind"], "refused");
    assert_eq!(json["follow"], serde_json::json!([]));
}

#[test]
fn release_that_its_caller_refuses_publishes_and_moves_nothing() {
    let world = beta_world();
    let refusing = Noting {
        refuses: Some("publish"),
        ..Noting::over(&world)
    };
    let released = released_by(&world, &refusing);
    assert!(released.publish.is_err(), "{released:?}");
    assert_eq!(released.follow, []);
    assert_eq!(recorded(&world), []);
    assert_eq!(chain(&world), []);
}
