//! The step after a landing that writes the cache entries of the build
//! identities its passing verdicts name, over the fakes: only those the
//! checkout's own run left
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks). The push's
//! main paths, after and before a landing, are the conformance suite's
//! cache scenarios.

use crate::world::{eco, World, LANDING};
use timber_core::{cache_name_at, push, push_folder, PushAsk, PushedFolder};
use timber_fakes::{FakeStore, ProjectionOp, StoreOp};
use timber_seams::{BuildId, Digest, Left, Outcome, Seam, SeamError, SeamResult};

/// The checkout a check job's run is pushed from.
const CHECKOUT: &str = "/runner/work/repo";

/// One build identity a run left: its one task, its outcome, and a file.
fn left(b: &str, task: &str, outcome: Outcome) -> Left {
    Left {
        build: BuildId::new(b),
        tasks: vec![task.into()],
        outcome,
        files: vec![format!("{CHECKOUT}/{task}/dist/out")],
    }
}

#[test]
fn a_build_the_checkouts_run_did_not_leave_is_absent_naming_the_checkout() {
    let world = World::new();
    for b in ["b7e1", "d5f6"] {
        world.verdict("test", &BuildId::new(b), Outcome::Pass, LANDING);
    }
    world
        .fakes
        .build
        .left_in(CHECKOUT, vec![left("b7e1", "test", Outcome::Pass)]);
    let answer = push(
        &world.fakes.seams(),
        &PushAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            at: CHECKOUT.into(),
        },
    )
    .unwrap_or_else(|not| panic!("the push answered {not:?}"));
    let (b, written) = &answer.entries[0];
    assert_eq!(*b, BuildId::new("b7e1"));
    assert!(written.is_ok(), "{written:?}");
    match &answer.entries[1] {
        (b, Err(SeamError::Absent(a))) => {
            assert_eq!(*b, BuildId::new("d5f6"));
            assert_eq!(a.source.seam, Seam::Build);
            assert!(
                a.what.contains("d5f6") && a.what.contains(CHECKOUT),
                "{}",
                a.what
            );
        }
        other => panic!("the build not left answered {other:?}"),
    }
    let packed: Vec<String> = world.fakes.projections[&eco("eco-a")]
        .calls()
        .into_iter()
        .filter(|c| c.op == ProjectionOp::Pack)
        .map(|c| c.given["build"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(packed, ["b7e1"], "d5f6 was packed");
}

/// A folder of a run's files, each a name and its bytes.
fn folder(files: &[(&str, &str)]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    for (name, bytes) in files {
        std::fs::write(folder.path().join(name), bytes).unwrap();
    }
    folder
}

/// The push of `folder`, whose files are named by their builds and `.tar`.
fn pushed(store: &FakeStore, folder: &tempfile::TempDir) -> SeamResult<PushedFolder> {
    push_folder(store, folder.path(), |name| {
        name.strip_suffix(".tar").map(BuildId::new)
    })
}

/// Whether each file was held before the push, every one of them held now.
fn held_already(answer: SeamResult<PushedFolder>) -> Vec<bool> {
    let entries = answer.unwrap().entries;
    entries
        .into_iter()
        .map(|(_, e)| e.unwrap().held_already)
        .collect()
}

#[test]
fn a_folder_pushed_twice_writes_once_and_other_bytes_of_a_build_stand_beside_the_first() {
    let store = FakeStore::new();
    let first = folder(&[("aa.tar", "one"), ("bb.tar", "two")]);
    assert_eq!(held_already(pushed(&store, &first)), [false, false]);
    let held = store.contents();
    assert_eq!(held_already(pushed(&store, &first)), [true, true]);
    assert_eq!(store.contents(), held);

    let other = folder(&[("aa.tar", "other")]);
    assert_eq!(held_already(pushed(&store, &other)), [false]);
    let names = store.contents().names;
    assert_eq!(names.len(), 3, "{names:?}");
    for (build, bytes) in [("aa", "one"), ("bb", "two"), ("aa", "other")] {
        let digest = Digest::of(bytes.as_bytes());
        let name = cache_name_at(&BuildId::new(build), &digest);
        assert_eq!(names.get(&name), Some(&digest));
    }
}

#[test]
fn a_folder_with_a_link_a_folder_or_a_name_of_no_build_is_refused_and_none_of_it_written() {
    let linked = folder(&[("aa.tar", "one")]);
    std::os::unix::fs::symlink("aa.tar", linked.path().join("bb.tar")).unwrap();
    let nested = folder(&[("aa.tar", "one")]);
    std::fs::create_dir(nested.path().join("cc.tar")).unwrap();
    let unnamed = folder(&[("aa.tar", "one"), ("notes.txt", "two")]);
    for (folder, name) in [
        (linked, "bb.tar"),
        (nested, "cc.tar"),
        (unnamed, "notes.txt"),
    ] {
        let store = FakeStore::new();
        match pushed(&store, &folder) {
            Err(SeamError::Refused(r)) => assert!(r.said.unwrap().starts_with(name)),
            other => panic!("{name}: {other:?}"),
        }
        assert_eq!(store.calls(), [], "{name}: the store was asked");
    }
}

#[test]
fn an_entry_that_gives_other_bytes_back_is_refused_and_a_second_push_ends_it() {
    let store = FakeStore::new();
    let run = folder(&[("aa.tar", "one"), ("bb.tar", "two")]);
    store.corrupt(&Digest::of(b"two"), b"broken");
    let entries = pushed(&store, &run).unwrap().entries;
    assert!(entries[0].1.is_ok(), "{entries:?}");
    assert!(
        matches!(entries[1].1, Err(SeamError::Refused(_))),
        "{entries:?}"
    );
    store.corrupt(&Digest::of(b"two"), b"two");
    assert_eq!(held_already(pushed(&store, &run)), [true, true]);
}

#[test]
fn an_empty_folder_writes_nothing_and_one_that_is_not_there_is_unreadable() {
    let store = FakeStore::new();
    let none = folder(&[]);
    assert_eq!(pushed(&store, &none).unwrap().entries, []);
    let gone = none.path().join("gone");
    let answer = push_folder(&store, &gone, |_| None);
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    let asked: Vec<StoreOp> = store.calls().into_iter().map(|c| c.op).collect();
    assert_eq!(asked, []);
}
