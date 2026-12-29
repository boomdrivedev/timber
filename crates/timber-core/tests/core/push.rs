//! The step after a landing that writes the cache entries of the build
//! identities its passing verdicts name, over the fakes: only those the
//! checkout's own run left
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks). The push's
//! main paths, after and before a landing, are the conformance suite's
//! cache scenarios.

use crate::world::{self, eco, World, LANDING};
use timber_core::{cache_name_at, push, push_folder, PushAsk, PushedFolder, SIGNED_RESULT};
use timber_fakes::{FakeStore, Fault, ProjectionOp, StoreOp, Times, NOW};
use timber_seams::{
    result_name, BuildId, Digest, LandedResults, Left, Outcome, Seam, SeamError, SeamResult, Why,
};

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

/// A landing that names signed results has the builds of their checks
/// written, whoever signed them, and none that a verdict recorded names.
#[test]
fn a_push_after_a_landing_takes_the_builds_that_its_results_give() {
    let world = World::new();
    let ran = world::passed("web:dist", &BuildId::new("b7e1"), &[Digest::of(b"a file")]);
    let run = world::signed_run(&[ran], "anyone");
    let run = world::result_in(&world.fakes.store, &run);
    world.names(&[world::line("web:dist", &run)]);
    world.verdict("test", &BuildId::new("d5f6"), Outcome::Pass, LANDING);
    let left = ["b7e1", "d5f6"].map(|b| left(b, "test", Outcome::Pass));
    world.fakes.build.left_in(CHECKOUT, left.to_vec());
    let ask = PushAsk {
        branch: world.main.clone(),
        revision: world.head.clone(),
        at: CHECKOUT.into(),
    };
    let answer = push(&world.fakes.seams(), &ask).unwrap();
    let [(build, Ok(_))] = answer.entries.as_slice() else {
        panic!("{answer:?}")
    };
    assert_eq!(*build, BuildId::new("b7e1"));

    world.fakes.store.forget(&result_name(&run));
    match push(&world.fakes.seams(), &ask) {
        Err(SeamError::Refused(r)) => {
            assert!(matches!(r.why, Why::ResultNotStored { .. }), "{r:?}");
        }
        other => panic!("answered {other:?}"),
    }

    let said = LandedResults::LaterEntry { later: None };
    world.fakes.landing.results(&world.head, said);
    match push(&world.fakes.seams(), &ask) {
        Err(SeamError::Refused(r)) => {
            assert!(matches!(r.why, Why::LaterEntry { .. }), "{r:?}");
        }
        other => panic!("answered {other:?}"),
    }
}

/// A result that another repository's run made is refused by name, named by
/// the landing or recorded before landings named any.
#[test]
fn a_push_takes_no_result_of_another_repository() {
    let world = World::new();
    let ran = world::passed("web:dist", &BuildId::new("b7e1"), &[Digest::of(b"a file")]);
    let run = world::result_in(&world.fakes.store, &world::signed_run(&[ran], "anyone"));
    world.names(&[world::line("web:dist", &run)]);
    world.verdict("test", &BuildId::new("d5f6"), Outcome::Pass, LANDING);
    world.is_at(Some(world::SITE));
    let refused = |world: &World| {
        let ask = PushAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            at: CHECKOUT.into(),
        };
        let words = push(&world.fakes.seams(), &ask).unwrap_err().to_string();
        for address in [world::APP, world::SITE] {
            assert!(words.contains(address), "{words}");
        }
    };
    refused(&world);

    world
        .fakes
        .landing
        .results(&world.head, LandedResults::Before);
    refused(&world);
}

/// A landing with no result is refused where its merge queue is too old for
/// timber, saying which one it takes; a landing that records no verdict by its
/// nature is a push with no entry.
#[test]
fn a_push_after_an_older_sluices_landing_says_which_sluice_it_needs() {
    let world = World::new();
    let ask = PushAsk {
        branch: world.main.clone(),
        revision: world.head.clone(),
        at: CHECKOUT.into(),
    };
    let left = vec![left("b7e1", "test", Outcome::Pass)];
    world.fakes.build.left_in(CHECKOUT, left);
    assert_eq!(push(&world.fakes.seams(), &ask).unwrap().entries, []);

    world.fakes.landing.older(&world.head);
    match push(&world.fakes.seams(), &ask) {
        Err(not @ SeamError::Refused(_)) => {
            let words = not.to_string();
            let needs = "timber needs a sluice later than 0.150.1";
            assert!(words.contains(needs), "{words}");
            assert!(words.contains(world.head.as_str()), "{words}");
        }
        other => panic!("answered {other:?}"),
    }
    let writes = world.fakes.store.calls();
    let puts = writes.iter().filter(|c| c.op == StoreOp::PutBytes);
    assert_eq!(puts.count(), 0);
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
    let before = store.contents();
    store.clock(NOW + 60);
    assert_eq!(held_already(pushed(&store, &first)), [true, true]);
    let after = store.contents();
    assert_eq!((&after.held, &after.names), (&before.held, &before.names));
    assert!(after.pushed.values().all(|at| *at == NOW + 60), "{after:?}");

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
    let run = folder(&[
        ("aa.tar", "one"),
        ("bb.tar", "two"),
        (SIGNED_RESULT, "signed"),
    ]);
    store.corrupt(&Digest::of(b"two"), b"broken");
    let answer = pushed(&store, &run).unwrap();
    let entries = answer.entries;
    assert!(entries[0].1.is_ok(), "{entries:?}");
    assert!(
        matches!(entries[1].1, Err(SeamError::Refused(_))),
        "{entries:?}"
    );
    assert_eq!(answer.result, None);
    assert_eq!(store.made_at(&result_name(&Digest::of(b"signed"))), None);
    store.corrupt(&Digest::of(b"two"), b"two");
    assert_eq!(held_already(pushed(&store, &run)), [true, true]);
}

/// The names that `store` was asked to make, each by the bytes it is at, and
/// the reads, in the order asked.
fn made_and_read(store: &FakeStore) -> Vec<(StoreOp, Digest)> {
    let asked = store.calls().into_iter().filter_map(|c| {
        let digest = match c.op {
            StoreOp::Name => &c.given["to"],
            StoreOp::Read => &c.given["digest"],
            _ => return None,
        };
        Some((c.op, Digest::parse(digest.as_str().unwrap()).unwrap()))
    });
    asked.collect()
}

#[test]
fn a_file_that_fails_stops_the_push_before_the_next_and_the_result() {
    let store = FakeStore::new();
    let run = folder(&[
        ("aa.tar", "one"),
        ("bb.tar", "two"),
        ("cc.tar", "three"),
        (SIGNED_RESULT, "signed"),
    ]);
    let fault = Fault::Refused("quota exceeded".into());
    store.fault(StoreOp::PutBytes, fault, Times::AfterNext);
    let first = pushed(&store, &run).unwrap();
    let answers: Vec<(&str, bool)> = first
        .entries
        .iter()
        .map(|(build, entry)| (build.as_str(), entry.is_ok()))
        .collect();
    assert_eq!(answers, [("aa", true), ("bb", false)]);
    assert_eq!(first.result, None);
    let last = store.calls().pop().unwrap();
    assert_eq!(last.op, StoreOp::PutBytes, "the store was asked on");

    store.heal(StoreOp::PutBytes);
    let second = pushed(&store, &run);
    let result = second.as_ref().unwrap().result.clone();
    assert!(!result.unwrap().unwrap().held_already);
    assert_eq!(held_already(second), [true, false, false]);
}

#[test]
fn the_signed_result_is_written_after_each_file_is_read_back() {
    let store = FakeStore::new();
    // By its name the result would come before the second archive.
    let run = folder(&[
        ("aa.tar", "one"),
        (SIGNED_RESULT, "signed"),
        ("tt.tar", "two"),
    ]);
    let answer = pushed(&store, &run).unwrap();
    let [one, two, signed] = ["one", "two", "signed"].map(|b| Digest::of(b.as_bytes()));
    assert_eq!(answer.entries.len(), 2);
    assert_eq!(answer.result.unwrap().unwrap().digest, signed);
    assert_eq!(
        made_and_read(&store),
        [
            (StoreOp::Name, one.clone()),
            (StoreOp::Read, one),
            (StoreOp::Name, two.clone()),
            (StoreOp::Read, two),
            (StoreOp::Name, signed.clone()),
            (StoreOp::Read, signed.clone()),
        ]
    );
    assert_eq!(
        store.contents().names.get(&result_name(&signed)),
        Some(&signed)
    );
}

#[test]
fn a_signed_result_alone_is_refused_and_the_store_asked_nothing() {
    let store = FakeStore::new();
    match pushed(&store, &folder(&[(SIGNED_RESULT, "signed")])) {
        Err(SeamError::Refused(r)) => assert!(r.said.unwrap().starts_with(SIGNED_RESULT)),
        other => panic!("a result alone answered {other:?}"),
    }
    assert_eq!(store.calls(), []);
}

#[test]
fn bytes_pushed_again_take_the_later_moment() {
    let store = FakeStore::new();
    let run = folder(&[("aa.tar", "one"), (SIGNED_RESULT, "signed")]);
    let entry = cache_name_at(&BuildId::new("aa"), &Digest::of(b"one"));
    let result = result_name(&Digest::of(b"signed"));
    let ten_days_later = NOW + 10 * 24 * 60 * 60;
    for (at, held) in [(NOW, false), (ten_days_later, true)] {
        store.clock(at);
        let answer = pushed(&store, &run).unwrap();
        assert_eq!(answer.entries[0].1.as_ref().unwrap().held_already, held);
        assert_eq!(answer.result.unwrap().unwrap().held_already, held);
        for name in [&entry, &result] {
            assert_eq!(store.made_at(name), Some(at), "{name}");
        }
    }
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
