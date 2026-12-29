//! The version stores' group: each version read, and each later claim
//! about it written, in the store its publish record names, whatever the
//! command binds (a-published-version-stays-where-it-was-published). The
//! world's bound store is the fakes' own, and each other store is one the
//! world's opener holds by the name a record keeps; a record's store bound
//! for the checkout's repository is the live opener's, which the binary's
//! own tests read.

use serde_json::json;
use timber_core::{apply, Applied, ApplyAsk, Promoted, Published, To};
use timber_fakes::{DriveStoreOp, FakeStore, FakeTarget, Fault, StoreOp, TargetOp, Times};
use timber_seams::{
    channel_name, AgentRules, Audience, ChannelId, ChannelName, Claim, ClaimKind, ComponentName,
    DeclaredInstallation, Digest, DriveStore, Envelope, IndexMeta, InstallationName, Manifest,
    Name, Publish, Record, Required, Revision, Running, Seam, SeamError, SeamResult, Signer,
    SignerId, Source, Store, TargetProfile, TargetTable, Version, Why, REPOSITORY_COMPONENT,
};

use crate::core::publish::{landed, one};
use crate::world::{rebuilt, FakeWorld, HOST, REBUILDER, STABLE, TARGET, WHEN};
use crate::{ok, Scenario};

pub const GROUP: &str = "version_stores";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        Scenario {
            name: "a version published before the registry changed",
            plays: None,
            cites: &[33, 39, 101],
            run: a_version_published_before_the_registry_changed,
        },
        Scenario {
            name: "an apply of a version in another store",
            plays: None,
            cites: &[40, 42, 88, 90, 136],
            run: an_apply_of_a_version_in_another_store,
        },
        Scenario {
            name: "a registry recorded",
            plays: None,
            cites: &[3, 9, 80],
            run: a_registry_recorded,
        },
        Scenario {
            name: "a layout recorded",
            plays: None,
            cites: &[58, 59],
            run: a_layout_recorded,
        },
        Scenario {
            name: "a store of no form",
            plays: None,
            cites: &[58, 59],
            run: a_store_of_no_form,
        },
        Scenario {
            name: "a drive of no account",
            plays: None,
            cites: &[3, 9, 80],
            run: a_drive_of_no_account,
        },
        Scenario {
            name: "an account's drive",
            plays: None,
            cites: &[33, 39, 101],
            run: an_accounts_drive,
        },
        Scenario {
            name: "an owner deleted the version",
            plays: None,
            cites: &[33, 39, 101],
            run: an_owner_deleted_the_version,
        },
        Scenario {
            name: "an apply of a version the store lost",
            plays: None,
            cites: &[40, 42, 88, 90, 136],
            run: an_apply_of_a_version_the_store_lost,
        },
        Scenario {
            name: "a promotion's claim",
            plays: None,
            cites: &[106, 109],
            run: a_promotions_claim,
        },
        Scenario {
            name: "a report",
            plays: None,
            cites: &[40, 42, 88, 90, 136],
            run: a_report,
        },
        Scenario {
            name: "a store that takes no write",
            plays: None,
            cites: &[106, 109],
            run: a_store_that_takes_no_write,
        },
        Scenario {
            name: "a channel moved across two stores",
            plays: None,
            cites: &[106, 109],
            run: a_channel_moved_across_two_stores,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
    ]
}

/// The store a record names in the scenarios of a version published
/// before its account named another registry.
const FIRST: &str = "first";

/// The store the later version's record names.
const SECOND: &str = "second";

/// The registry the record names where an owner deleted the version.
const R1: &str = "registry localhost:5000/r1";

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new(STABLE))
}

fn to(version: &str) -> To {
    To::Version(Version::new(version))
}

fn store(name: &str) -> Source {
    Source::new(Seam::Store, name)
}

/// `revision` landed with its passing verdicts, each build's cache entry
/// pushed into the store `name`, and published into it, its index
/// carrying the rebuild signer's matching rebuild there; the index.
fn published_into(world: &FakeWorld, name: &str, revision: &Revision) -> Digest {
    let verdicts = landed(world, revision);
    let into = world.fakes.stores.add(name);
    world.pushed_into(&into, &verdicts);
    let published = ok(
        one(world.publish_into(name, &world.ask(revision))),
        "the publish",
    );
    let Published::Version { index, .. } = published else {
        panic!("{revision} was not published: {published:?}")
    };
    let theirs = timber_fakes::FakeSigner::new();
    let id = SignerId::new(REBUILDER);
    theirs.hold(&id);
    let rebuild = Claim {
        subject: index.clone(),
        kind: ClaimKind::Rebuild,
        revision: revision.clone(),
        build: None,
        body: rebuilt(revision, true),
    };
    let envelope = ok(theirs.sign(&rebuild, &id), "the rebuild's sign");
    ok(into.attach(&index, &envelope), "the rebuild's attach");
    index
}

/// 0.1.0 published at `start` into `first`, 0.2.0 at `head` into
/// `second`, and `stable`'s policy requiring a rebuild; the two indexes.
fn two_into(world: &FakeWorld, first: &str, second: &str) -> (Digest, Digest) {
    let one = published_into(world, first, &world.start);
    let two = published_into(world, second, &world.head);
    world.channel_policy(STABLE, true, None);
    (one, two)
}

/// The store the world's opener holds as `name`.
fn held(world: &FakeWorld, name: &str) -> FakeStore {
    world
        .fakes
        .stores
        .get(name)
        .unwrap_or_else(|| panic!("the opener holds no {name}"))
}

/// Whether `store` was asked to read anything of a version: an index, its
/// claims, or a version's name resolved.
fn read_a_version(store: &FakeStore) -> bool {
    store.calls().iter().any(|c| match c.op {
        StoreOp::Read | StoreOp::BytesOf | StoreOp::ClaimsOf => true,
        StoreOp::Resolve => c.given["name"]
            .as_str()
            .is_some_and(|name| !name.starts_with("channel/") && name != STABLE),
        _ => false,
    })
}

/// The promotion claims `store` holds beside `index`, none where it
/// holds no index.
fn promotions_on(store: &FakeStore, index: &Digest) -> Vec<Digest> {
    store
        .claims_of(index)
        .unwrap_or_default()
        .iter()
        .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Promotion))
        .map(Envelope::digest)
        .collect()
}

fn moved(answer: SeamResult<Promoted>, asked: &str) -> (Digest, SeamResult<timber_core::Mirrored>) {
    match answer {
        Ok(Promoted::Moved { claim, store, .. }) => (claim, store),
        other => panic!("{asked} answered {other:?}, not a move"),
    }
}

/// The appends the drive store was asked.
fn appends(world: &FakeWorld) -> usize {
    world
        .drive_store_calls()
        .iter()
        .filter(|op| **op == DriveStoreOp::Append)
        .count()
}

fn a_version_published_before_the_registry_changed(world: &FakeWorld) {
    let (first, _) = two_into(world, FIRST, FIRST);
    ok(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "stable to 0.1.0",
    );
    let read: Vec<serde_json::Value> = held(world, FIRST)
        .calls()
        .iter()
        .filter(|c| c.op == StoreOp::ClaimsOf)
        .map(|c| c.given["digest"].clone())
        .collect();
    assert!(
        read.contains(&json!(first)),
        "0.1.0's claims were not read in the store its record names"
    );
    assert!(
        !read_a_version(&world.fakes.store),
        "the bound store was asked of 0.1.0: {:?}",
        world.fakes.store.calls()
    );
}

/// The installation the group applies.
fn cache() -> InstallationName {
    InstallationName::new("cache")
}

fn target(world: &FakeWorld) -> FakeTarget {
    world.fakes.targets[&TargetProfile::new(TARGET)].clone()
}

/// Both versions published into `name`, `stable` moved to 0.2.0, and
/// `cache` declared at the head following `stable` on the fake target,
/// which runs 0.1.0; the head's index.
fn applying_into(world: &FakeWorld, name: &str) -> Digest {
    let (first, second) = two_into(world, name, name);
    ok(
        world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
        "stable to 0.2.0",
    );
    world.fakes.policy.declares_at(
        &world.head,
        DeclaredInstallation {
            name: cache(),
            channel: stable(),
            waits: false,
            approvers: vec![],
            target: Some(TargetTable {
                profile: TargetProfile::new(TARGET),
                settings: json!({ "at": "a place of its own" }),
                definition: None,
            }),
            applied_by: None,
            address: None,
            setup: vec![],
            agents: AgentRules::default(),
        },
    );
    let target = target(world);
    target.runs(
        &cache(),
        Running {
            digest: first,
            converged_at: "2026-01-01T00:00:00Z".into(),
            note: None,
        },
    );
    target.at("2026-11-05T09:00:00Z");
    second
}

fn applied(world: &FakeWorld) -> SeamResult<Applied> {
    apply(
        &world.seams(),
        &world.history(),
        &ApplyAsk {
            branch: world.main.clone(),
            component: None,
            installation: cache(),
            signer: SignerId::new(HOST),
            at: WHEN,
        },
    )
}

fn an_apply_of_a_version_in_another_store(world: &FakeWorld) {
    let head = applying_into(world, FIRST);
    let before = held(world, FIRST).calls().len();
    let bound = world.fakes.store.calls().len();
    ok(applied(world), "the apply");
    assert!(
        held(world, FIRST).calls()[before..]
            .iter()
            .any(|c| c.op == StoreOp::ClaimsOf && c.given["digest"] == json!(head)),
        "the head was not judged in the store its record names"
    );
    let handed = target(world)
        .calls()
        .into_iter()
        .find(|c| c.op == TargetOp::Apply)
        .expect("the target was asked to apply");
    assert_eq!(handed.given["version"]["index"], json!(head));
    assert_eq!(handed.given["version"]["store"], json!(store(FIRST)));
    assert!(
        !world.fakes.store.calls()[bound..]
            .iter()
            .any(|c| matches!(c.op, StoreOp::Read | StoreOp::ClaimsOf | StoreOp::Attach)),
        "the bound store was asked of the head"
    );
}

/// Acceptance requiring nothing, so verify tells what is attached.
fn accepting(world: &FakeWorld) {
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance { claims: vec![] },
    );
}

fn a_registry_recorded(world: &FakeWorld) {
    let index = published_into(world, R1, &world.head);
    accepting(world);
    let verified = ok(
        world.verify(&world.verify_ask("0.2.0", Audience::Acceptance)),
        "verify",
    );
    assert_eq!(verified.index, index);
    assert!(
        held(world, R1)
            .calls()
            .iter()
            .any(|c| c.op == StoreOp::Read && c.given["digest"] == json!(index)),
        "the index was not read in the registry the record names"
    );
    assert!(!read_a_version(&world.fakes.store));
}

/// `0.2.0` recorded at an index in the store `named`, which the opener
/// holds none of; the index.
fn recorded_nowhere(world: &FakeWorld, named: &str) -> Digest {
    let index = Digest::of(b"an index the opener cannot reach");
    ok(
        world.fakes.drive_store.record(&Record::Publish(Publish {
            component: ComponentName::new(REPOSITORY_COMPONENT),
            version: Version::new("0.2.0"),
            tag: "v0.2.0".into(),
            revision: world.head.clone(),
            branch: world.main.clone(),
            index: index.clone(),
            store: store(named),
            notes: None,
            link: None,
            outputs: vec![],
        })),
        "the record",
    );
    landed(world, &world.head);
    accepting(world);
    index
}

/// verify of 0.2.0 recorded in `named`, which the opener cannot open:
/// unreadable naming it, no other store asked and nothing written.
fn unreadable_naming(world: &FakeWorld, named: &str) {
    recorded_nowhere(world, named);
    let written = world.writes().len();
    match world.verify(&world.verify_ask("0.2.0", Audience::Acceptance)) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains(named), "{u:?}");
        }
        other => panic!("verify answered {other:?}, not unreadable"),
    }
    assert!(!read_a_version(&world.fakes.store));
    assert_eq!(world.writes().len(), written, "something was written");
    assert!(world.fakes.stores.get(named).is_none(), "{named} was made");
}

fn a_layout_recorded(world: &FakeWorld) {
    unreadable_naming(world, "layout /srv/timber");
}

fn a_store_of_no_form(world: &FakeWorld) {
    unreadable_naming(world, "tape /dev/st0");
}

fn a_drive_of_no_account(world: &FakeWorld) {
    landed(world, &world.start);
    landed(world, &world.head);
    accepting(world);
    let index = IndexMeta::new(
        ComponentName::new(REPOSITORY_COMPONENT),
        Version::new("0.1.0"),
        vec![],
    )
    .expect("an index of no artifact");
    let index = ok(
        world.fakes.store.put_artifact(&Manifest::Index(index)),
        "the index's put",
    )
    .digest;
    ok(
        world.fakes.store.name(&Name::new("v0.1.0"), &index, None),
        "the version's name",
    );
    let verified = ok(
        world.verify(&world.verify_ask("0.1.0", Audience::Acceptance)),
        "verify",
    );
    assert_eq!(verified.index, index);
}

fn an_accounts_drive(world: &FakeWorld) {
    two_into(world, FIRST, FIRST);
    let (signs, appended) = (world.signs(), appends(world));
    match world.ask_move(&world.promote_ask(STABLE, to("0.9.0"))) {
        Err(SeamError::Absent(a)) => {
            assert!(a.what.contains("v0.9.0"), "{a:?}");
            assert_eq!(a.source.seam, Seam::Store, "{a:?}");
        }
        other => panic!("a move to a version no store holds answered {other:?}"),
    }
    assert_eq!(world.signs(), signs, "something was asked to be signed");
    assert_eq!(appends(world), appended, "something was appended");
}

fn an_owner_deleted_the_version(world: &FakeWorld) {
    let (first, _) = two_into(world, R1, R1);
    world.fakes.stores.bind(R1, FakeStore::named(R1));
    let refusals = world.fakes.drive_store.refusals_recorded().len();
    let appended = appends(world);
    let answer = world.promote(&world.promote_ask(STABLE, to("0.1.0")));
    let words = answer.as_ref().map(drop).unwrap_err().to_string();
    match answer {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::Unserved {
                store: R1.into(),
                index: first.clone(),
            }
        ),
        other => panic!("a move to a version its store lost answered {other:?}"),
    }
    assert!(words.contains("localhost:5000/r1"), "{words}");
    assert!(words.contains(first.as_str()), "{words}");
    assert_eq!(
        world.fakes.drive_store.refusals_recorded().len(),
        refusals + 1,
        "the refused promotion was not recorded"
    );
    assert_eq!(appends(world), appended, "the refused move was appended");
}

fn an_apply_of_a_version_the_store_lost(world: &FakeWorld) {
    let head = applying_into(world, FIRST);
    world.fakes.stores.bind(FIRST, FakeStore::named(FIRST));
    let refusals = world.fakes.drive_store.refusals_recorded().len();
    let asked = target(world).calls().len();
    match applied(world) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::Unserved {
                store: FIRST.into(),
                index: head.clone(),
            }
        ),
        other => panic!("an apply of a version its store lost answered {other:?}"),
    }
    assert!(
        !target(world).calls()[asked..]
            .iter()
            .any(|c| matches!(c.op, TargetOp::Apply | TargetOp::Desired)),
        "the target was asked to apply"
    );
    let recorded = world.fakes.drive_store.refusals_recorded();
    assert_eq!(recorded.len(), refusals + 1);
    assert_eq!(recorded[refusals].act, timber_seams::Act::Apply);
    assert_eq!(recorded[refusals].index, Some(head));
}

fn a_promotions_claim(world: &FakeWorld) {
    let (first, _) = two_into(world, FIRST, FIRST);
    let (claim, mirrored) = moved(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "stable to 0.1.0",
    );
    ok(mirrored, "the mirror");
    assert_eq!(promotions_on(&held(world, FIRST), &first), vec![claim]);
    assert!(
        world.fakes.store.contents().attached.is_empty(),
        "the bound store holds a claim"
    );
}

fn a_report(world: &FakeWorld) {
    let head = applying_into(world, FIRST);
    let answer = ok(applied(world), "the apply");
    let report = ok(answer.report, "the report");
    let reports: Vec<Digest> = ok(held(world, FIRST).claims_of(&head), "the head's claims")
        .iter()
        .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Report))
        .map(Envelope::digest)
        .collect();
    assert_eq!(reports, vec![report]);
    assert!(world.fakes.store.contents().attached.is_empty());
}

fn a_store_that_takes_no_write(world: &FakeWorld) {
    let (first, _) = two_into(world, FIRST, FIRST);
    let into = held(world, FIRST);
    for op in [StoreOp::Attach, StoreOp::Name] {
        into.fault(
            op,
            Fault::Refused("the store is read-only".into()),
            Times::UntilHealed,
        );
    }
    let (claim, mirrored) = moved(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "stable to 0.1.0",
    );
    match mirrored {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, store(FIRST));
            assert_eq!(r.said.as_deref(), Some("the store is read-only"));
        }
        other => panic!("the mirror answered {other:?}"),
    }
    let chain = ok(world.fakes.drive_store.chain(&stable()), "the chain");
    assert_eq!(
        chain
            .claims
            .iter()
            .map(Envelope::digest)
            .collect::<Vec<_>>(),
        vec![claim]
    );
    into.heal(StoreOp::Attach);
    assert!(promotions_on(&into, &first).is_empty());
    assert!(world.fakes.store.contents().attached.is_empty());
}

fn a_channel_moved_across_two_stores(world: &FakeWorld) {
    let (first, second) = two_into(world, FIRST, SECOND);
    ok(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "stable to 0.1.0",
    );
    ok(
        moved(
            world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
            "stable to 0.2.0",
        )
        .1,
        "the mirror",
    );
    let name = channel_name(&stable());
    assert_eq!(
        ok(held(world, SECOND).resolve(&name), "second's name"),
        second
    );
    assert_eq!(ok(held(world, FIRST).resolve(&name), "first's name"), first);
    assert!(world
        .fakes
        .store
        .contents()
        .names
        .keys()
        .all(|n| *n != name));
}
