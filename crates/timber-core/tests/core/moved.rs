//! The carry after a move of the store, over the fakes: a publish reads
//! the store the drive's newest publish record names, and where it is
//! another than the one it binds, puts into the bound store each cache
//! entry a passing verdict of a branch's newest landing names, read from
//! the store left, before any component is derived
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
//! a-change-of-registry-takes-effect-at-the-next-publish). One test for
//! each scenario of the publishing delta.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::json;
use timber_core::moved::moved;
use timber_core::{
    cache_name, cache_name_at, publish, push_folder, Moved, MovedEntry, Publish as Answer,
    Published,
};
use timber_fakes::{
    DriveStoreOp, FakeSigner, FakeStore, FakeStores, Fault, PolicyOp, StoreOp, Times,
};
use timber_seams::{
    result_name, Branch, BuildId, Check, Claim, ClaimKind, ComponentName, Digest, DriveStore,
    Envelope, Held, LandedResults, Manifest, Name, NamedSigner, Outcome, Publish, Pushed, Put,
    Record, RepositoryName, Revision, Seam, SeamError, SeamResult, Signer, SignerId, Source, Store,
    Stores, Verdict, Version, Why,
};

use crate::publish::installation;
use crate::world::{self, build_of, output, store, two_components, World, LANDING};

/// The store the newest record names in these tests, which the store
/// left is.
const FIRST: &str = "first";

/// The bolt whose newest landing names an entry.
const BOLT: &str = "bolt/x";

fn first() -> Source {
    Source::new(Seam::Store, FIRST)
}

/// A publish of `lib` recorded in the drive store, naming `store` as
/// where it was offered, as a publish before the move recorded it.
fn recorded_in(world: &World, store: &Source) {
    let publish = Publish {
        component: ComponentName::new("lib"),
        version: Version::new("0.1.0"),
        tag: "lib-v0.1.0".into(),
        revision: world.start.clone(),
        branch: world.main.clone(),
        index: Digest::of(b"lib 0.1.0's index"),
        store: store.clone(),
        notes: None,
        link: None,
    };
    world
        .fakes
        .drive_store
        .record(&Record::Publish(publish))
        .unwrap();
}

/// The cache entry of `build` held in `store`; its digest.
fn held_in(store: &FakeStore, build: &BuildId) -> Digest {
    let bytes = format!("the archive of {build}");
    let digest = store.put_bytes(bytes.as_bytes()).unwrap().digest;
    store.name(&cache_name(build), &digest, None).unwrap();
    digest
}

/// A passing verdict of `check` on `build` at `revision`, signed as the
/// landing signs, recorded for it.
fn passed(world: &World, revision: &Revision, check: &str, build: &BuildId) -> Verdict {
    let verdict = verdict_of(revision, check, build);
    world.fakes.landing.verdict(revision, verdict.clone());
    verdict
}

/// The verdict that [`passed`] records.
fn verdict_of(revision: &Revision, check: &str, build: &BuildId) -> Verdict {
    let id = SignerId::new(LANDING);
    let theirs = FakeSigner::new();
    theirs.hold(&id);
    let claim = Claim {
        subject: Digest::of(build.as_str().as_bytes()),
        kind: ClaimKind::Verdict,
        revision: revision.clone(),
        build: Some(build.clone()),
        body: json!({ "check": check, "outcome": Outcome::Pass }),
    };
    Verdict {
        check: Check::new(check),
        build: build.clone(),
        outcome: Outcome::Pass,
        signer: id.clone(),
        envelope: theirs.sign(&claim, &id).unwrap(),
        found: format!("the fake landing's record of {check} on {build}"),
        files: Vec::new(),
    }
}

/// `bolt/x` landed at a revision of its own, a passing verdict of its
/// newest landing naming `build`.
fn bolt_names(world: &World, build: &BuildId) {
    let revision = Revision::new("b0172a0b0172a0");
    world.fakes.landing.land(&Branch::new(BOLT), &revision);
    passed(world, &revision, "site:make", build);
}

/// The world moved from [`FIRST`] to its bound store: the newest record
/// names `first`, the head's passing verdicts name `lib`'s two outputs,
/// and `first` holds both entries and the bound store neither; the store
/// left, and the two build identities.
fn moved_world(world: &World) -> (FakeStore, BuildId, BuildId) {
    recorded_in(world, &first());
    let left = world.fakes.stores.add(FIRST);
    world.tasks_passed(&["lib-pack", "lib-docs"]);
    let (pack, docs) = (
        build_of("lib-pack", &world.head),
        build_of("lib-docs", &world.head),
    );
    held_in(&left, &pack);
    held_in(&left, &docs);
    (left, pack, docs)
}

fn publish_of(world: &World) -> Answer {
    world.publish(&world.ask_for("lib")).unwrap()
}

fn lib(answer: &Answer) -> &SeamResult<Published> {
    &answer.components[0].1
}

/// The drive store holds no publish of the drive: nothing is carried,
/// the answer says nothing of a move, and its JSON holds no `moved`.
#[test]
fn a_first_publish_carries_nothing() {
    let world = World::new();
    let left = world.fakes.stores.add(FIRST);
    world.tasks_passed(&["lib-pack", "lib-docs"]);
    world.pushed(&["lib-pack", "lib-docs"]);

    let answer = publish_of(&world);

    assert_eq!(answer.moved, None);
    assert!(serde_json::to_value(&answer)
        .unwrap()
        .get("moved")
        .is_none());
    assert!(
        matches!(lib(&answer), Ok(Published::Version { .. })),
        "{answer:?}"
    );
    assert!(left.calls().is_empty(), "a store but the bound was asked");
    assert!(world
        .fakes
        .drive_store
        .calls()
        .iter()
        .any(|c| c.op == DriveStoreOp::Published));
}

/// The newest record names the store the publish binds: no store but it
/// is opened, and the answer says nothing of a move.
#[test]
fn the_same_store_opens_no_other() {
    let world = World::new();
    recorded_in(&world, &store());
    let left = world.fakes.stores.add(FIRST);
    world.tasks_passed(&["lib-pack", "lib-docs"]);
    world.pushed(&["lib-pack", "lib-docs"]);

    let answer = publish_of(&world);

    assert_eq!(answer.moved, None);
    assert!(
        matches!(lib(&answer), Ok(Published::Version { .. })),
        "{answer:?}"
    );
    assert!(left.calls().is_empty(), "{FIRST} was asked");
}

/// The newest record names `first`, the publish binds another store, and
/// passing verdicts of the newest landings of `main` and `bolt/x` name
/// entries `first` holds and the bound store does not: the bound store
/// holds each at `first`'s digest before any artifact is put, and the
/// version is offered from them.
#[test]
fn a_move_carries_each_entry_a_newest_landing_names() {
    let world = World::new();
    let (left, pack, docs) = moved_world(&world);
    let bolts = BuildId::new("site@b0172a0");
    let bolt_digest = held_in(&left, &bolts);
    bolt_names(&world, &bolts);

    let answer = publish_of(&world);

    assert!(
        matches!(lib(&answer), Ok(Published::Version { .. })),
        "{answer:?}"
    );
    let bound = &world.fakes.store;
    for build in [&pack, &docs, &bolts] {
        assert_eq!(
            bound.resolve(&cache_name(build)),
            left.resolve(&cache_name(build)),
            "{build} is not in the bound store at {FIRST}'s digest"
        );
    }
    assert_eq!(bound.resolve(&cache_name(&bolts)), Ok(bolt_digest));
    let ops: Vec<(StoreOp, serde_json::Value)> =
        bound.calls().into_iter().map(|c| (c.op, c.given)).collect();
    let last_carried = ops
        .iter()
        .rposition(|(op, given)| {
            *op == StoreOp::Name
                && given["name"]
                    .as_str()
                    .is_some_and(|n| n.starts_with("cache/"))
        })
        .expect("no cache entry was named");
    let first_artifact = ops
        .iter()
        .position(|(op, _)| *op == StoreOp::PutArtifact)
        .expect("no artifact was put");
    assert!(
        last_carried < first_artifact,
        "an artifact was put before the carry ended: {ops:?}"
    );
}

/// The entries of a pushed folder, whose names hold each file's digest, are
/// carried under those names, and the version is offered from them. The
/// build identities' own names, which no store holds, are not answered.
#[test]
fn a_move_carries_the_entries_of_a_pushed_folder() {
    let world = World::new();
    recorded_in(&world, &first());
    let left = world.fakes.stores.add(FIRST);
    // A digest counts only from a pass of a signer that the policy lists.
    world.fakes.policy.signers(&[NamedSigner {
        id: SignerId::new(LANDING),
        verified_by: "the landing's key".into(),
        kinds: vec![ClaimKind::Verdict],
        checks: vec![Check::new("lib-docs:make"), Check::new("lib-pack:make")],
        root: None,
        installations: None,
    }]);
    let mut want = Vec::new();
    for task in ["lib-docs", "lib-pack"] {
        let build = build_of(task, &world.head);
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join(build.as_str()), task).unwrap();
        push_folder(&left, folder.path(), |name| Some(BuildId::new(name))).unwrap();
        let digest = Digest::of(task.as_bytes());
        world.fakes.landing.verdict(
            &world.head,
            Verdict {
                files: vec![digest.clone()],
                ..verdict_of(&world.head, &format!("{task}:make"), &build)
            },
        );
        want.push((cache_name_at(&build, &digest), digest));
    }

    let carried = moved(&world.fakes.seams(), &store()).unwrap().unwrap();
    let carried: Vec<(Name, MovedEntry)> = carried
        .entries
        .into_iter()
        .map(|(entry, became)| (cache_name(&entry), became))
        .collect();
    let want: Vec<(Name, MovedEntry)> = want
        .into_iter()
        .map(|(name, digest)| (name, MovedEntry::Carried { digest }))
        .collect();
    assert_eq!(carried, want);

    // The publish reads the move again: the bound store has each file, so
    // the store left is not asked.
    let since = left.calls().len();
    let answer = publish_of(&world);
    assert!(
        matches!(lib(&answer), Ok(Published::Version { .. })),
        "{answer:?}"
    );
    assert_eq!(answer.moved.unwrap().counts(), (0, 2));
    assert_eq!(left.calls().len(), since, "{FIRST} was asked again");
}

/// The store left holds the file that a pass names under the build's own
/// name, as `push --left` wrote it: a bound store that lacks the build
/// takes it there, and one that holds other bytes there takes the file
/// under its digest.
#[test]
fn a_file_under_its_builds_own_name_is_carried_past_other_bytes_there() {
    for other in [false, true] {
        let world = World::new();
        recorded_in(&world, &first());
        let left = world.fakes.stores.add(FIRST);
        let build = BuildId::new("b7e1");
        let digest = held_in(&left, &build);
        world.fakes.landing.verdict(
            &world.head,
            Verdict {
                files: vec![digest.clone()],
                ..verdict_of(&world.head, "test", &build)
            },
        );
        let bound = &world.fakes.store;
        if other {
            let theirs = bound.put_bytes(b"another run's").unwrap().digest;
            bound.name(&cache_name(&build), &theirs, None).unwrap();
        }

        let carried = moved(&world.fakes.seams(), &store()).unwrap().unwrap();

        let name = if other {
            cache_name_at(&build, &digest)
        } else {
            cache_name(&build)
        };
        assert_eq!(bound.resolve(&name), Ok(digest));
        assert!(
            carried
                .entries
                .iter()
                .all(|(_, e)| *e != MovedEntry::NotHeld),
            "{carried:?}"
        );
    }
}

/// `main`'s pass names a file of the build, which the bound store holds, and
/// `bolt/x`'s pass of the same build names none: the build's own name, which
/// the bolt's reader takes, is carried too.
#[test]
fn a_builds_own_name_is_carried_for_the_landing_that_names_no_file() {
    let world = World::new();
    recorded_in(&world, &first());
    let left = world.fakes.stores.add(FIRST);
    let build = BuildId::new("b7e1");
    let digest = held_in(&left, &build);
    let bound = &world.fakes.store;
    let file = bound.put_bytes(b"main's file").unwrap().digest;
    bound
        .name(&cache_name_at(&build, &file), &file, None)
        .unwrap();
    world.fakes.landing.verdict(
        &world.head,
        Verdict {
            files: vec![file],
            ..verdict_of(&world.head, "test", &build)
        },
    );
    bolt_names(&world, &build);

    moved(&world.fakes.seams(), &store()).unwrap();

    assert_eq!(bound.resolve(&cache_name(&build)), Ok(digest));
}

/// The first publish after a move is of `main`, and a passing verdict of
/// `bolt/x`'s newest landing names an entry only `first` holds: the
/// bound store holds it, and `bolt/x`'s later landing on `main`, its
/// verdict taken again, publishes from it.
#[test]
fn a_bolts_entries_are_carried_at_mains_publish() {
    let world = World::new();
    let (left, _, _) = moved_world(&world);
    let bolts = BuildId::new("lib-pack@b0172a0");
    held_in(&left, &bolts);
    bolt_names(&world, &bolts);

    let answer = publish_of(&world);
    assert!(
        matches!(lib(&answer), Ok(Published::Version { .. })),
        "{answer:?}"
    );
    assert_eq!(
        world.fakes.store.resolve(&cache_name(&bolts)),
        left.resolve(&cache_name(&bolts))
    );

    let next = world.next("feat: the bolt lands");
    passed(&world, &next, "lib-pack:make", &bolts);
    let docs = build_of("lib-docs", &next);
    passed(&world, &next, "lib-docs:make", &docs);
    held_in(&world.fakes.store, &docs);
    let since = left.calls().len();
    let later = world
        .publish(&timber_core::Ask {
            revision: next,
            ..world.ask_for("lib")
        })
        .unwrap();

    assert_eq!(later.moved, None, "the move was read again");
    assert!(
        matches!(lib(&later), Ok(Published::Version { .. })),
        "{later:?}"
    );
    assert_eq!(left.calls().len(), since, "{FIRST} was asked again");
}

/// The newest record names `first`, the publish binds another, and the
/// landing records no verdicts: `first` is not opened, and the answer
/// names the move with no entry.
#[test]
fn nothing_named_opens_nothing() {
    let world = World::new();
    recorded_in(&world, &first());
    let left = world.fakes.stores.add(FIRST);

    let answer = publish_of(&world);

    assert_eq!(
        answer.moved,
        Some(Moved {
            from: first(),
            to: store(),
            entries: vec![],
        })
    );
    assert!(left.calls().is_empty(), "{FIRST} was asked");
}

/// A carry puts every named entry, and a later carry reads the same move:
/// each entry is answered held already, and the store left is not read.
#[test]
fn a_carry_again_reads_nothing_of_the_store_left() {
    let world = World::new();
    let (left, pack, docs) = moved_world(&world);
    let seams = world.fakes.seams();
    let carried = moved(&seams, &store()).unwrap().unwrap();
    assert!(
        carried
            .entries
            .iter()
            .all(|(_, e)| matches!(e, MovedEntry::Carried { .. })),
        "{carried:?}"
    );
    let since = left.calls().len();

    let again = moved(&seams, &store()).unwrap().unwrap();

    let digest = |build: &BuildId| left.resolve(&cache_name(build)).unwrap();
    let mut want = vec![
        (
            docs.clone(),
            MovedEntry::HeldAlready {
                digest: digest(&docs),
            },
        ),
        (
            pack.clone(),
            MovedEntry::HeldAlready {
                digest: digest(&pack),
            },
        ),
    ];
    want.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(again.entries, want);
    assert_eq!(left.calls().len(), since + 2, "{FIRST} was read again");
}

/// A named entry is in neither store: it is answered not held, the carry
/// goes on, and the version whose output it is refuses naming the output
/// and its build identity.
#[test]
fn an_entry_neither_store_holds_is_not_held() {
    let world = World::new();
    let (left, pack, docs) = moved_world(&world);
    left.forget(&cache_name(&pack));

    let answer = publish_of(&world);

    let moved = answer.moved.clone().expect("no move was read");
    assert!(
        moved.entries.contains(&(pack.clone(), MovedEntry::NotHeld)),
        "{moved:?}"
    );
    assert!(
        moved
            .entries
            .iter()
            .any(|(b, e)| *b == docs && matches!(e, MovedEntry::Carried { .. })),
        "{moved:?}"
    );
    match lib(&answer) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NotInStore {
                output: timber_seams::OutputName::new("lib-pack"),
                build: pack,
            }
        ),
        other => panic!("lib answered {other:?}"),
    }
}

// Requirement: A move of the store carries each named result with its files

/// The names that the bound store was asked to make under `cache/`, in
/// order.
fn cache_names_made(world: &World) -> Vec<Name> {
    let calls = world.fakes.store.calls().into_iter();
    calls
        .filter(|call| call.op == StoreOp::Name)
        .map(|call| Name::new(call.given["name"].as_str().unwrap()))
        .filter(|name| name.as_str().starts_with("cache/"))
        .collect()
}

/// `entry` as a move's answer lists it: its name after `cache/`.
fn listed(name: &Name) -> BuildId {
    BuildId::new(name.as_str().strip_prefix("cache/").unwrap())
}

#[test]
fn a_move_carries_a_named_result_after_its_files() {
    let world = World::new();
    recorded_in(&world, &first());
    let left = world.fakes.stores.add(FIRST);
    let lines = world.results_in(&left, &["lib-pack", "lib-docs"]);
    world.names(&lines);

    let answer = publish_of(&world);

    assert!(
        matches!(lib(&answer), Ok(Published::Version { .. })),
        "{answer:?}"
    );
    let results = lines.iter().map(|line| result_name(&line.digest));
    let mut want: Vec<Name> = ["lib-docs", "lib-pack"]
        .iter()
        .map(|o| {
            let build = build_of(o, &world.head);
            let file = Digest::of(format!("the archive of {build}").as_bytes());
            cache_name_at(&build, &file)
        })
        .collect();
    want.extend(results);
    assert_eq!(cache_names_made(&world), want);
    let entries = answer.moved.unwrap().entries;
    for name in &want {
        let digest = left.resolve(name).unwrap();
        assert_eq!(world.fakes.store.resolve(name), Ok(digest.clone()));
        let carried = (listed(name), MovedEntry::Carried { digest });
        assert!(entries.contains(&carried), "{entries:?}");
    }
}

/// `bolt/x`'s newest landing names a result that neither store holds, one
/// that a check failed in, and nothing of it is carried; the result of
/// `main` is, and its version is offered.
#[test]
fn a_named_result_that_neither_store_holds_is_answered_not_held() {
    let world = World::new();
    recorded_in(&world, &first());
    let left = world.fakes.stores.add(FIRST);
    world.names(&world.results_in(&left, &["lib-pack", "lib-docs"]));
    let bolt = Revision::new("b0172a0b0172a0");
    world.fakes.landing.land(&Branch::new(BOLT), &bolt);
    let gone = Digest::of(b"a result that is gone");
    let failed = timber_seams::RanCheck {
        outcome: Outcome::Fail,
        ..world::passed("site:make", &BuildId::new("b7e1"), &[Digest::of(b"a file")])
    };
    let failed = world::result_in(&left, &world::signed_run(&[failed], LANDING));
    let lines = [&gone, &failed].map(|digest| world::line("site:make", digest));
    let named = LandedResults::Named(lines.to_vec());
    world.fakes.landing.results(&bolt, named);

    let answer = publish_of(&world);

    assert!(
        matches!(lib(&answer), Ok(Published::Version { .. })),
        "{answer:?}"
    );
    let entries = answer.moved.unwrap().entries;
    let became = |digest: &Digest| {
        let mut entries = entries.iter();
        let entry = entries.find(|(entry, _)| *entry == listed(&result_name(digest)));
        entry.map(|(_, became)| became.clone())
    };
    assert_eq!(became(&gone), Some(MovedEntry::NotHeld));
    let Some(MovedEntry::NotTaken { why }) = became(&failed) else {
        panic!("{entries:?}")
    };
    assert!(why.contains("that check failed in it"), "{why}");
    assert!(world.fakes.store.resolve(&result_name(&failed)).is_err());
}

/// The store the newest record names answers unreadable, and a named
/// entry is not in the bound store: the publish answers unreadable in
/// that store's words, no tag is claimed, the drive store records no
/// publish and no refusal, since an answer unreadable records none, and
/// its newest publish still names the store left.
#[test]
fn a_store_left_that_cannot_be_read_refuses_the_publish_recorded() {
    let world = World::new();
    let (left, _, _) = moved_world(&world);
    left.fault(
        StoreOp::Resolve,
        Fault::Unreadable("first does not answer".into()),
        Times::Once,
    );
    let tags = world.repo.tags(Some("lib-v*"));

    let answer = world.publish(&world.ask_for("lib"));

    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u))
            if u.said.as_deref() == Some("first does not answer")),
        "{answer:?}"
    );
    assert_eq!(world.repo.tags(Some("lib-v*")), tags, "a tag was claimed");
    let newest = world.fakes.drive_store.published(None).unwrap();
    assert_eq!(newest.last().map(|p| &p.store), Some(&first()));
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
}

/// The bound store refuses the bytes of a named entry the store left
/// holds: the publish is refused in the bound store's words, no tag is
/// claimed, the drive store records the refusal, and its newest publish
/// still names the store left.
#[test]
fn a_carry_the_bound_store_refuses_refuses_the_publish_recorded() {
    let world = World::new();
    moved_world(&world);
    let tags = world.repo.tags(Some("lib-v*"));
    world.fakes.store.fault(
        StoreOp::PutBytes,
        Fault::Refused("the bound store takes no bytes".into()),
        Times::Once,
    );

    let answer = world.publish(&world.ask_for("lib"));
    assert!(matches!(&answer, Err(SeamError::Refused(_))), "{answer:?}");
    assert_eq!(world.repo.tags(Some("lib-v*")), tags, "a tag was claimed");
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(
        refusals.len(),
        1,
        "the refusal was not recorded once: {refusals:?}"
    );
    assert!(
        refusals[0].words.contains("the bound store takes no bytes"),
        "{refusals:?}"
    );
    let newest = world.fakes.drive_store.published(None).unwrap();
    assert_eq!(newest.last().map(|p| &p.store), Some(&first()));
}

/// A store that answers as its fake does, but answers reading `failing`
/// unreadable while it is set.
#[derive(Clone)]
struct Failing {
    inner: FakeStore,
    failing: Rc<RefCell<Option<Digest>>>,
}

impl Store for Failing {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.inner.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.inner.put_artifact(manifest)
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.inner.put_copy(manifest, digest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.inner.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.inner.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.inner.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.inner.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        if self.failing.borrow().as_ref() == Some(digest) {
            return Err(SeamError::unreadable(
                &first(),
                format!("the blob {digest}"),
                Some("first dropped the connection".into()),
            ));
        }
        self.inner.read(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<Version>> {
        self.inner.versions(ecosystem, name)
    }
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        self.inner.cache_entries()
    }
    fn remove_cache_entry(&self, build: &BuildId, at: &Digest) -> SeamResult<()> {
        self.inner.remove_cache_entry(build, at)
    }
}

/// The world's opener, opening `left` for its cache in place of the
/// fake it holds as [`FIRST`].
struct Opening {
    stores: FakeStores,
    left: Failing,
}

impl Stores for Opening {
    fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        self.stores.open(store)
    }
    fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        if store.profile == FIRST {
            return Ok(Box::new(self.left.clone()));
        }
        self.stores.cache_of(store)
    }
    fn open_for(&self, store: &Source, repository: &RepositoryName) -> SeamResult<Box<dyn Store>> {
        self.stores.open_for(store, repository)
    }
}

/// A carry ends unreadable after it carried one of two entries; the store
/// left then answers, and the next publish runs: the first entry is held
/// already, the second carried, and the version published.
#[test]
fn the_publish_after_a_refused_carry_carries_the_rest() {
    let world = World::new();
    let (left, pack, docs) = moved_world(&world);
    let mut builds = [docs.clone(), pack.clone()];
    builds.sort();
    let [one, two] = builds;
    let failing = Rc::new(RefCell::new(Some(left.resolve(&cache_name(&two)).unwrap())));
    let mut seams = world.fakes.seams();
    seams.stores = Box::new(Opening {
        stores: world.fakes.stores.clone(),
        left: Failing {
            inner: left.clone(),
            failing: failing.clone(),
        },
    });
    let history = world.history();

    let answer = publish(&seams, &history, &world.ask_for("lib"));
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    assert_eq!(
        world.fakes.store.resolve(&cache_name(&one)),
        left.resolve(&cache_name(&one)),
        "the first entry was not carried before the second failed"
    );

    failing.borrow_mut().take();
    let answer = publish(&seams, &history, &world.ask_for("lib")).unwrap();

    let digest = |build: &BuildId| left.resolve(&cache_name(build)).unwrap();
    assert_eq!(
        answer.moved.as_ref().map(|m| m.entries.clone()),
        Some(vec![
            (
                one.clone(),
                MovedEntry::HeldAlready {
                    digest: digest(&one)
                }
            ),
            (
                two.clone(),
                MovedEntry::Carried {
                    digest: digest(&two)
                }
            ),
        ])
    );
    assert!(
        matches!(lib(&answer), Ok(Published::Version { .. })),
        "{answer:?}"
    );
}

/// A publish carries one entry and finds another held already: its answer
/// names `first` and the bound store, the first entry carried at its
/// digest and the second held already at its digest, and its JSON
/// carries the move as `moved`.
#[test]
fn a_publish_answers_the_entries_it_carried() {
    let world = World::new();
    let (left, pack, docs) = moved_world(&world);
    let held = held_in(&world.fakes.store, &docs);

    let answer = publish_of(&world);

    let carried = left.resolve(&cache_name(&pack)).unwrap();
    let moved = answer.moved.clone().expect("no move was read");
    assert_eq!((&moved.from, &moved.to), (&first(), &store()));
    let mut want = vec![
        (
            docs.clone(),
            MovedEntry::HeldAlready {
                digest: held.clone(),
            },
        ),
        (
            pack.clone(),
            MovedEntry::Carried {
                digest: carried.clone(),
            },
        ),
    ];
    want.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(moved.entries, want);
    assert_eq!(moved.counts(), (1, 1));
    let json = serde_json::to_value(&answer).unwrap();
    let entries = json["moved"]["entries"].as_array().unwrap();
    assert!(
        entries.contains(&json!({
            "build": pack, "entry": "carried", "digest": carried
        })),
        "{json}"
    );
    assert!(
        entries.contains(&json!({
            "build": docs, "entry": "held_already", "digest": held
        })),
        "{json}"
    );
    assert_eq!(json["moved"]["from"], json!(first()));
}

/// The landing after a move names the start as the revision whose gate
/// judged it, which declares `lib-pack` alone, and declares an
/// installation of its own: the carry takes both entries the newest
/// landing names, the version holds `lib-pack` alone, as the judging
/// revision declares, and the policy recorded is the landing's own.
#[test]
fn a_move_publishes_what_the_judging_revision_declares_and_records_the_landings_policy() {
    let world = World::new();
    let (left, pack, docs) = moved_world(&world);
    let mut packed_alone = two_components();
    packed_alone.components[0].outputs = vec![output("lib-pack")];
    world
        .fakes
        .policy
        .declares_at_revision(&world.start, packed_alone);
    let srv = installation("lib", "srv", "beta", None);
    world.fakes.policy.declares_at(&world.head, srv.clone());
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);

    let answer = publish_of(&world);

    for build in [&pack, &docs] {
        assert_eq!(
            world.fakes.store.resolve(&cache_name(build)),
            left.resolve(&cache_name(build)),
            "{build} was not carried"
        );
    }
    match lib(&answer) {
        Ok(Published::Version { artifacts, .. }) => assert_eq!(
            artifacts.iter().map(|a| &a.output).collect::<Vec<_>>(),
            [&output("lib-pack")]
        ),
        other => panic!("lib answered {other:?}"),
    }
    assert_eq!(answer.declarations.unwrap().revision, world.start);
    let policy = answer.policy.unwrap();
    assert_eq!(policy.revision, world.head);
    assert_eq!(
        policy
            .installations
            .iter()
            .map(|i| &i.installation)
            .collect::<Vec<_>>(),
        [&srv.name]
    );
    assert_eq!(world.fakes.drive_store.policies_recorded(), [policy]);
}

/// The declarations of the landing after a move cannot be read: the carry
/// still puts each entry into the bound store, since it rests on the
/// drive's record and the landing alone, and no component is published.
#[test]
fn a_carry_runs_though_the_declarations_cannot_be_read() {
    let world = World::new();
    let (left, pack, docs) = moved_world(&world);
    world.fakes.policy.fault(
        PolicyOp::Declarations,
        Fault::Unreadable("bad file".into()),
        Times::UntilHealed,
    );

    let answer = publish_of(&world);

    assert!(
        matches!(&answer.declarations, Err(SeamError::Unreadable(u))
            if u.said.as_deref() == Some("bad file")),
        "{answer:?}"
    );
    assert_eq!(answer.components, []);
    let moved = answer.moved.expect("no move was read");
    assert_eq!(moved.entries.len(), 2, "{moved:?}");
    for build in [&pack, &docs] {
        assert_eq!(
            world.fakes.store.resolve(&cache_name(build)),
            left.resolve(&cache_name(build)),
            "{build} was not carried"
        );
    }
}

/// The drive store cannot be read: no one can say whether the store
/// moved, so the publish answers unreadable in its words, before the
/// policy is read, and asks no store of versions.
#[test]
fn a_drive_store_that_cannot_say_whether_the_store_moved_is_the_publishs_answer() {
    let world = World::new();
    world.fakes.drive_store.unreachable("no route to the store");

    let answer = world.publish(&world.ask_for("lib"));

    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u))
            if u.source.seam == Seam::DriveStore
                && u.said.as_deref() == Some("no route to the store")),
        "{answer:?}"
    );
    assert_eq!(world.fakes.policy.calls(), []);
    assert_eq!(world.fakes.store.calls(), []);
}
