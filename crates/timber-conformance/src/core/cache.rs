//! The cache's group: cache entries written by one host and rendered on
//! another, held once, never an artifact, and removable at any time with
//! nothing accepted or released the worse for it, the next landing
//! building again under a new build identity among them
//! (only-a-publish-makes-an-artifact-of-a-cache-entry); the push after a
//! landing, which writes the entries of a landing's passing builds and
//! offers and keeps nothing; the push before one, which writes what a
//! checkout's run left with the landing asked nothing, for a host that
//! holds none of it to publish; and prune, which removes each entry once
//! the keeping time the policy gives at a landed revision has passed
//! since its push, but each that a branch's newest landing, or one within the
//! keeping time, names, however old, reads those landings before the store,
//! removes nothing where they were read as last fetched, and removes nothing accepted or released, no record of a claimed
//! version and no drive store
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
//! the-version-is-derived-and-claimed-before-anything-is-packed,
//! a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved); and
//! the carry after a move of the store, which puts each entry a branch's
//! newest landing names into the store bound from the store the newest
//! record names, reading that store only for an entry the bound store
//! lacks, and carries nothing where those landings were read as last
//! fetched
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).

use timber_core::{
    cache_name, prune, push, push_left, sync, write, Fate, Filled, LeftAsk, MovedEntry, PruneAsk,
    Pruned, Published, Push, PushAsk, PushedLeft, SyncAsk, Synced, Verified,
};
use timber_fakes::{
    DriveStoreOp, Fault, LandingOp, PolicyOp, ProjectionOp, SignerOp, StoreOp, Times,
};
use timber_fakes::{FakeLanding, FakeStore};
use timber_seams::{
    result_name, Approvers, Artifact, AskedOf, Audience, Branch, BuildId, CacheEntry, Check,
    ClaimKind, ComponentName, Contents, Digest, Ecosystem, Fetched, Held, LandedResult,
    LandedResults, Layout, Left, Miss, Name, NamedSigner, Outcome, Output, OutputName, PackAt,
    Packed, Pin, Pinned, Projection, RanCheck, Range, Refusal, Rendered, Request, Required,
    RequiredClaim, Requirement, Response, Revision, SeamError, SeamResult, SignedResult, SignerId,
    Store, Upstream, Verdict, Version, Why,
};

use crate::core::publish::{landed, one, passing, version_of};
use crate::world::{build_of, FakeWorld, Write, FILE, HOST, LANDING};
use crate::{ok, Scenario};

pub const GROUP: &str = "cache";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "written on one host, read on another",
            plays: None,
            cites: &[52],
            run: written_on_one_host_read_on_another,
        },
        Scenario {
            name: "an entry held already",
            plays: None,
            cites: &[52],
            run: an_entry_held_already,
        },
        Scenario {
            name: "one store object for an artifact and an entry",
            plays: None,
            cites: &[100],
            run: one_store_object_for_an_artifact_and_an_entry,
        },
        Scenario {
            name: "an entry is never an artifact",
            plays: None,
            cites: &[53],
            run: an_entry_is_never_an_artifact,
        },
        Scenario {
            name: "an entry removed",
            plays: None,
            cites: &[54],
            run: an_entry_removed,
        },
        Scenario {
            name: "a removed entry builds again",
            plays: Some("S14"),
            cites: &[54],
            run: a_removed_entry_builds_again,
        },
        Scenario {
            name: "a landing's archives pushed and synced on another host",
            plays: None,
            cites: &[52],
            run: a_landings_archives_pushed_and_synced_on_another_host,
        },
        Scenario {
            name: "a push of a revision not landed",
            plays: None,
            cites: &[77],
            run: a_push_of_a_revision_not_landed,
        },
        Scenario {
            name: "a push repeated writes nothing",
            plays: None,
            cites: &[52],
            run: a_push_repeated_writes_nothing,
        },
        Scenario {
            name: "an archive not on the pushing host",
            plays: None,
            cites: &[54],
            run: an_archive_not_on_the_pushing_host,
        },
        Scenario {
            name: "a push offers and keeps nothing",
            plays: None,
            cites: &[53],
            run: a_push_offers_and_keeps_nothing,
        },
        Scenario {
            name: "pushed before the landing, published elsewhere",
            plays: None,
            cites: &[52, 53],
            run: pushed_before_the_landing_published_elsewhere,
        },
        Scenario {
            name: "a failed build identity left",
            plays: None,
            cites: &[52, 54],
            run: a_failed_build_identity_left,
        },
        Scenario {
            name: "an entry past its keeping time removed, one within kept",
            plays: None,
            cites: &[145],
            run: an_entry_past_its_keeping_time_removed_one_within_kept,
        },
        Scenario {
            name: "an entry with no push moment removed",
            plays: None,
            cites: &[145, 54],
            run: an_entry_with_no_push_moment_removed,
        },
        Scenario {
            name: "the keeping time read at the landed revision",
            plays: None,
            cites: &[145, 22],
            run: the_keeping_time_read_at_the_landed_revision,
        },
        Scenario {
            name: "a released version read back whole after prune",
            plays: None,
            cites: &[145, 54, 22, 34],
            run: a_released_version_read_back_whole_after_prune,
        },
        Scenario {
            name: "an entry a bolt's newest landing names kept past its time",
            plays: None,
            cites: &[145, 54],
            run: an_entry_a_bolts_newest_landing_names_kept_past_its_time,
        },
        Scenario {
            name: "prune reads the newest landings before the store",
            plays: None,
            cites: &[145, 54],
            run: prune_reads_the_newest_landings_before_the_store,
        },
        Scenario {
            name: "a prune whose landings are read as last fetched",
            plays: None,
            cites: &[145, 54, 77],
            run: a_prune_whose_landings_are_read_as_last_fetched,
        },
        Scenario {
            name: "a move carries each entry a newest landing names",
            plays: None,
            cites: &[52, 16, 58],
            run: a_move_carries_each_entry_a_newest_landing_names,
        },
        Scenario {
            name: "an entry held already, the store left unread",
            plays: None,
            cites: &[52, 16, 58],
            run: an_entry_held_already_the_store_left_unread,
        },
        Scenario {
            name: "an entry neither store holds",
            plays: None,
            cites: &[52, 16, 58],
            run: an_entry_neither_store_holds,
        },
        Scenario {
            name: "a store left that cannot be read",
            plays: None,
            cites: &[52, 16, 58],
            run: a_store_left_that_cannot_be_read,
        },
        Scenario {
            name: "a move whose landings are read as last fetched",
            plays: None,
            cites: &[52, 58, 77],
            run: a_move_whose_landings_are_read_as_last_fetched,
        },
        Scenario {
            name: "one landing's verdicts read as last fetched",
            plays: None,
            cites: &[52, 145, 77],
            run: one_landings_verdicts_read_as_last_fetched,
        },
        Scenario {
            name: "what a recent landing names kept past its time",
            plays: None,
            cites: &[145, 77, 54],
            run: what_a_recent_landing_names_kept_past_its_time,
        },
    ]
}

/// The world's two outputs, as the policy file declares them.
const OUTPUTS: [&str; 2] = ["site", "server"];

fn output(name: &str, revision: &Revision) -> Output {
    Output {
        name: OutputName::new(name),
        files: vec![format!("dist/{name}@{revision}")],
    }
}

/// `revision` landed with passing verdicts on both outputs, each naming the
/// output's cache entry, which is written at its build identity; the entries.
fn written(world: &FakeWorld, revision: &Revision) -> Vec<CacheEntry> {
    landed(world, revision);
    OUTPUTS
        .iter()
        .map(|o| {
            let build = build_of(o, revision);
            let answer = ok(
                write(&world.seams(), &output(o, revision), &build),
                &format!("the write of {build}"),
            );
            assert_eq!(answer.held_at, None, "the write of {build} found it held");
            world.names_file(&build, &answer.entry.digest);
            answer.entry
        })
        .collect()
}

/// `revision` synced in `world`, rendered into its clone.
fn synced(world: &FakeWorld, revision: &Revision) -> Synced {
    let ask = SyncAsk {
        branch: world.main.clone(),
        revision: revision.clone(),
        at: world.repo().path.display().to_string(),
    };
    ok(sync(&world.seams(), &world.history(), &ask), "the sync")
}

fn filled<'a>(synced: &'a Synced, build: &BuildId) -> &'a SeamResult<Filled> {
    &synced
        .entries
        .iter()
        .find(|(b, _)| b == build)
        .unwrap_or_else(|| panic!("the sync named no entry for {build}: {synced:?}"))
        .1
}

/// The entries each render of `world`'s `ecosystem` projection was
/// given, by build identity and digest, one list per render.
fn renders(world: &FakeWorld, ecosystem: &str) -> Vec<Vec<(String, String)>> {
    world.fakes.projections[&Ecosystem::new(ecosystem)]
        .calls()
        .into_iter()
        .filter(|c| c.op == ProjectionOp::Render)
        .map(|c| {
            c.given["contents"]["cache_entries"]
                .as_array()
                .unwrap_or_else(|| panic!("a render of no cache entries: {}", c.given))
                .iter()
                .map(|e| {
                    (
                        e["build"].as_str().unwrap_or_default().to_string(),
                        e["digest"].as_str().unwrap_or_default().to_string(),
                    )
                })
                .collect()
        })
        .collect()
}

/// The landing as `world` reads it names each of `entries`, which another
/// host's run pushed.
fn named_in(world: &FakeWorld, entries: &[CacheEntry]) {
    for entry in entries {
        world.names_file(&entry.build, &entry.digest);
    }
}

/// A second host: a world of its own, sharing only `world`'s store.
fn second_host(world: &FakeWorld) -> FakeWorld {
    let mut second = FakeWorld::new();
    second.fakes.store = world.fakes.store.clone();
    second
}

fn written_on_one_host_read_on_another(world: &FakeWorld) {
    let entries = written(world, &world.start);
    let second = second_host(world);
    landed(&second, &world.start);
    named_in(&second, &entries);
    let answer = synced(&second, &world.start);

    let expected: Vec<Vec<(String, String)>> = entries
        .iter()
        .map(|e| vec![(e.build.to_string(), e.digest.to_string())])
        .collect();
    for ecosystem in second.fakes.projections.keys() {
        assert_eq!(
            renders(&second, ecosystem.as_str()),
            expected,
            "the second host's {ecosystem} projection was not asked to render exactly \
             the first host's entries"
        );
    }
    for entry in &entries {
        let filled = ok(filled(&answer, &entry.build).clone(), "the entry's render");
        assert_eq!(
            filled.digest, entry.digest,
            "{} rendered other bytes",
            entry.build
        );
    }
    for (ecosystem, projection) in &world.fakes.projections {
        assert!(
            projection
                .calls()
                .iter()
                .all(|c| c.op != ProjectionOp::Render),
            "the first host's {ecosystem} projection rendered for the second"
        );
    }
}

fn an_entry_held_already(world: &FakeWorld) {
    let entries = written(world, &world.start);
    let names = world.fakes.store.contents().names;
    let second = second_host(world);
    landed(&second, &world.start);
    for projection in second.fakes.projections.values() {
        projection.unsteady();
    }
    for (o, entry) in OUTPUTS.iter().zip(&entries) {
        let again = ok(
            write(&second.seams(), &output(o, &world.start), &entry.build),
            "the second host's write",
        );
        assert_eq!(
            again.held_at.as_ref(),
            Some(&entry.digest),
            "the second host's write of {} was not answered held at the first's digest",
            entry.build
        );
        assert_ne!(
            again.entry.digest, entry.digest,
            "the second host packed the same bytes; the scenario needs other bytes"
        );
    }
    assert_eq!(
        world.fakes.store.contents().names,
        names,
        "a name moved when the second host wrote"
    );
}

/// A projection that packs, at no version, the bytes it is given.
struct Carrying(Vec<u8>);

impl Projection for Carrying {
    fn pack(&self, _: &Output, _: &BuildId, version: Option<&PackAt<'_>>) -> SeamResult<Packed> {
        assert!(version.is_none(), "an entry was packed at a version");
        Ok(Packed {
            bytes: self.0.clone(),
            meta: None,
            same_again: true,
        })
    }

    fn render(&self, _: Contents<'_>, _: &str) -> SeamResult<Rendered> {
        unreachable!("a write renders nothing")
    }

    fn serve(&self, _: &Layout, _: &Request, _: Miss<'_>) -> SeamResult<Response> {
        unreachable!("a write serves nothing")
    }

    fn pinned(&self, _: &str) -> SeamResult<Vec<Pin>> {
        unreachable!("a write reads no lockfile")
    }

    fn requires(&self, _: &Artifact) -> SeamResult<Vec<Requirement>> {
        Ok(Vec::new())
    }

    fn satisfying(&self, _: &Range, _: &[Version]) -> SeamResult<Vec<Version>> {
        Ok(Vec::new())
    }

    fn fetch(&self, _: &Upstream, _: &Pinned) -> SeamResult<Fetched> {
        unreachable!("a write fetches nothing")
    }
}

/// Acceptance requires the host's provenance on each artifact.
fn acceptance() -> Required {
    Required::Acceptance {
        claims: vec![RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![NamedSigner {
                id: SignerId::new(HOST),
                verified_by: format!("{HOST}'s key"),
                kinds: vec![ClaimKind::Provenance],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
            asked_of: AskedOf::Every,
        }],
    }
}

fn verified(world: &FakeWorld, version: &Version) -> Verified {
    ok(
        world.verify(&world.verify_ask(version.as_str(), Audience::Acceptance)),
        "verify",
    )
}

fn one_store_object_for_an_artifact_and_an_entry(world: &FakeWorld) {
    passing(world, &world.head);
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let (version, _) = version_of(&published);
    let version = version.clone();
    let Published::Version { artifacts, .. } = &published else {
        unreachable!("a version")
    };
    let artifact = &artifacts[0];
    let Held::Bytes(bytes) = ok(
        world.fakes.store.read(&artifact.bytes),
        "the artifact's bytes",
    ) else {
        panic!("{} holds no bytes", artifact.bytes)
    };
    let before = verified(world, &version);
    let held = world.fakes.store.contents().held;

    let mut seams = world.seams();
    seams.projections.clear();
    seams
        .projections
        .insert(Ecosystem::new("carrying"), Box::new(Carrying(bytes)));
    let entry = ok(
        write(&seams, &output("site", &world.head), &artifact.build),
        "the entry's write",
    );
    assert!(
        entry.bytes_held_already,
        "the put of bytes an artifact holds was not answered held already"
    );
    assert_eq!(entry.entry.digest, artifact.bytes);
    assert_eq!(
        world.fakes.store.contents().held,
        held,
        "the store holds other objects after the entry's write"
    );
    assert_eq!(
        verified(world, &version),
        before,
        "the version verifies otherwise after the entry"
    );
}

fn an_entry_is_never_an_artifact(world: &FakeWorld) {
    let entries = written(world, &world.start);
    synced(world, &world.start);

    let writes = world.writes();
    let expected: Vec<Write> = entries
        .iter()
        .flat_map(|e| {
            [
                Write::Bytes(e.digest.clone()),
                Write::Name {
                    name: cache_name(&e.build),
                    to: e.digest.clone(),
                    expected: None,
                },
            ]
        })
        .collect();
    assert_eq!(
        writes, expected,
        "writing and syncing entries asked the store for more than each entry's bytes and name"
    );
    let names: Vec<Name> = world.fakes.store.contents().names.into_keys().collect();
    assert!(
        names.iter().all(|n| n.as_str().starts_with("cache/")),
        "a name beside the entries': {names:?}"
    );
    assert!(
        world
            .fakes
            .policy
            .calls()
            .iter()
            .all(|c| c.op != PolicyOp::PolicyFor),
        "the policy was asked"
    );
}

fn an_entry_removed(world: &FakeWorld) {
    let entries = written(world, &world.start);
    let (gone, kept) = (&entries[0], &entries[1]);
    world.fakes.store.forget(&cache_name(&gone.build));
    let answer = synced(world, &world.start);
    assert!(
        matches!(filled(&answer, &gone.build), Err(SeamError::Absent(_))),
        "the removed entry answered {:?}",
        filled(&answer, &gone.build)
    );
    let filled = ok(filled(&answer, &kept.build).clone(), "the kept entry");
    assert_eq!(filled.digest, kept.digest);
    assert_eq!(
        renders(world, FILE),
        [vec![(kept.build.to_string(), kept.digest.to_string())]],
        "the removed entry was rendered"
    );
}

fn a_removed_entry_builds_again(world: &FakeWorld) {
    let entries = written(world, &world.start);
    let site = entries
        .iter()
        .find(|e| e.build == build_of("site", &world.start))
        .expect("the site's entry");
    world.fakes.store.forget(&cache_name(&site.build));
    passing(world, &world.head);
    let names = world.fakes.store.contents().names;

    let answer = synced(world, &world.start);
    for (build, entry) in &answer.entries {
        assert!(
            !matches!(entry, Err(SeamError::Refused(_) | SeamError::Unreadable(_))),
            "the sync refused {build}: {entry:?}"
        );
    }
    assert!(
        matches!(filled(&answer, &site.build), Err(SeamError::Absent(_))),
        "the removed entry was not answered absent"
    );
    ok(
        filled(&answer, &build_of("server", &world.start)).clone(),
        "the server's entry",
    );

    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let Published::Version { artifacts, .. } = &published else {
        panic!("the head was not published: {published:?}")
    };
    let mut built: Vec<BuildId> = artifacts.iter().map(|a| a.build.clone()).collect();
    built.sort();
    let mut expected: Vec<BuildId> = OUTPUTS.iter().map(|o| build_of(o, &world.head)).collect();
    expected.sort();
    assert_eq!(built, expected, "the publish did not offer the new builds");

    let now = world.fakes.store.contents();
    for (name, digest) in &names {
        assert_eq!(
            now.names.get(name),
            Some(digest),
            "{name} names otherwise after the sync and the publish"
        );
        assert!(now.held.contains_key(digest), "{digest} is no longer held");
    }
}

/// `revision` landed with the verdicts `landed` records, both passing,
/// and a third failing on a build identity of its own; every verdict.
fn landed_with_a_failure(world: &FakeWorld, revision: &Revision) -> Vec<Verdict> {
    let mut verdicts = landed(world, revision);
    let failed = world.verdict(
        revision,
        "lint",
        &failed_build(revision),
        Outcome::Fail,
        LANDING,
    );
    world.land(revision, std::slice::from_ref(&failed));
    verdicts.push(failed);
    verdicts
}

/// The build identity the failing verdict names.
fn failed_build(revision: &Revision) -> BuildId {
    build_of("lint", revision)
}

/// The push of `revision` in the clone of `world`, the checkout whose run
/// it writes.
fn push_ask(world: &FakeWorld, revision: &Revision) -> PushAsk {
    PushAsk {
        branch: world.main.clone(),
        revision: revision.clone(),
        at: world.repo().path.display().to_string(),
    }
}

/// `revision` pushed from `world`, its clone having left each output's
/// build at `revision` with a pass, as the run of the landing's checks
/// there did.
fn pushed(world: &FakeWorld, revision: &Revision) -> Push {
    world.fakes.build.left_in(
        &world.repo().path.display().to_string(),
        OUTPUTS
            .iter()
            .map(|o| left(&build_of(o, revision), Outcome::Pass))
            .collect(),
    );
    ok(push(&world.seams(), &push_ask(world, revision)), "the push")
}

/// The entry a push wrote for `build`, or a panic naming its answer.
fn pushed_entry(push: &Push, build: &BuildId) -> CacheEntry {
    let (_, answer) = push
        .entries
        .iter()
        .find(|(b, _)| b == build)
        .unwrap_or_else(|| panic!("the push named no entry for {build}: {push:?}"));
    ok(answer.clone(), &format!("the push of {build}")).entry
}

fn a_landings_archives_pushed_and_synced_on_another_host(world: &FakeWorld) {
    let verdicts = landed_with_a_failure(world, &world.start);
    let answer = pushed(world, &world.start);
    let builds: Vec<BuildId> = answer.entries.iter().map(|(b, _)| b.clone()).collect();
    let passing: Vec<BuildId> = OUTPUTS.iter().map(|o| build_of(o, &world.start)).collect();
    assert_eq!(
        builds, passing,
        "the push did not answer exactly the passing build identities"
    );
    let entries: Vec<CacheEntry> = passing.iter().map(|b| pushed_entry(&answer, b)).collect();

    let second = second_host(world);
    second.land(&world.start, &verdicts);
    named_in(&second, &entries);
    let synced = synced(&second, &world.start);
    let expected: Vec<Vec<(String, String)>> = entries
        .iter()
        .map(|e| vec![(e.build.to_string(), e.digest.to_string())])
        .collect();
    for ecosystem in second.fakes.projections.keys() {
        assert_eq!(
            renders(&second, ecosystem.as_str()),
            expected,
            "the second host's {ecosystem} projection was not asked to render exactly \
             the pushed entries"
        );
    }
    for entry in &entries {
        let filled = ok(filled(&synced, &entry.build).clone(), "the entry's render");
        assert_eq!(
            filled.digest, entry.digest,
            "{} synced other bytes",
            entry.build
        );
    }
    assert!(
        !world
            .fakes
            .store
            .contents()
            .names
            .contains_key(&cache_name(&failed_build(&world.start))),
        "the failed build's entry was written"
    );
}

fn a_push_of_a_revision_not_landed(world: &FakeWorld) {
    landed(world, &world.start);
    let asked = world.asked();
    let answer = push(&world.seams(), &push_ask(world, &world.head));
    match answer {
        Err(SeamError::Refused(Refusal {
            why: Why::NotLanded { branch, revision },
            ..
        })) => {
            assert_eq!(branch, world.main, "the refusal names another branch");
            assert_eq!(revision, world.head, "the refusal names another revision");
        }
        other => panic!("the push of a revision not landed answered {other:?}"),
    }
    assert_eq!(
        world.asked(),
        asked + 1,
        "the push asked more than whether the branch landed the revision"
    );
    assert_eq!(world.writes(), [], "the store was written");
}

fn a_push_repeated_writes_nothing(world: &FakeWorld) {
    landed(world, &world.start);
    let first = pushed(world, &world.start);
    let held = world.fakes.store.contents();
    let second = pushed(world, &world.start);
    assert_eq!(first.entries.len(), second.entries.len());
    for (build, _) in &first.entries {
        let entry = pushed_entry(&first, build);
        let (_, again) = second
            .entries
            .iter()
            .find(|(b, _)| b == build)
            .expect("the second push names the same build identities");
        let again = ok(again.clone(), "the second push");
        assert_eq!(
            again.held_at.as_ref(),
            Some(&entry.digest),
            "the second push of {build} was not answered held at the first's digest"
        );
    }
    assert_eq!(
        world.fakes.store.contents(),
        held,
        "the store holds otherwise after the second push"
    );
}

fn an_archive_not_on_the_pushing_host(world: &FakeWorld) {
    landed(world, &world.start);
    let (gone, kept) = (
        build_of("site", &world.start),
        build_of("server", &world.start),
    );
    for projection in world.fakes.projections.values() {
        projection.no_archive(&gone);
    }
    let answer = pushed(world, &world.start);
    let (_, missing) = answer
        .entries
        .iter()
        .find(|(b, _)| *b == gone)
        .expect("the push names the build with no archive");
    assert!(
        matches!(missing, Err(SeamError::Absent(_))),
        "the build with no archive answered {missing:?}"
    );
    for (build, entry) in &answer.entries {
        assert!(
            !matches!(entry, Err(SeamError::Refused(_) | SeamError::Unreadable(_))),
            "the push refused {build}: {entry:?}"
        );
    }
    let entry = pushed_entry(&answer, &kept);
    let names = world.fakes.store.contents().names;
    assert_eq!(names.get(&cache_name(&kept)), Some(&entry.digest));
    assert!(
        !names.contains_key(&cache_name(&gone)),
        "a name was made for the build with no archive"
    );
}

fn a_push_offers_and_keeps_nothing(world: &FakeWorld) {
    landed(world, &world.start);
    ok(
        timber_seams::DriveStore::record(
            &world.fakes.drive_store,
            &timber_seams::Record::Publish(timber_seams::Publish {
                component: ComponentName::new("repository"),
                version: Version::new("0.1.0"),
                tag: "v0.1.0".into(),
                revision: world.start.clone(),
                branch: Branch::new(crate::fixture::MAIN),
                index: Digest::of(b"an index published before"),
                store: world.store(),
                notes: None,
                link: None,
                outputs: vec![],
            }),
        ),
        "the record's entry",
    );
    let record = world.record();
    let answer = pushed(world, &world.start);

    let expected: Vec<Write> = answer
        .entries
        .iter()
        .flat_map(|(build, _)| {
            let entry = pushed_entry(&answer, build);
            [
                Write::Bytes(entry.digest.clone()),
                Write::Name {
                    name: cache_name(build),
                    to: entry.digest,
                    expected: None,
                },
            ]
        })
        .collect();
    assert_eq!(expected.len(), 2 * OUTPUTS.len());
    assert_eq!(
        world.writes(),
        expected,
        "the push asked the store for more than each entry's bytes and name"
    );
    assert_eq!(world.fakes.signer.calls(), [], "the signer was asked");
    assert!(
        world
            .fakes
            .policy
            .calls()
            .iter()
            .all(|c| c.op != PolicyOp::PolicyFor),
        "the policy was asked"
    );
    assert_eq!(world.record(), record, "the push changed the host's record");
}

/// What the build of `world`'s clone left of `build`: its one task, its
/// outcome and its file.
fn left(build: &BuildId, outcome: Outcome) -> Left {
    Left {
        build: build.clone(),
        tasks: vec![format!("{build}:task")],
        outcome,
        files: vec![format!("dist/{build}")],
    }
}

/// What the clone of `world` left, pushed before any landing.
fn pushed_left(world: &FakeWorld) -> PushedLeft {
    let ask = LeftAsk {
        at: world.repo().path.display().to_string(),
    };
    ok(
        push_left(&world.seams(), &ask),
        "the push of what the clone left",
    )
}

fn pushed_before_the_landing_published_elsewhere(world: &FakeWorld) {
    let builds: Vec<BuildId> = OUTPUTS.iter().map(|o| build_of(o, &world.head)).collect();
    world.fakes.build.left_in(
        &world.repo().path.display().to_string(),
        builds.iter().map(|b| left(b, Outcome::Pass)).collect(),
    );
    let answer = pushed_left(world);
    let entries: Vec<CacheEntry> = builds
        .iter()
        .map(|build| {
            let (_, written) = answer
                .entries
                .iter()
                .find(|(b, _)| b == build)
                .unwrap_or_else(|| panic!("the push named no entry for {build}: {answer:?}"));
            ok(written.clone(), &format!("the push of {build}")).entry
        })
        .collect();
    for write in world.writes() {
        assert!(
            matches!(&write, Write::Bytes(_))
                || matches!(&write, Write::Name { name, .. } if name.as_str().starts_with("cache/")),
            "the push offered more than an entry: {write:?}"
        );
    }

    // A second host holding no archive of either build publishes the
    // landed revision from the store alone.
    let second = second_host(world);
    landed(&second, &second.head);
    named_in(&second, &entries);
    for projection in second.fakes.projections.values() {
        for build in &builds {
            projection.no_archive(build);
        }
    }
    let published = ok(
        one(second.publish(&second.ask(&second.head))),
        "the second host's publish",
    );
    assert!(
        matches!(published, Published::Version { .. }),
        "the second host offered no version: {published:?}"
    );
    let expected: Vec<Vec<(String, String)>> = entries
        .iter()
        .map(|e| vec![(e.build.to_string(), e.digest.to_string())])
        .collect();
    // Each is rendered before each restore of the outputs: once before the
    // version's name is claimed and once before the pack.
    let expected = [expected.clone(), expected].concat();
    for ecosystem in second.fakes.projections.keys() {
        assert_eq!(
            renders(&second, ecosystem.as_str()),
            expected,
            "the second host's {ecosystem} projection did not render exactly the entries pushed"
        );
    }
    assert_eq!(
        world.fakes.landing.calls(),
        [],
        "the push before the landing asked the landing"
    );
}

fn a_failed_build_identity_left(world: &FakeWorld) {
    let (passed, failed, gone) = (
        build_of("site", &world.head),
        failed_build(&world.head),
        build_of("server", &world.head),
    );
    world.fakes.build.left_in(
        &world.repo().path.display().to_string(),
        vec![
            left(&failed, Outcome::Fail),
            left(&passed, Outcome::Pass),
            left(&gone, Outcome::Pass),
        ],
    );
    for projection in world.fakes.projections.values() {
        projection.no_archive(&gone);
    }
    let answer = pushed_left(world);
    let named: Vec<&BuildId> = answer.entries.iter().map(|(b, _)| b).collect();
    assert_eq!(
        named,
        [&passed, &gone],
        "the push did not answer exactly the passing build identities"
    );
    let (_, missing) = &answer.entries[1];
    assert!(
        matches!(missing, Err(SeamError::Absent(_))),
        "the build whose archive is gone answered {missing:?}"
    );
    let (_, written) = &answer.entries[0];
    let entry = ok(written.clone(), "the passing build's push").entry;
    let names = world.fakes.store.contents().names;
    assert_eq!(names.get(&cache_name(&passed)), Some(&entry.digest));
    for build in [&failed, &gone] {
        assert!(
            !names.contains_key(&cache_name(build)),
            "an entry was written for {build}"
        );
    }

    // Pushed again, the entry is held already and nothing is written.
    let held = world.fakes.store.contents();
    let again = pushed_left(world);
    let (_, written) = &again.entries[0];
    assert_eq!(
        ok(written.clone(), "the second push").held_at.as_ref(),
        Some(&entry.digest),
        "the second push was not answered held at the first's digest"
    );
    assert_eq!(
        world.fakes.store.contents(),
        held,
        "the second push wrote to the store"
    );
    assert_eq!(world.fakes.landing.calls(), [], "the landing was asked");
}

/// The moment every prune here runs at, in seconds since the Unix epoch.
const NOW: u64 = 1_800_000_000;

/// A day, in seconds.
const DAY: u64 = 86_400;

/// Prune asked at `revision` of `main` at [`NOW`].
fn pruned(world: &FakeWorld, revision: &Revision) -> Pruned {
    let ask = PruneAsk {
        branch: world.main.clone(),
        revision: revision.clone(),
        now: NOW,
    };
    ok(prune(&world.seams(), &world.history(), &ask), "the prune")
}

/// What became of the entry of `build`.
fn fate<'a>(pruned: &'a Pruned, build: &BuildId) -> &'a SeamResult<Fate> {
    &pruned
        .entries
        .iter()
        .find(|(b, _)| b == build)
        .unwrap_or_else(|| panic!("prune named no entry for {build}: {pruned:?}"))
        .1
}

/// The build identities the store lists, in its order.
fn listed(world: &FakeWorld) -> Vec<BuildId> {
    ok(world.fakes.store.cache_entries(), "cache-entries")
        .into_iter()
        .map(|(build, _)| build)
        .collect()
}

/// A revision `main` landed after the head, with no verdict, so the
/// head's is a landing before `main`'s newest: a commit of the history, since a
/// follow reads the policy at the newest landing.
fn landed_after_the_head(world: &FakeWorld) -> Revision {
    let later = world.grow();
    world.land(&later, &[]);
    later
}

/// The head landed with passing verdicts on both outputs and their
/// entries pushed, the site's at `site` and the server's at `server`, a
/// moment or none, and `main` landed again after it with no verdict, so
/// no branch's newest landing names either entry; the two build
/// identities.
fn pushed_at(world: &FakeWorld, site: Option<u64>, server: Option<u64>) -> (BuildId, BuildId) {
    passing(world, &world.head);
    landed_after_the_head(world);
    let (s, v) = (
        build_of("site", &world.head),
        build_of("server", &world.head),
    );
    world.fakes.store.pushed(&s, site);
    world.fakes.store.pushed(&v, server);
    (s, v)
}

/// The policy's thirty days given, an entry pushed thirty-one days ago
/// is removed and one pushed twenty-nine days ago kept until a day
/// after the prune
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn an_entry_past_its_keeping_time_removed_one_within_kept(world: &FakeWorld) {
    let (old, recent) = (NOW - 31 * DAY, NOW - 29 * DAY);
    let (site, server) = pushed_at(world, Some(old), Some(recent));
    let pruned = pruned(world, &world.head);
    assert_eq!(
        (pruned.keeping.seconds, pruned.keeping.given),
        (30 * DAY, true),
        "the givens' thirty days were not the keeping time"
    );
    assert_eq!(
        fate(&pruned, &site),
        &Ok(Fate::Removed { pushed: Some(old) }),
        "the entry past its time was not removed"
    );
    assert_eq!(
        fate(&pruned, &server),
        &Ok(Fate::Kept {
            pushed: recent,
            until: NOW + DAY
        }),
        "the entry within its time was not kept"
    );
    assert_eq!(listed(world), [server], "the store lists otherwise");
}

/// An entry with no push moment, pushed before moments were written, is
/// removed, and the revision's sync answers it absent, refusing nothing
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn an_entry_with_no_push_moment_removed(world: &FakeWorld) {
    let (site, server) = pushed_at(world, None, Some(NOW));
    let pruned = pruned(world, &world.head);
    assert_eq!(
        fate(&pruned, &site),
        &Ok(Fate::Removed { pushed: None }),
        "the entry with no moment was not removed"
    );
    assert!(
        matches!(fate(&pruned, &server), Ok(Fate::Kept { .. })),
        "the entry pushed now was not kept"
    );
    let answer = synced(world, &world.head);
    assert!(
        matches!(filled(&answer, &site), Err(SeamError::Absent(_))),
        "the removed entry was not answered absent by a sync: {:?}",
        filled(&answer, &site)
    );
}

/// The keeping time is read at the landed revision prune is asked,
/// never at another, and prune claims no version: the record of the
/// versions claimed, the history's tags, is as it was
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
/// the-version-is-derived-and-claimed-before-anything-is-packed).
fn the_keeping_time_read_at_the_landed_revision(world: &FakeWorld) {
    let at = NOW - 8 * DAY;
    let (site, server) = pushed_at(world, Some(at), Some(at));
    world.fakes.policy.keeps_at(&world.head, 7 * DAY);
    world.fakes.policy.keeps_at(&world.start, 60 * DAY);
    let tags = (world.repo().tags(), world.shared().tags());
    let pruned = pruned(world, &world.head);
    assert_eq!(
        (pruned.keeping.seconds, pruned.keeping.given),
        (7 * DAY, false),
        "the time written at the landed revision was not read"
    );
    for build in [&site, &server] {
        assert_eq!(
            fate(&pruned, build),
            &Ok(Fate::Removed { pushed: Some(at) }),
            "{build} was not removed after its seven days"
        );
    }
    let asked: Vec<String> = world
        .fakes
        .policy
        .calls()
        .iter()
        .filter(|c| c.op == PolicyOp::CacheKept)
        .map(|c| c.given["revision"].as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(
        asked,
        [world.head.as_str()],
        "the keeping time was read at another revision"
    );
    assert_eq!(
        (world.repo().tags(), world.shared().tags()),
        tags,
        "prune changed the record of claimed versions"
    );
}

/// A version published from the entries its landing pushed and moved to
/// `beta` by the policy's move reads back whole once prune has
/// removed those entries: every name outside `cache/` at the digest it
/// was, every claim as it was, the chain as it was and the history's
/// tags too; and prune asked the store only to read the signed result that
/// the newest landing names, and to list and remove cache
/// entries, and nothing of the drive store or a signer
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
/// the-version-is-derived-and-claimed-before-anything-is-packed,
/// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved).
fn a_released_version_read_back_whole_after_prune(world: &FakeWorld) {
    let beta = timber_seams::ChannelId::new(None, timber_seams::ChannelName::new("beta"));
    let host = NamedSigner {
        id: world.host.clone(),
        verified_by: format!("{}'s key", world.host),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let (site, server) = pushed_at(world, Some(NOW - 40 * DAY), None);
    let policy = &world.fakes.policy;
    policy.require(Audience::Acceptance, acceptance());
    policy.require(
        Audience::Channel(beta.clone()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![host.clone()],
            approvers: Approvers::NoneNamed(vec![host]),
        },
    );
    policy.auto(&beta, false);
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let (version, index) = version_of(&published);
    let followed = world.follow(&world.follow_ask(version.as_str(), None));
    assert!(
        followed
            .as_ref()
            .is_ok_and(|f| f.channels.iter().all(|(_, a)| a.is_ok())),
        "beta was not moved: {followed:?}"
    );

    let names: Vec<(Name, Digest)> = world
        .fakes
        .store
        .contents()
        .names
        .into_iter()
        .filter(|(name, _)| !name.as_str().starts_with("cache/"))
        .collect();
    assert!(
        names.iter().any(|(_, at)| at == index),
        "no name outside cache/ is at the index: {names:?}"
    );
    let claims: Vec<(Digest, Vec<timber_seams::Envelope>)> = world
        .fakes
        .store
        .contents()
        .attached
        .into_keys()
        .map(|d| {
            let held = ok(world.fakes.store.claims_of(&d), "claims-of");
            (d, held)
        })
        .collect();
    let chain = ok(
        timber_seams::DriveStore::chain(&world.fakes.drive_store, &beta),
        "beta's chain",
    )
    .claims;
    let tags = (world.repo().tags(), world.shared().tags());
    let newest = Revision::new(format!("{:040x}", 0x1a7e6));
    world.land(&newest, &[]);
    let (line, [result, file]) = signed_result(world, NOW - 40 * DAY);
    let landing = &world.fakes.landing;
    landing.results(&newest, LandedResults::Named(vec![line]));
    let counts = (
        world.fakes.store.calls().len(),
        world.fakes.drive_store.calls().len(),
        world.fakes.signer.calls().len(),
    );

    let pruned = pruned(world, &world.head);
    let store_ops: Vec<StoreOp> = world.fakes.store.calls()[counts.0..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert_eq!(
        store_ops,
        [
            StoreOp::Resolve,
            StoreOp::Read,
            StoreOp::CacheEntries,
            StoreOp::RemoveCacheEntry,
            StoreOp::RemoveCacheEntry
        ],
        "prune asked the store otherwise than to read the named result and to list and remove \
         cache entries"
    );
    let drive_store: Vec<DriveStoreOp> = world.fakes.drive_store.calls()[counts.1..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert!(
        drive_store.is_empty(),
        "prune asked the drive store {drive_store:?}"
    );
    let signer: Vec<SignerOp> = world.fakes.signer.calls()[counts.2..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert!(signer.is_empty(), "prune asked a signer {signer:?}");
    for build in [&site, &server] {
        assert!(
            matches!(fate(&pruned, build), Ok(Fate::Removed { .. })),
            "{build} was not removed: {:?}",
            fate(&pruned, build)
        );
    }
    let mut kept = vec![result, file];
    kept.sort();
    assert_eq!(listed(world), kept, "the store lists otherwise");

    for (name, at) in &names {
        assert_eq!(
            world.fakes.store.resolve(name).as_ref(),
            Ok(at),
            "{name} names otherwise after prune"
        );
    }
    for (digest, held) in &claims {
        assert_eq!(
            world.fakes.store.claims_of(digest).as_ref(),
            Ok(held),
            "the claims on {digest} changed"
        );
    }
    assert_eq!(
        ok(
            timber_seams::DriveStore::chain(&world.fakes.drive_store, &beta),
            "beta's chain"
        )
        .claims,
        chain,
        "beta's chain changed"
    );
    assert_eq!(
        (world.repo().tags(), world.shared().tags()),
        tags,
        "prune changed the record of claimed versions"
    );
    assert!(
        matches!(
            world.fakes.store.read(index),
            Ok(Held::Manifest(timber_seams::Manifest::Index(_)))
        ),
        "the index does not read back as an index"
    );
}

/// A passing verdict of `<output>:make` on `build` at `revision`, landed
/// on `branch` and its entry pushed at `at`; the build identity.
fn landed_on(
    world: &FakeWorld,
    branch: &Branch,
    revision: &Revision,
    build: &str,
    at: u64,
) -> BuildId {
    let build = BuildId::new(build);
    let verdict = world.verdict(revision, "site:make", &build, Outcome::Pass, LANDING);
    world.fakes.landing.land(branch, revision);
    world.fakes.landing.verdict(revision, verdict.clone());
    world.pushed(&[verdict]);
    world.fakes.store.pushed(&build, Some(at));
    build
}

/// The policy's thirty days given: an entry a passing verdict of
/// `bolt/x`'s newest landing names, pushed ninety days before prune runs,
/// is kept, named by `bolt/x`, and the store still holds it; an entry of
/// `main`'s landing before its newest, pushed thirty-one days before, is
/// removed; and so is the entry of a deleted bolt's last landing
/// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
/// prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn an_entry_a_bolts_newest_landing_names_kept_past_its_time(world: &FakeWorld) {
    let old = NOW - 31 * DAY;
    let (site, server) = pushed_at(world, Some(old), Some(old));
    let bolt = Branch::new("bolt/x");
    let held = landed_on(
        world,
        &bolt,
        &Revision::new(format!("{:040x}", 0xb0172)),
        "bolt-site",
        NOW - 90 * DAY,
    );
    let deleted = Branch::new("bolt/y");
    let gone = landed_on(
        world,
        &deleted,
        &Revision::new(format!("{:040x}", 0xb0173)),
        "deleted-bolt-site",
        old,
    );
    world.fakes.landing.delete(&deleted);

    let pruned = pruned(world, &world.head);

    assert_eq!(
        fate(&pruned, &held),
        &Ok(Fate::Named {
            pushed: Some(NOW - 90 * DAY),
            branches: vec![bolt.clone()],
            landing: None,
        }),
        "the entry bolt/x's newest landing names was not kept"
    );
    for build in [&site, &server] {
        assert_eq!(
            fate(&pruned, build),
            &Ok(Fate::Removed { pushed: Some(old) }),
            "{build}, of main's landing before its newest, was not removed"
        );
    }
    assert_eq!(
        fate(&pruned, &gone),
        &Ok(Fate::Removed { pushed: Some(old) }),
        "the entry of a deleted bolt's last landing was not removed"
    );
    assert!(
        pruned.landings.iter().any(|l| l.branch == bolt)
            && !pruned.landings.iter().any(|l| l.branch == deleted),
        "prune named the newest landings otherwise: {:?}",
        pruned.landings
    );
    assert_eq!(listed(world), [held], "the store lists otherwise");
}

/// A signed result of a run that made one file, held in the world's store
/// with the file, both pushed at `at`: the line that names it, and the two
/// entries as the store lists them, the result's and the file's.
fn signed_result(world: &FakeWorld, at: u64) -> (LandedResult, [BuildId; 2]) {
    let store = &world.fakes.store;
    let build = BuildId::new("a-run");
    let held = |name: &dyn Fn(&Digest) -> Name, bytes: &[u8]| {
        let digest = ok(store.put_bytes(bytes), "the put").digest;
        let name = name(&digest);
        ok(store.name(&name, &digest, None), "the name");
        let entry = BuildId::new(name.as_str().trim_start_matches("cache/"));
        store.pushed(&entry, Some(at));
        (entry, digest)
    };
    let (file, made) = held(
        &|digest| timber_core::cache_name_at(&build, digest),
        b"the file that the run made",
    );
    let verdict = world.verdict(&world.head, "site:make", &build, Outcome::Pass, LANDING);
    let bytes = FakeLanding::written(&SignedResult {
        envelope: verdict.envelope,
        system: "linux-x64".into(),
        checks: vec![RanCheck {
            check: verdict.check.clone(),
            build: build.clone(),
            outcome: Outcome::Pass,
            files: vec![made],
        }],
    });
    let (result, digest) = held(&result_name, &bytes);
    let line = LandedResult {
        check: Check::new("site:make"),
        system: "linux-x64".into(),
        digest,
    };
    (line, [result, file])
}

/// The policy's thirty days given: `bolt/x` landed ten days before prune
/// runs by a signed result pushed forty days before, `main` reaches that
/// landing, and the bolt is deleted: the result and its file are kept, named
/// by that landing. Once it is thirty days old they are removed
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn what_a_recent_landing_names_kept_past_its_time(world: &FakeWorld) {
    let pushed = NOW - 40 * DAY;
    let (line, mut entries) = signed_result(world, pushed);
    let (bolt, landed) = (
        Branch::new("bolt/x"),
        Revision::new(format!("{:040x}", 0xb0172)),
    );
    world.land(&world.head, &[]);
    let landing = &world.fakes.landing;
    landing.land(&bolt, &landed);
    landing.results(&landed, LandedResults::Named(vec![line]));
    landing.dated(&landed, NOW - 10 * DAY);
    landing.reached(&landed);
    landing.delete(&bolt);

    let kept = pruned(world, &world.head);

    for entry in &entries {
        assert_eq!(
            fate(&kept, entry),
            &Ok(Fate::Named {
                pushed: Some(pushed),
                branches: vec![],
                landing: Some(landed.clone()),
            }),
            "{entry}, which a recent landing names, was not kept"
        );
    }
    entries.sort();
    assert_eq!(listed(world), entries, "the store lists otherwise");

    landing.dated(&landed, NOW - 30 * DAY);
    let gone = pruned(world, &world.head);
    for entry in &entries {
        assert_eq!(
            fate(&gone, entry),
            &Ok(Fate::Removed {
                pushed: Some(pushed)
            }),
            "{entry}, which a landing past the keeping time names, was not removed"
        );
    }
    assert!(listed(world).is_empty(), "an entry is still listed");
}

/// Where the landing answers the newest landings unreadable, prune
/// answers that after reading the keeping time, and the store is asked
/// nothing: no entry listed and none removed
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn prune_reads_the_newest_landings_before_the_store(world: &FakeWorld) {
    let (site, server) = pushed_at(world, Some(NOW - 31 * DAY), None);
    world.fakes.landing.fault(
        LandingOp::Newest,
        Fault::Unreadable("the landing's remote does not answer".into()),
        Times::Once,
    );
    let since = world.fakes.store.calls().len();

    let answer = prune(
        &world.seams(),
        &world.history(),
        &PruneAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            now: NOW,
        },
    );

    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u))
            if u.said.as_deref() == Some("the landing's remote does not answer")),
        "prune answered {answer:?}"
    );
    let asked: Vec<StoreOp> = world.fakes.store.calls()[since..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert!(asked.is_empty(), "prune asked the store {asked:?}");
    let mut held = listed(world);
    held.sort();
    let mut both = vec![site, server];
    both.sort();
    assert_eq!(held, both, "an entry was removed");
}

/// The store the start's publish records, which the store left is once
/// the world's bound store is named.
const FIRST: &str = "first";

/// The start landed and published into [`FIRST`], its entries pushed
/// there, then the head landed with passing verdicts on both outputs and
/// their entries pushed into `first` alone, as a check job bound to the
/// store left pushed them: the store left, and the head's two build
/// identities.
fn moved_from_first(world: &FakeWorld) -> (FakeStore, BuildId, BuildId) {
    let at_start = landed(world, &world.start);
    let left = world.fakes.stores.add(FIRST);
    world.pushed_into(&left, &at_start);
    ok(
        one(world.publish_into(FIRST, &world.ask(&world.start))),
        "the start's publish into first",
    );
    let at_head = landed(world, &world.head);
    world.pushed_into(&left, &at_head);
    (
        left,
        build_of("site", &world.head),
        build_of("server", &world.head),
    )
}

/// The newest record names `first`, the publish binds the world's own
/// store, and the head's passing verdicts name entries `first` alone
/// holds: the bound store holds each at `first`'s digest, the answer
/// names each carried, and the version is offered from them
/// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
fn a_move_carries_each_entry_a_newest_landing_names(world: &FakeWorld) {
    let (left, site, server) = moved_from_first(world);
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    let moved = publish.moved.clone().expect("the publish read no move");
    assert_eq!(
        moved.from.profile, FIRST,
        "the move names another store left"
    );
    for build in [&site, &server] {
        let at = ok(left.resolve(&cache_name(build)), "first's entry");
        assert!(
            moved
                .entries
                .contains(&(build.clone(), MovedEntry::Carried { digest: at.clone() })),
            "{build} was not carried at {at}: {moved:?}"
        );
        assert_eq!(
            world.fakes.store.resolve(&cache_name(build)),
            Ok(at),
            "the bound store does not hold {build} at first's digest"
        );
    }
    let [(_, published)] = <[_; 1]>::try_from(publish.components).expect("one component");
    assert!(
        matches!(published, Ok(Published::Version { .. })),
        "the version was not offered from the entries carried: {published:?}"
    );
}

/// Each entry the head's verdicts name is in the bound store already:
/// each is answered held already at the bound store's digest, and the
/// store left is not read (a-name-moves-only-from-the-digest-it-is-expected-at).
fn an_entry_held_already_the_store_left_unread(world: &FakeWorld) {
    let (left, site, server) = moved_from_first(world);
    world.pushed(&crate::core::publish::tasks_passed(world, &world.head));
    let since = left.calls().len();
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    let moved = publish.moved.expect("the publish read no move");
    for build in [&site, &server] {
        let at = ok(world.fakes.store.resolve(&cache_name(build)), "the entry");
        assert!(
            moved
                .entries
                .contains(&(build.clone(), MovedEntry::HeldAlready { digest: at })),
            "{build} was not answered held already: {moved:?}"
        );
    }
    assert_eq!(
        left.calls().len(),
        since,
        "the store left was read: {:?}",
        &left.calls()[since..]
    );
}

/// A named entry is in neither store: it is answered not held, the carry
/// goes on, and the version whose output it is refuses naming the output
/// and its build identity.
fn an_entry_neither_store_holds(world: &FakeWorld) {
    let (left, site, server) = moved_from_first(world);
    let file = ok(left.resolve(&cache_name(&server)), "first's entry");
    left.forget(&cache_name(&server));
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    let moved = publish.moved.expect("the publish read no move");
    let lacked = timber_core::cache_name_at(&server, &file);
    assert!(
        moved
            .entries
            .iter()
            .any(|(entry, e)| cache_name(entry) == lacked && *e == MovedEntry::NotHeld),
        "the entry in neither store was not answered not held: {moved:?}"
    );
    assert!(
        moved
            .entries
            .iter()
            .any(|(b, e)| *b == site && matches!(e, MovedEntry::Carried { .. })),
        "the carry stopped at the entry not held: {moved:?}"
    );
    let [(_, published)] = <[_; 1]>::try_from(publish.components).expect("one component");
    match published {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NotInStore {
                output: OutputName::new("server"),
                build: server,
            },
            "the version refused naming another output or build"
        ),
        other => panic!("a version whose entry is in neither store answered {other:?}"),
    }
}

/// The store left answers unreadable, and a named entry is not in the
/// bound store: the publish answers unreadable in that store's words, no
/// tag is claimed, and the drive store's newest publish still names the
/// store left, so the next publish carries again (58).
fn a_store_left_that_cannot_be_read(world: &FakeWorld) {
    let (left, _, _) = moved_from_first(world);
    left.fault(
        StoreOp::Resolve,
        Fault::Unreadable("first does not answer".into()),
        Times::Once,
    );
    let tags = (world.repo().tags(), world.shared().tags());
    let answer = world.publish(&world.ask(&world.head));
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u))
            if u.said.as_deref() == Some("first does not answer")),
        "the publish answered {answer:?}"
    );
    assert_eq!(
        (world.repo().tags(), world.shared().tags()),
        tags,
        "a tag was claimed"
    );
    let newest = ok(
        timber_seams::DriveStore::published(&world.fakes.drive_store, None),
        "the publishes",
    );
    assert_eq!(
        newest.last().map(|p| p.store.profile.as_str()),
        Some(FIRST),
        "the newest publish names another store than the store left"
    );
}

/// The words the landing's remote fails with.
const HUNG_UP: &str = "remote hung up";

/// `bolt/x`, which sorts before `main`, landed with a passing verdict on
/// a build of its own; the verdict.
fn bolt_lands(world: &FakeWorld) -> Verdict {
    let revision = Revision::new(format!("{:040x}", 0xb0172));
    let build = BuildId::new("bolt-site");
    let verdict = world.verdict(&revision, "site:make", &build, Outcome::Pass, LANDING);
    world.fakes.landing.land(&Branch::new("bolt/x"), &revision);
    world.fakes.landing.verdict(&revision, verdict.clone());
    verdict
}

/// `answer` is unreadable for the landing, with its remote's words and
/// the time of its copy.
fn as_last_fetched<T: std::fmt::Debug>(answer: SeamResult<T>) {
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u))
            if u.source.seam == timber_seams::Seam::Landing
                && u.said.as_deref() == Some(HUNG_UP)
                && u.what.contains(&timber_seams::utc(timber_fakes::NOW))),
        "landings read as last fetched were acted on: {answer:?}"
    );
}

/// Prune at the head ends as [`as_last_fetched`] says, the store asked
/// nothing.
fn prune_removes_nothing(world: &FakeWorld) {
    let since = world.fakes.store.calls().len();
    let ask = PruneAsk {
        branch: world.main.clone(),
        revision: world.head.clone(),
        now: NOW,
    };
    as_last_fetched(prune(&world.seams(), &world.history(), &ask));
    let asked: Vec<StoreOp> = world.fakes.store.calls()[since..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert!(asked.is_empty(), "prune asked the store {asked:?}");
}

/// The publish of the head ends as [`as_last_fetched`] says: neither the
/// bound store nor `left` is asked for an entry, no tag is claimed, and
/// the newest publish recorded still names the store left.
fn publish_carries_nothing(world: &FakeWorld, left: &FakeStore) {
    let held = world.fakes.store.contents();
    let since = (world.fakes.store.calls().len(), left.calls().len());
    let tags = (world.repo().tags(), world.shared().tags());
    as_last_fetched(world.publish(&world.ask(&world.head)));
    assert!(
        !world.fakes.store.calls()[since.0..]
            .iter()
            .any(|c| c.given.to_string().contains("cache/")),
        "the bound store was asked for an entry"
    );
    assert_eq!(left.calls().len(), since.1, "the store left was asked");
    assert_eq!(world.fakes.store.contents(), held, "something was carried");
    assert_eq!(
        (world.repo().tags(), world.shared().tags()),
        tags,
        "a tag was claimed"
    );
    let publishes = ok(
        timber_seams::DriveStore::published(&world.fakes.drive_store, None),
        "the publishes",
    );
    assert_eq!(
        publishes.last().map(|p| p.store.profile.as_str()),
        Some(FIRST),
        "a publish was recorded"
    );
}

/// `bolt/x` landed after the landing last answered, a passing verdict
/// naming an entry past its time, and the remote then does not answer:
/// prune answers that, and removes neither that entry nor any other; once
/// the remote answers, the entry is kept, named by `bolt/x`
/// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
fn a_prune_whose_landings_are_read_as_last_fetched(world: &FakeWorld) {
    let old = NOW - 31 * DAY;
    pushed_at(world, Some(old), Some(old));
    ok(
        timber_seams::Landing::newest(&world.fakes.landing),
        "the newest landings",
    );
    let bolts = bolt_lands(world);
    world.pushed(std::slice::from_ref(&bolts));
    world.fakes.store.pushed(&bolts.build, Some(old));
    world.fakes.landing.unreachable(HUNG_UP);

    prune_removes_nothing(world);
    assert_eq!(listed(world).len(), 3, "an entry was removed");

    world.fakes.landing.reachable();
    let pruned = pruned(world, &world.head);
    assert!(
        matches!(fate(&pruned, &bolts.build), Ok(Fate::Named { .. })),
        "the entry bolt/x's newest landing names was not kept: {pruned:?}"
    );
    assert_eq!(listed(world), [bolts.build], "the store lists otherwise");
}

/// The store moved, `bolt/x` landed after the landing last answered, and
/// the remote then does not answer: the publish answers that, carries
/// nothing and records nothing; the next, once the remote answers, carries
/// every entry, `bolt/x`'s among them
/// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
fn a_move_whose_landings_are_read_as_last_fetched(world: &FakeWorld) {
    let (left, site, server) = moved_from_first(world);
    ok(
        timber_seams::Landing::newest(&world.fakes.landing),
        "the newest landings",
    );
    let bolts = bolt_lands(world);
    world.pushed_into(&left, std::slice::from_ref(&bolts));
    world.fakes.landing.unreachable(HUNG_UP);

    publish_carries_nothing(world, &left);

    world.fakes.landing.reachable();
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    let moved = publish.moved.expect("the next publish read no move");
    for build in [&site, &server, &bolts.build] {
        assert!(
            moved
                .entries
                .iter()
                .any(|(b, e)| b == build && matches!(e, MovedEntry::Carried { .. })),
            "{build} was not carried: {moved:?}"
        );
    }
}

/// The remote answers the newest landings and the verdicts of `bolt/x`'s,
/// and then no longer, so the verdicts of `main`'s alone are read as last
/// fetched: prune removes nothing, and a publish after a move carries and
/// records nothing
/// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
fn one_landings_verdicts_read_as_last_fetched(world: &FakeWorld) {
    let (left, _, _) = moved_from_first(world);
    bolt_lands(world);
    let landing = &world.fakes.landing;
    let old = BuildId::new("old-site");
    let entry = world.verdict(&world.head, "site:make", &old, Outcome::Pass, LANDING);
    world.pushed(&[entry]);
    world.fakes.store.pushed(&old, None);

    landing.unreachable_after(LandingOp::VerdictsOf, HUNG_UP);
    prune_removes_nothing(world);
    assert_eq!(listed(world), [old], "an entry was removed");

    landing.reachable();
    landing.unreachable_after(LandingOp::VerdictsOf, HUNG_UP);
    publish_carries_nothing(world, &left);
}
