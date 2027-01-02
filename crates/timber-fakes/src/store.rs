//! The fake store: what it holds by digest, the attestations beside each,
//! its names, and when each cache entry's name was made or moved, in
//! memory. A cache entry is listed with that moment and removed by its
//! build identity, its bytes kept
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::json;
use timber_seams::{
    artifact_name, cache_name, canonical, BuildId, Digest, Ecosystem, EcosystemName, Envelope,
    Held, Manifest, Name, Pushed, Put, RepositoryName, Seam, SeamError, SeamResult, Source, Store,
    Stores, Version, Why, BOUND, CACHE,
};

use crate::script::InText;
use crate::{Fake, NOW, PROFILE};

/// The fake store's operations, as its record and its faults name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreOp {
    PutBytes,
    PutArtifact,
    PutCopy,
    Attach,
    ClaimsOf,
    Name,
    Resolve,
    Read,
    BytesOf,
    Versions,
    CacheEntries,
    RemoveCacheEntry,
}

/// Everything the fake store holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreState {
    /// Bytes and manifests, by the digest they are held under.
    pub held: BTreeMap<Digest, Held>,
    /// The attestations attached beside each digest, in the order
    /// attached.
    pub attached: BTreeMap<Digest, Vec<Envelope>>,
    pub names: BTreeMap<Name, Digest>,
    /// When each name under `cache/` was made or last moved, in seconds
    /// since the Unix epoch; a name with none here has no moment
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub pushed: BTreeMap<Name, u64>,
    /// The moment a test set the store's clock to, [`NOW`] where none.
    pub clock: Option<u64>,
    /// The most characters that a name has here, as a registry's tag has a
    /// most; any where none.
    pub longest_name: Option<usize>,
}

impl StoreState {
    fn hold(&mut self, digest: Digest, what: Held) -> Put {
        let held_already = self.held.contains_key(&digest);
        self.held.entry(digest.clone()).or_insert(what);
        Put {
            digest,
            held_already,
        }
    }

    /// The store's clock: the moment a test set, or [`NOW`].
    pub fn now(&self) -> u64 {
        self.clock.unwrap_or(NOW)
    }
}

/// A store in memory. A manifest's digest is the digest of its canonical
/// JSON.
pub type FakeStore = Fake<StoreState, StoreOp>;

impl Default for FakeStore {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeStore {
    pub fn new() -> Self {
        Fake::with(Seam::Store, StoreState::default())
    }

    /// A store holding nothing that answers as `name` in place of
    /// [`PROFILE`], as a second store a version's record names does.
    pub fn named(name: &str) -> Self {
        Fake::with_profile(Seam::Store, name, StoreState::default())
    }

    /// `bytes`, not its own, held under `digest`, so read answers them
    /// and the core can refuse naming both
    /// (bytes-are-written-only-under-their-own-digest).
    pub fn corrupt(&self, digest: &Digest, bytes: &[u8]) {
        self.state()
            .held
            .insert(digest.clone(), Held::Bytes(bytes.to_vec()));
    }

    /// `what` held under `digest`, whatever its own digest is, so a test
    /// that names an index before it is made gives it one.
    pub fn hold_at(&self, digest: &Digest, what: Held) {
        self.state().held.insert(digest.clone(), what);
    }

    /// `name` removed and what it named left held, standing in for a
    /// store's own retention, which removes a cache entry's name behind
    /// timber's back; timber's own removal is
    /// [`Store::remove_cache_entry`], which names a build identity and is
    /// recorded.
    pub fn forget(&self, name: &Name) {
        let mut state = self.state();
        state.names.remove(name);
        state.pushed.remove(name);
    }

    /// The store's clock set to `seconds` since the Unix epoch, the
    /// moment every cache entry's name made or moved from now on is
    /// stamped with
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub fn clock(&self, seconds: u64) {
        self.state().clock = Some(seconds);
    }

    /// Every name longer than `most` characters refused from now on.
    pub fn longest_name(&self, most: usize) {
        self.state().longest_name = Some(most);
    }

    /// The cache entry of `build` stamped with `at`, or with no moment,
    /// as an entry pushed before moments were written lists
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub fn pushed(&self, build: &BuildId, at: Option<u64>) {
        let name = cache_name(build);
        let mut state = self.state();
        match at {
            Some(at) => state.pushed.insert(name, at),
            None => state.pushed.remove(&name),
        };
    }

    /// The moment that `name`, a cache entry's or a signed result's, was
    /// made at; none where it has none.
    pub fn made_at(&self, name: &Name) -> Option<u64> {
        self.state().pushed.get(name).copied()
    }

    /// Everything the store holds now.
    pub fn contents(&self) -> StoreState {
        self.state().clone()
    }
}

impl Store for FakeStore {
    fn takes_name(&self, name: &Name) -> SeamResult<()> {
        let length = name.as_str().len();
        let longest = self.state().longest_name;
        match longest {
            Some(most) if length > most => Err(SeamError::refused(
                &self.source(),
                Why::Said,
                Some(format!(
                    "the name {name} is {length} characters, past the {most} a name holds"
                )),
            )),
            _ => Ok(()),
        }
    }

    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        let digest = Digest::of(bytes);
        self.ask(
            StoreOp::PutBytes,
            json!({ "bytes": bytes }),
            format!("the put of {digest}"),
            |s, _| Ok(s.hold(digest, Held::Bytes(bytes.to_vec()))),
        )
    }

    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        let digest = Digest::of(&canonical(manifest));
        self.ask(
            StoreOp::PutArtifact,
            json!({ "manifest": manifest }),
            format!("the put of {digest}"),
            |s, _| Ok(s.hold(digest, Held::Manifest(manifest.clone()))),
        )
    }

    /// The fake writes one form, so any digest but its own is refused.
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        let answered = Digest::of(&canonical(manifest));
        self.ask(
            StoreOp::PutCopy,
            json!({ "manifest": manifest, "digest": digest }),
            format!("the put of {digest}"),
            |s, source| {
                if answered != *digest {
                    let expected = digest.clone();
                    return Err(SeamError::refused(
                        source,
                        Why::OtherBytes { expected, answered },
                        None,
                    ));
                }
                Ok(s.hold(answered, Held::Manifest(manifest.clone())))
            },
        )
    }

    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        let given = json!({ "subject": subject, "attestation": attestation.to_string() });
        self.ask(
            StoreOp::Attach,
            given,
            format!("the claims of {subject}"),
            |s, source| {
                if !s.held.contains_key(subject) {
                    return Err(SeamError::absent(source, subject.to_string()));
                }
                let attached = s.attached.entry(subject.clone()).or_default();
                let held_already = attached.contains(attestation);
                if !held_already {
                    attached.push(attestation.clone());
                }
                Ok(Put {
                    digest: attestation.digest(),
                    held_already,
                })
            },
        )
    }

    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.ask(
            StoreOp::ClaimsOf,
            json!({ "digest": digest }),
            format!("the claims of {digest}"),
            |s, source| {
                if !s.held.contains_key(digest) {
                    return Err(SeamError::absent(source, digest.to_string()));
                }
                Ok(InText(s.attached.get(digest).cloned().unwrap_or_default()))
            },
        )
        .map(|InText(claims)| claims)
    }

    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        let given = json!({ "name": name, "to": to, "expected": expected });
        self.ask(
            StoreOp::Name,
            given,
            format!("the name {name}"),
            |s, source| {
                let at = s.names.get(name).cloned();
                if at.as_ref() != expected {
                    return Err(SeamError::refused(source, Why::NameAt { at }, None));
                }
                s.names.insert(name.clone(), to.clone());
                if name.as_str().starts_with(CACHE) {
                    let now = s.now();
                    s.pushed.insert(name.clone(), now);
                }
                Ok(())
            },
        )
    }

    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.ask(
            StoreOp::Resolve,
            json!({ "name": name }),
            format!("the name {name}"),
            |s, source| {
                s.names
                    .get(name)
                    .cloned()
                    .ok_or_else(|| SeamError::absent(source, format!("name {name}")))
            },
        )
    }

    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.ask(
            StoreOp::Read,
            json!({ "digest": digest }),
            digest.to_string(),
            |s, source| {
                s.held
                    .get(digest)
                    .cloned()
                    .ok_or_else(|| SeamError::absent(source, digest.to_string()))
            },
        )
    }

    /// The bytes put, or the canonical JSON over which a manifest's digest
    /// is computed.
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.ask(
            StoreOp::BytesOf,
            json!({ "digest": digest }),
            format!("the bytes of {digest}"),
            |s, source| {
                let bytes = match s.held.get(digest) {
                    Some(Held::Bytes(bytes)) => bytes.clone(),
                    Some(Held::Manifest(manifest)) => canonical(manifest),
                    None => return Err(SeamError::absent(source, digest.to_string())),
                };
                let answered = Digest::of(&bytes);
                if answered != *digest {
                    let expected = digest.clone();
                    return Err(SeamError::refused(
                        source,
                        Why::OtherBytes { expected, answered },
                        None,
                    ));
                }
                Ok(bytes)
            },
        )
    }

    /// The version of every name it holds that reads back as an
    /// artifact's of `ecosystem` and `name`, in the order of its names
    /// (an-artifacts-name-points-at-its-versions-index).
    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        let given = json!({ "ecosystem": ecosystem, "name": name });
        let of = artifact_name(ecosystem, name, &Version::new(""));
        self.ask(
            StoreOp::Versions,
            given,
            format!("the names {of}"),
            |s, _| {
                Ok(s.names
                    .keys()
                    .filter_map(Name::as_artifact)
                    .filter(|(e, n, _)| e == ecosystem && n == name)
                    .map(|(_, _, v)| v)
                    .collect())
            },
        )
    }

    /// Every name under `cache/`, a signed result's among them, in the
    /// order of its names, with the digest it is at and its moment, none where it has none
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        self.ask(
            StoreOp::CacheEntries,
            json!({}),
            "the cache entries",
            |s, _| {
                Ok(s.names
                    .iter()
                    .filter_map(|(name, digest)| {
                        let build = name.as_str().strip_prefix(CACHE)?;
                        let pushed = Pushed {
                            digest: digest.clone(),
                            at: s.pushed.get(name).copied(),
                        };
                        Some((BuildId::new(build), Ok(pushed)))
                    })
                    .collect())
            },
        )
    }

    /// The name of `build`'s entry removed where it is at the digest and
    /// has the moment `listed`, its moment with it, and the bytes it named kept
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn remove_cache_entry(&self, build: &BuildId, listed: &Pushed) -> SeamResult<()> {
        let name = cache_name(build);
        let given = json!({ "build": build, "at": listed.digest, "pushed": listed.at });
        self.ask(
            StoreOp::RemoveCacheEntry,
            given,
            format!("the name {name}"),
            |s, source| match (s.names.get(&name), s.pushed.get(&name).copied()) {
                (None, _) => Err(SeamError::absent(source, format!("cache entry {build}"))),
                (Some(held), _) if *held != listed.digest => Err(SeamError::refused(
                    source,
                    Why::NameAt {
                        at: Some(held.clone()),
                    },
                    None,
                )),
                (Some(_), at) if at != listed.at => {
                    Err(SeamError::refused(source, Why::PushedAgain { at }, None))
                }
                (Some(_), _) => {
                    s.names.remove(&name);
                    s.pushed.remove(&name);
                    Ok(())
                }
            },
        )
    }
}

/// The opener of the stores a version's record names, in memory: each
/// store by the name a record keeps it under, the binding's own store as
/// [`PROFILE`] and as [`BOUND`], the core's name of the bound store, and
/// every other a test adds by its name, answering as that
/// name; a name it holds no store of answered unreadable naming it
/// (a-published-version-stays-where-it-was-published). Every clone is a
/// view of the same stores.
#[derive(Clone)]
pub struct FakeStores {
    stores: Rc<RefCell<BTreeMap<String, FakeStore>>>,
}

impl FakeStores {
    /// The opener holding `own`, the binding's own store, as
    /// [`PROFILE`] and [`BOUND`].
    pub fn new(own: FakeStore) -> Self {
        let stores = FakeStores {
            stores: Rc::new(RefCell::new(BTreeMap::new())),
        };
        stores.bind(BOUND, own.clone());
        stores.bind(PROFILE, own);
        stores
    }

    /// A store holding nothing, answering as `name`, opened for a record
    /// naming `name` from now on; the store already held where `name`
    /// names one.
    pub fn add(&self, name: &str) -> FakeStore {
        self.stores
            .borrow_mut()
            .entry(name.to_string())
            .or_insert_with(|| FakeStore::named(name))
            .clone()
    }

    /// `store` opened for a record naming `name` from now on, as a host
    /// whose bindings name one store by two names opens it.
    pub fn bind(&self, name: &str, store: FakeStore) {
        self.stores.borrow_mut().insert(name.to_string(), store);
    }

    /// `store` opened for `repository` in the store `name` from now on.
    pub fn bind_for(&self, name: &str, repository: &RepositoryName, store: FakeStore) {
        self.bind(&of_repository(name, repository), store);
    }

    /// The store a record naming `name` opens, where one is held.
    pub fn get(&self, name: &str) -> Option<FakeStore> {
        self.stores.borrow().get(name).cloned()
    }
}

/// The key of `repository`'s store in the store `name`.
fn of_repository(name: &str, repository: &RepositoryName) -> String {
    format!("{name} for {repository}")
}

impl Stores for FakeStores {
    /// What [`Stores::open`] answers: a fake store holds every name as
    /// written, whatever it is bound for.
    fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        self.open(store)
    }

    fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        match self
            .get(&store.profile)
            .filter(|_| store.seam == Seam::Store)
        {
            Some(held) => Ok(Box::new(held)),
            None => Err(SeamError::unreadable(
                &Source::new(Seam::Store, "fake stores"),
                format!("the store {}", store.profile),
                Some(format!(
                    "no fake store is held as {}, which the record names",
                    store.profile
                )),
            )),
        }
    }

    fn open_for(&self, store: &Source, repository: &RepositoryName) -> SeamResult<Box<dyn Store>> {
        self.open(&Source::new(
            store.seam,
            of_repository(&store.profile, repository),
        ))
    }
}

/// An opener holding one store of any kind, opened for every record
/// whatever store it names: a target's test's, whose versions all sit in
/// that one store. A clone of the store is opened each time, every clone
/// a view of the same store as a fake's is.
#[derive(Clone)]
pub struct OneStore<S>(pub S);

impl<S: Store + Clone + 'static> Stores for OneStore<S> {
    fn open(&self, _: &Source) -> SeamResult<Box<dyn Store>> {
        Ok(Box::new(self.0.clone()))
    }

    fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        self.open(store)
    }

    fn open_for(&self, store: &Source, _: &RepositoryName) -> SeamResult<Box<dyn Store>> {
        self.open(store)
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{result_name, Artifact, ArtifactMeta, ComponentName, IndexMeta};

    use super::*;
    use crate::{Fault, Times};

    // Requirement: The store answers the bytes that it holds under a digest

    /// The bytes put, an artifact's manifest and an index's each have the
    /// digest that its put answered.
    #[test]
    fn bytes_of_what_was_put_have_its_digest() {
        let store = FakeStore::new();
        let version = Version::new("1.2.0");
        let meta = ArtifactMeta::new(
            Ecosystem::new("file"),
            EcosystemName::new("site"),
            version.clone(),
        )
        .unwrap();
        let layer = store.put_bytes(b"the site").unwrap().digest;
        let artifact = Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer.clone()],
        };
        let artifact = store.put_artifact(&artifact).unwrap().digest;
        let names = vec![Artifact {
            digest: artifact.clone(),
            meta,
        }];
        let index = IndexMeta::new(ComponentName::new("site"), version, names).unwrap();
        let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
        assert_eq!(store.bytes_of(&layer), Ok(b"the site".to_vec()));
        for digest in [layer, artifact, index] {
            assert_eq!(Digest::of(&store.bytes_of(&digest).unwrap()), digest);
        }
    }

    #[test]
    fn bytes_of_a_digest_not_held_are_absent() {
        let digest = Digest::of(b"never put");
        let answer = FakeStore::new().bytes_of(&digest);
        assert!(matches!(answer, Err(SeamError::Absent(_))), "{answer:?}");
    }

    #[test]
    fn bytes_of_a_corrupted_digest_are_refused_naming_both() {
        let store = FakeStore::new();
        let expected = store.put_bytes(b"the site").unwrap().digest;
        store.corrupt(&expected, b"another");
        let Err(SeamError::Refused(refused)) = store.bytes_of(&expected) else {
            panic!("other bytes were answered");
        };
        let answered = Digest::of(b"another");
        assert_eq!(refused.why, Why::OtherBytes { expected, answered });
    }

    /// It fails alone: a read of the same digest still answers.
    #[test]
    fn bytes_of_fails_alone_where_a_test_says_so() {
        let store = FakeStore::new();
        let digest = store.put_bytes(b"the site").unwrap().digest;
        let away = Fault::Unreadable("the store is away".into());
        store.fault(StoreOp::BytesOf, away, Times::Once);
        let answer = store.bytes_of(&digest);
        assert!(
            matches!(answer, Err(SeamError::Unreadable(_))),
            "{answer:?}"
        );
        assert!(store.read(&digest).is_ok());
        assert!(store.bytes_of(&digest).is_ok());
    }

    #[test]
    fn a_signed_result_is_listed_beside_an_entry_and_its_moment_is_read() {
        let store = FakeStore::new();
        let bytes = store.put_bytes(b"a signed result").unwrap().digest;
        let (result, entry) = (result_name(&bytes), cache_name(&BuildId::new("b7e1")));
        store.clock(NOW + 60);
        store.name(&result, &bytes, None).unwrap();
        store.name(&entry, &bytes, None).unwrap();
        let entries = store.cache_entries().unwrap();
        let pushed = Pushed {
            digest: bytes.clone(),
            at: Some(NOW + 60),
        };
        let listed = BuildId::new(format!("runs/sha256-{}", bytes.hex()));
        assert_eq!(
            entries,
            [
                (BuildId::new("b7e1"), Ok(pushed.clone())),
                (listed.clone(), Ok(pushed.clone()))
            ]
        );
        assert_eq!(store.made_at(&result), Some(NOW + 60));
        assert_eq!(store.made_at(&Name::new("cache/c9d2")), None);

        store.remove_cache_entry(&listed, &pushed).unwrap();
        assert!(matches!(store.resolve(&result), Err(SeamError::Absent(_))));
        assert_eq!(store.resolve(&entry), Ok(bytes));
    }

    #[test]
    fn an_entry_named_again_is_not_removed_as_it_was_listed() {
        let store = FakeStore::new();
        let bytes = store.put_bytes(b"a cache entry").unwrap().digest;
        let entry = cache_name(&BuildId::new("b7e1"));
        store.name(&entry, &bytes, None).unwrap();
        let (build, listed) = store.cache_entries().unwrap().remove(0);
        store.clock(NOW + 60);
        store.name(&entry, &bytes, Some(&bytes)).unwrap();
        match store.remove_cache_entry(&build, &listed.unwrap()) {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.why, Why::PushedAgain { at: Some(NOW + 60) })
            }
            other => panic!("an entry pushed again answered {other:?}"),
        }
        assert_eq!(store.resolve(&entry), Ok(bytes));
    }
}
