//! What this host keeps of the versions it published, and status answered
//! from it alone; and beside it every channel the policy declares, read
//! from its chain alone.

use crate::common;
use crate::world;
use std::fs;

use crate::world::World;
use timber_core::{
    overview, row, status, Ask, Channel, ChannelStatus, Head, HeadAt, History, InstallationCounts,
    Logged, Noted, Overview, OverviewAsk, Published, RepositoryName, RunsOn, Shown, StatusAsk,
    LOCAL, NOTES,
};
use timber_fakes::form::signed_in;
use timber_fakes::{DriveStoreOp, FakeSigner, Fault, Form, LandingOp, StoreOp, Times, NOW};
use timber_seams::{
    AppliedBy, Approvers, Audience, Branch, ChannelId, ChannelName, ComponentName, Digest,
    DriveStore, Envelope, Held, Manifest, Moved, Outcome, Promotion, PromotionPolicy, Publish,
    Read, Record, Required, Revision, Satisfied, Seam, SeamError, SeamResult, SetupName, Signer,
    SignerId, Source, Store, TargetProfile, Version, Why,
};

pub(crate) fn entry(component: &str, version: &str, revision: &str) -> Publish {
    Publish {
        component: ComponentName::new(component),
        version: Version::new(version),
        tag: format!("{component}-v{version}"),
        revision: Revision::new(revision),
        branch: Branch::new("main"),
        index: Digest::of(version.as_bytes()),
        store: world::store(),
        notes: None,
        link: None,
    }
}

fn published(world: &World) -> (Version, Digest) {
    let answer = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { version, index, .. } = answer else {
        panic!("{answer:?}")
    };
    (version, index)
}

/// The bytes of the notes the index at `index` names, as the fake store
/// holds them, as text.
fn notes_held(world: &World, index: &Digest) -> String {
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
    String::from_utf8(bytes.clone()).unwrap()
}

// Requirement: The host keeps which versions it published from which revisions

/// The publishes the drive store holds, every component's.
fn held(world: &World) -> Vec<Publish> {
    world.fakes.drive_store.published(None).unwrap()
}

/// `publish` recorded through the drive store.
fn kept(world: &World, publish: Publish) {
    world
        .fakes
        .drive_store
        .record(&Record::Publish(publish))
        .unwrap();
}

#[test]
fn a_publish_before_notes_reads_back_naming_none_and_is_held_once() {
    let world = World::new();
    world::published_before_notes(&world);
    let before = held(&world);
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].notes, None);
    let again = world.publish_one(&world.ask_for("lib")).unwrap();
    assert!(
        matches!(&again, Published::Version { notes: None, .. }),
        "{again:?}"
    );
    assert_eq!(held(&world), before);
}

#[test]
fn two_worktrees_of_one_repository_read_one_record() {
    let world = World::new();
    let other = world.fixture.path("other");
    world.repo.worktree("elsewhere", &other);
    let (version, _) = published(&world);
    let there = History::open(&other).unwrap();
    let answer = status(&world.fakes.drive_store, &there, &StatusAsk::default()).unwrap();
    assert_eq!(answer.components[0].versions[0].entry.version, version);
}

// Requirement: Status shows each version's notes from git

#[test]
fn a_version_with_no_notes_shows_none_and_one_whose_commit_is_gone_shows_them_unreadable() {
    let world = World::new();
    kept(&world, entry("lib", "0.1.0", world.start.as_str()));
    let gone = Revision::new("4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c");
    let lost = Publish {
        notes: Some(Noted {
            last: Some("web-v0.1.0".into()),
            commits: vec![world.start.clone(), gone.clone()],
        }),
        ..entry("web", "0.2.0", world.start.as_str())
    };
    kept(&world, lost.clone());

    let answer = status(
        &world.fakes.drive_store,
        &world.history(),
        &StatusAsk::default(),
    )
    .unwrap();
    let shown: Vec<&Shown> = answer
        .components
        .iter()
        .flat_map(|c| c.versions.iter())
        .collect();
    assert_eq!(shown.len(), 2, "{answer:?}");
    assert_eq!(shown[0].entry, entry("lib", "0.1.0", world.start.as_str()));
    assert_eq!(shown[0].notes, None);
    assert_eq!(shown[1].entry, lost);
    let Some(Err(SeamError::Unreadable(u))) = &shown[1].notes else {
        panic!(
            "notes rendered from a commit the history lacks: {:?}",
            shown[1]
        )
    };
    assert!(u.what.contains(gone.as_str()), "{u:?}");
    assert!(u.said.as_deref().unwrap().contains(gone.as_str()), "{u:?}");

    let json = serde_json::to_value(&answer).unwrap();
    let versions: Vec<&serde_json::Value> = json["components"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["versions"].as_array().unwrap())
        .collect();
    assert!(versions[0].get("notes").is_none(), "{json}");
    assert_eq!(versions[1]["notes"]["answer"], "unreadable", "{json}");
    assert_eq!(versions[1]["revision"], world.start.as_str());
}

#[test]
fn status_for_one_revision_answers_the_versions_it_became_and_no_other() {
    let world = World::new();
    kept(&world, entry("lib", "0.1.0", world.start.as_str()));
    kept(&world, entry("web", "0.1.0", world.start.as_str()));
    published(&world);
    let at_start = status(
        &world.fakes.drive_store,
        &world.history(),
        &StatusAsk {
            component: None,
            revision: Some(world.start.clone()),
        },
    )
    .unwrap();
    let versions: Vec<(&str, &str)> = at_start
        .components
        .iter()
        .flat_map(|c| c.versions.iter())
        .map(|s| (s.entry.component.as_str(), s.entry.version.as_str()))
        .collect();
    assert_eq!(versions, [("lib", "0.1.0"), ("web", "0.1.0")]);
    let at_head = status(
        &world.fakes.drive_store,
        &world.history(),
        &StatusAsk {
            component: None,
            revision: Some(world.head.clone()),
        },
    )
    .unwrap();
    assert_eq!(at_head.components.len(), 1);
    assert_eq!(at_head.components[0].versions.len(), 1);
    assert_eq!(
        at_head.components[0].versions[0].entry.version.as_str(),
        "0.2.0"
    );
}

#[test]
fn versions_are_ordered_by_the_version_rules() {
    let world = World::new();
    for version in ["1.10.0", "1.9.0", "1.10.0-pre.2", "1.2.0"] {
        kept(&world, entry("lib", version, "4f2a9c1"));
    }
    let answer = status(
        &world.fakes.drive_store,
        &world.history(),
        &StatusAsk::default(),
    )
    .unwrap();
    let order: Vec<&str> = answer.components[0]
        .versions
        .iter()
        .map(|s| s.entry.version.as_str())
        .collect();
    assert_eq!(order, ["1.2.0", "1.9.0", "1.10.0-pre.2", "1.10.0"]);
}

// Requirement: Status shows every channel the policy declares

/// The moment every promotion here was made at.
const AT: u64 = 1_793_000_000;

/// The channel `name` of `component`, as the world declares components
/// (a-channel-is-its-component-and-its-name).
fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

fn beta() -> ChannelId {
    of("lib", "beta")
}

fn stable() -> ChannelId {
    of("lib", "stable")
}

/// `channel` declared at every revision, bound to `bound_to` where it
/// names one.
fn declare(world: &World, channel: &ChannelId, bound_to: Option<&str>) {
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: bound_to.map(ChannelName::new),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
}

pub(crate) fn moved(version: &str) -> Moved {
    Moved {
        version: Version::new(version),
        index: Digest::of(format!("{version}'s index").as_bytes()),
    }
}

/// A promotion of `channel` to the version and index `to`, from `from`,
/// after the claim `predecessor`, signed by the gate as the fake signer
/// signs.
fn sealed_to(
    world: &World,
    channel: &ChannelId,
    to: &Moved,
    from: Option<&Moved>,
    predecessor: Option<&Digest>,
    at: u64,
) -> (Promotion, Envelope) {
    let promotion = Promotion {
        channel: channel.name.clone(),
        component: channel.component_name(),
        to: to.clone(),
        from: from.cloned(),
        predecessor: predecessor.cloned(),
        asked_by: Some(SignerId::new("gate")),
        asker: None,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: world.head.clone(),
            claims: vec![Digest::of(b"acceptance")],
        },
        at,
    };
    let gate = FakeSigner::new();
    gate.hold(&SignerId::new("gate"));
    let envelope = gate
        .sign(
            &promotion.claim(world.start.clone()),
            &SignerId::new("gate"),
        )
        .unwrap();
    (promotion, envelope)
}

/// `channel` promoted in the fake drive store to each version in turn, each
/// from the one before: every promotion with its envelope's digest.
pub(crate) fn promoted(
    world: &World,
    channel: &ChannelId,
    versions: &[&str],
) -> Vec<(Digest, Promotion)> {
    let moves: Vec<Moved> = versions.iter().map(|v| moved(v)).collect();
    promoted_to(world, channel, &moves)
}

/// `channel` promoted in the fake drive store to each version and index in
/// turn, each from the one before: every promotion with its envelope's
/// digest.
fn promoted_to(world: &World, channel: &ChannelId, moves: &[Moved]) -> Vec<(Digest, Promotion)> {
    let mut chain: Vec<(Digest, Promotion)> = Vec::new();
    for (i, to) in moves.iter().enumerate() {
        let from = i.checked_sub(1).map(|j| &moves[j]);
        let predecessor = chain.last().map(|(d, _)| d.clone());
        let (promotion, envelope) = sealed_to(
            world,
            channel,
            to,
            from,
            predecessor.as_ref(),
            AT + i as u64,
        );
        let digest = world
            .fakes
            .drive_store
            .append(channel, &envelope, predecessor.as_ref())
            .unwrap();
        chain.push((digest, promotion));
    }
    chain
}

pub(crate) fn ask(world: &World) -> OverviewAsk {
    OverviewAsk {
        branch: world.main.clone(),
        component: None,
        revision: None,
        at: AT + 100,
    }
}

pub(crate) fn asked(world: &World, ask: &OverviewAsk) -> Overview {
    let history = world.history();
    overview(&world.fakes.seams(), &history, ask)
}

pub(crate) fn channels_of(overview: &Overview) -> &[ChannelStatus] {
    match &overview.channels {
        Ok(channels) => &channels.channels,
        Err(not) => panic!("the channels answered {not:?}"),
    }
}

#[test]
fn every_channel_is_at_its_version_or_empty_with_the_chain_that_put_it_there() {
    let world = World::new();
    declare(&world, &beta(), None);
    declare(&world, &stable(), Some("beta"));
    let chain = promoted(&world, &stable(), &["0.1.0", "0.2.0"]);

    let answer = asked(&world, &ask(&world));
    assert_eq!(answer.branch, world.main);
    assert_eq!(answer.asked_at, AT + 100);
    assert_eq!(
        answer.channels.as_ref().map(|c| &c.revision),
        Ok(&world.head)
    );
    let channels = channels_of(&answer);
    let names: Vec<&str> = channels.iter().map(|c| c.name().as_str()).collect();
    assert_eq!(names, ["beta", "stable"]);
    assert_eq!(
        channels[0].declared.channel.component_name(),
        ComponentName::new("lib")
    );
    assert_eq!(channels[0].declared.policy, PromotionPolicy::Manual);
    assert_eq!(channels[0].declared.bound_to, None);
    assert_eq!(channels[0].at, Ok(Channel::Empty { read: Read::Source }));
    assert_eq!(channels[1].declared.policy, PromotionPolicy::Manual);
    assert_eq!(channels[1].declared.bound_channel(), Some(beta()));
    assert_eq!(
        channels[1].at,
        Ok(Channel::At {
            head: chain[1].1.clone(),
            chain: chain.clone(),
            read: Read::Source,
        })
    );

    // A drive store that holds no publish: the record's part is absent, naming
    // the drive store, apart from the channels.
    let Err(SeamError::Absent(a)) = &answer.published else {
        panic!("the record answered {:?}", answer.published)
    };
    assert_eq!(a.source.seam, Seam::DriveStore);

    // Each inner answer is in the one form every surface renders.
    let json = serde_json::to_value(&answer).unwrap();
    assert_eq!(json["asked_at"], AT + 100);
    assert_eq!(json["channels"]["answer"], "ok", "{json}");
    let listed = &json["channels"]["value"]["channels"];
    assert_eq!(listed[0]["channel"]["name"], "beta", "{json}");
    assert_eq!(listed[0]["channel"]["component"], "lib", "{json}");
    assert_eq!(listed[0]["policy"], "manual", "{json}");
    assert!(listed[0].get("bound_to").is_none(), "{json}");
    assert_eq!(listed[0]["at"]["answer"], "ok", "{json}");
    assert_eq!(listed[0]["at"]["value"]["state"], "empty", "{json}");
    assert_eq!(listed[1]["policy"], "manual", "{json}");
    assert_eq!(listed[1]["bound_to"], "beta", "{json}");
    assert_eq!(listed[1]["at"]["value"]["state"], "at", "{json}");
    assert_eq!(listed[1]["at"]["value"]["head"]["to"]["version"], "0.2.0");
    assert_eq!(json["published"]["answer"], "absent", "{json}");
}

/// A person's move whose body names no one who asked: shown by the
/// fingerprint of the key that its signature carries, whatever its envelope
/// calls its signer, and by that name where the signature carries no key;
/// neither a signer nor the keys' seam is asked anything.
#[test]
fn a_persons_move_is_shown_by_the_key_its_signature_carries_and_no_ledger_is_reached() {
    let key = timber_fakes::SoftKey::new(timber_fakes::SoftType::Plain, 7);
    let sig = key.sign("timber-key", b"a move").unwrap();
    let fingerprint = weir_sign::fingerprint(&weir_sign::signing_key(&sig).unwrap());
    for (sig, shown) in [
        (sig.into_bytes(), fingerprint.as_str()),
        (b"no SSH signature".to_vec(), "the envelope's name"),
    ] {
        let world = World::new();
        declare(&world, &stable(), None);
        let promotion = Promotion {
            asked_by: None,
            asker: Some(timber_seams::Asker::Person),
            ..sealed_to(&world, &stable(), &moved("0.1.0"), None, None, AT).0
        };
        let device = FakeSigner::new();
        let name = SignerId::new("the envelope's name");
        device.hold(&name);
        let envelope = device
            .sign(&promotion.claim(world.start.clone()), &name)
            .unwrap()
            .changed(|held| held.signatures[0].sig = sig);
        world
            .fakes
            .drive_store
            .append(&stable(), &envelope, None)
            .unwrap();
        let before = world.fakes.signer.calls().len();

        let answer = asked(&world, &ask(&world));
        let Ok(Channel::At { head, chain, .. }) = &channels_of(&answer)[0].at else {
            panic!("stable answered {:?}", channels_of(&answer)[0].at)
        };
        assert_eq!(head.asked_by, Some(SignerId::new(shown)));
        assert_eq!(chain[0].1.asked_by, Some(SignerId::new(shown)));
        let json = serde_json::to_value(&answer).unwrap();
        assert_eq!(
            json["channels"]["value"]["channels"][0]["at"]["value"]["head"]["asked_by"], shown,
            "{json}"
        );
        assert_eq!(world.fakes.signer.calls().len(), before);
        assert_eq!(world.fakes.keys.calls(), vec![], "status asked a ledger");
    }
}

#[test]
fn a_head_not_landed_refuses_the_channels_and_the_record_still_answers() {
    let world = World::new();
    declare(&world, &beta(), None);
    let (version, _) = published(&world);
    let unlanded = world.repo.touch("feat: lib grows again", &["crates/lib"]);
    let answer = asked(&world, &ask(&world));
    let Err(SeamError::Refused(r)) = &answer.channels else {
        panic!("the channels answered {:?}", answer.channels)
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: world.main.clone(),
            revision: Revision::new(unlanded.as_str()),
        }
    );
    let published = answer.published.as_ref().expect("the record answered");
    assert_eq!(published.components[0].versions[0].entry.version, version);
}

// Requirement: Every reader gets one answer as of when it read

#[test]
fn a_landing_that_cannot_be_read_is_the_channels_unreadable_answer_and_the_rest_still_answers() {
    let world = World::new();
    declare(&world, &stable(), None);
    published(&world);
    promoted(&world, &stable(), &["0.1.0"]);
    let before = asked(&world, &ask(&world));
    assert_eq!(channels_of(&before).len(), 1);
    world.fakes.landing.fault(
        LandingOp::Landed,
        Fault::Unreadable("fatal: unable to access 'https://example.com/o/r.git/'".into()),
        Times::Once,
    );
    let asked_of_drive_store = world.fakes.drive_store.calls().len();

    let answer = asked(&world, &ask(&world));
    let Err(SeamError::Unreadable(u)) = &answer.channels else {
        panic!("the channels answered {:?}", answer.channels)
    };
    assert_eq!(u.source.seam, Seam::Landing);
    assert_eq!(
        u.said.as_deref(),
        Some("fatal: unable to access 'https://example.com/o/r.git/'")
    );
    let mut was = before.published.clone().expect("the record answered");
    for shown in was
        .components
        .iter_mut()
        .flat_map(|c| c.versions.iter_mut())
    {
        shown.runs = Some(Err(SeamError::Unreadable(u.clone())));
    }
    assert_eq!(
        answer.published,
        Ok(was),
        "the record is not as before, each version carrying the landing's answer for where it runs"
    );
    assert_eq!(
        answer.installations.as_ref().err(),
        Some(&SeamError::Unreadable(u.clone())),
        "the installations are not the landing's answer"
    );
    assert!(before.installations.is_ok(), "{:?}", before.installations);
    assert!(
        world.fakes.drive_store.calls()[asked_of_drive_store..]
            .iter()
            .all(|c| matches!(c.op, DriveStoreOp::Published | DriveStoreOp::Sync)),
        "a chain or a report was asked with the landing unread"
    );
    let json = serde_json::to_value(&answer).unwrap();
    assert_eq!(json["channels"]["answer"], "unreadable", "{json}");
}

// Requirement: Status says when the landing was fetched

const UNREACHABLE: &str = "fatal: unable to access 'https://example.com/o/r.git/': \
                           Could not resolve host: example.com\n";

#[test]
fn a_head_not_landed_as_last_fetched_refuses_the_channels_and_the_record_still_answers() {
    let world = World::new();
    declare(&world, &beta(), None);
    let (version, _) = published(&world);
    let later = world.repo.touch("feat: lib grows again", &["crates/lib"]);
    world.fakes.landing.land(&world.main, &later);
    world.fakes.landing.unreachable(UNREACHABLE);

    let answer = asked(&world, &ask(&world));
    let Err(SeamError::Refused(r)) = &answer.channels else {
        panic!("the channels answered {:?}", answer.channels)
    };
    let Why::NotLandedAsFetched {
        branch,
        revision,
        fetched,
    } = &r.why
    else {
        panic!("{} is not a refusal as last fetched", r.why)
    };
    assert_eq!((branch, revision), (&world.main, &later));
    assert_eq!(
        *fetched, NOW,
        "fetched at {fetched}, not by the fakes' clock"
    );
    assert_eq!(r.said.as_deref(), Some(UNREACHABLE));
    assert!(r.why.to_string().contains("ask again"), "{}", r.why);
    let published = answer.published.as_ref().expect("the record answered");
    assert_eq!(published.components[0].versions[0].entry.version, version);
}

// Requirement: A channel's changelog is its chain read with each
// promotion's notes

/// `lib` published at the head, 0.2.0, and again at `later`, one commit
/// on from it: each version and its index.
fn published_again(world: &World, later: &Revision) -> [Moved; 2] {
    let (version, index) = published(world);
    let answer = world
        .publish_one(&Ask {
            revision: later.clone(),
            ..world.ask_for("lib")
        })
        .unwrap();
    let (again, at) = world::version_of(&answer);
    [
        Moved { version, index },
        Moved {
            version: again.clone(),
            index: at.clone(),
        },
    ]
}

/// `lib` published at the head, 0.2.0, and one feature later, 0.3.0.
fn two_published(world: &World) -> [Moved; 2] {
    let later = world.next("feat: lib grows more");
    published_again(world, &later)
}

/// `moved`'s notes as the fake store holds them, answered.
fn held_notes(world: &World, moved: &Moved) -> Logged {
    Logged {
        version: moved.version.clone(),
        index: moved.index.clone(),
        notes: Ok(notes_held(world, &moved.index)),
    }
}

#[test]
fn a_channel_promoted_to_two_versions_answers_each_versions_notes_as_its_index_holds_them() {
    let world = World::new();
    declare(&world, &stable(), None);
    let [first, second] = two_published(&world);
    let chain = promoted_to(&world, &stable(), &[first.clone(), second.clone()]);

    let answer = asked(&world, &ask(&world));
    let stable = &channels_of(&answer)[0];
    assert_eq!(
        stable.at,
        Ok(Channel::At {
            head: chain[1].1.clone(),
            chain: chain.clone(),
            read: Read::Source,
        })
    );
    for (_, promotion) in &chain {
        assert_eq!(promotion.asked_by, Some(SignerId::new("gate")));
    }
    assert_eq!(
        stable.notes,
        [held_notes(&world, &first), held_notes(&world, &second)]
    );
    assert_ne!(stable.notes[0].notes, stable.notes[1].notes);

    // Beside the channel, each version's notes in the one form.
    let json = serde_json::to_value(&answer).unwrap();
    let notes = &json["channels"]["value"]["channels"][0]["notes"];
    assert_eq!(notes[0]["version"], "0.2.0", "{json}");
    assert_eq!(notes[0]["index"], first.index.as_str(), "{json}");
    assert_eq!(notes[0]["notes"]["answer"], "ok", "{json}");
    assert_eq!(
        notes[0]["notes"]["value"],
        notes_held(&world, &first.index).as_str()
    );
    assert_eq!(notes[1]["version"], "0.3.0", "{json}");
    assert_eq!(
        notes[1]["notes"]["value"],
        notes_held(&world, &second.index).as_str()
    );
}

// Requirement: Each version's notes in the changelog are their own answer

#[test]
fn a_tag_the_history_does_not_hold_leaves_that_versions_notes_unreadable_and_the_rest_shown() {
    let world = World::new();
    declare(&world, &stable(), None);
    let [first, second] = two_published(&world);
    let chain = promoted_to(&world, &stable(), &[first.clone(), second.clone()]);
    world.repo.delete_tag("lib-v0.2.0");
    world.shared.delete_tag("lib-v0.2.0");

    let answer = asked(&world, &ask(&world));
    let stable = &channels_of(&answer)[0];
    assert_eq!(
        stable.at,
        Ok(Channel::At {
            head: chain[1].1.clone(),
            chain: chain.clone(),
            read: Read::Source,
        })
    );
    assert_eq!(
        stable.notes.len(),
        2,
        "every version keeps its place: {:?}",
        stable.notes
    );
    assert_eq!(
        (&stable.notes[0].version, &stable.notes[0].index),
        (&first.version, &first.index)
    );
    let Err(SeamError::Unreadable(u)) = &stable.notes[0].notes else {
        panic!("the notes of a tag gone answered {:?}", stable.notes[0])
    };
    assert_eq!(u.source, Source::history(LOCAL));
    assert_eq!(u.what, "the notes of lib 0.2.0");
    let said = u.said.as_deref().unwrap();
    assert!(said.contains("no tag lib-v0.2.0"), "{said}");
    assert!(said.contains(world.repo.head().as_str()), "{said}");
    // The second is rendered still, since the last tag the history holds.
    assert_eq!(
        (&stable.notes[1].version, &stable.notes[1].index),
        (&second.version, &second.index)
    );
    assert!(stable.notes[1].notes.is_ok(), "{:?}", stable.notes[1]);
    let json = serde_json::to_value(&answer).unwrap();
    let notes = &json["channels"]["value"]["channels"][0]["notes"];
    assert_eq!(notes[0]["notes"]["answer"], "unreadable", "{json}");
    assert_eq!(notes[1]["notes"]["answer"], "ok", "{json}");
}

// Requirement: Status shows every installation the policy declares

/// The signer whose reports count, which the policy lets claim one.
fn deployer() -> timber_seams::NamedSigner {
    timber_seams::NamedSigner {
        id: SignerId::new(DEPLOYER),
        verified_by: format!("{DEPLOYER}'s key"),
        kinds: vec![timber_seams::ClaimKind::Report],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The policy for a layout lists the deployer, letting it claim a report
/// (a-claim-counts-only-through-a-signer-the-policy-names).
fn lets_report(world: &World) {
    world.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![deployer()],
        },
    );
}

/// `name` declared at `main`'s head, following `channel`, waiting on a member of the teams
/// `approvers` where `waits`, with no target and nothing that runs its
/// apply.
fn declares(world: &World, name: &str, channel: &ChannelId, waits: bool, approvers: &[&str]) {
    world.fakes.policy.declares_at(
        &world.history().head(&world.main).unwrap(),
        timber_seams::DeclaredInstallation {
            name: inst(name),
            channel: channel.clone(),
            waits,
            approvers: approvers
                .iter()
                .map(|a| timber_seams::Team::new(*a))
                .collect(),
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
}

/// `name` declared at `main`'s head, following `channel` on its own,
/// with no target, its apply run by `applied_by`.
fn declares_applied_by(world: &World, name: &str, channel: &ChannelId, applied_by: AppliedBy) {
    world.fakes.policy.declares_at(
        &world.history().head(&world.main).unwrap(),
        timber_seams::DeclaredInstallation {
            name: inst(name),
            channel: channel.clone(),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: Some(applied_by),
            setup: vec![],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
}

/// `channel` promoted to each version in turn, each version's index held
/// in the fake store: every promotion with its envelope's digest.
fn held_chain(world: &World, channel: &ChannelId, versions: &[&str]) -> Vec<(Digest, Promotion)> {
    for version in versions {
        held_index(world, &format!("{version}'s index"));
    }
    promoted(world, channel, versions)
}

/// The installations' part of `overview`, answered.
fn installations_of(overview: &Overview) -> &timber_core::Installations {
    match &overview.installations {
        Ok(installations) => installations,
        Err(not) => panic!("the installations answered {not:?}"),
    }
}

/// The installation `name` of `overview`'s installations.
fn one<'o>(overview: &'o Overview, name: &str) -> &'o timber_core::InstallationStatus {
    installations_of(overview)
        .installations
        .iter()
        .find(|e| e.installation == inst(name))
        .unwrap_or_else(|| panic!("no installation {name} in {:?}", overview.installations))
}

fn counts(
    converged: usize,
    behind: usize,
    waiting: usize,
    unreadable: usize,
) -> InstallationCounts {
    InstallationCounts {
        converged,
        behind,
        waiting,
        unreadable,
    }
}

/// What a head at `version` of the fake chains answers.
fn at(version: &str) -> HeadAt {
    let moved = moved(version);
    HeadAt::At {
        version: moved.version,
        index: moved.index,
    }
}

/// The absent answer `answer` carries, naming what is not there.
fn absent_what<T: std::fmt::Debug>(answer: &timber_seams::SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Absent(a)) => a.what.clone(),
        other => panic!("answered {other:?}, not absent"),
    }
}

#[test]
fn status_carries_what_runs_each_installations_apply() {
    let mut world = World::new();
    let production = world.fakes.target(&TargetProfile::new("fake"));
    declare(&world, &stable(), None);
    let ci = AppliedBy::Ci("github-actions".into());
    declares_applied_by(&world, "srv", &stable(), ci.clone());
    declares(&world, "desk", &stable(), false, &[]);

    let answer = asked(&world, &ask(&world));
    assert_eq!(one(&answer, "srv").applied_by, Some(ci));
    assert_eq!(one(&answer, "desk").applied_by, None);
    assert!(production.calls().is_empty(), "status asked the target");
    let json = serde_json::to_value(&answer).unwrap();
    let installations = &json["installations"]["value"]["installations"];
    let named = |name: &str| {
        installations
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["installation"] == name)
            .unwrap_or_else(|| panic!("no {name} in {json}"))
            .clone()
    };
    assert_eq!(
        named("srv")["applied_by"],
        serde_json::json!({ "ci": "github-actions" }),
        "{json}"
    );
    assert!(named("desk").get("applied_by").is_none(), "{json}");
}

/// Status carries each installation's setup as the policy answers it,
/// read from the policy alone, and reaches nothing it names
/// (an-installation-applied-in-ci-names-its-setup).
#[test]
fn status_carries_each_installations_setup() {
    let mut world = World::new();
    let production = world.fakes.target(&TargetProfile::new("fake"));
    declare(&world, &stable(), None);
    world.fakes.policy.declares_at(
        &world.history().head(&world.main).unwrap(),
        timber_seams::DeclaredInstallation {
            name: inst("srv"),
            channel: stable(),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: Some(AppliedBy::Ci("github-actions".into())),
            setup: vec![SetupName::new("proto")],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
    declares(&world, "desk", &stable(), false, &[]);

    let answer = asked(&world, &ask(&world));
    assert_eq!(one(&answer, "srv").setup, vec![SetupName::new("proto")]);
    assert_eq!(one(&answer, "desk").setup, Vec::<SetupName>::new());
    assert!(production.calls().is_empty(), "status asked the target");
    let json = serde_json::to_value(&answer).unwrap();
    let installations = &json["installations"]["value"]["installations"];
    let named = |name: &str| {
        installations
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["installation"] == name)
            .unwrap_or_else(|| panic!("no {name} in {json}"))
            .clone()
    };
    assert_eq!(
        named("srv")["setup"],
        serde_json::json!(["proto"]),
        "{json}"
    );
    assert!(named("desk").get("setup").is_none(), "{json}");
}

/// Each channel carries the installations its followers see as the
/// policy answers them, `stable` with `production` and `staging` and
/// `beta` with none, and the installations part shows every installation,
/// whichever a channel's followers see: status is the publisher's own
/// read (a-follow-carries-where-the-publisher-runs-each-version).
#[test]
fn each_channel_carries_the_installations_its_followers_see_and_every_installation_is_shown() {
    let world = World::new();
    declare(&world, &beta(), None);
    declare(&world, &stable(), Some("beta"));
    declares(&world, "production", &stable(), false, &[]);
    declares(&world, "staging", &beta(), false, &[]);
    declares(&world, "desk", &stable(), false, &[]);
    let seen = [inst("production"), inst("staging")];
    world.fakes.policy.followers_see_at(
        &world.history().head(&world.main).unwrap(),
        &stable(),
        &seen,
    );

    let answer = asked(&world, &ask(&world));
    let seen_by = |channel: ChannelId| {
        channels_of(&answer)
            .iter()
            .find(|c| c.declared.channel == channel)
            .map(|c| c.declared.followers_see.clone())
    };
    assert_eq!(seen_by(stable()), Some(seen.to_vec()));
    assert_eq!(seen_by(beta()), Some(vec![]));
    let shown: Vec<&str> = installations_of(&answer)
        .installations
        .iter()
        .map(|e| e.installation.as_str())
        .collect();
    assert_eq!(shown, ["desk", "production", "staging"]);

    let json = serde_json::to_value(&answer).unwrap();
    let channel = |name: &str| {
        json["channels"]["value"]["channels"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["channel"]["name"] == name)
            .unwrap_or_else(|| panic!("no {name} in {json}"))
            .clone()
    };
    assert_eq!(
        channel("stable")["followers_see"],
        serde_json::json!(["production", "staging"]),
        "{json}"
    );
    assert!(channel("beta").get("followers_see").is_none(), "{json}");
}

#[test]
fn a_waiting_installation_whose_own_channel_is_behind_the_one_it_is_bound_to_is_waiting() {
    let world = World::new();
    let desk = of("lib", "desk");
    lets_report(&world);
    declare(&world, &stable(), None);
    declare(&world, &desk, Some("stable"));
    declares(&world, "desk", &desk, true, &["@ops"]);
    held_chain(&world, &stable(), &["0.1.0", "0.2.0"]);
    let own = held_chain(&world, &desk, &["0.1.0"]);
    reported_by(
        &world,
        DEPLOYER,
        ("desk", &desk),
        ("0.1.0", &own[0].1.to.index),
        AT,
    );
    let answer = asked(&world, &ask(&world));
    let desk_status = one(&answer, "desk");
    assert_eq!(desk_status.should, Ok(at("0.1.0")));
    assert_eq!(desk_status.state, Ok(timber_core::State::Waiting));
    assert_eq!(
        desk_status.moves_on,
        Some(timber_core::MovesOn::Asking {
            bound_to: ChannelName::new("stable"),
            at: Ok(at("0.2.0")),
        })
    );
    assert_eq!(desk_status.approvers, [timber_seams::Team::new("@ops")]);
    assert_eq!(installations_of(&answer).counts, counts(0, 0, 1, 0));

    // Its own channel moved on, its converge due, it is behind and waits
    // on no one.
    let (_, envelope) = sealed_to(
        &world,
        &desk,
        &moved("0.2.0"),
        Some(&moved("0.1.0")),
        Some(&own[0].0),
        AT + 1,
    );
    world
        .fakes
        .drive_store
        .append(&desk, &envelope, Some(&own[0].0))
        .unwrap();
    let answer = asked(&world, &ask(&world));
    assert_eq!(one(&answer, "desk").state, Ok(timber_core::State::Behind));
}

#[test]
fn a_policy_letting_no_signer_report_leaves_every_installation_unread_saying_so() {
    let world = World::new();
    declare(&world, &stable(), None);
    declares(&world, "srv", &stable(), false, &[]);
    declares(&world, "eu", &stable(), false, &[]);
    let chain = held_chain(&world, &stable(), &["0.1.0"]);
    reported_by(
        &world,
        DEPLOYER,
        ("srv", &stable()),
        ("0.1.0", &chain[0].1.to.index),
        AT,
    );
    let answer = asked(&world, &ask(&world));
    for name in ["srv", "eu"] {
        let what = absent_what(&one(&answer, name).runs);
        assert!(
            what.contains(&format!("installation {name} of lib")),
            "{what}"
        );
        assert!(
            what.contains("the policy lets no signer claim a report"),
            "{what}"
        );
    }
    assert_eq!(installations_of(&answer).counts, counts(0, 0, 0, 2));
}

#[test]
fn one_component_asked_shows_its_channels_and_installations_alone_and_counts_them() {
    let world = World::new();
    let site = of("web", "stable");
    lets_report(&world);
    declare(&world, &stable(), None);
    declare(&world, &site, None);
    declares(&world, "srv", &stable(), false, &[]);
    declares(&world, "edge", &site, false, &[]);
    let answer = asked(
        &world,
        &OverviewAsk {
            component: Some(ComponentName::new("web")),
            ..ask(&world)
        },
    );
    let channels: Vec<&ChannelId> = channels_of(&answer)
        .iter()
        .map(|c| &c.declared.channel)
        .collect();
    assert_eq!(channels, [&site]);
    let names: Vec<_> = installations_of(&answer)
        .installations
        .iter()
        .map(|e| e.installation.clone())
        .collect();
    assert_eq!(names, [inst("edge")]);
    assert_eq!(installations_of(&answer).counts, counts(0, 0, 0, 1));
    let everything = asked(&world, &ask(&world));
    assert_eq!(channels_of(&everything).len(), 2);
    assert_eq!(installations_of(&everything).installations.len(), 2);
}

#[test]
fn reports_the_drive_store_cannot_read_leave_what_the_installation_runs_unreadable_with_its_words()
{
    let world = World::new();
    lets_report(&world);
    declare(&world, &stable(), None);
    declares(&world, "srv", &stable(), false, &[]);
    held_chain(&world, &stable(), &["0.1.0"]);
    world.fakes.drive_store.fault(
        DriveStoreOp::Reports,
        Fault::Unreadable("database disk image is malformed".into()),
        Times::UntilHealed,
    );
    let answer = asked(&world, &ask(&world));
    let srv = one(&answer, "srv");
    let Err(SeamError::Unreadable(u)) = &srv.runs else {
        panic!("srv runs {:?}", srv.runs)
    };
    assert_eq!(u.said.as_deref(), Some("database disk image is malformed"));
    assert!(srv.state.is_err());
}

#[test]
fn status_answers_the_drive_stores_sync_beside_the_channels() {
    let world = World::new();
    let answer = asked(&world, &ask(&world));
    assert_eq!(answer.sync, Ok(timber_seams::StoreSync::NoBackend));
    let json = serde_json::to_value(&answer).unwrap();
    assert_eq!(json["sync"]["value"]["sync"], "no_backend", "{json}");
    world.fakes.drive_store.fault(
        DriveStoreOp::Sync,
        Fault::Unreadable("the store is shut".into()),
        Times::Once,
    );
    let answer = asked(&world, &ask(&world));
    assert!(matches!(answer.sync, Err(SeamError::Unreadable(_))));
    assert!(answer.channels.is_ok(), "{:?}", answer.channels);
}

// Requirement: The versions between what an installation runs and what it
// should

/// `lib` tagged each of `versions` in turn, the first at the head and
/// each after at a commit one feature on, landed on `main`: each one's
/// revision.
fn released(world: &World, versions: &[&str]) -> Vec<Revision> {
    versions
        .iter()
        .enumerate()
        .map(|(i, version)| {
            let revision = match i {
                0 => world.head.clone(),
                _ => world.next(&format!("feat: lib grows to {version}")),
            };
            world.repo.tag(&format!("lib-v{version}"), &revision);
            revision
        })
        .collect()
}

/// `srv` declared at `main`'s head, following `stable`, which is
/// promoted to `chain` in turn, and reporting it runs `runs`, by the
/// deployer the policy lets report: status's answer.
fn behind(world: &World, chain: &[&str], runs: &str) -> Overview {
    lets_report(world);
    declare(world, &stable(), None);
    declares(world, "srv", &stable(), false, &[]);
    held_chain(world, &stable(), chain);
    let index = held_index(world, &format!("{runs}'s index"));
    reported_by(world, DEPLOYER, ("srv", &stable()), (runs, &index), AT);
    asked(world, &ask(world))
}

/// `srv`'s versions between, answered.
fn between_of(overview: &Overview) -> &timber_core::Between {
    let srv = one(overview, "srv");
    assert_eq!(srv.state, Ok(timber_core::State::Behind));
    match &srv.between {
        Some(Ok(between)) => between,
        other => panic!("srv's between answered {other:?}"),
    }
}

/// The versions and revisions `between` names, in its order.
fn named(between: &timber_core::Between) -> Vec<(Version, Revision)> {
    between
        .versions
        .iter()
        .map(|v| (v.version.clone(), v.revision.clone()))
        .collect()
}

#[test]
fn two_versions_ahead_are_named_with_their_tags_revisions_and_notes_as_the_changelogs() {
    let world = World::new();
    let revisions = released(&world, &["0.2.0", "0.3.0", "0.4.0"]);
    let stores = world.fakes.store.calls().len();
    let answer = behind(&world, &["0.2.0", "0.3.0", "0.4.0"], "0.2.0");
    let between = between_of(&answer);
    assert_eq!(between.direction, timber_core::Direction::Ahead);
    assert_eq!(
        named(between),
        [
            (Version::new("0.3.0"), revisions[1].clone()),
            (Version::new("0.4.0"), revisions[2].clone()),
        ]
    );
    let changelog = &channels_of(&answer)[0].notes;
    for version in &between.versions {
        let logged = changelog
            .iter()
            .find(|l| l.version == version.version)
            .expect("the changelog holds the version");
        let notes = version.notes.as_ref().expect("the notes rendered");
        assert_eq!(
            Ok(notes.as_bytes()),
            logged.notes.as_ref().map(|n| n.as_bytes())
        );
        assert!(notes.contains(version.version.as_str()), "{notes}");
    }
    assert!(
        world.fakes.store.calls()[stores..].iter().all(|c| matches!(
            c.op,
            StoreOp::ClaimsOf | StoreOp::PutBytes | StoreOp::Attach
        )),
        "status asked the store for the notes"
    );
    let json = serde_json::to_value(&answer).unwrap();
    let srv = &json["installations"]["value"]["installations"][0];
    assert_eq!(srv["between"]["answer"], "ok", "{json}");
    assert_eq!(srv["between"]["value"]["direction"], "ahead", "{json}");
    assert_eq!(
        srv["between"]["value"]["versions"][1]["version"], "0.4.0",
        "{json}"
    );
    assert_eq!(
        srv["between"]["value"]["versions"][1]["notes"]["answer"], "ok",
        "{json}"
    );
}

#[test]
fn a_version_the_channel_skipped_is_between_with_its_notes() {
    let world = World::new();
    released(&world, &["0.2.0", "0.3.0", "0.4.0"]);
    let answer = behind(&world, &["0.2.0", "0.4.0"], "0.2.0");
    let between = between_of(&answer);
    let versions: Vec<Version> = named(between).into_iter().map(|(v, _)| v).collect();
    assert_eq!(versions, [Version::new("0.3.0"), Version::new("0.4.0")]);
    let skipped = between.versions[0].notes.as_ref().expect("0.3.0's notes");
    assert!(skipped.contains("lib grows to 0.3.0"), "{skipped}");
    assert!(
        channels_of(&answer)[0]
            .notes
            .iter()
            .all(|l| l.version != Version::new("0.3.0")),
        "the changelog holds 0.3.0, which the channel skipped"
    );
}

#[test]
fn a_prerelease_between_is_left_out_and_a_prerelease_at_the_higher_end_is_named() {
    let world = World::new();
    released(&world, &["0.2.0", "0.3.0", "0.4.0-rc.1", "0.4.0"]);
    let answer = behind(&world, &["0.3.0", "0.4.0"], "0.3.0");
    let versions: Vec<Version> = named(between_of(&answer))
        .into_iter()
        .map(|(v, _)| v)
        .collect();
    assert_eq!(versions, [Version::new("0.4.0")]);

    let world = World::new();
    released(&world, &["0.2.0", "0.3.0", "0.4.0-rc.1", "0.4.0"]);
    let answer = behind(&world, &["0.3.0", "0.4.0-rc.1"], "0.3.0");
    let versions: Vec<Version> = named(between_of(&answer))
        .into_iter()
        .map(|(v, _)| v)
        .collect();
    assert_eq!(versions, [Version::new("0.4.0-rc.1")]);
}

/// One version between whose notes cannot be rendered: 0.3.0 tagged at a
/// revision whose template the rule's tool cannot read.
#[test]
fn a_version_whose_notes_cannot_be_rendered_is_its_own_answer_and_the_rest_shown() {
    let world = World::new();
    world.repo.tag("lib-v0.2.0", &world.head);
    let three = world.repo.commit(
        "feat: lib grows to 0.3.0",
        &[
            ("crates/lib/touched", "0.3.0"),
            ("cliff.toml", "[changelog\nbody = "),
        ],
    );
    world.fakes.landing.land(&world.main, &three);
    world.repo.tag("lib-v0.3.0", &three);
    let four = world.repo.commit(
        "feat: lib grows to 0.4.0",
        &[
            ("crates/lib/touched", "0.4.0"),
            ("cliff.toml", common::CLIFF_TOML),
        ],
    );
    world.fakes.landing.land(&world.main, &four);
    world.repo.tag("lib-v0.4.0", &four);
    let answer = behind(&world, &["0.2.0", "0.4.0"], "0.2.0");
    let between = between_of(&answer);
    assert_eq!(
        named(between),
        [
            (Version::new("0.3.0"), three.clone()),
            (Version::new("0.4.0"), four.clone()),
        ]
    );
    let Err(SeamError::Unreadable(u)) = &between.versions[0].notes else {
        panic!("0.3.0's notes answered {:?}", between.versions[0].notes)
    };
    assert!(u.what.contains("cliff.toml"), "{u:?}");
    assert!(u.said.is_some(), "{u:?}");
    let shown = between.versions[1].notes.as_ref().expect("0.4.0's notes");
    assert!(shown.contains("lib grows to 0.4.0"), "{shown}");
    let srv = one(&answer, "srv");
    assert!(srv.should.is_ok() && srv.runs.is_ok(), "{srv:?}");
}

/// A commit the history lacks, between the two ends: the tags the head
/// reaches cannot be read past it, so the versions between are unreadable
/// naming them with git's words, never empty, and the rest is shown.
#[test]
fn a_commit_the_history_lacks_makes_the_versions_between_unreadable_naming_it() {
    let world = World::new();
    world.repo.tag("lib-v0.2.0", &world.head);
    let mend = world.repo.touch("fix: lib mends", &["crates/lib"]);
    let three = world.next("feat: lib grows to 0.3.0");
    world.repo.tag("lib-v0.3.0", &three);
    let four = world.next("feat: lib grows to 0.4.0");
    world.repo.tag("lib-v0.4.0", &four);
    let hex = mend.as_str();
    fs::remove_file(
        world
            .repo
            .path
            .join(".git/objects")
            .join(&hex[..2])
            .join(&hex[2..]),
    )
    .unwrap();
    let answer = behind(&world, &["0.2.0", "0.4.0"], "0.2.0");
    let srv = one(&answer, "srv");
    let Some(Err(SeamError::Unreadable(u))) = &srv.between else {
        panic!("srv's between answered {:?}", srv.between)
    };
    assert_eq!(u.source, Source::history(LOCAL));
    assert!(u.what.contains("lib-v"), "{u:?}");
    assert!(u.said.as_deref().unwrap_or_default().contains(hex), "{u:?}");
    assert_eq!(srv.state, Ok(timber_core::State::Behind));
    assert!(srv.should.is_ok() && srv.runs.is_ok(), "{srv:?}");
}

// Requirement: A repository's row is made from its status

fn repository() -> RepositoryName {
    RepositoryName::from_remote("https://example.com/o/r.git").unwrap()
}

#[test]
fn a_row_names_every_channels_head_and_the_installations_counts() {
    let world = World::new();
    lets_report(&world);
    declare(&world, &beta(), None);
    declare(&world, &stable(), Some("beta"));
    declares(&world, "srv", &stable(), false, &[]);
    declares(&world, "eu", &stable(), false, &[]);
    let chain = held_chain(&world, &stable(), &["0.1.0", "0.2.0"]);
    let (first, second) = (&chain[0].1.to.index, &chain[1].1.to.index);
    reported_by(&world, DEPLOYER, ("srv", &stable()), ("0.2.0", second), AT);
    reported_by(&world, DEPLOYER, ("eu", &stable()), ("0.1.0", first), AT);
    let answer = asked(&world, &ask(&world));
    let row = row(&repository(), &answer);
    assert_eq!(row.repository, repository());
    assert_eq!(
        row.heads,
        Ok(vec![
            Head {
                component: ComponentName::new("lib"),
                channel: ChannelName::new("beta"),
                at: Ok(HeadAt::Empty),
            },
            Head {
                component: ComponentName::new("lib"),
                channel: ChannelName::new("stable"),
                at: Ok(HeadAt::At {
                    version: Version::new("0.2.0"),
                    index: chain[1].1.to.index.clone(),
                }),
            },
        ])
    );
    assert_eq!(row.installations, Ok(counts(1, 1, 0, 0)));
    assert_eq!(
        row.installations.as_ref().ok(),
        answer.installations.as_ref().ok().map(|e| &e.counts)
    );
    let json = serde_json::to_value(&row).unwrap();
    assert_eq!(json["repository"]["owner"], "o", "{json}");
    assert_eq!(json["heads"]["value"][1]["at"]["value"]["state"], "at");
    assert_eq!(
        json["installations"],
        serde_json::json!({
            "answer": "ok",
            "value": { "converged": 1, "behind": 1, "waiting": 0, "unreadable": 0 },
        })
    );

    // The installations' part's own answer where it gives no counts.
    world.fakes.policy.fault(
        timber_fakes::PolicyOp::Installations,
        Fault::Unreadable("policy file: expected `]`".into()),
        Times::Once,
    );
    let answer = asked(&world, &ask(&world));
    let row = timber_core::row(&repository(), &answer);
    let Err(SeamError::Unreadable(u)) = &row.installations else {
        panic!("the row's installations answered {:?}", row.installations)
    };
    assert_eq!(u.said.as_deref(), Some("policy file: expected `]`"));
    assert_eq!(
        row.installations.as_ref().err(),
        answer.installations.as_ref().err()
    );
}

// Requirement: The repository is in the path, by its remote's owner and
// name

#[test]
fn a_remotes_address_is_read_as_written_with_no_rewrite_applied() {
    let world = World::new();
    let url = "https://example.com/agentplot/timber.git";
    world.repo.remote_add("upstream", url);
    world
        .repo
        .config("url./srv/elsewhere/.insteadOf", "https://example.com/");
    let history = world.history();
    assert_eq!(history.remote_url("upstream"), Ok(Some(url.to_string())));
    assert_eq!(history.remote_url("nowhere"), Ok(None));
    assert_eq!(
        timber_core::RepositoryName::from_remote(url).map(|r| r.to_string()),
        Some("agentplot/timber".to_string())
    );
}

// Requirement: The reports are fetched into the host's copy

/// The signer whose reports the policy lets count.
/// `job` names `staging` and `mac` names `production`, and each signed a
/// later report of the other's: each installation runs what its own
/// signer reported last.
#[test]
fn status_reads_each_installation_through_its_signers() {
    let world = World::new();
    let naming = |id: &str, installation: &str| timber_seams::NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        installations: Some(vec![format!("lib.{installation}")]),
        ..deployer()
    };
    world.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![naming("job", "staging"), naming("mac", "production")],
        },
    );
    declare(&world, &stable(), None);
    declares(&world, "staging", &stable(), false, &[]);
    declares(&world, "production", &stable(), false, &[]);
    let chain = held_chain(&world, &stable(), &["0.3.0", "0.4.0"]);
    let (third, fourth) = (&chain[0].1.to.index, &chain[1].1.to.index);
    let report = |signer: &str, installation: &str, version, at| {
        reported_by(&world, signer, (installation, &stable()), version, at).digest()
    };
    let staging = report("job", "staging", ("0.4.0", fourth), AT);
    report("mac", "staging", ("0.3.0", third), AT + 1);
    let production = report("mac", "production", ("0.3.0", third), AT);
    report("job", "production", ("0.4.0", fourth), AT + 1);

    let answer = asked(&world, &ask(&world));
    for (name, version, claim, signer, state) in [
        (
            "staging",
            "0.4.0",
            staging,
            "job",
            timber_core::State::Converged,
        ),
        (
            "production",
            "0.3.0",
            production,
            "mac",
            timber_core::State::Behind,
        ),
    ] {
        let status = one(&answer, name);
        let runs = status.runs.as_ref().expect("a counted report");
        assert_eq!(runs.version, Version::new(version), "{name}");
        assert_eq!(runs.claim, claim, "{name}");
        assert_eq!(runs.signer, SignerId::new(signer), "{name}");
        assert_eq!(status.state, Ok(state), "{name}");
    }
}

const DEPLOYER: &str = "deployer";

fn inst(name: &str) -> timber_seams::InstallationName {
    timber_seams::InstallationName::new(name)
}

/// A digest the fake store holds, which a chain may have moved to.
fn held_index(world: &World, name: &str) -> Digest {
    world.fakes.store.put_bytes(name.as_bytes()).unwrap().digest
}

/// A claim of `kind` with `body` about `index`, signed by `signer` as
/// the fake signer signs and attached to the index: its envelope.
fn attach_claim(
    world: &World,
    index: &Digest,
    signer: &str,
    kind: timber_seams::ClaimKind,
    body: serde_json::Value,
) -> Envelope {
    let theirs = FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let claim = timber_seams::Claim {
        subject: index.clone(),
        kind,
        revision: world.head.clone(),
        build: None,
        body,
    };
    let envelope = theirs.sign(&claim, &SignerId::new(signer)).unwrap();
    world.fakes.store.attach(index, &envelope).unwrap();
    envelope
}

/// A report of `installation` of `lib`, which follows `channel`, running
/// `version` at `index`, from an apply at `at`, by `signer`, attached to
/// the index: its envelope.
fn reported_by(
    world: &World,
    signer: &str,
    (installation, channel): (&str, &ChannelId),
    (version, index): (&str, &Digest),
    at: u64,
) -> Envelope {
    reported_converged(
        world,
        signer,
        (installation, channel),
        (version, index),
        ("2026-10-31T09:00:00Z", at),
    )
}

/// A report as [`reported_by`] makes one, its target saying it converged
/// at `converged_at`.
fn reported_converged(
    world: &World,
    signer: &str,
    (installation, channel): (&str, &ChannelId),
    (version, index): (&str, &Digest),
    (converged_at, at): (&str, u64),
) -> Envelope {
    let report = timber_core::Reported {
        installation: inst(installation),
        component: channel.component_name(),
        channel: channel.name.clone(),
        version: Version::new(version),
        index: index.clone(),
        runs: index.clone(),
        converged_at: converged_at.into(),
        at,
        credentials: Default::default(),
    };
    let envelope = attach_claim(
        world,
        index,
        signer,
        timber_seams::ClaimKind::Report,
        serde_json::to_value(&report).unwrap(),
    );
    world
        .fakes
        .drive_store
        .record(&Record::Report(timber_seams::InstallationReport {
            installation: report.installation.clone(),
            component: report.component.clone(),
            channel: report.channel.clone(),
            index: index.clone(),
            envelope: envelope.clone(),
        }))
        .unwrap();
    envelope
}

// Requirement: A report signed under the key of before reads as made

#[test]
fn a_report_of_before_counts_in_status() {
    let world = World::new();
    lets_report(&world);
    declare(&world, &stable(), None);
    declares(&world, "srv", &stable(), false, &[]);
    let chain = held_chain(&world, &stable(), &["0.1.0"]);
    let index = &chain[0].1.to.index;
    let report = timber_core::Reported {
        installation: inst("srv"),
        component: stable().component_name(),
        channel: stable().name.clone(),
        version: Version::new("0.1.0"),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2026-10-31T09:00:00Z".into(),
        at: AT,
        credentials: Default::default(),
    };
    let mut body = serde_json::to_value(&report).unwrap();
    let srv = body
        .as_object_mut()
        .unwrap()
        .remove("installation")
        .unwrap();
    body["environment"] = srv; // boom: allow environment
    let envelope = attach_claim(
        &world,
        index,
        DEPLOYER,
        timber_seams::ClaimKind::Report,
        body,
    );
    world
        .fakes
        .drive_store
        .record(&Record::Report(timber_seams::InstallationReport {
            installation: inst("srv"),
            component: report.component.clone(),
            channel: report.channel.clone(),
            index: index.clone(),
            envelope: envelope.clone(),
        }))
        .unwrap();

    let answer = asked(&world, &ask(&world));
    let srv = one(&answer, "srv");
    let runs = srv.runs.as_ref().expect("srv's report of before counts");
    assert_eq!(&runs.index, index);
    assert_eq!(runs.claim, envelope.digest());
    assert_eq!(srv.state, Ok(timber_core::State::Converged));
}

// Requirement: Each version status shows names each installation that
// runs it; Where a version runs is read as the installations part reads it

/// The moments of the applies at 10:00 and at 11:00 on 2026-12-05.
const TEN: u64 = 1_796_464_800;
const ELEVEN: u64 = 1_796_468_400;

/// `lib` declared with `stable`, the deployer let report, `stable`
/// promoted to 0.3.0 and then 0.4.0, each published from the landed
/// head, and each of `installations` following `stable`: each version
/// with its index.
fn running(world: &World, installations: &[&str]) -> [(Version, Digest); 2] {
    lets_report(world);
    declare(world, &stable(), None);
    for name in installations {
        declares(world, name, &stable(), false, &[]);
    }
    let chain = held_chain(world, &stable(), &["0.3.0", "0.4.0"]);
    let head = world.head.as_str().to_string();
    let versions = [0, 1].map(|i| {
        let to = &chain[i].1.to;
        kept(
            world,
            Publish {
                index: to.index.clone(),
                ..entry("lib", to.version.as_str(), &head)
            },
        );
        (to.version.clone(), to.index.clone())
    });
    versions
}

/// Where `version` of `overview`'s published part runs, as answered.
fn runs_of(overview: &Overview, version: &Version) -> Option<SeamResult<Vec<RunsOn>>> {
    let published = overview.published.as_ref().expect("the record answered");
    published
        .components
        .iter()
        .flat_map(|c| &c.versions)
        .find(|shown| shown.entry.version == *version)
        .unwrap_or_else(|| panic!("no {version} in {published:?}"))
        .runs
        .clone()
}

fn runs_on(installation: &str, converged_at: &str, at: u64) -> RunsOn {
    RunsOn {
        installation: inst(installation),
        converged_at: converged_at.into(),
        at,
    }
}

/// Each version names each installation whose newest counted report names
/// its index, in the installations part's order, each with the time its
/// target says it converged and the apply's moment its report names; a
/// version no installation runs names none
/// (a-follow-carries-where-the-publisher-runs-each-version).
#[test]
fn where_a_version_runs_names_each_installation_its_newest_counted_report_names() {
    let world = World::new();
    let [(older, _), (newer, index)] = running(&world, &["production", "staging"]);
    reported_converged(
        &world,
        DEPLOYER,
        ("staging", &stable()),
        (newer.as_str(), &index),
        ("2026-12-04T09:00:00Z", TEN),
    );
    reported_converged(
        &world,
        DEPLOYER,
        ("production", &stable()),
        (newer.as_str(), &index),
        ("2026-12-05T14:02:11Z", ELEVEN),
    );

    let answer = asked(&world, &ask(&world));
    assert_eq!(
        runs_of(&answer, &newer),
        Some(Ok(vec![
            runs_on("production", "2026-12-05T14:02:11Z", ELEVEN),
            runs_on("staging", "2026-12-04T09:00:00Z", TEN),
        ]))
    );
    assert_eq!(runs_of(&answer, &older), Some(Ok(vec![])));
    let json = serde_json::to_value(&answer).unwrap();
    let versions = &json["published"]["value"]["components"][0]["versions"];
    assert_eq!(versions[1]["version"], "0.4.0", "{json}");
    assert_eq!(
        versions[1]["runs"],
        serde_json::json!({ "answer": "ok", "value": [
            { "installation": "production", "converged_at": "2026-12-05T14:02:11Z", "at": ELEVEN },
            { "installation": "staging", "converged_at": "2026-12-04T09:00:00Z", "at": TEN },
        ] }),
        "{json}"
    );
    assert_eq!(
        status(
            &world.fakes.drive_store,
            &world.history(),
            &StatusAsk::default()
        )
        .unwrap()
        .components[0]
            .versions[1]
            .runs,
        None,
        "the record's part alone read where a version runs"
    );
}

/// An installation rolled back runs the older version: `srv`, which
/// reported 0.4.0 from an apply at 10:00 and 0.3.0 from one at 11:00, is
/// named by 0.3.0 with the converged time of the report of 11:00, and by
/// 0.4.0 not at all.
#[test]
fn where_a_version_runs_after_a_roll_back_is_the_older_version() {
    let world = World::new();
    let [(older, back), (newer, index)] = running(&world, &["srv"]);
    reported_converged(
        &world,
        DEPLOYER,
        ("srv", &stable()),
        (newer.as_str(), &index),
        ("2026-12-05T10:00:00Z", TEN),
    );
    reported_converged(
        &world,
        DEPLOYER,
        ("srv", &stable()),
        (older.as_str(), &back),
        ("2026-12-05T11:00:00Z", ELEVEN),
    );

    let answer = asked(&world, &ask(&world));
    assert_eq!(
        runs_of(&answer, &older),
        Some(Ok(vec![runs_on("srv", "2026-12-05T11:00:00Z", ELEVEN)]))
    );
    assert_eq!(runs_of(&answer, &newer), Some(Ok(vec![])));
}

/// The drive store of `world`, but that the reports of `installation`
/// cannot be read, answered with `words`.
struct ReportsUnreadable {
    drive_store: timber_fakes::FakeDriveStore,
    installation: timber_seams::InstallationName,
    words: String,
}

impl DriveStore for ReportsUnreadable {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        self.drive_store.append(channel, promotion, predecessor)
    }
    fn chain(&self, channel: &ChannelId) -> SeamResult<timber_seams::Chain> {
        self.drive_store.chain(channel)
    }
    fn record(&self, record: &Record) -> SeamResult<()> {
        self.drive_store.record(record)
    }
    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        self.drive_store.published(component)
    }
    fn reports(
        &self,
        installation: &timber_seams::InstallationName,
        component: &ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        if *installation == self.installation {
            return Err(SeamError::unreadable(
                &Source::new(Seam::DriveStore, timber_fakes::PROFILE),
                format!("the reports of {installation} of {component}"),
                Some(self.words.clone()),
            ));
        }
        self.drive_store.reports(installation, component)
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        self.drive_store.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        self.drive_store.policies()
    }
    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        self.drive_store.signed_policies()
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.drive_store.sync()
    }
    fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
        self.drive_store.tree()
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
        self.drive_store.roots(sizes)
    }

    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.drive_store.place(envelope)
    }
    fn read(&self) -> SeamResult<Read> {
        self.drive_store.read()
    }
}

/// An installation whose reports cannot be read runs no version here,
/// and the installations part shows it unreadable with the store's words.
#[test]
fn where_a_version_runs_leaves_out_an_installation_whose_reports_cannot_be_read() {
    let world = World::new();
    let [_, (newer, index)] = running(&world, &["production", "staging"]);
    for name in ["production", "staging"] {
        reported_converged(
            &world,
            DEPLOYER,
            (name, &stable()),
            (newer.as_str(), &index),
            ("2026-12-05T14:02:11Z", ELEVEN),
        );
    }
    let mut seams = world.fakes.seams();
    seams.drive_store = Box::new(ReportsUnreadable {
        drive_store: world.fakes.drive_store.clone(),
        installation: inst("staging"),
        words: "database disk image is malformed".into(),
    });

    let answer = overview(&seams, &world.history(), &ask(&world));
    assert_eq!(
        runs_of(&answer, &newer),
        Some(Ok(vec![runs_on(
            "production",
            "2026-12-05T14:02:11Z",
            ELEVEN
        )]))
    );
    let staging = one(&answer, "staging");
    let Err(SeamError::Unreadable(u)) = &staging.runs else {
        panic!("staging runs {:?}", staging.runs)
    };
    assert_eq!(u.said.as_deref(), Some("database disk image is malformed"));
}

/// Where the head is not landed, the installations part is that refusal,
/// and each version, its entry and notes answered, carries it in place of
/// where it runs, reaching no target or signer for it (60).
#[test]
fn where_a_version_runs_carries_the_installations_refusal_for_a_head_not_landed() {
    let world = World::new();
    declare(&world, &beta(), None);
    let (version, _) = published(&world);
    let unlanded = world.repo.touch("feat: lib grows again", &["crates/lib"]);
    let calls = world.fakes.signer.calls().len();
    let answer = asked(&world, &ask(&world));
    let refusal = Why::NotLanded {
        branch: world.main.clone(),
        revision: Revision::new(unlanded.as_str()),
    };
    let Err(SeamError::Refused(r)) = &answer.installations else {
        panic!("the installations answered {:?}", answer.installations)
    };
    assert_eq!(r.why, refusal);
    let published = answer.published.as_ref().expect("the record answered");
    let shown = &published.components[0].versions[0];
    assert_eq!(shown.entry.version, version);
    assert!(shown.notes.as_ref().is_some_and(Result::is_ok), "{shown:?}");
    assert_eq!(
        shown.runs,
        Some(answer.installations.clone().map(|_| vec![]))
    );
    assert_eq!(
        world.fakes.signer.calls().len(),
        calls,
        "status reached the signer"
    );
}

// Requirement: Status shows each required check of the newest version; the
// newest version is of the channel followed; a channel's checks are an
// answer of their own

const PERF: &str = "cli:test-perf";

/// `channel` declared at every revision, moved by `chuck`, requiring each of
/// `checks` from `forge`.
fn requires_checks(world: &World, channel: &ChannelId, bound_to: Option<&str>, checks: &[&str]) {
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims: checks.iter().map(|c| world::required_check(c)).collect(),
            bound_to: bound_to.map(ChannelName::new),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
}

/// The publish of `version` of `lib` at `revision` recorded, its index
/// [`moved`]'s.
fn recorded(world: &World, version: &str, revision: &Revision) {
    let publish = Publish {
        index: moved(version).index,
        ..entry("lib", version, revision.as_str())
    };
    kept(world, publish);
}

/// The checks of the channel `name` in `overview`.
fn checks_of<'o>(
    overview: &'o Overview,
    name: &str,
) -> Option<&'o SeamResult<timber_core::ChannelChecks>> {
    channels_of(overview)
        .iter()
        .find(|c| c.name().as_str() == name)
        .expect("the channel is listed")
        .checks
        .as_ref()
}

/// The version of `stable`'s checks, and each check in words.
fn stables_checks(overview: &Overview) -> (String, Vec<String>) {
    match checks_of(overview, "stable") {
        Some(Ok(checks)) => (
            checks.version.to_string(),
            checks.checks.iter().map(ToString::to_string).collect(),
        ),
        other => panic!("stable's checks answered {other:?}"),
    }
}

/// `beta`, which requires no check, at 0.2.0, published at the head, and
/// `stable`, bound to it and requiring `checks`.
fn stable_after_beta(world: &World, checks: &[&str]) {
    requires_checks(world, &stable(), Some("beta"), checks);
    recorded(world, "0.1.0", &world.start);
    recorded(world, "0.2.0", &world.head);
    beta_follows(world, &["0.1.0", "0.2.0"]);
}

/// `beta` following each publish, promoted by main's CI job, which moved it
/// to each of `versions` in turn in its run on `main`.
fn beta_follows(world: &World, versions: &[&str]) {
    let host = SignerId::new(world::HOST);
    world.fakes.policy.require(
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![timber_seams::NamedSigner {
                id: host.clone(),
                verified_by: "the host's key".into(),
                kinds: vec![timber_seams::ClaimKind::Promotion],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    world.fakes.policy.auto(&beta(), false);
    let run = FakeSigner::new();
    run.hold(&host);
    run.in_run(&host, Some(&world.main));
    let (mut from, mut predecessor): (Option<Moved>, Option<Digest>) = (None, None);
    for version in versions {
        let to = moved(version);
        let (mut promotion, _) =
            sealed_to(world, &beta(), &to, from.as_ref(), predecessor.as_ref(), AT);
        promotion.asked_by = Some(host.clone());
        promotion.asker = Some(timber_seams::Asker::Ci);
        promotion.cause = Some(timber_seams::Cause::Publish {
            revision: world.head.clone(),
            index: to.index.clone(),
        });
        let claim = promotion.claim(world.head.clone());
        let envelope = run.sign(&claim, &host).unwrap();
        let store = &world.fakes.drive_store;
        let digest = store
            .append(&beta(), &envelope, predecessor.as_ref())
            .unwrap();
        (from, predecessor) = (Some(to), Some(digest));
    }
}

/// How many times the landing was asked for the results at a revision.
fn results_asked(world: &World) -> usize {
    let calls = world.fakes.landing.calls();
    calls.iter().filter(|c| c.op == LandingOp::ChecksAt).count()
}

#[test]
fn a_channels_checks_are_each_passed_missing_or_failed_for_the_newest_version() {
    let world = World::new();
    stable_after_beta(&world, &[world::TOOLS, world::E2E, PERF]);
    world.checked(&world.start, world::E2E, Outcome::Pass, world::FORGE);
    world.checked(&world.head, world::TOOLS, Outcome::Pass, world::FORGE);
    world.checked(&world.head, PERF, Outcome::Fail, world::FORGE);
    let refusals = world.fakes.drive_store.refusals_recorded();
    let answer = asked(&world, &ask(&world));
    let Some(Ok(checks)) = checks_of(&answer, "stable") else {
        panic!("{:?}", checks_of(&answer, "stable"))
    };
    assert_eq!(checks.revision, world.head);
    assert_eq!(checks.landing, Read::Source);
    assert_eq!(
        stables_checks(&answer),
        (
            "0.2.0".into(),
            vec![
                "check cli:test-tools passed by forge".into(),
                "check cli:test-e2e missing (counted from forge)".into(),
                "check cli:test-perf failed by forge".into(),
            ]
        )
    );

    // beta requires none: it carries no such part, and the landing was
    // asked for stable's alone. The store was asked nothing and nothing
    // was recorded.
    assert_eq!(checks_of(&answer, "beta"), None);
    assert_eq!(results_asked(&world), 1);
    assert_eq!(world.fakes.store.calls(), []);
    assert_eq!(world.fakes.drive_store.refusals_recorded(), refusals);
    let json = serde_json::to_value(&answer).unwrap();
    let listed = &json["channels"]["value"]["channels"];
    assert!(listed[0].get("checks").is_none(), "{json}");
    assert_eq!(listed[1]["checks"]["answer"], "ok", "{json}");
    let shown = &listed[1]["checks"]["value"];
    assert_eq!(shown["version"], "0.2.0", "{json}");
    assert_eq!(shown["checks"][0]["standing"], "passed", "{json}");
}

#[test]
fn a_channels_checks_are_of_the_newest_version_the_channel_followed_held() {
    let world = World::new();
    declare(&world, &beta(), None);
    requires_checks(&world, &stable(), Some("beta"), &[world::TOOLS]);
    recorded(&world, "1.4.2", &world.start);
    recorded(&world, "1.4.3", &world.head);
    promoted(&world, &beta(), &["1.4.2", "1.4.3", "1.4.2"]);
    world.checked(&world.head, world::TOOLS, Outcome::Pass, world::FORGE);
    let (version, checks) = stables_checks(&asked(&world, &ask(&world)));
    assert_eq!(version, "1.4.3");
    assert_eq!(checks, ["check cli:test-tools passed by forge"]);
}

/// A channel bound to none shows the newest version its component's record
/// holds, by semantic version, whichever was recorded last.
#[test]
fn a_channels_checks_bound_to_none_are_of_the_newest_version_published() {
    let world = World::new();
    requires_checks(&world, &stable(), None, &[world::TOOLS]);
    let answer = asked(&world, &ask(&world));
    match checks_of(&answer, "stable") {
        Some(Err(SeamError::Absent(a))) => assert!(a.what.contains("lib"), "{}", a.what),
        other => panic!("no version published answered {other:?}"),
    }
    recorded(&world, "0.10.0", &world.head);
    recorded(&world, "0.9.0", &world.start);
    assert_eq!(stables_checks(&asked(&world, &ask(&world))).0, "0.10.0");
}

#[test]
fn a_channels_checks_are_absent_naming_the_channel_followed_where_it_holds_none() {
    let world = World::new();
    declare(&world, &beta(), None);
    requires_checks(&world, &stable(), Some("beta"), &[world::TOOLS]);
    recorded(&world, "0.2.0", &world.head);
    let answer = asked(&world, &ask(&world));
    match checks_of(&answer, "stable") {
        Some(Err(SeamError::Absent(a))) => assert!(a.what.contains("beta"), "{}", a.what),
        other => panic!("stable's checks answered {other:?}"),
    }
    assert_eq!(results_asked(&world), 0);
}

// Requirement: Status gives the command for a missing check

/// 2.4.0 published at the head and `live`, of `component` where one is
/// named, requiring two checks, the results of which `outcomes` records:
/// the command its checks carry, as status and its JSON give it.
fn live_asks(component: Option<&str>, outcomes: [Option<Outcome>; 2]) -> Option<String> {
    let checks = ["shop:load-test", "shop:accessibility"];
    let world = World::with_policy(component.map_or(world::UNDECLARED, |_| world::POLICY));
    let live = ChannelId::new(component.map(ComponentName::new), ChannelName::new("live"));
    requires_checks(&world, &live, None, &checks);
    let of = live.component_name();
    kept(&world, entry(of.as_str(), "2.4.0", world.head.as_str()));
    for (check, outcome) in checks.iter().zip(outcomes) {
        if let Some(outcome) = outcome {
            world.checked(&world.head, check, outcome, world::FORGE);
        }
    }
    let overview = asked(&world, &ask(&world));
    let Some(Ok(checks)) = checks_of(&overview, "live") else {
        panic!("live's checks answered {:?}", checks_of(&overview, "live"))
    };
    let json = serde_json::to_value(checks).unwrap();
    assert_eq!(
        json.get("ask").and_then(|a| a.as_str()),
        checks.ask.as_deref()
    );
    checks.ask.clone()
}

#[test]
fn a_missing_checks_command_names_the_component_that_the_channel_names() {
    let command = "timber qualify 2.4.0 --for live --component lib";
    for outcomes in [
        [Some(Outcome::Pass), None],
        [Some(Outcome::Fail), None],
        [None, None],
    ] {
        assert_eq!(live_asks(Some("lib"), outcomes).as_deref(), Some(command));
    }
}

#[test]
fn a_missing_checks_command_names_no_component_where_none_is_declared() {
    let command = live_asks(None, [None, Some(Outcome::Pass)]);
    assert_eq!(command.as_deref(), Some("timber qualify 2.4.0 --for live"));
}

#[test]
fn a_missing_checks_command_is_not_given_where_none_is_missing() {
    let (pass, fail) = (Some(Outcome::Pass), Some(Outcome::Fail));
    for outcomes in [[pass, fail], [fail, fail], [pass, pass]] {
        assert_eq!(live_asks(Some("lib"), outcomes), None);
    }
}

/// A move of `channel` to `to` from `from`, in the form a person's move
/// takes, naming the world's head and the result `pass`, signed by
/// `signer` on a device of its own, and appended at the chain's end however
/// it was made, as a drive store holds any envelope it is given.
pub(crate) fn moved_by(
    world: &World,
    channel: &ChannelId,
    signer: &str,
    from: Option<&Moved>,
    to: &Moved,
    pass: &Digest,
) {
    let (mut promotion, _) = sealed_to(world, channel, to, from, None, AT);
    promotion.asked_by = None;
    promotion.asker = Some(timber_seams::Asker::Person);
    promotion.policy.claims = vec![pass.clone()];
    let device = FakeSigner::new();
    device.hold(&SignerId::new(signer));
    let envelope = device
        .sign(&promotion.claim(world.head.clone()), &SignerId::new(signer))
        .unwrap();
    let store = &world.fakes.drive_store;
    store.append(channel, &envelope, None).unwrap();
}

/// [`stable_after_beta`] requiring [`world::TOOLS`], which `forge` passed
/// at 0.2.0's revision: that result.
fn stable_with_a_pass(world: &World) -> Digest {
    stable_after_beta(world, &[world::TOOLS]);
    world.checked(&world.head, world::TOOLS, Outcome::Pass, world::FORGE)
}

/// `forge` failed [`world::TOOLS`] at 0.2.0's revision, after its pass.
fn fails_later(world: &World) {
    world.checked(&world.head, world::TOOLS, Outcome::Fail, world::FORGE);
}

/// Why an apply of an installation that follows `stable` refuses the move
/// at the head of its chain.
fn an_apply_refuses(mut world: World) -> Why {
    let fake = TargetProfile::new("fake");
    world.fakes.target(&fake);
    world.fakes.policy.declares_at(
        &world.head,
        timber_seams::DeclaredInstallation {
            name: inst("production"),
            channel: stable(),
            waits: false,
            approvers: vec![],
            target: Some(timber_seams::TargetTable {
                profile: fake,
                settings: serde_json::json!({}),
                definition: None,
            }),
            applied_by: None,
            setup: vec![],
            address: None,
            agents: timber_seams::AgentRules::default(),
        },
    );
    let ask = timber_core::ApplyAsk {
        branch: world.main.clone(),
        component: Some(ComponentName::new("lib")),
        installation: inst("production"),
        signer: SignerId::new(world::HOST),
        at: AT + 100,
    };
    match timber_core::apply(&world.fakes.seams(), &world.history(), &ask) {
        Err(SeamError::Refused(refused)) => refused.why,
        other => panic!("the apply answered {other:?}, not refused"),
    }
}

/// What the head's move counted keeps counting, as an apply counts it: a
/// failure recorded after `stable` moved leaves the check passed.
#[test]
fn a_channels_checks_keep_what_its_heads_move_counted() {
    let world = World::new();
    let pass = stable_with_a_pass(&world);
    moved_by(
        &world,
        &stable(),
        world::CHUCK,
        None,
        &moved("0.2.0"),
        &pass,
    );
    fails_later(&world);
    let (_, checks) = stables_checks(&asked(&world, &ask(&world)));
    assert_eq!(checks, ["check cli:test-tools passed by forge"]);
}

/// A head signed by an approver whom a signed policy brought keeps what it
/// counted only once that signed policy counts for good, as an apply counts
/// it (a-release-moves-only-on-a-yes-that-counts-for-good).
#[test]
fn a_channels_checks_keep_what_a_new_approvers_move_counted_once_their_policy_is_settled() {
    for settled in [false, true] {
        let world = World::new();
        let pass = stable_with_a_pass(&world);
        let required = Required::Channel {
            claims: vec![world::required_check(world::TOOLS)],
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        };
        world.approvers_change(&stable(), &required);
        let policy = world.policy_signed(&world.head, world::CHUCK);
        let act = policy.envelope.digest();
        let store = &world.fakes.drive_store;
        store.record(&Record::SignedPolicy(policy)).unwrap();
        let standing = match settled {
            true => timber_seams::keys::Standing::ForGood { entry: 30 },
            false => timber_seams::keys::Standing::Waits,
        };
        world.fakes.keys.stands(&act, standing);
        let to = moved("0.2.0");
        moved_by(&world, &stable(), world::ALICE, None, &to, &pass);
        fails_later(&world);
        let (_, checks) = stables_checks(&asked(&world, &ask(&world)));
        if settled {
            assert_eq!(checks, ["check cli:test-tools passed by forge"]);
            continue;
        }
        assert_eq!(checks, ["check cli:test-tools failed by forge"]);
        let why = an_apply_refuses(world);
        assert!(matches!(&why, Why::ActWaits { .. }), "{why:?}");
    }
}

/// `beta`'s move to 0.2.0 by no promoter of it: `stable`'s head, made to that
/// version, counts no result, and an apply refuses it.
#[test]
fn a_channels_checks_count_no_move_to_what_an_uncounted_move_took_beta_to() {
    let world = World::new();
    let pass = stable_with_a_pass(&world);
    let beta_by_no_one = Required::Channel {
        claims: vec![],
        bound_to: None,
        promoted_by: vec![],
        approvers: Approvers::NoneNamed(vec![]),
    };
    let of = Audience::Channel(beta());
    world.fakes.policy.require(of, beta_by_no_one);
    let to = moved("0.2.0");
    moved_by(&world, &stable(), world::CHUCK, None, &to, &pass);
    fails_later(&world);
    let (_, checks) = stables_checks(&asked(&world, &ask(&world)));
    assert_eq!(checks, ["check cli:test-tools failed by forge"]);
    let why = an_apply_refuses(world);
    assert!(matches!(&why, Why::Said), "{why:?}");
}

/// A head that no one the policy names signed counts no result: a failure
/// recorded since shows, as it stands for a move made now, and an apply
/// refuses the head
/// (a-claim-counts-only-through-a-signer-the-policy-names).
#[test]
fn a_channels_checks_count_no_forged_moves_pass_beside_a_failure() {
    let world = World::new();
    let pass = stable_with_a_pass(&world);
    moved_by(&world, &stable(), "stranger", None, &moved("0.2.0"), &pass);
    fails_later(&world);
    let (_, checks) = stables_checks(&asked(&world, &ask(&world)));
    assert_eq!(checks, ["check cli:test-tools failed by forge"]);
    let why = an_apply_refuses(world);
    assert!(matches!(&why, Why::NotApprover { .. }), "{why:?}");
}

/// Nor does such a head bring back the pass of a signer that has expired.
#[test]
fn a_channels_checks_count_no_forged_moves_pass_by_an_expired_signer() {
    let world = World::new();
    let pass = stable_with_a_pass(&world);
    moved_by(&world, &stable(), "stranger", None, &moved("0.2.0"), &pass);
    world.fakes.signer.expire(&SignerId::new(world::FORGE));
    let (_, checks) = stables_checks(&asked(&world, &ask(&world)));
    assert_eq!(
        checks,
        ["check cli:test-tools missing (counted from forge; forge passed it, and its identity has expired)"]
    );
    let why = an_apply_refuses(world);
    assert!(matches!(&why, Why::NotApprover { .. }), "{why:?}");
}

/// A move that a member signed from a version `stable` was not at counts
/// no result either
/// (a-channel-moves-only-from-the-version-it-is-at).
#[test]
fn a_channels_checks_count_no_move_from_a_version_the_channel_was_not_at() {
    let world = World::new();
    let pass = stable_with_a_pass(&world);
    let (from, to) = (moved("0.1.0"), moved("0.2.0"));
    moved_by(&world, &stable(), world::CHUCK, Some(&from), &to, &pass);
    fails_later(&world);
    let (_, checks) = stables_checks(&asked(&world, &ask(&world)));
    assert_eq!(checks, ["check cli:test-tools failed by forge"]);
    let why = an_apply_refuses(world);
    assert!(matches!(&why, Why::MovesFrom { .. }), "{why:?}");
}

/// A move to a version that `beta` never held is of no version whose
/// checks status shows, and the pass that it names counts for none
/// (a-channel-is-its-component-and-its-name).
#[test]
fn a_channels_checks_count_no_move_to_a_version_the_channel_followed_never_held() {
    let world = World::new();
    let pass = stable_with_a_pass(&world);
    recorded(&world, "0.3.0", &world.head);
    moved_by(
        &world,
        &stable(),
        world::CHUCK,
        None,
        &moved("0.3.0"),
        &pass,
    );
    fails_later(&world);
    let (version, checks) = stables_checks(&asked(&world, &ask(&world)));
    assert_eq!(version, "0.2.0");
    assert_eq!(checks, ["check cli:test-tools failed by forge"]);
    let why = an_apply_refuses(world);
    assert!(matches!(&why, Why::NeverHeld { .. }), "{why:?}");
}

/// Where what tells who signed the move cannot be read, no check is told
/// passed or missing, and the rest of status answers
/// (absent-refused-and-unreadable-are-three-answers).
#[test]
fn a_channels_checks_are_unreadable_where_its_heads_move_cannot_be_told() {
    let world = World::new();
    let pass = stable_with_a_pass(&world);
    moved_by(
        &world,
        &stable(),
        world::CHUCK,
        None,
        &moved("0.2.0"),
        &pass,
    );
    world.fakes.drive_store.fault(
        DriveStoreOp::SignedPolicies,
        Fault::Unreadable("no route".into()),
        Times::UntilHealed,
    );
    world.fakes.policy.first_policy(&world.head);
    let answer = asked(&world, &ask(&world));
    match checks_of(&answer, "stable") {
        Some(Err(SeamError::Unreadable(u))) => assert_eq!(u.said.as_deref(), Some("no route")),
        other => panic!("stable's checks answered {other:?}"),
    }
    assert!(channels_of(&answer).iter().all(|c| c.at.is_ok()));
}

#[test]
fn a_channels_checks_that_cannot_be_read_leave_the_rest_answered() {
    let world = World::new();
    stable_after_beta(&world, &[world::TOOLS]);
    promoted(&world, &stable(), &["0.1.0"]);
    let before = asked(&world, &ask(&world));
    world.fakes.landing.fault(
        LandingOp::ChecksAt,
        Fault::Unreadable("no route".into()),
        Times::UntilHealed,
    );
    let answer = asked(&world, &ask(&world));
    match checks_of(&answer, "stable") {
        Some(Err(SeamError::Unreadable(u))) => assert_eq!(u.said.as_deref(), Some("no route")),
        other => panic!("stable's checks answered {other:?}"),
    }
    for (was, is) in channels_of(&before).iter().zip(channels_of(&answer)) {
        assert_eq!((&was.at, &was.notes), (&is.at, &is.notes));
    }
    assert_eq!(answer.published, before.published);
}

#[test]
fn a_channels_checks_as_last_fetched_are_shown_with_when_and_the_landings_words() {
    let world = World::new();
    stable_after_beta(&world, &[world::TOOLS]);
    world.checked(&world.head, world::TOOLS, Outcome::Pass, world::FORGE);
    asked(&world, &ask(&world));
    world.fakes.landing.unreachable(UNREACHABLE);
    let answer = asked(&world, &ask(&world));
    let Some(Ok(checks)) = checks_of(&answer, "stable") else {
        panic!("{:?}", checks_of(&answer, "stable"))
    };
    assert_eq!(
        checks.landing,
        Read::Kept {
            at: NOW,
            said: UNREACHABLE.into()
        }
    );
    assert_eq!(
        checks.checks[0].to_string(),
        "check cli:test-tools passed by forge"
    );
}

// The versions part alone, as another tool on the host is answered it

/// The versions part alone is the one the whole of status holds, over one
/// binding: each version with its notes and what runs it.
#[test]
fn published_alone_is_the_part_the_whole_of_status_holds() {
    let world = World::new();
    let [_, (newer, index)] = running(&world, &["production"]);
    reported_converged(
        &world,
        DEPLOYER,
        ("production", &stable()),
        (newer.as_str(), &index),
        ("2026-12-05T14:02:11Z", ELEVEN),
    );
    let noted = published(&world).0;
    let whole = asked(&world, &ask(&world));
    let alone =
        timber_core::published_versions(&world.fakes.seams(), &world.history(), &ask(&world));
    assert_eq!(alone, whole.published);
    assert_eq!(
        runs_of(&whole, &newer),
        Some(Ok(vec![runs_on(
            "production",
            "2026-12-05T14:02:11Z",
            ELEVEN
        )]))
    );
    let shown = alone.unwrap().components.remove(0).versions;
    let shown = shown.iter().find(|s| s.entry.version == noted).unwrap();
    assert!(matches!(shown.notes, Some(Ok(_))), "{shown:?}");
}

/// A landing that cannot be read is what runs each version, and leaves each
/// version's notes answered.
#[test]
fn published_alone_answers_the_notes_where_the_landing_cannot_be_read() {
    let world = World::new();
    published(&world);
    let words = "fatal: unable to access 'https://example.com/o/r.git/'";
    world.fakes.landing.fault(
        LandingOp::Landed,
        Fault::Unreadable(words.into()),
        Times::Once,
    );
    let alone =
        timber_core::published_versions(&world.fakes.seams(), &world.history(), &ask(&world));
    let shown = alone.unwrap().components.remove(0).versions.remove(0);
    assert!(matches!(shown.notes, Some(Ok(_))), "{shown:?}");
    let Some(Err(SeamError::Unreadable(u))) = shown.runs else {
        panic!("a landing that cannot be read answered {:?}", shown.runs)
    };
    assert_eq!(u.said.as_deref(), Some(words));
}

/// Where nothing can render them, the publishes carry one answer as their
/// notes, where they name any, and as what runs them, and never absent.
#[test]
fn published_unrendered_carries_one_answer_and_never_an_absent_one() {
    let world = World::new();
    kept(&world, entry("lib", "0.1.0", world.start.as_str()));
    let (version, _) = published(&world);
    let not = SeamError::absent(&Source::new(Seam::Host, "serve"), "checkout of o/r");
    let answer = timber_core::versions::unrendered(&world.fakes.drive_store, &not).unwrap();
    let [before, noted] = &answer.components[0].versions[..] else {
        panic!("{answer:?}")
    };
    assert_eq!(before.notes, None, "a publish that names no notes");
    assert_eq!(noted.entry.version, version);
    let notes = noted.notes.clone().unwrap().unwrap_err();
    for (what, answered) in [
        (format!("the notes of lib {version}"), notes),
        (
            format!("what runs lib {version}"),
            noted.runs.clone().unwrap().unwrap_err(),
        ),
        (
            "what runs lib 0.1.0".into(),
            before.runs.clone().unwrap().unwrap_err(),
        ),
    ] {
        let SeamError::Unreadable(u) = answered else {
            panic!("{what} answered {answered:?}")
        };
        assert_eq!(u.what, what);
        assert_eq!(u.said, Some(not.to_string()));
    }
}

// Requirement: An older policy is read without the keys that timber does
// not know

/// `srv` one version behind `stable`: the notes of the version between are
/// rendered under that version's own policy, read without its unknown key,
/// and status names the key once.
#[test]
fn unknown_key_version_between_shows_its_notes_and_is_named() {
    let world = World::new();
    let revisions = released(&world, &["0.2.0", "0.3.0", "0.4.0"]);
    let keys = world::misspelled(&world.fakes.policy, &revisions[1]);
    let answer = behind(&world, &["0.2.0", "0.4.0"], "0.2.0");
    let between = between_of(&answer);
    assert_eq!(between.versions.len(), 2, "{between:?}");
    for version in &between.versions {
        assert!(version.notes.is_ok(), "{version:?}");
    }
    assert_eq!(answer.unknown_keys, keys);
    let json = serde_json::to_value(&answer).unwrap();
    assert_eq!(json["unknown_keys"][0]["key"], "aprovers", "{json}");
}

/// A head whose policy holds such a key leaves the channels and the
/// installations unreadable, and names no key it was read without.
#[test]
fn unknown_key_version_at_the_head_leaves_the_channels_unreadable() {
    let world = World::new();
    declare(&world, &stable(), None);
    world::misspelled(&world.fakes.policy, &world.head);
    let answer = asked(&world, &ask(&world));
    assert!(matches!(answer.channels, Err(SeamError::Unreadable(_))));
    assert!(matches!(
        answer.installations,
        Err(SeamError::Unreadable(_))
    ));
    assert_eq!(answer.unknown_keys, []);
}

// Requirement: A time in a claim reads as text or as seconds

/// The JSON answers that print a claim's moment, status's whole and an
/// installation's newest report, over a chain and a report signed in
/// `form`. Each envelope's digest, which its form changes, is replaced by
/// the envelope's place.
fn printed_over(form: Form) -> (serde_json::Value, serde_json::Value) {
    signed_in(form, || {
        let world = World::new();
        let [_, (newer, index)] = running(&world, &["srv"]);
        let report = reported_converged(
            &world,
            DEPLOYER,
            ("srv", &stable()),
            (newer.as_str(), &index),
            ("2026-12-05T14:02:11Z", ELEVEN),
        );
        let chain = world.fakes.drive_store.chain(&stable()).unwrap();
        let envelopes: Vec<Envelope> = chain.claims.into_iter().chain([report]).collect();
        let placed = |answer: serde_json::Value| -> serde_json::Value {
            let mut text = answer.to_string();
            for (at, envelope) in envelopes.iter().enumerate() {
                text = text.replace(envelope.digest().as_str(), &format!("envelope {at}"));
            }
            serde_json::from_str(&text).unwrap()
        };
        let newest = timber_core::newest(
            &world.fakes.seams(),
            &inst("srv"),
            &ComponentName::new("lib"),
            &[deployer()],
            None,
        );
        (
            placed(serde_json::to_value(asked(&world, &ask(&world))).unwrap()),
            placed(timber_core::answer_json(&newest)),
        )
    })
}

#[test]
fn claim_form_changes_no_json_answer_that_prints_a_claims_moment() {
    let (status, newest) = printed_over(Form::Before);
    let head = &status["channels"]["value"]["channels"][0]["at"]["value"]["head"];
    assert_eq!(head["at"], AT + 1, "{status}");
    assert_eq!(head["predecessor"], "envelope 0", "{status}");
    assert_eq!(
        newest["value"]["newest"]["report"]["at"], ELEVEN,
        "{newest}"
    );

    assert_eq!(printed_over(Form::Stays), (status, newest));
}
