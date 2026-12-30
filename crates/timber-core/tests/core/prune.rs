//! Prune over the fakes, one property over every listing: the keeping
//! time read at a landed revision, each cache entry past it removed at
//! the digest and the moment it was listed at but each a landing names,
//! each answered on its own, and nothing but those entries removed or
//! asked (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store);
//! and the store asked nothing where the newest landings cannot be read.
//! A released version reading back whole after prune is the conformance
//! suite's scenario.

use crate::common::Fixture;
use crate::world::{file_in, line, misspelled, passed, result_in, signed_run, verdict_at, World};
use proptest::prelude::*;
use serde_json::json;
use timber_core::{cache_name, cache_name_at, prune, Fate, LineUnread, LostResult, PruneAsk};
use timber_fakes::{FakeStore, Fakes, Fault, LandingOp, PolicyOp, StoreOp, Times};
use timber_seams::{
    result_name, utc, Branch, BuildId, Digest, Ecosystem, EcosystemName, Envelope, Held, Keeping,
    LandedResult, LandedResults, Manifest, Name, NewestLanding, Outcome, Pushed, Put, Revision,
    Seam, SeamError, SeamResult, Source, Store, TargetProfile, UnreadLine, Verdict, Version, Why,
};

/// The moment every prune here runs at.
const NOW: u64 = 1_800_000_000;

/// A day, in seconds.
const DAY: u64 = 86_400;

/// The keeping time when the policy writes none, in seconds.
const GIVEN: u64 = 30 * DAY;

/// The policy's words where it cannot give the keeping time.
const POLICY_WORDS: &str = "[cache] names keep, and [cache] holds expire_after alone";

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
    /// Pushed again at the same bytes between the listing and its removal,
    /// at [`AGAIN`].
    SameBytes,
}

/// The moment of a push between a listing and a removal.
const AGAIN: u64 = NOW + 5;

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
    Written(u64),
    Unread,
}

fn kind() -> impl Strategy<Value = Kind> {
    prop_oneof![
        3 => Just(Kind::Held),
        1 => Just(Kind::Unreadable),
        1 => Just(Kind::Gone),
        1 => Just(Kind::Repushed),
        1 => Just(Kind::SameBytes),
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
    verdict_at(revision, &[("test", Outcome::Pass)], build, "landing").remove(0)
}

fn keep() -> impl Strategy<Value = Keep> {
    prop_oneof![
        2 => Just(Keep::Given),
        3 => (0..=60 * DAY).prop_map(Keep::Written),
        1 => Just(Keep::Unread),
    ]
}

/// A store that lists its fake's entries and, after them, those named
/// unreadable; and, once it has listed, forgets the entries named gone
/// and pushes again those named repushed, at other bytes, and those named
/// for the same bytes, before prune removes any. It
/// answers prune's two cache operations alone: any other is a failure.
struct Listing {
    inner: FakeStore,
    unread: Vec<BuildId>,
    gone: Vec<BuildId>,
    repushed: Vec<BuildId>,
    same_bytes: Vec<BuildId>,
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
        for build in &self.same_bytes {
            self.inner.pushed(build, Some(AGAIN));
        }
        Ok(listed)
    }
    fn remove_cache_entry(&self, build: &BuildId, listed: &Pushed) -> SeamResult<()> {
        self.inner.remove_cache_entry(build, listed)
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
    fn bytes_of(&self, _: &Digest) -> SeamResult<Vec<u8>> {
        unreachable!("prune read the store")
    }
    fn versions(&self, _: &Ecosystem, _: &EcosystemName) -> SeamResult<Vec<Version>> {
        unreachable!("prune listed versions")
    }
}

/// The cache entry of `build` held in `store`, pushed at `at`, or with
/// no moment; its digest.
fn entry(store: &FakeStore, build: &BuildId, at: Option<u64>) -> Digest {
    entry_of(store, build, &format!("the archive of {build}"), at)
}

/// [`entry`] at `bytes`.
fn entry_of(store: &FakeStore, build: &BuildId, bytes: &str, at: Option<u64>) -> Digest {
    let digest = store.put_bytes(bytes.as_bytes()).unwrap().digest;
    store.name(&cache_name(build), &digest, None).unwrap();
    store.pushed(build, at);
    digest
}

/// What prune answers of entries pushed `ago` seconds before it, in that
/// order, under a policy that keeps them `kept_for` seconds.
fn pruned_after(kept_for: u64, ago: &[u64]) -> Vec<Fate> {
    let fakes = Fakes::new();
    let (main, revision) = (Branch::new("main"), Revision::new("4f2a9c1"));
    fakes.landing.land(&main, &revision);
    fakes.policy.keeps_at(&revision, kept_for);
    for (n, ago) in ago.iter().enumerate() {
        entry(
            &fakes.store,
            &BuildId::new(format!("b{n:02}")),
            Some(NOW - ago),
        );
    }
    let fixture = Fixture::new();
    let ask = PruneAsk {
        branch: main,
        revision,
        now: NOW,
    };
    let pruned = prune(&fakes.seams(), &fixture.repo("repo").history(), &ask).unwrap();
    pruned
        .entries
        .into_iter()
        .map(|(_, fate)| fate.unwrap())
        .collect()
}

/// A keeping time of a day and a half keeps an entry until its last second
/// and removes it from then on.
#[test]
fn length_of_time_of_a_day_and_a_half_parts_the_entries_on_each_side() {
    let kept_for = 36 * 3600;
    assert_eq!(
        pruned_after(kept_for, &[kept_for - 1, kept_for]),
        [
            Fate::Kept {
                pushed: NOW - kept_for + 1,
                until: NOW + 1
            },
            Fate::Removed {
                pushed: Some(NOW - kept_for)
            },
        ]
    );
}

/// A keeping time of no time at all removes every entry, one pushed at the
/// moment of the prune too.
#[test]
fn length_of_time_of_none_removes_every_entry() {
    assert_eq!(
        pruned_after(0, &[0, DAY]),
        [
            Fate::Removed { pushed: Some(NOW) },
            Fate::Removed {
                pushed: Some(NOW - DAY)
            },
        ]
    );
}

proptest! {
    /// Whatever the store lists and whatever keeping time the policy
    /// gives, prune refuses a revision its branch has not landed and
    /// removes nothing while it cannot read the keeping time; else it
    /// asks for each branch's newest landing, for the recent landings and
    /// for the newest ones' verdicts, and answers
    /// each entry, a build's or a signed result, in the listing's order: one listed unreadable carried as
    /// listed, one a passing verdict of a branch's newest landing names
    /// kept however old naming that branch, one pushed within its time
    /// kept until it passes, and any other, one with no moment among them,
    /// removed at the digest it was listed at: gone already where it went
    /// before, refused where it was pushed again since at other bytes and
    /// kept where it was at the same ones, which keeps the
    /// newer push. Every name outside the cache, every entry kept and
    /// every held object stays, and nothing is asked of the store but its
    /// two cache operations, nor of the policy but the keeping time, nor
    /// of the landing but landed, newest, the recent landings and the newest
    /// landings' verdicts, nor of any other seam
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
    /// each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
    /// publish-refuses-a-revision-that-has-not-landed).
    #[test]
    fn prune_removes_each_entry_past_its_keeping_time_at_its_listed_digest_and_nothing_else(
        landed in prop::bool::weighted(0.9),
        keeping in keep(),
        entries in prop::collection::vec((kind(), moment(), namer(), any::<bool>()), 0..8),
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
        let kept_for = match keeping {
            Keep::Given => GIVEN,
            Keep::Written(seconds) => {
                fakes.policy.keeps_at(&revision, seconds);
                seconds
            }
            Keep::Unread => {
                fakes.policy.fault(
                    PolicyOp::CacheKept,
                    Fault::Unreadable(POLICY_WORDS.into()),
                    Times::Once,
                );
                GIVEN
            }
        };

        let store = &fakes.store;
        let released = store.put_bytes(b"a released version's index").unwrap().digest;
        for name in ["lib:lib-v0.1.0", "channel/lib/beta"] {
            store.name(&Name::new(name), &released, None).unwrap();
        }
        let mut listed = Vec::new();
        let mut unread = Vec::new();
        for (n, (kind, moment, namer, signed)) in entries.iter().enumerate() {
            // No verdict names a signed result.
            let namer = namer.filter(|_| !signed);
            let (build, bytes) = if *signed {
                let bytes = format!("the signed result {n}");
                let hex = Digest::of(bytes.as_bytes()).hex().to_string();
                (BuildId::new(format!("runs/sha256-{hex}")), bytes)
            } else {
                let build = BuildId::new(format!("b{n:02}"));
                let bytes = format!("the archive of {build}");
                (build, bytes)
            };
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
                let digest = entry_of(store, &build, &bytes, at);
                listed.push((build, *kind, at, digest, named));
            }
        }
        listed.sort_by(|one, other| one.0.cmp(&other.0));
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
            same_bytes: only(Kind::SameBytes),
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
            prop_assert_eq!(&landing_ops, &[LandingOp::Landed, LandingOp::NamingSince]);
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
            prop_assert_eq!(&landing_ops, &[LandingOp::Landed, LandingOp::DefaultBranch]);
            prop_assert!(asked.is_empty(), "the store was asked {asked:?}");
            prop_assert_eq!(store.contents(), before);
            return Ok(());
        }
        prop_assert_eq!(
            &landing_ops,
            &[
                LandingOp::Landed,
                LandingOp::DefaultBranch,
                LandingOp::Newest,
                LandingOp::NamingSince,
                LandingOp::ResultsOf,
                LandingOp::VerdictsOf,
                LandingOp::ResultsOf,
                LandingOp::VerdictsOf,
            ]
        );
        let pruned = answer.unwrap_or_else(|not| panic!("prune answered {not:?}"));
        prop_assert_eq!(pruned.keeping, Keeping { seconds: kept_for, given: matches!(keeping, Keep::Given) });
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
                    &Ok(Fate::Named {
                        pushed: *at,
                        branches: vec![branch.clone()],
                        landing: None,
                    })
                );
                continue;
            }
            if !passed(*at) {
                let at = at.unwrap();
                prop_assert_eq!(fate, &Ok(Fate::Kept { pushed: at, until: at + kept_for }));
                continue;
            }
            removals.push(serde_json::json!({ "build": build, "at": digest, "pushed": at }));
            match kind {
                Kind::Held => prop_assert_eq!(fate, &Ok(Fate::Removed { pushed: *at })),
                Kind::Gone => prop_assert_eq!(fate, &Ok(Fate::GoneAlready { pushed: *at })),
                Kind::SameBytes => {
                    prop_assert_eq!(fate, &Ok(Fate::PushedAgain { pushed: Some(AGAIN) }))
                }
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
                Kind::SameBytes => prop_assert_eq!(now, Some(digest)),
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

/// Where the landing answers the recent landings unreadable, and where the
/// clone is not whole, prune answers that and the store is asked nothing.
#[test]
fn a_clone_that_is_not_whole_removes_nothing_and_asks_the_store_nothing() {
    let world = World::new();
    let store = &world.fakes.store;
    entry(store, &BuildId::new("b00"), None);
    let (before, since) = (store.contents(), store.calls().len());
    let landing = &world.fakes.landing;
    let silent = Fault::Unreadable("connection refused".into());
    landing.fault(LandingOp::NamingSince, silent, Times::Once);
    let answer = pruned(&world);
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("connection refused")),
        "{answer:?}"
    );
    landing.not_whole("the clone is shallow");
    let answer = pruned(&world);
    assert!(
        matches!(&answer, Err(SeamError::Refused(r)) if r.said.as_deref() == Some("the clone is shallow")),
        "{answer:?}"
    );
    // A landing that such a clone does not show is no word on the landing.
    let ask = PruneAsk {
        branch: world.main.clone(),
        revision: Revision::new("not shown"),
        now: NOW,
    };
    let answer = prune(&world.fakes.seams(), &world.history(), &ask);
    assert!(
        matches!(&answer, Err(SeamError::Refused(r)) if r.said.as_deref() == Some("the clone is shallow")),
        "{answer:?}"
    );
    assert_eq!(store.calls().len(), since);
    assert_eq!(store.contents(), before);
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

/// What became of the entry that `name` names.
fn fate(pruned: &timber_core::Pruned, name: &Name) -> Fate {
    let mut entries = pruned.entries.iter();
    let entry = entries.find(|(build, _)| cache_name(build) == *name);
    entry.unwrap().1.clone().unwrap()
}

/// The entry named by the newest landings of `branches`, or by `landing`, and
/// pushed `days` ago.
fn named(days: u64, branches: &[&Branch], landing: Option<&Revision>) -> Fate {
    Fate::Named {
        pushed: Some(NOW - days * DAY),
        branches: branches.iter().copied().cloned().collect(),
        landing: landing.cloned(),
    }
}

/// A signed result of `check` in the world's store, whose one file holds
/// `bytes`, both pushed `days` ago: its line, its name and the file's.
fn result_of(world: &World, check: &str, bytes: &str, days: u64) -> (LandedResult, [Name; 2]) {
    let (build, store) = (BuildId::new("b7e1"), &world.fakes.store);
    let file = file_in(store, &build, bytes);
    let run = signed_run(
        &[passed(check, &build, std::slice::from_ref(&file))],
        "anyone",
    );
    let line = line(check, &result_in(store, &run));
    let names = [result_name(&line.digest), cache_name_at(&build, &file)];
    for name in &names {
        let listed = name.as_str().strip_prefix("cache/").unwrap();
        store.pushed(&BuildId::new(listed), Some(NOW - days * DAY));
    }
    (line, names)
}

/// `main` lands `revision`, dated `days` ago, by the results of `lines`.
fn lands(
    world: &World,
    branch: &Branch,
    revision: &str,
    days: u64,
    lines: &[&LandedResult],
) -> Revision {
    let revision = Revision::new(revision);
    let landing = &world.fakes.landing;
    landing.land(branch, &revision);
    let lines = lines.iter().copied().cloned().collect();
    landing.results(&revision, LandedResults::Named(lines));
    landing.dated(&revision, NOW - days * DAY);
    revision
}

/// The store holds main's entries beside a bolt's, so a prune of the bolt
/// keeps each for main's time, at main's newest landing, whatever the bolt's
/// own policy says.
#[test]
fn a_prune_of_a_bolt_keeps_each_entry_for_mains_time() {
    let world = World::new();
    let bolt = Branch::new("bolt/x");
    let on_the_bolt = lands(&world, &bolt, "b1", 1, &[]);
    world.fakes.policy.keeps_at(&world.start, 7 * DAY);
    world.fakes.policy.keeps_at(&world.head, 30 * DAY);
    world.fakes.policy.keeps_at(&on_the_bolt, 14 * DAY);
    let store = &world.fakes.store;
    let (young, old) = (BuildId::new("a1"), BuildId::new("a2"));
    entry(store, &young, Some(NOW - 20 * DAY));
    entry(store, &old, Some(NOW - 31 * DAY));

    let ask = PruneAsk {
        branch: bolt,
        revision: on_the_bolt,
        now: NOW,
    };
    let pruned = prune(&world.fakes.seams(), &world.history(), &ask).unwrap();
    assert_eq!(pruned.keeping.seconds, 30 * DAY);
    let kept = Fate::Kept {
        pushed: NOW - 20 * DAY,
        until: NOW + 10 * DAY,
    };
    assert_eq!(fate(&pruned, &cache_name(&young)), kept);
    let removed = Fate::Removed {
        pushed: Some(NOW - 31 * DAY),
    };
    assert_eq!(fate(&pruned, &cache_name(&old)), removed);
}

#[test]
fn a_signed_result_goes_at_its_time_and_stays_while_a_newest_landing_names_it() {
    let world = World::new();
    let (kept, names) = result_of(&world, "web:dist", "one", 90);
    let (_, old) = result_of(&world, "web:dist", "two", 31);
    let (_, young) = result_of(&world, "web:dist", "three", 29);
    lands(&world, &world.main, "m1", 90, &[&kept]);
    let pruned = pruned(&world).unwrap();
    for name in &names {
        assert_eq!(fate(&pruned, name), named(90, &[&world.main], None));
    }
    for name in &old {
        let pushed = Some(NOW - 31 * DAY);
        assert_eq!(fate(&pruned, name), Fate::Removed { pushed });
        assert!(world.fakes.store.resolve(name).is_err());
    }
    for name in &young {
        let (pushed, until) = (NOW - 29 * DAY, NOW + DAY);
        assert_eq!(fate(&pruned, name), Fate::Kept { pushed, until });
    }
}

/// `main` landed `days` ago by a result of forty days ago, and again today by
/// none: within the keeping time the earlier landing keeps the result and its
/// file, and at its end it does not.
#[test]
fn what_a_landing_within_the_keeping_time_names_stays_and_goes_after() {
    for (days, keeps, stays) in [
        (20, None, true),
        (30, None, false),
        (31, None, false),
        (20, Some(14), false),
    ] {
        let world = World::new();
        let (line, names) = result_of(&world, "web:dist", "one", 40);
        let earlier = lands(&world, &world.main, "m1", days, &[&line]);
        lands(&world, &world.main, "m2", 0, &[]);
        if let Some(keeps) = keeps {
            world.fakes.policy.keeps_at(&world.head, keeps);
        }
        let pruned = pruned(&world).unwrap();
        for name in &names {
            let held = world.fakes.store.resolve(name).is_ok();
            assert_eq!(held, stays, "{days} days, kept {keeps:?}");
            let expected = if stays {
                named(40, &[], Some(&earlier))
            } else {
                Fate::Removed {
                    pushed: Some(NOW - 40 * DAY),
                }
            };
            assert_eq!(fate(&pruned, name), expected);
        }
    }
}

#[test]
fn a_deleted_bolts_landing_keeps_its_result() {
    let world = World::new();
    let bolt = Branch::new("bolt/x");
    let (of_the_bolt, names) = result_of(&world, "web:dist", "one", 40);
    let (of_main, _) = result_of(&world, "web:dist", "two", 40);
    let landed = lands(&world, &bolt, "b1", 10, &[&of_the_bolt]);
    lands(&world, &world.main, "m1", 9, &[&of_main]);
    world.fakes.landing.reached(&landed);
    world.fakes.landing.delete(&bolt);
    let pruned = pruned(&world).unwrap();
    for name in &names {
        assert_eq!(fate(&pruned, name), named(40, &[], Some(&landed)));
        assert!(world.fakes.store.resolve(name).is_ok());
    }
}

#[test]
fn a_result_pushed_again_since_the_listing_stays() {
    let world = World::new();
    let (_, [result, file]) = result_of(&world, "web:dist", "one", 40);
    let listed = result.as_str().strip_prefix("cache/").unwrap();
    let mut seams = world.fakes.seams();
    seams.store = Box::new(Listing {
        inner: world.fakes.store.clone(),
        unread: vec![],
        gone: vec![],
        repushed: vec![],
        same_bytes: vec![BuildId::new(listed)],
    });
    let ask = PruneAsk {
        branch: world.main.clone(),
        revision: world.head.clone(),
        now: NOW,
    };
    let pruned = prune(&seams, &world.history(), &ask).unwrap();
    let again = Fate::PushedAgain {
        pushed: Some(AGAIN),
    };
    assert_eq!(fate(&pruned, &result), again);
    let json = serde_json::to_value(&again).unwrap();
    assert_eq!(
        json,
        json!({ "fate": "pushed_again", "pushed_at": utc(AGAIN) })
    );
    assert!(world.fakes.store.resolve(&result).is_ok());
    assert!(world.fakes.store.resolve(&file).is_err());
}

#[test]
fn a_named_result_of_other_bytes_refuses_the_prune() {
    let world = World::new();
    let store = &world.fakes.store;
    let (line, [name, _]) = result_of(&world, "web:dist", "one", 40);
    let other = store.put_bytes(b"other bytes").unwrap().digest;
    store.name(&name, &other, Some(&line.digest)).unwrap();
    lands(&world, &world.main, "m1", 0, &[&line]);
    let before = store.contents();
    let answer = pruned(&world);
    let Err(not @ SeamError::Refused(_)) = answer else {
        panic!("other bytes were taken: {answer:?}")
    };
    for digest in [&line.digest, &other] {
        assert!(not.to_string().contains(digest.as_str()), "{not}");
    }
    assert_eq!(store.contents(), before);
}

#[test]
fn an_entry_that_a_named_result_names_is_kept_and_another_runs_is_not() {
    let (world, line, [kept, gone]) = naming_a_result();
    let pruned = pruned(&world).unwrap();
    assert_eq!(fate(&pruned, &kept), named(90, &[&world.main], None));
    assert!(
        matches!(fate(&pruned, &gone), Fate::Removed { .. }),
        "{pruned:?}"
    );
    let store = &world.fakes.store;
    assert!(store.resolve(&kept).is_ok());
    assert!(store.resolve(&gone).is_err());
    assert_eq!(
        store.resolve(&result_name(&line.digest)),
        Ok(line.digest.clone())
    );
}

/// Of two results that the newest landing names, the store lacks one: it is
/// said, the other keeps its file, and an entry that nothing names goes.
#[test]
fn a_named_result_that_is_gone_is_said_and_the_prune_goes_on() {
    let world = World::new();
    let (lost, names) = result_of(&world, "web:docs", "one", 90);
    let (held, held_names) = result_of(&world, "web:dist", "two", 90);
    let landing = lands(&world, &world.main, "m1", 0, &[&lost, &held]);
    world.fakes.store.forget(&names[0]);
    let pruned = pruned(&world).unwrap();
    assert_eq!(
        pruned.lost,
        [LostResult {
            check: lost.check.clone(),
            system: lost.system.clone(),
            result: lost.digest.clone(),
            landing: landing.clone(),
        }]
    );
    let json = serde_json::to_value(&pruned).unwrap();
    assert_eq!(
        json["lost"],
        json!([{
            "check": "web:docs",
            "system": lost.system,
            "result": lost.digest,
            "landing": "m1",
        }])
    );
    for name in &held_names {
        assert_eq!(fate(&pruned, name), named(90, &[&world.main], None));
    }
    assert!(
        matches!(fate(&pruned, &names[1]), Fate::Removed { .. }),
        "{pruned:?}"
    );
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

/// What the branch pruned says of its results is unreadable, or is nothing
/// where an earlier landing says something: nothing goes. Another branch's
/// says the same, or that a later landing names them: the prune goes on.
#[test]
fn only_the_pruned_branchs_own_landing_refuses_the_prune_by_what_it_says() {
    let why = SeamError::unreadable(
        &Source::new(Seam::Landing, "test"),
        "a line",
        Some("no hash".into()),
    );
    let unread = LandedResults::Unread {
        why: why.clone(),
        named: vec![],
    };
    let (world, _, _) = naming_a_result();
    world.fakes.landing.results(&world.head, unread.clone());
    let before = world.fakes.store.contents();
    assert_eq!(pruned(&world), Err(why));
    assert_eq!(world.fakes.store.contents(), before);

    let silent = LandedResults::Silent {
        earlier: Revision::new("b0"),
    };
    for said in [unread, LandedResults::LaterEntry { later: None }, silent] {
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

/// The answer of a landing one of whose lines cannot be read, beside those
/// that name `named`.
fn unread_beside(named: &[&LandedResult]) -> LandedResults {
    let source = Source::new(Seam::Landing, "test");
    LandedResults::Unread {
        why: SeamError::unreadable(&source, "a line", None),
        named: named.iter().copied().cloned().collect(),
    }
}

fn unread_line(line: &str, unknown_form: bool) -> UnreadLine {
    UnreadLine {
        line: line.into(),
        unknown_form,
    }
}

/// The newest landing of `bolt/x`, older than the keeping time, has a line
/// that cannot be read and one that names a result: the result and its file
/// stay, named by `bolt/x`.
#[test]
fn another_branchs_newest_landing_keeps_what_its_good_lines_name() {
    let world = World::new();
    let bolt = Branch::new("bolt/x");
    let (line, names) = result_of(&world, "web:dist", "one", 90);
    let (_, old) = result_of(&world, "web:dist", "two", 90);
    lands(&world, &world.main, "m1", 0, &[]);
    let landed = lands(&world, &bolt, "b1", 80, &[]);
    let landing = &world.fakes.landing;
    landing.results(&landed, unread_beside(&[&line]));
    landing.unread_lines(&landed, vec![unread_line("another", true)]);
    let pruned = pruned(&world).unwrap();
    for name in &names {
        assert_eq!(fate(&pruned, name), named(90, &[&bolt], None));
    }
    for name in &old {
        assert!(world.fakes.store.resolve(name).is_err());
    }
    assert_eq!(pruned.unread, []);
}

/// An older landing of `main` has a line that cannot be read beside one that
/// names a result. The line is said with its landing, and the named result
/// stays. Where the line has a form that is not known, every other result
/// stays too, and a file past its time goes; a broken one keeps nothing.
#[test]
fn a_line_that_cannot_be_read_is_said_and_one_of_an_unknown_form_keeps_each_result() {
    for unknown in [true, false] {
        let world = World::new();
        let (line, names) = result_of(&world, "web:dist", "one", 40);
        let (_, [other, file]) = result_of(&world, "web:dist", "two", 40);
        let earlier = lands(&world, &world.main, "m1", 20, &[&line]);
        lands(&world, &world.main, "m2", 0, &[]);
        let said = unread_line("a line", unknown);
        world
            .fakes
            .landing
            .unread_lines(&earlier, vec![said.clone()]);
        let pruned = pruned(&world).unwrap();
        assert_eq!(
            pruned.unread,
            [LineUnread {
                landing: earlier.clone(),
                line: said,
            }]
        );
        for name in &names {
            assert_eq!(fate(&pruned, name), named(40, &[], Some(&earlier)));
        }
        let pushed = Some(NOW - 40 * DAY);
        let expected = if unknown {
            Fate::MayBeNamed {
                pushed,
                landing: earlier,
            }
        } else {
            Fate::Removed { pushed }
        };
        assert_eq!(fate(&pruned, &other), expected);
        assert_eq!(world.fakes.store.resolve(&other).is_ok(), unknown);
        assert_eq!(fate(&pruned, &file), Fate::Removed { pushed });
    }
}

/// A landing of another branch within the keeping time has a line of a form
/// that is not known: it is not said, and keeps no result but its own.
#[test]
fn another_branchs_unread_line_holds_no_result() {
    let world = World::new();
    let bolt = Branch::new("bolt/x");
    let (_, [other, _]) = result_of(&world, "web:dist", "two", 40);
    lands(&world, &world.main, "m1", 0, &[]);
    let earlier = lands(&world, &bolt, "b1", 20, &[]);
    lands(&world, &bolt, "b2", 1, &[]);
    let lines = vec![unread_line("another", true)];
    world.fakes.landing.unread_lines(&earlier, lines);
    let pruned = pruned(&world).unwrap();
    assert_eq!(pruned.unread, []);
    assert!(matches!(fate(&pruned, &other), Fate::Removed { .. }));
}

/// The newest landing of `bolt/x` says nothing of its results, and an earlier
/// one names one: what its own verdict names and what the earlier one does
/// both stay, named by `bolt/x`.
#[test]
fn another_branchs_silent_landing_keeps_what_it_can_name() {
    let world = World::new();
    let bolt = Branch::new("bolt/x");
    let (line, names) = result_of(&world, "web:dist", "one", 90);
    let earlier = lands(&world, &bolt, "b1", 80, &[&line]);
    let silent = lands(&world, &bolt, "b2", 70, &[]);
    lands(&world, &world.main, "m1", 0, &[]);
    let landing = &world.fakes.landing;
    landing.results(&silent, LandedResults::Silent { earlier });
    let build = BuildId::new("c0de");
    entry(&world.fakes.store, &build, Some(NOW - 90 * DAY));
    landing.verdict(&silent, passing(&silent, &build));
    let pruned = pruned(&world).unwrap();
    for name in names.iter().chain([&cache_name(&build)]) {
        assert_eq!(fate(&pruned, name), named(90, &[&bolt], None));
    }
}

/// A landing whose date cannot be read may be within the keeping time: on
/// another branch it keeps what it names, and on the branch pruned nothing
/// goes.
#[test]
fn a_landing_with_no_date_keeps_what_it_names_and_stops_its_own_branch_alone() {
    let world = World::new();
    let bolt = Branch::new("bolt/x");
    let (line, names) = result_of(&world, "web:dist", "one", 40);
    lands(&world, &world.main, "m1", 0, &[]);
    let undated = lands(&world, &bolt, "b1", 20, &[&line]);
    lands(&world, &bolt, "b2", 1, &[]);
    world.fakes.landing.undated(&undated);
    let pruned = pruned(&world).unwrap();
    for name in &names {
        assert_eq!(fate(&pruned, name), named(40, &[], Some(&undated)));
    }

    world.fakes.landing.land(&world.main, &undated);
    lands(&world, &world.main, "m2", 0, &[]);
    let before = world.fakes.store.contents();
    let answer = self::pruned(&world);
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u)) if u.what.contains("b1")),
        "{answer:?}"
    );
    assert_eq!(world.fakes.store.contents(), before);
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
