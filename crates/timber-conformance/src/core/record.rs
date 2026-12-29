//! The record's group: the drive's store deleted and its record rebuilt
//! into the drive store from the store and git to the same state, a rebuild
//! recording nothing but publishes and reports, appending no promotion,
//! and naming what it could not read
//! (absent-refused-and-unreadable-are-three-answers,
//! every-record-is-readable-with-no-timber-process-running,
//! timbers-records-are-events-of-its-store-for-each-drive); and, below
//! the marker, each publish's link: a link rebuilt byte for byte from
//! beside its index, and a publish held with no link answered held and
//! left with none (every-publish-signs-a-link-to-its-landing).

use std::path::PathBuf;

use timber_core::{rebuild, status, RebuildAsk, Rebuilt, Status, StatusAsk};
use timber_fakes::{Fault, PolicyOp, StoreOp, Times};
use timber_seams::{DriveStore, Name, Outcome, Publish, Record, Revision, SeamError, SeamResult};

use crate::world::FakeWorld;
use crate::{ok, Scenario};

pub const GROUP: &str = "record";

/// The group runs over [`FakeWorld::two_components`].
pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "everything kept deleted and rebuilt",
            plays: Some("S12"),
            cites: &[63],
            run: everything_kept_deleted_and_rebuilt,
        },
        Scenario {
            name: "a claimed version with no index",
            plays: None,
            cites: &[63],
            run: a_claimed_version_with_no_index,
        },
        Scenario {
            name: "a rebuild records only publishes and reports",
            plays: None,
            cites: &[63],
            run: a_rebuild_records_only_publishes_and_reports,
        },
        Scenario {
            name: "a rebuild that cannot read the store",
            plays: None,
            cites: &[58, 63],
            run: a_rebuild_that_cannot_read_the_store,
        },
        Scenario {
            name: "a link rebuilt",
            plays: None,
            cites: &[63, 144],
            run: a_link_rebuilt,
        },
        Scenario {
            name: "a publish held with no link",
            plays: None,
            cites: &[63, 144],
            run: a_publish_held_with_no_link,
        },
    ]
}

/// `revision` landed with no verdicts, both components' outputs built
/// and passing there.
fn landed(world: &FakeWorld, revision: &Revision) {
    world.land(revision, &[]);
    world.outputs(
        revision,
        &[("library", Outcome::Pass), ("server", Outcome::Pass)],
    );
}

/// Both components published at the start, `lib-v0.1.0` and
/// `app-v0.1.0`, and `lib` again at the head, `lib-v0.2.0`.
fn published(world: &FakeWorld) {
    for revision in [&world.start, &world.head] {
        landed(world, revision);
        let answer = ok(world.publish(&world.ask(revision)), "the publish");
        for (component, published) in answer.components {
            ok(published, &format!("the publish of {component}"));
        }
    }
}

fn rebuilt(world: &FakeWorld) -> SeamResult<Rebuilt> {
    let history = world.history();
    let ask = RebuildAsk {
        branch: world.main.clone(),
        revision: world.head.clone(),
        store: world.store(),
    };
    rebuild(&world.seams(), &history, &ask)
}

/// Each publish the drive store holds, by its component and tag, and its
/// JSON.
fn record(world: &FakeWorld) -> Vec<(PathBuf, Vec<u8>)> {
    world
        .record()
        .into_iter()
        .map(|(path, bytes, _)| (path, bytes))
        .collect()
}

fn status_of(world: &FakeWorld) -> Status {
    ok(
        status(
            &world.fakes.drive_store,
            &world.history(),
            &StatusAsk::default(),
        ),
        "status",
    )
}

/// Whether the drive store holds a publish of `tag`, of `component`.
fn holds(world: &FakeWorld, component: &str, tag: &str) -> bool {
    world
        .record()
        .iter()
        .any(|(path, _, _)| *path == PathBuf::from(component).join(format!("{tag}.json")))
}

fn everything_kept_deleted_and_rebuilt(world: &FakeWorld) {
    published(world);
    let before = record(world);
    let tags: Vec<String> = before
        .iter()
        .map(|(p, _)| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        tags,
        ["app-v0.1.0", "lib-v0.1.0", "lib-v0.2.0"],
        "the publishes kept other versions"
    );
    let answered = status_of(world);
    world.delete_record();
    assert_eq!(world.record(), [], "the record was not deleted");

    let answer = ok(rebuilt(world), "the rebuild");
    for (entry, written) in &answer.entries {
        assert!(written.is_ok(), "{} answered {written:?}", entry.tag);
    }
    assert_eq!(
        record(world),
        before,
        "the rebuilt record holds other files or other bytes"
    );
    assert_eq!(
        status_of(world),
        answered,
        "status answers otherwise after the rebuild"
    );
    assert_eq!(
        world.files_beside_git(),
        Vec::<std::path::PathBuf>::new(),
        "a record or copy file was written beside git"
    );
}

fn a_claimed_version_with_no_index(world: &FakeWorld) {
    published(world);
    world.delete_record();
    world.fakes.store.forget(&Name::new("app:app-v0.1.0"));
    ok(rebuilt(world), "the rebuild");
    assert!(
        !holds(world, "app", "app-v0.1.0"),
        "a version whose name the store does not hold was rebuilt"
    );
    for tag in ["lib-v0.1.0", "lib-v0.2.0"] {
        assert!(holds(world, "lib", tag), "{tag} was not rebuilt");
    }
}

fn a_rebuild_records_only_publishes_and_reports(world: &FakeWorld) {
    published(world);
    world.delete_record();
    let (writes, store) = (world.writes(), world.store_calls().len());
    let (signer, build, policy, drive_store, targets) = (
        world.fakes.signer.calls().len(),
        world.build_calls().len(),
        world.fakes.policy.calls().len(),
        world.drive_store_calls().len(),
        world.target_calls().len(),
    );
    let projections: Vec<usize> = world
        .fakes
        .projections
        .values()
        .map(|p| p.calls().len())
        .collect();

    ok(rebuilt(world), "the rebuild");
    assert_eq!(world.writes(), writes, "the rebuild wrote to the store");
    let asked: Vec<StoreOp> = world.store_calls().split_off(store);
    assert!(
        !asked.is_empty()
            && asked
                .iter()
                .all(|op| matches!(op, StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf)),
        "the store was asked {asked:?}, not only to resolve and read"
    );
    assert_eq!(
        world.fakes.signer.calls().len(),
        signer,
        "a signer was asked"
    );
    assert_eq!(world.build_calls().len(), build, "the build was asked");
    // The declarations and the installations at the landed revision, the
    // keys that a policy was read without, and nothing more.
    let asked: Vec<PolicyOp> = world.fakes.policy.calls()[policy..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert!(
        asked.iter().all(|op| matches!(
            op,
            PolicyOp::Declarations | PolicyOp::Installations | PolicyOp::UnknownKeys
        )),
        "the policy was asked {asked:?}"
    );
    assert!(
        world.drive_store_calls()[drive_store..]
            .iter()
            .all(|op| *op != timber_fakes::DriveStoreOp::Append),
        "the rebuild appended a promotion"
    );
    assert_eq!(world.target_calls().len(), targets, "a target was asked");
    let after: Vec<usize> = world
        .fakes
        .projections
        .values()
        .map(|p| p.calls().len())
        .collect();
    assert_eq!(after, projections, "a projection was asked");
    assert_eq!(world.record().len(), 3, "the record was not rebuilt");
}

fn a_rebuild_that_cannot_read_the_store(world: &FakeWorld) {
    published(world);
    world.delete_record();
    world.fakes.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    match rebuilt(world) {
        Err(SeamError::Unreadable(u)) => assert_eq!(
            u.said.as_deref(),
            Some("connection refused"),
            "the store's words were not carried verbatim"
        ),
        other => panic!("a rebuild over a store it cannot read answered {other:?}"),
    }
    assert_eq!(world.record(), [], "a publish was recorded");
}

/// Every publish the drive store holds.
fn publishes(world: &FakeWorld) -> Vec<Publish> {
    ok(
        world.fakes.drive_store.published(None),
        "the drive store's publishes",
    )
}

fn a_link_rebuilt(world: &FakeWorld) {
    published(world);
    let before = publishes(world);
    assert!(
        before.iter().all(|p| p.link.is_some()),
        "a publish was recorded with no link: {before:?}"
    );
    world.delete_record();

    let answer = ok(rebuilt(world), "the rebuild");
    for (entry, written) in &answer.entries {
        assert!(written.is_ok(), "{} answered {written:?}", entry.tag);
    }
    let after = publishes(world);
    assert_eq!(
        after.len(),
        before.len(),
        "the rebuild kept other publishes"
    );
    for publish in &before {
        let rebuilt = after
            .iter()
            .find(|p| p.component == publish.component && p.version == publish.version)
            .unwrap_or_else(|| panic!("{} was not rebuilt", publish.tag));
        let (was, is) = (publish.link.as_ref(), rebuilt.link.as_ref());
        assert_eq!(
            is.map(timber_seams::Envelope::written),
            was.map(timber_seams::Envelope::written),
            "{}'s link was not rebuilt byte for byte",
            publish.tag
        );
    }
}

fn a_publish_held_with_no_link(world: &FakeWorld) {
    published(world);
    let held = publishes(world);
    world.delete_record();
    for publish in &held {
        ok(
            world.fakes.drive_store.record(&Record::Publish(Publish {
                link: None,
                ..publish.clone()
            })),
            "the record of a publish with no link",
        );
    }

    let answer = ok(rebuilt(world), "the rebuild");
    assert!(!answer.entries.is_empty(), "nothing was rebuilt");
    for (entry, written) in &answer.entries {
        assert_eq!(
            written,
            &Ok(timber_core::RecordedAs::Held),
            "{} held with no link was not answered held",
            entry.tag
        );
        assert!(
            entry.link.is_some(),
            "{}'s index carries no link to rebuild",
            entry.tag
        );
    }
    for publish in publishes(world) {
        assert_eq!(
            publish.link, None,
            "{}'s publish held with no link was changed",
            publish.tag
        );
    }
}
