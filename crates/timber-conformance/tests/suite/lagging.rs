//! The store's group over a store whose reads lag its moves, as a
//! registry's may: within the bound its rig declares it keeps the group,
//! with no bound it fails, and a name answered at a digest it was never
//! at fails without a wait. Its reads lag by reads alone, so the rig lets
//! each wait pass at once, keeping each one it was asked for: the group
//! waits on no real clock
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use timber_conformance::fakes::WORDS;
use timber_conformance::seams::store::{self, StoreRig};
use timber_conformance::{run, Rig};
use timber_fakes::{FakeStore, Fault, StoreOp, Times};
use timber_seams::{
    Digest, Envelope, Held, Manifest, Name, Put, Seam, SeamError, SeamResult, Source, Store,
};

const LAGGING: &str = "a store whose reads lag its moves";

/// How many resolves after a move answer the name's former place.
const LAG: usize = 2;

/// A store over the fake whose next `LAG` resolves of a name after each
/// move answer the place it was at, nothing where it was made from
/// nothing, or `elsewhere` where it is set, and every one after where it
/// is.
struct Lagging {
    inner: FakeStore,
    elsewhere: Option<Digest>,
    lags: RefCell<HashMap<Name, (Option<Digest>, usize)>>,
}

impl Store for Lagging {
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
        let was = self.inner.resolve(name).ok();
        self.inner.name(name, to, expected)?;
        let was = self.elsewhere.clone().or(was);
        self.lags.borrow_mut().insert(name.clone(), (was, LAG));
        Ok(())
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        if let Some((was, left)) = self.lags.borrow_mut().get_mut(name) {
            if *left > 0 {
                *left -= 1;
                return was.clone().ok_or_else(|| {
                    SeamError::absent(&Source::new(Seam::Store, LAGGING), format!("name {name}"))
                });
            }
        }
        self.inner.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.inner.read(digest)
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.inner.bytes_of(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.inner.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.inner.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        listed: &timber_seams::Pushed,
    ) -> SeamResult<()> {
        self.inner.remove_cache_entry(build, listed)
    }
}

struct LaggingRig {
    store: Lagging,
    within: Duration,
    paused: Rc<RefCell<Vec<Duration>>>,
}

impl LaggingRig {
    fn new(within: Duration, elsewhere: Option<Digest>) -> Self {
        LaggingRig::keeping(within, elsewhere, Rc::default())
    }

    /// A rig keeping each wait it lets pass in `paused`.
    fn keeping(
        within: Duration,
        elsewhere: Option<Digest>,
        paused: Rc<RefCell<Vec<Duration>>>,
    ) -> Self {
        LaggingRig {
            store: Lagging {
                inner: FakeStore::new(),
                elsewhere,
                lags: RefCell::default(),
            },
            within,
            paused,
        }
    }
}

impl Rig for LaggingRig {
    fn profile(&self) -> String {
        LAGGING.into()
    }
}

impl StoreRig for LaggingRig {
    fn store(&self) -> &dyn Store {
        &self.store
    }

    fn another(&self) -> Box<dyn Store> {
        Box::new(FakeStore::new())
    }

    fn unreachable(&self) -> String {
        use StoreOp::*;
        for op in [
            PutBytes,
            PutArtifact,
            PutCopy,
            Attach,
            ClaimsOf,
            Name,
            Resolve,
            Read,
        ] {
            self.store
                .inner
                .fault(op, Fault::Unreadable(WORDS.into()), Times::UntilHealed);
        }
        WORDS.into()
    }

    fn settles_within(&self) -> Duration {
        self.within
    }

    fn pause(&self, wait: Duration) {
        self.paused.borrow_mut().push(wait);
    }

    fn now(&self) -> u64 {
        self.store.inner.contents().now()
    }

    fn later(&self) {
        self.store.inner.clock(self.now() + 1);
    }

    fn names_conditional(&self) -> bool {
        true
    }
}

/// The report's words over a lagging store whose rig declares `within`,
/// which fails the scenarios that read a name once it is moved: the move
/// refused, the names a listing's versions resolve by
/// (an-artifacts-name-points-at-its-versions-index), the four that
/// read a cache entry's name once it is made
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed),
/// the two of a signed result's name, and the upstream name read once it is made
/// (timber-reads-public-packages-through-a-pull-through-cache).
fn failed(within: Duration, elsewhere: Option<Digest>) -> String {
    failed_keeping(within, elsewhere, &Rc::default())
}

/// [`failed`]'s words, each wait the group asked for kept in `paused`.
fn failed_keeping(
    within: Duration,
    elsewhere: Option<Digest>,
    paused: &Rc<RefCell<Vec<Duration>>>,
) -> String {
    let report = run(store::GROUP, &store::scenarios(), &|| {
        Box::new(LaggingRig::keeping(
            within,
            elsewhere.clone(),
            paused.clone(),
        ))
    });
    let failed: Vec<&str> = report.failures.iter().map(|f| f.scenario).collect();
    assert_eq!(
        failed,
        [
            "a name moved from where it is not",
            "a name's versions listed",
            "a cache entry listed with when it was pushed",
            "a cache entry removed, its bytes' other names left",
            "a cache entry's removal from where it is not",
            "an upstream name at an artifact",
            "a signed result read back by its name",
            "a signed result listed as no cache entry",
            "a cache entry named again where it is",
        ],
        "{report}"
    );
    let text = report.to_string();
    for words in [
        "- `a cache entry listed with when it was pushed` (clauses 145, 52): ",
        "- `a cache entry removed, its bytes' other names left` (clauses 145, 54, 100): ",
        "- `a cache entry's removal from where it is not` (clause 145): ",
        "cache/b7e1 does not resolve to its bytes",
    ] {
        assert!(text.contains(words), "{text}\ndoes not say: {words}");
    }
    text
}

#[test]
fn a_store_whose_reads_lag_within_its_bound_keeps_the_group() {
    run(store::GROUP, &store::scenarios(), &|| {
        Box::new(LaggingRig::new(Duration::from_secs(5), None))
    })
    .assert();
}

#[test]
fn a_store_whose_reads_lag_with_no_bound_fails_naming_the_former_place() {
    let text = failed(Duration::ZERO, None);
    for words in [
        "- `a name moved from where it is not` (clauses 70, 71): ",
        "resolve answered Absent(",
    ] {
        assert!(text.contains(words), "{text}\ndoes not say: {words}");
    }
}

#[test]
fn a_name_at_a_digest_it_was_never_at_fails_without_a_wait() {
    let paused = Rc::default();
    let text = failed_keeping(
        Duration::from_secs(30),
        Some(Digest::of(b"a digest no name was at")),
        &paused,
    );
    let paused = paused.borrow();
    assert!(
        paused.iter().sum::<Duration>() < Duration::from_secs(30),
        "the group waited out its bound on a digest the name was never at: {paused:?}"
    );
    assert!(text.contains("a refused move moved the name"), "{text}");
}
