//! A version found by its record, over the fakes with two stores of
//! their own, `first` and `second`, beside the bound one
//! (a-published-version-stays-where-it-was-published).

use timber_core::stored::{of_index, of_tag, of_version};
use timber_fakes::{FakeStore, Fakes};
use timber_seams::{
    version_name, Branch, BuildId, Component, ComponentName, Digest, DriveStore, Ecosystem,
    EcosystemName, Envelope, Held, Manifest, Name, Publish, Pushed, Put, Record, Revision, Seam,
    SeamError, SeamResult, Source, Store, Version, BOUND,
};

// Requirement: A version is read in the store its record names
// Requirement: A version with no record is read as its drive allows

fn lib() -> Component {
    Component {
        name: ComponentName::new("lib"),
        outputs: Vec::new(),
        paths: Vec::new(),
        prefix: "lib-v".into(),
    }
}

fn store(name: &str) -> Source {
    Source::new(Seam::Store, name)
}

/// `0.1.0` of `lib` recorded at `index` in the store `named`.
fn recorded(fakes: &Fakes, version: &str, index: &Digest, named: &str) {
    fakes
        .drive_store
        .record(&Record::Publish(Publish {
            component: ComponentName::new("lib"),
            version: Version::new(version),
            tag: format!("lib-v{version}"),
            revision: Revision::new("4f2a9c1"),
            branch: Branch::new("main"),
            index: index.clone(),
            store: store(named),
            notes: None,
            link: None,
            outputs: vec![],
        }))
        .unwrap();
}

/// Fakes with the stores `first` and `second` added, `first` holding a
/// manifest at `D`, and the bound store holding nothing.
fn two_stores() -> (Fakes, FakeStore, FakeStore, Digest) {
    let fakes = Fakes::new();
    let first = fakes.stores.add("first");
    let second = fakes.stores.add("second");
    let index = first.put_bytes(b"0.1.0's index").unwrap().digest;
    (fakes, first, second, index)
}

#[test]
fn a_record_naming_first_opens_first() {
    let (fakes, first, second, index) = two_stores();
    recorded(&fakes, "0.1.0", &index, "first");
    let seams = fakes.seams();
    let stored = of_version(&seams, &lib(), &Version::new("0.1.0")).unwrap();
    assert_eq!(stored.index, index);
    assert_eq!(stored.name, store("first"));
    assert!(stored.recorded());
    assert_eq!(
        stored.store().read(&index),
        Ok(Held::Bytes(b"0.1.0's index".to_vec()))
    );
    assert!(second.calls().is_empty(), "second was asked");
    assert!(fakes.store.calls().is_empty(), "the bound store was asked");
    assert_eq!(
        first.calls().len(),
        2,
        "first was asked other than the read"
    );
}

#[test]
fn of_index_finds_the_record_whose_index_it_is() {
    let (fakes, _, second, index) = two_stores();
    let other = second.put_bytes(b"0.2.0's index").unwrap().digest;
    recorded(&fakes, "0.1.0", &index, "first");
    recorded(&fakes, "0.2.0", &other, "second");
    let seams = fakes.seams();
    let stored = of_index(&seams, &ComponentName::new("lib"), &other).unwrap();
    assert_eq!(stored.index, other);
    assert_eq!(stored.name, store("second"));
    let stored = of_index(&seams, &ComponentName::new("lib"), &index).unwrap();
    assert_eq!(stored.name, store("first"));
}

#[test]
fn of_tag_finds_the_record_whose_tag_it_is() {
    let (fakes, _, _, index) = two_stores();
    recorded(&fakes, "0.1.0", &index, "first");
    let seams = fakes.seams();
    let stored = of_tag(&seams, &lib(), "lib-v0.1.0").unwrap();
    assert_eq!(stored.index, index);
    assert_eq!(stored.name, store("first"));
    assert!(fakes.store.calls().is_empty(), "the bound store was asked");
}

#[test]
fn a_version_with_no_record_resolves_its_name_in_the_bound_store() {
    let (fakes, first, _, _) = two_stores();
    let index = fakes.store.put_bytes(b"0.1.0's index").unwrap().digest;
    fakes
        .store
        .name(
            &version_name(&ComponentName::new("lib"), "lib-v0.1.0"),
            &index,
            None,
        )
        .unwrap();
    let seams = fakes.seams();
    let stored = of_version(&seams, &lib(), &Version::new("0.1.0")).unwrap();
    assert_eq!(stored.index, index);
    assert_eq!(stored.name, store(BOUND));
    assert!(!stored.recorded());
    let given = Digest::of(b"an index no record names");
    let stored = of_index(&seams, &ComponentName::new("lib"), &given).unwrap();
    assert_eq!(stored.index, given);
    assert_eq!(stored.name, store(BOUND));
    assert!(
        first.calls().len() == 1,
        "first was asked of a version it holds no record of"
    );
}

/// The store an account's drive binds: `unbound`, holding nothing, every
/// act absent naming its binding.
struct Unbound;

impl Unbound {
    fn absent<T>() -> SeamResult<T> {
        Err(SeamError::absent(
            &store("unbound"),
            "binding of the store, which the account's drive d1 binds none",
        ))
    }
}

impl Store for Unbound {
    fn put_bytes(&self, _: &[u8]) -> SeamResult<Put> {
        Unbound::absent()
    }
    fn put_artifact(&self, _: &Manifest) -> SeamResult<Put> {
        Unbound::absent()
    }
    fn put_copy(&self, _: &Manifest, _: &Digest) -> SeamResult<Put> {
        Unbound::absent()
    }
    fn attach(&self, _: &Digest, _: &Envelope) -> SeamResult<Put> {
        Unbound::absent()
    }
    fn claims_of(&self, _: &Digest) -> SeamResult<Vec<Envelope>> {
        Unbound::absent()
    }
    fn name(&self, _: &Name, _: &Digest, _: Option<&Digest>) -> SeamResult<()> {
        Unbound::absent()
    }
    fn resolve(&self, _: &Name) -> SeamResult<Digest> {
        Unbound::absent()
    }
    fn read(&self, _: &Digest) -> SeamResult<Held> {
        Unbound::absent()
    }
    fn bytes_of(&self, _: &Digest) -> SeamResult<Vec<u8>> {
        Unbound::absent()
    }
    fn versions(&self, _: &Ecosystem, _: &EcosystemName) -> SeamResult<Vec<Version>> {
        Unbound::absent()
    }
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        Unbound::absent()
    }
    fn remove_cache_entry(&self, _: &BuildId, _: &Pushed) -> SeamResult<()> {
        Unbound::absent()
    }
}

#[test]
fn an_unbound_store_answers_absent_naming_the_tag() {
    let fakes = Fakes::new();
    let mut seams = fakes.seams();
    seams.store = Box::new(Unbound);
    match of_version(&seams, &lib(), &Version::new("0.9.0")) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, store("unbound"));
            assert!(a.what.contains("lib:lib-v0.9.0"), "{a:?}");
        }
        Err(other) => panic!("the unbound store answered {other:?}"),
        Ok(_) => panic!("a version no store holds was found"),
    }
}

#[test]
fn a_record_naming_a_store_the_opener_lacks_is_unreadable_naming_it() {
    let (fakes, first, second, index) = two_stores();
    recorded(&fakes, "0.1.0", &index, "registry localhost:5000/r1");
    let seams = fakes.seams();
    match of_version(&seams, &lib(), &Version::new("0.1.0")) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains("registry localhost:5000/r1"), "{u:?}");
        }
        Err(other) => panic!("the record answered {other:?}"),
        Ok(_) => panic!("a store the opener lacks was opened"),
    }
    assert_eq!(first.calls().len(), 1, "first was asked");
    assert!(second.calls().is_empty(), "second was asked");
    assert!(fakes.store.calls().is_empty(), "the bound store was asked");
}
