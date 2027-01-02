//! The signed results that a landing names, as a publish takes them from the
//! store and from the roots that the repository left: a lost one refused
//! with the landing's command, one of a signer that the policy does not name
//! refused, and one that only a root left holds copied after its files. What
//! a result has to say is the module's own unit tests'.

use timber_core::{cache_name, cache_name_at, Published};
use timber_fakes::{Call, FakeDriveStore, FakeStore, StoreOp};
use timber_seams::{
    result_name, Check, Digest, LandedResult, Name, RepositoryName, SeamError, SeamResult,
    SignerId, Store as _, Why,
};

use crate::world::{self, World, LANDING};

/// `lib`'s two outputs, whose tasks are `<output>:make`.
const LIB: [&str; 2] = ["lib-pack", "lib-docs"];

fn publish_lib(world: &World) -> SeamResult<Published> {
    world.publish_one(&world.ask_for("lib"))
}

/// Why `answer` is refused, and the refusal's words.
fn refused(answer: SeamResult<Published>) -> (Why, String) {
    match answer {
        Err(SeamError::Refused(r)) => (r.why.clone(), SeamError::Refused(r).to_string()),
        other => panic!("not refused: {other:?}"),
    }
}

/// No version of `lib` was claimed, and the bound store was offered nothing
/// since its `since`th call.
fn nothing_claimed_or_written(world: &World, since: usize) {
    let tags = world.repo.tags(None);
    assert!(!tags.iter().any(|t| t.starts_with("lib-v0.2")), "{tags:?}");
    assert_eq!(names_made(world, since), Vec::<Name>::new());
    let puts = |call: &&Call<StoreOp>| call.op == StoreOp::PutBytes;
    let calls = world.fakes.store.calls();
    assert_eq!(calls[since..].iter().filter(puts).count(), 0);
}

/// Each name that the bound store was asked to make since its `since`th
/// call, in order.
fn names_made(world: &World, since: usize) -> Vec<Name> {
    world.fakes.store.calls()[since..]
        .iter()
        .filter(|call| call.op == StoreOp::Name)
        .map(|call| Name::new(call.given["name"].as_str().unwrap()))
        .collect()
}

fn root(owner: &str, name: &str) -> RepositoryName {
    RepositoryName {
        owner: owner.into(),
        name: name.into(),
    }
}

/// The repository's record naming `acme/old`, `acme/app` and the bound
/// `acme/site`, with a store of its own for each of the two left, the oldest
/// first.
fn renamed_twice(world: &World) -> (FakeStore, FakeStore) {
    let landed =
        timber_core::Landed::check(&world.fakes.landing.clone(), &world.main, &world.head).unwrap();
    let (oldest, last) = (FakeStore::new(), FakeStore::new());
    for (name, store) in [("old", Some(&oldest)), ("app", Some(&last)), ("site", None)] {
        let root = root("acme", name);
        world.history().record_root(&landed, &root).unwrap();
        match store {
            Some(store) => world
                .fakes
                .roots
                .leave(&root, store, &FakeDriveStore::new()),
            None => world.fakes.roots.bind(&root),
        }
    }
    (oldest, last)
}

/// What changed `store` since its `since`th call.
fn written(store: &FakeStore, since: usize) -> Vec<StoreOp> {
    store.calls()[since..]
        .iter()
        .map(|call| call.op)
        .filter(|op| !matches!(op, StoreOp::Resolve | StoreOp::Read))
        .collect()
}

#[test]
fn a_result_the_store_lacks_is_refused_with_the_command() {
    let world = World::new();
    let gone = Digest::of(b"a result that is gone");
    let mut lines = world.results_in(&world.fakes.store, &LIB);
    lines[1].digest = gone.clone();
    world.names(&lines);
    let since = world.fakes.store.calls().len();
    let (why, said) = refused(publish_lib(&world));
    assert_eq!(
        why,
        Why::ResultNotStored {
            check: Check::new("lib-docs:make"),
            result: gone,
            file: None,
            again: format!("fake again main {} lib-docs:make", world.head),
        }
    );
    assert!(said.contains("within 7 days"), "{said}");
    nothing_claimed_or_written(&world, since);
}

#[test]
fn a_result_of_a_signer_the_policy_does_not_name_is_refused() {
    let world = World::new();
    let lines = world.results_in(&world.fakes.store, &LIB);
    world.names(&lines);
    let since = world.fakes.store.calls().len();
    let checks = |of: &[&str]| of.iter().map(|c| Check::new(*c)).collect::<Vec<_>>();
    let both = checks(&["lib-pack:make", "lib-docs:make"]);
    for (listing, why) in [
        (
            world::verdicts_by("stranger", both),
            "no signer that the policy names signed it",
        ),
        (
            world::verdicts_by(LANDING, checks(&["lib-docs:make"])),
            "claim no verdict of lib-pack:make. To name it, write under [signers.landing]: \
             checks = [\"lib-docs:make\", \"lib-pack:make\"]",
        ),
    ] {
        world.fakes.policy.signers(&[listing]);
        let said = refused(publish_lib(&world)).1;
        assert!(said.contains("lib-pack:make"), "{said}");
        assert!(said.contains(lines[0].digest.as_str()), "{said}");
        assert!(said.contains(why), "{said}");
        nothing_claimed_or_written(&world, since);
    }
}

/// The store is every branch's, so a name of a build can hold what a bolt
/// pushed: `main`'s publish takes the file that `main`'s own signed result names
/// and no other bytes (a-pass-names-the-digest-of-each-file-its-check-made).
#[test]
fn a_file_that_a_bolt_pushed_under_the_same_name_is_refused() {
    let world = World::new();
    let store = &world.fakes.store;
    let build = world::build_of("lib-pack", &world.head);
    let mains = "the file that main's check made";
    let made = Digest::of(mains.as_bytes());
    let run = world::signed_run(
        &[world::passed(
            "lib-pack:make",
            &build,
            std::slice::from_ref(&made),
        )],
        LANDING,
    );
    let result = world::result_in(store, &run);
    let mut lines = world.results_in(store, &["lib-docs"]);
    lines.insert(0, world::line("lib-pack:make", &result));
    world.names(&lines);
    let bolts = store
        .put_bytes(b"the file that a bolt made")
        .unwrap()
        .digest;
    store.name(&cache_name(&build), &bolts, None).unwrap();
    let by_file = cache_name_at(&build, &made);
    store.name(&by_file, &bolts, None).unwrap();

    let since = store.calls().len();
    let (why, _) = refused(publish_lib(&world));
    let lost = Why::ResultNotStored {
        check: Check::new("lib-pack:make"),
        result,
        file: Some(made.clone()),
        again: format!("fake again main {} lib-pack:make", world.head),
    };
    assert_eq!(why, lost);
    nothing_claimed_or_written(&world, since);

    // Once main's own file is there, it is taken, the bolt's beside it.
    store.put_bytes(mains.as_bytes()).unwrap();
    store.name(&by_file, &made, Some(&bolts)).unwrap();
    let since = store.calls().len();
    assert!(matches!(publish_lib(&world), Ok(Published::Version { .. })));
    let calls = store.calls();
    let asked_of = |digest: &Digest| {
        let given = |call: &Call<StoreOp>| call.given.to_string().contains(digest.as_str());
        calls[since..].iter().any(given)
    };
    assert!(!asked_of(&bolts), "the bolt's file was taken");
    // What each restore of the output was given is the file taken for it.
    let restores = world.fakes.build.calls();
    let restored: Vec<&str> = restores
        .iter()
        .filter(|call| call.given["build"] == build.as_str())
        .map(|call| call.given["digest"].as_str().unwrap())
        .collect();
    assert!(!restored.is_empty(), "no file was taken: {restores:?}");
    assert!(
        restored.iter().all(|digest| *digest == made.as_str()),
        "another file than main's was taken: {restored:?}"
    );
}

#[test]
fn a_result_is_carried_under_its_signers_name() {
    let world = World::new();
    let lines = world.results_in(&world.fakes.store, &LIB);
    world.names(&lines);
    let Published::Version { artifacts, .. } = publish_lib(&world).unwrap() else {
        panic!("no version")
    };
    for (artifact, line) in artifacts.iter().zip(&lines) {
        let claims = world.fakes.store.claims_of(&artifact.digest).unwrap();
        let carried = claims
            .iter()
            .filter_map(timber_seams::Claim::from_envelope)
            .find_map(|claim| timber_core::Provenance::of(&claim))
            .expect("a provenance")
            .carried;
        let [carried] = carried.as_slice() else {
            panic!("carried {carried:?}")
        };
        assert_eq!(carried.signer, SignerId::new(LANDING));
        assert_eq!(
            carried.envelope.sole().unwrap().signer,
            SignerId::new(LANDING)
        );
        assert_eq!(carried.found.at, result_name(&line.digest).to_string());
    }
}

/// The names that a copy of `lines`' results makes: each result's one file
/// and then the result.
fn copied(world: &World, lines: &[LandedResult]) -> Vec<Name> {
    LIB.iter()
        .zip(lines)
        .flat_map(|(output, line)| {
            let build = world::build_of(output, &world.head);
            let file = Digest::of(format!("the archive of {build}").as_bytes());
            [cache_name_at(&build, &file), result_name(&line.digest)]
        })
        .collect()
}

#[test]
fn a_result_in_a_root_left_is_copied_after_its_files() {
    for older in [false, true] {
        let world = World::new();
        let (oldest, last) = renamed_twice(&world);
        let store = if older { &oldest } else { &last };
        let lines = world.results_in(store, &LIB);
        world::file_in(store, &timber_seams::BuildId::new("another"), "another's");
        world.names(&lines);
        let (since, left) = (world.fakes.store.calls().len(), store.calls().len());
        publish_lib(&world).unwrap();

        let made = names_made(&world, since);
        assert_eq!(made[..4], copied(&world, &lines), "older: {older}");
        assert!(!made[4..].iter().any(|n| n.as_str().starts_with("cache/")));
        for line in &lines {
            let held = world.fakes.store.resolve(&result_name(&line.digest));
            assert_eq!(held, Ok(line.digest.clone()));
        }
        assert_eq!(written(store, left), [], "the root left was written");
        // The newest root is read first, and each from its mark on.
        let asked: Vec<_> = world
            .fakes
            .roots
            .calls()
            .into_iter()
            .filter(|call| call.given.get("from").is_some())
            .map(|call| (call.given["from"].clone(), call.given["to"].clone()))
            .collect();
        let of = |r: &str| serde_json::json!(root("acme", r));
        let mut expected = vec![(of("app"), of("site"))];
        if older {
            expected.push((of("old"), of("app")));
        }
        assert_eq!(asked, expected);
    }
}

/// One run passed `lib`'s two checks and `site`'s, which no line names: the
/// bound root holds the file of each, so none that the result names is lost
/// to a later landing that names it for `site`'s.
#[test]
fn a_result_in_a_root_left_is_copied_with_the_files_of_its_other_checks() {
    let world = World::new();
    let (_, last) = renamed_twice(&world);
    let mut ran = Vec::new();
    let mut made = Vec::new();
    for output in ["site", LIB[0], LIB[1]] {
        let build = world::build_of(output, &world.head);
        let file = world::file_in(&last, &build, &format!("the archive of {build}"));
        made.push(cache_name_at(&build, &file));
        ran.push(world::passed(&format!("{output}:make"), &build, &[file]));
    }
    let result = world::result_in(&last, &world::signed_run(&ran, LANDING));
    made.push(result_name(&result));
    world.names(&LIB.map(|output| world::line(&format!("{output}:make"), &result)));
    let (since, left) = (world.fakes.store.calls().len(), last.calls().len());
    publish_lib(&world).unwrap();

    assert_eq!(names_made(&world, since)[..4], made);
    let held = world.fakes.store.resolve(&made[0]);
    assert_eq!(held, Ok(ran[0].files[0].clone()));
    assert_eq!(written(&last, left), [], "the root left was written");
}

#[test]
fn a_result_that_no_root_holds_is_refused_and_nothing_copied() {
    let world = World::new();
    let (_, last) = renamed_twice(&world);
    let mut lines = world.results_in(&last, &LIB);
    lines[1].digest = Digest::of(b"a result that is gone");
    world.names(&lines);
    let since = world.fakes.store.calls().len();
    assert!(matches!(
        refused(publish_lib(&world)).0,
        Why::ResultNotStored { file: None, .. }
    ));
    nothing_claimed_or_written(&world, since);
}

#[test]
fn a_result_of_a_root_left_that_is_not_taken_is_not_copied() {
    let world = World::new();
    let (_, last) = renamed_twice(&world);
    world.names(&world.results_in(&last, &LIB));
    let docs = vec![Check::new("lib-docs:make")];
    let pack = vec![Check::new("lib-pack:make")];
    world.fakes.policy.signers(&[
        world::verdicts_by(LANDING, pack),
        world::verdicts_by("stranger", docs),
    ]);
    let since = world.fakes.store.calls().len();
    let said = refused(publish_lib(&world)).1;
    assert!(said.contains("claim no verdict of lib-docs:make"), "{said}");
    nothing_claimed_or_written(&world, since);
}
