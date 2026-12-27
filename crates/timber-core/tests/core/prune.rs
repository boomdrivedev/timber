//! Prune over the fakes, one property over every listing: the keeping
//! time read at a landed revision, each cache entry past it removed at
//! the digest it was listed at but each a branch's newest landing names,
//! each answered on its own, and nothing but those entries removed or
//! asked (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store);
//! and the store asked nothing where the newest landings cannot be read.
//! A released version reading back whole after prune is the conformance
//! suite's scenario.

use crate::common::Fixture;
use crate::world::{file_in, line, misspelled, passed, result_in, signed_run, World};
use proptest::prelude::*;
use serde_json::json;
use timber_core::{cache_name, cache_name_at, prune, Fate, PruneAsk};
use timber_fakes::{FakeSigner, FakeStore, Fakes, Fault, LandingOp, PolicyOp, StoreOp, Times};
use timber_seams::{
    result_name, Branch, BuildId, Check, Claim, ClaimKind, Digest, Ecosystem, EcosystemName,
    Envelope, Held, Keeping, LandedResult, LandedResults, Manifest, Name, NewestLanding, Outcome,
    Pushed, Put, Revision, Seam, SeamError, SeamResult, Signer, SignerId, Source, Store,
    TargetProfile, Verdict, Version, Why,
};

/// The moment every prune here runs at.
const NOW: u64 = 1_800_000_000;

/// A day, in seconds.
const DAY: u64 = 86_400;

/// The keeping time when the policy writes none.
const GIVEN_DAYS: u32 = 30;

/// The policy's words where it cannot give the keeping time.
const POLICY_WORDS: &str = "[cache] names keep, and [cache] holds keep_days alone";

/// The store's words for an entry it cannot read.
const STORE_WORDS: &str = "the tag x1 names sha256:00, which is no cache manifest";

/// How the store answers one entry it lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Held at the digest listed until prune removes it.
    Held,
    /// Listed unreadable, in the store's words.
    Unreadable,
    /// Gone between the listing and its removal, as the store's own
    /// retention leaves it.
    Gone,
    /// Pushed again at other bytes between the listing and its removal,
    /// as another host's push leaves it.
    Repushed,
}

/// When an entry was pushed.
#[derive(Clone, Copy, Debug)]
enum Moment {
    /// Before push moments were written.
    None,
    /// That many seconds before the prune.
    Ago(u64),
    /// That many seconds after the moment its keeping time passes at the
    /// prune, its edge.
    Edge(i64),
}

/// The keeping time the policy gives at the landed revision.
#[derive(Clone, Copy, Debug)]
enum Keep {
    Given,
    Written(u32),
    Unread,
}

fn kind() -> impl Strategy<Value = Kind> {
    prop_oneof![
        3 => Just(Kind::Held),
        1 => Just(Kind::Unreadable),
        1 => Just(Kind::Gone),
        1 => Just(Kind::Repushed),
    ]
}

fn moment() -> impl Strategy<Value = Moment> {
    prop_oneof![
        Just(Moment::None),
        (0..61 * DAY).prop_map(Moment::Ago),
        (-2i64..=2).prop_map(Moment::Edge),
    ]
}

/// Which branch's newest landing names an entry by a passing verdict:
/// none, `main`'s, or `bolt/x`'s.
fn namer() -> impl Strategy<Value = Option<&'static str>> {
    prop_oneof![
        3 => Just(None),
        1 => Just(Some("main")),
        1 => Just(Some("bolt/x")),
    ]
}

/// A passing verdict of `test` on `build` at `revision`, signed as the
/// landing signs.
fn passing(revision: &Revision, build: &BuildId) -> Verdict {
    let id = SignerId::new("landing");
    let theirs = FakeSigner::new();
    theirs.hold(&id);
    let claim = Claim {
        subject: Digest::of(build.as_str().as_bytes()),
        kind: ClaimKind::Verdict,
        revision: revision.clone(),
        build: Some(build.clone()),
        body: json!({ "check": "test", "outcome": Outcome::Pass }),
    };
    Verdict {
        check: Check::new("test"),
        build: build.clone(),
        outcome: Outcome::Pass,
        signer: id.clone(),
        envelope: theirs.sign(&claim, &id).unwrap(),
        found: format!("the fake landing's record of test on {build}"),
        files: Vec::new(),
        replays: vec![],
    }
}

fn keep() -> impl Strategy<Value = Keep> {
    prop_oneof![
        2 => Just(Keep::Given),
        3 => (0u32..=60).prop_map(Keep::Written),
        1 => Just(Keep::Unread),
    ]
}

/// A store that lists its fake's entries and, after them, those named
/// unreadable; and, once it has listed, forgets the entries named gone
/// and pushes again those named repushed, before prune removes any. It
/// answers prune's two cache operations alone: any other is a failure.
struct Listing {
    inner: FakeStore,
    unread: Vec<BuildId>,
    gone: Vec<BuildId>,
    repushed: Vec<BuildId>,
}

impl Store for Listing {
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        let mut listed = self.inner.cache_entries()?;
        for build in &self.unread {
            listed.push((
                build.clone(),
                Err(SeamError::unreadable(
                    &Source::new(Seam::Store, "fake"),
                    format!("the cache entry {build}"),
                    Some(STORE_WORDS.into()),
                )),
            ));
        }
        for build in &self.gone {
            self.inner.forget(&cache_name(build));
        }
        for build in &self.repushed {
            let name = cache_name(build);
            let at = self.inner.contents().names.get(&name).cloned();
            let again = self
                .inner
                .put_bytes(format!("{build} pushed again").as_bytes())?
                .digest;
            self.inner.name(&name, &again, at.as_ref())?;
        }
        Ok(listed)
    }
    fn remove_cache_entry(&self, build: &BuildId, at: &Digest) -> SeamResult<()> {
        self.inner.remove_cache_entry(build, at)
    }
    fn put_bytes(&self, _: &[u8]) -> SeamResult<Put> {
        unreachable!("prune put bytes")
    }
    fn put_artifact(&self, _: &Manifest) -> SeamResult<Put> {
        unreachable!("prune put an artifact")
    }
    fn put_copy(&self, _: &Manifest, _: &Digest) -> SeamResult<Put> {
        unreachable!("prune put a copy")
    }
    fn attach(&self, _: &Digest, _: &Envelope) -> SeamResult<Put> {
        unreachable!("prune attached a claim")
    }
    fn claims_of(&self, _: &Digest) -> SeamResult<Vec<Envelope>> {
        unreachable!("prune read claims")
    }
    fn name(&self, _: &Name, _: &Digest, _: Option<&Digest>) -> SeamResult<()> {
        unreachable!("prune moved a name")
    }
    fn resolve(&self, _: &Name) -> SeamResult<Digest> {
        unreachable!("prune resolved a name")
    }
    fn read(&self, _: &Digest) -> SeamResult<Held> {
        unreachable!("prune read the store")
    }
    fn versions(&self, _: &Ecosystem, _: &EcosystemName) -> SeamResult<Vec<Version>> {
        unreachable!("prune listed versions")
    }
}

/// The cache entry of `build` held in `store`, pushed at `at`, or with
/// no moment; its digest.
fn entry(store: &FakeStore, build: &BuildId, at: Option<u64>) -> Digest {
    let digest = store
        .put_bytes(format!("the archive of {build}").as_bytes())
        .unwrap()
        .digest;
    store.name(&cache_name(build), &digest, None).unwrap();
    store.pushed(build, at);
    digest
}

proptest! {
    /// Whatever the store lists and whatever keeping time the policy
    /// gives, prune refuses a revision its branch has not landed and
    /// removes nothing while it cannot read the keeping time; else it
    /// reads each branch's newest landing and its verdicts, and answers
    /// each entry in the listing's order: one listed unreadable carried as
    /// listed, one a passing verdict of a branch's newest landing names
    /// kept however old naming that branch, one pushed within its time
    /// kept until it passes, and any other, one with no moment among them,
    /// removed at the digest it was listed at: gone already where it went
    /// before, refused where it was pushed again since, which keeps the
    /// newer push. Every name outside the cache, every entry kept and
    /// every held object stays, and nothing is asked of the store but its
    /// two cache operations, nor of the policy but the keeping time, nor
    /// of the landing but landed, newest and the newest landings'
    /// verdicts, nor of any other seam
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
    /// each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
    /// publish-refuses-a-revision-that-has-not-landed).
    #[test]
    fn prune_removes_each_entry_past_its_keeping_time_at_its_listed_digest_and_nothing_else(
        landed in prop::bool::weighted(0.9),
        keeping in keep(),
        entries in prop::collection::vec((kind(), moment(), namer()), 0..8),
    ) {
        let mut fakes = Fakes::new();
        let projection = fakes.projection(&Ecosystem::new("eco-a"));
        let target = fakes.target(&TargetProfile::new("pushed"));
        let (main, revision) = (Branch::new("main"), Revision::new("4f2a9c1"));
        let (bolt, on_the_bolt) = (Branch::new("bolt/x"), Revision::new("b0172a"));
        if landed {
            fakes.landing.land(&main, &revision);
        }
        fakes.landing.land(&bolt, &on_the_bolt);
        let days = match keeping {
            Keep::Given => GIVEN_DAYS,
            Keep::Written(days) => {
                fakes.policy.keeps_at(&revision, days);
                days
            }
            Keep::Unread => {
                fakes.policy.fault(
                    PolicyOp::CacheKept,
                    Fault::Unreadable(POLICY_WORDS.into()),
                    Times::Once,
                );
                GIVEN_DAYS
            }
        };
        let kept_for = u64::from(days) * DAY;

        let store = &fakes.store;
        let released = store.put_bytes(b"a released version's index").unwrap().digest;
        for name in ["lib:lib-v0.1.0", "channel/lib/beta"] {
            store.name(&Name::new(name), &released, None).unwrap();
        }
        let mut listed = Vec::new();
        let mut unread = Vec::new();
        for (n, (kind, moment, namer)) in entries.iter().enumerate() {
            let build = BuildId::new(format!("b{n:02}"));
            let at = match *moment {
                Moment::None => None,
                Moment::Ago(seconds) => Some(NOW - seconds),
                Moment::Edge(seconds) => Some((NOW - kept_for).saturating_add_signed(seconds)),
            };
            let named = namer.map(|name| {
                let (branch, at) = if name == "main" {
                    (&main, &revision)
                } else {
                    (&bolt, &on_the_bolt)
                };
                fakes.landing.verdict(at, passing(at, &build));
                branch.clone()
            });
            if *kind == Kind::Unreadable {
                unread.push(build);
            } else {
                let digest = entry(store, &build, at);
                listed.push((build, *kind, at, digest, named));
            }
        }
        let before = store.contents();
        let since = store.calls().len();
        let only = |kind| -> Vec<BuildId> {
            listed.iter().filter(|e| e.1 == kind).map(|e| e.0.clone()).collect()
        };
        let mut seams = fakes.seams();
        seams.store = Box::new(Listing {
            inner: store.clone(),
            unread: unread.clone(),
            gone: only(Kind::Gone),
            repushed: only(Kind::Repushed),
        });

        let fixture = Fixture::new();
        let history = fixture.repo("repo").history();
        let answer = prune(&seams, &history, &PruneAsk { branch: main.clone(), revision: revision.clone(), now: NOW });

        let asked: Vec<(StoreOp, serde_json::Value)> = store.calls()[since..]
            .iter()
            .map(|c| (c.op, c.given.clone()))
            .collect();
        prop_assert!(fakes.drive_store.calls().is_empty(), "the drive store was asked");
        prop_assert!(fakes.signer.calls().is_empty(), "a signer was asked");
        prop_assert!(fakes.build.calls().is_empty(), "the build was asked");
        prop_assert!(fakes.roots.calls().is_empty(), "the roots were asked");
        prop_assert!(projection.calls().is_empty(), "a projection was asked");
        prop_assert!(target.calls().is_empty(), "a target was asked");
        let landing_ops: Vec<LandingOp> = fakes.landing.calls().iter().map(|c| c.op).collect();
        let policy: Vec<PolicyOp> = fakes.policy.calls().iter().map(|c| c.op).collect();

        if !landed {
            let Err(SeamError::Refused(r)) = &answer else {
                panic!("a revision not landed was pruned: {answer:?}")
            };
            prop_assert_eq!(&r.why, &Why::NotLanded { branch: main, revision });
            prop_assert_eq!(&landing_ops, &[LandingOp::Landed]);
            prop_assert!(policy.is_empty(), "the policy was asked");
            prop_assert!(asked.is_empty(), "the store was asked {asked:?}");
            return Ok(());
        }
        prop_assert_eq!(&policy, &[PolicyOp::CacheKept]);
        prop_assert_eq!(&fakes.policy.calls()[0].given["revision"], revision.as_str());
        if let Keep::Unread = keeping {
            prop_assert!(
                matches!(&answer, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some(POLICY_WORDS)),
                "{:?}", answer
            );
            prop_assert_eq!(&landing_ops, &[LandingOp::Landed]);
            prop_assert!(asked.is_empty(), "the store was asked {asked:?}");
            prop_assert_eq!(store.contents(), before);
            return Ok(());
        }
        prop_assert_eq!(
            &landing_ops,
            &[
                LandingOp::Landed,
                LandingOp::Newest,
                LandingOp::ResultsOf,
                LandingOp::VerdictsOf,
                LandingOp::ResultsOf,
                LandingOp::VerdictsOf,
            ]
        );
        let pruned = answer.unwrap_or_else(|not| panic!("prune answered {not:?}"));
        prop_assert_eq!(pruned.keeping, Keeping { days, given: matches!(keeping, Keep::Given) });
        prop_assert_eq!(
            &pruned.landings,
            &[
                NewestLanding { branch: bolt.clone(), revision: on_the_bolt.clone() },
                NewestLanding { branch: main.clone(), revision: revision.clone() },
            ]
        );

        let passed = |at: Option<u64>| at.is_none_or(|at| at.saturating_add(kept_for) <= NOW);
        let mut removals = Vec::new();
        prop_assert_eq!(pruned.entries.len(), listed.len() + unread.len());
        for ((build, fate), (listed_as, kind, at, digest, named)) in pruned.entries.iter().zip(&listed) {
            prop_assert_eq!(build, listed_as);
            if let Some(branch) = named {
                prop_assert_eq!(
                    fate,
                    &Ok(Fate::Named { pushed: *at, branches: vec![branch.clone()] })
                );
                continue;
            }
            if !passed(*at) {
                let at = at.unwrap();
                prop_assert_eq!(fate, &Ok(Fate::Kept { pushed: at, until: at + kept_for }));
                continue;
            }
            removals.push(serde_json::json!({ "build": build, "at": digest }));
            match kind {
                Kind::Held => prop_assert_eq!(fate, &Ok(Fate::Removed { pushed: *at })),
                Kind::Gone => prop_assert_eq!(fate, &Ok(Fate::GoneAlready { pushed: *at })),
                _ => prop_assert!(
                    matches!(fate, Err(SeamError::Refused(r)) if matches!(r.why, Why::NameAt { .. })),
                    "{} pushed again answered {:?}", build, fate
                ),
            }
        }
        for ((build, fate), listed_as) in pruned.entries[listed.len()..].iter().zip(&unread) {
            prop_assert_eq!(build, listed_as);
            prop_assert!(
                matches!(fate, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some(STORE_WORDS)),
                "{} answered {:?}", build, fate
            );
        }
        let removed: Vec<serde_json::Value> = asked
            .iter()
            .filter(|(op, _)| *op == StoreOp::RemoveCacheEntry)
            .map(|(_, given)| given.clone())
            .collect();
        prop_assert_eq!(removed, removals);

        let after = store.contents();
        for name in ["lib:lib-v0.1.0", "channel/lib/beta"] {
            prop_assert_eq!(after.names.get(&Name::new(name)), Some(&released));
        }
        for digest in before.held.keys() {
            prop_assert!(after.held.contains_key(digest), "{} is no longer held", digest);
        }
        for (build, kind, at, digest, named) in &listed {
            let now = after.names.get(&cache_name(build));
            match kind {
                Kind::Held if named.is_some() => prop_assert_eq!(now, Some(digest)),
                Kind::Held if passed(*at) => prop_assert_eq!(now, None),
                Kind::Held => prop_assert_eq!(now, Some(digest)),
                Kind::Gone => prop_assert_eq!(now, None),
                _ => prop_assert!(now.is_some_and(|d| d != digest), "{}'s new push went", build),
            }
        }
    }
}

/// Where the landing answers the newest landings unreadable, prune
/// answers that, after the keeping time, and the store is asked nothing
/// and holds what it held (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[test]
fn prune_asks_the_store_nothing_where_the_newest_landings_cannot_be_read() {
    let fakes = Fakes::new();
    let (main, revision) = (Branch::new("main"), Revision::new("4f2a9c1"));
    fakes.landing.land(&main, &revision);
    entry(&fakes.store, &BuildId::new("b00"), None);
    fakes.landing.fault(
        LandingOp::Newest,
        Fault::Unreadable("connection refused".into()),
        Times::Once,
    );
    let before = fakes.store.contents();
    let since = fakes.store.calls().len();

    let fixture = Fixture::new();
    let answer = prune(
        &fakes.seams(),
        &fixture.repo("repo").history(),
        &PruneAsk {
            branch: main,
            revision,
            now: NOW,
        },
    );

    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("connection refused")),
        "{answer:?}"
    );
    assert_eq!(
        fakes
            .policy
            .calls()
            .iter()
            .map(|c| c.op)
            .collect::<Vec<_>>(),
        [PolicyOp::CacheKept]
    );
    assert!(
        fakes.store.calls()[since..].is_empty(),
        "the store was asked {:?}",
        &fakes.store.calls()[since..]
    );
    assert_eq!(fakes.store.contents(), before);
}

/// Two runs of one build left other bytes, each under the build and its own
/// digest: the entry whose digest a passing verdict names is kept however
/// old, and the other is removed.
#[test]
fn the_entry_at_the_digest_a_pass_names_is_kept_and_another_of_its_build_removed() {
    let world = World::new();
    let build = BuildId::new("b7e1");
    let store = &world.fakes.store;
    let held = |bytes: &[u8]| {
        let digest = store.put_bytes(bytes).unwrap().digest;
        let name = cache_name_at(&build, &digest);
        store.name(&name, &digest, None).unwrap();
        (name, digest)
    };
    let (kept, file) = held(b"the run that passed");
    let (gone, _) = held(b"another run");
    for name in [&kept, &gone] {
        let listed = name.as_str().strip_prefix("cache/").unwrap();
        store.pushed(&BuildId::new(listed), Some(NOW - 90 * DAY));
    }
    world.fakes.landing.verdict(
        &world.head,
        Verdict {
            files: vec![file.clone()],
            ..passing(&world.head, &build)
        },
    );
    let ask = PruneAsk {
        branch: world.main.clone(),
        revision: world.head.clone(),
        now: NOW,
    };

    prune(&world.fakes.seams(), &world.history(), &ask).unwrap();

    assert_eq!(store.resolve(&kept), Ok(file));
    assert!(store.resolve(&gone).is_err());
}

/// The world whose head names a signed result of `web:dist`, whose one file
/// and another run's of the same build were pushed ninety days ago; the
/// result's line, and the names of the two files.
fn naming_a_result() -> (World, LandedResult, [Name; 2]) {
    let world = World::new();
    let (build, store) = (BuildId::new("b7e1"), &world.fakes.store);
    let [file, other] = ["the run that passed", "another run"].map(|bytes| {
        let file = file_in(store, &build, bytes);
        let name = cache_name_at(&build, &file);
        let listed = name.as_str().strip_prefix("cache/").unwrap();
        store.pushed(&BuildId::new(listed), Some(NOW - 90 * DAY));
        (name, file)
    });
    let ran = passed("web:dist", &build, &[file.1]);
    let run = result_in(store, &signed_run(&[ran], "anyone"));
    let line = line("web:dist", &run);
    let named = LandedResults::Named(vec![line.clone()]);
    world.fakes.landing.results(&world.head, named);
    (world, line, [file.0, other.0])
}

fn pruned(world: &World) -> SeamResult<timber_core::Pruned> {
    let ask = PruneAsk {
        branch: world.main.clone(),
        revision: world.head.clone(),
        now: NOW,
    };
    prune(&world.fakes.seams(), &world.history(), &ask)
}

#[test]
fn an_entry_that_a_named_result_names_is_kept_and_another_runs_is_not() {
    let (world, line, [kept, gone]) = naming_a_result();
    let pruned = pruned(&world).unwrap();
    let fate = |name: &Name| {
        let mut entries = pruned.entries.iter();
        let entry = entries.find(|(build, _)| cache_name(build) == *name);
        entry.unwrap().1.clone().unwrap()
    };
    let Fate::Named { branches, .. } = fate(&kept) else {
        panic!("{pruned:?}")
    };
    assert_eq!(branches, std::slice::from_ref(&world.main));
    assert!(matches!(fate(&gone), Fate::Removed { .. }), "{pruned:?}");
    let store = &world.fakes.store;
    assert!(store.resolve(&kept).is_ok());
    assert!(store.resolve(&gone).is_err());
    assert_eq!(
        store.resolve(&result_name(&line.digest)),
        Ok(line.digest.clone())
    );
}

#[test]
fn a_named_result_that_is_gone_refuses_the_prune() {
    let (world, line, _) = naming_a_result();
    world.fakes.store.forget(&result_name(&line.digest));
    let before = world.fakes.store.contents();
    match pruned(&world) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::ResultNotStored {
                check: Check::new("web:dist"),
                result: line.digest,
                file: None,
                again: format!("fake again main {} web:dist", world.head),
            }
        ),
        other => panic!("answered {other:?}"),
    }
    assert_eq!(world.fakes.store.contents(), before);
}

#[test]
fn a_newest_landing_that_says_nothing_of_its_results_refuses_the_prune() {
    let (world, _, _) = naming_a_result();
    let earlier = world.start.clone();
    let silent = LandedResults::Silent {
        earlier: earlier.clone(),
    };
    world.fakes.landing.results(&world.head, silent);
    let before = world.fakes.store.contents();
    match pruned(&world) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NoResults {
                landing: world.head.clone(),
                earlier,
            }
        ),
        other => panic!("answered {other:?}"),
    }
    assert_eq!(world.fakes.store.contents(), before);
}

/// What the push's last landing names is not read yet, so nothing goes.
#[test]
fn a_newest_landing_before_the_last_of_its_push_refuses_the_prune() {
    let (world, _, _) = naming_a_result();
    let said = LandedResults::LaterEntry { later: None };
    world.fakes.landing.results(&world.head, said);
    let before = world.fakes.store.contents();
    let answer = pruned(&world);
    let landing = world.head.clone();
    assert!(
        matches!(&answer, Err(SeamError::Refused(r))
            if r.why == Why::LaterEntry { landing, later: None }),
        "{answer:?}"
    );
    assert_eq!(world.fakes.store.contents(), before);
}

/// What the branch pruned says of its results is unreadable: nothing goes.
/// Another branch's says so, or that a later landing names them: it names
/// nothing, and the prune goes on.
#[test]
fn only_the_pruned_branchs_own_landing_refuses_the_prune_by_what_it_says() {
    let why = SeamError::unreadable(
        &Source::new(Seam::Landing, "test"),
        "a line",
        Some("no hash".into()),
    );
    let unread = LandedResults::Unread { why: why.clone() };
    let (world, _, _) = naming_a_result();
    world.fakes.landing.results(&world.head, unread.clone());
    let before = world.fakes.store.contents();
    assert_eq!(pruned(&world), Err(why));
    assert_eq!(world.fakes.store.contents(), before);

    for said in [unread, LandedResults::LaterEntry { later: None }] {
        let (world, _, [kept, gone]) = naming_a_result();
        // By name it is before `main`.
        let bolt = Revision::new("b0172a0b0172a0");
        world.fakes.landing.land(&Branch::new("bolt/x"), &bolt);
        world.fakes.landing.results(&bolt, said.clone());
        let pruned = pruned(&world).unwrap();
        assert_eq!(pruned.landings.len(), 2, "{pruned:?}");
        assert!(world.fakes.store.resolve(&kept).is_ok());
        assert!(world.fakes.store.resolve(&gone).is_err());

        // The pruned branch's own, though another branch is there too.
        world
            .fakes
            .landing
            .land(&Branch::new("bolt/x"), &world.head);
        world.fakes.landing.results(&world.head, said);
        let before = world.fakes.store.contents();
        assert!(self::pruned(&world).is_err());
        assert_eq!(world.fakes.store.contents(), before);
    }
}

/// A prune at the head, whose policy holds a key that timber does not
/// know, is unreadable and removes nothing; below the head it removes each
/// entry past its time and names the key.
#[test]
fn unknown_key_asked_of_a_prune_is_refused_at_the_head_and_named_below_it() {
    let world = World::new();
    let keys = misspelled(&world.fakes.policy, &world.head);
    let build = BuildId::new("b7e1");
    let digest = entry(&world.fakes.store, &build, None);
    let ask = PruneAsk {
        branch: world.main.clone(),
        revision: world.head.clone(),
        now: NOW,
    };
    let answer = prune(&world.fakes.seams(), &world.history(), &ask);
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    assert_eq!(world.fakes.store.resolve(&cache_name(&build)), Ok(digest));

    world.next("fix: the key");
    let pruned = prune(&world.fakes.seams(), &world.history(), &ask).unwrap();
    assert_eq!(pruned.unknown_keys, keys);
    assert_eq!(pruned.entries.len(), 1);
    assert!(world.fakes.store.resolve(&cache_name(&build)).is_err());
    let json = serde_json::to_value(&pruned).unwrap();
    assert_eq!(json["unknown_keys"][0]["key"], "aprovers", "{json}");
}
