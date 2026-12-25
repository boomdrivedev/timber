//! What a timber pushed under the names of before, read as made
//! (timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it).
//! `tests/pushed_before/` holds the bytes that the timber of 84d49ec5f put
//! in a layout and in a registry: `lib` 0.4.0 of one npm package, with a
//! report on its index, and a cache entry. The files were written before
//! timber wrote its lasting names, and they never change.

use std::collections::BTreeMap;
use std::fs;

use serde::Deserialize;
use tempfile::TempDir;
use timber_seams::{
    artifact_name, ArtifactMeta, BuildId, Caused, Claim, ComponentName, Digest, Ecosystem,
    EcosystemName, Held, IndexMeta, Manifest, Name, Pushed, RepositoryName, Store, Version,
};
use timber_verify::reports::Reported;

use super::layout::Layout;
use super::registry::stub::{self, Behaviour, Stub};
use super::registry::Registry;

/// Each file of the layout by its path, its bytes as text.
const LAYOUT: &str = include_str!("../../../tests/pushed_before/layout.json");
/// Each repository of the registry by its path.
const REGISTRY: &str = include_str!("../../../tests/pushed_before/registry.json");

/// The digest of the version's index, in both.
const INDEX: &str = "sha256:5190dc60790e9f8b5aaf72e773062baf01817d12b00027c04406bdbfc5501bca";
/// The package's bytes, and the cache entry's.
const PACKAGE: &[u8] = b"the package's bytes";
const ENTRY: &[u8] = b"a cache entry";
/// The moment the cache entry was put.
const AT: u64 = 1_793_000_000;

/// One repository of the registry, each blob and manifest its bytes as
/// text.
#[derive(Deserialize)]
struct Repository {
    blobs: Vec<String>,
    manifests: Vec<(String, String)>,
    tags: BTreeMap<String, Digest>,
}

/// A layout in a new temporary directory holding what [`LAYOUT`] gives.
fn layout() -> (TempDir, Layout) {
    let dir = TempDir::new().unwrap();
    let files: BTreeMap<String, String> = serde_json::from_str(LAYOUT).unwrap();
    for (path, text) in files {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let layout = Layout::open(dir.path()).unwrap();
    (dir, layout)
}

/// A stub registry holding what [`REGISTRY`] gives.
fn registry(serves_referrers: bool) -> Stub {
    let stub = Stub::start(
        Behaviour {
            serves_referrers,
            ..Behaviour::default()
        },
        &[],
    );
    let repositories: BTreeMap<String, Repository> = serde_json::from_str(REGISTRY).unwrap();
    for (path, repository) in repositories {
        let blobs = repository.blobs.into_iter().map(String::into_bytes);
        let manifests = repository.manifests.into_iter();
        stub.hold(
            &path,
            stub::Held {
                blobs: blobs.map(|b| (Digest::of(&b), b)).collect(),
                manifests: manifests
                    .map(|(t, text)| (Digest::of(text.as_bytes()), (t, text.into_bytes())))
                    .collect(),
                tags: repository.tags,
            },
        );
    }
    stub
}

/// A store over `stub`, bound for `acme/app` and the build `moon`.
fn store(stub: &Stub) -> Registry {
    Registry::new(&stub.repository("acme/store"))
        .unwrap()
        .for_repository(Ok(RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        }))
        .bound_for("moon", false)
}

/// The index that `store` answers for the version by its name.
fn version(store: &dyn Store) -> IndexMeta {
    let index = store.resolve(&Name::new("lib:lib-v0.4.0")).unwrap();
    assert_eq!(index.as_str(), INDEX);
    match store.read(&index).unwrap() {
        Held::Manifest(Manifest::Index(meta)) => meta,
        other => panic!("the index was read as {other:?}"),
    }
}

/// The version, found by its own name and by its package's, with all that
/// its index says, its artifact and its bytes.
fn reads_the_version(store: &dyn Store) {
    let index = version(store);
    let (ecosystem, name) = (Ecosystem::new("npm"), EcosystemName::new("@acme/lib"));
    let meta = ArtifactMeta::new(ecosystem.clone(), name.clone(), Version::new("0.4.0")).unwrap();
    assert_eq!(index.component().as_str(), "lib");
    assert_eq!(index.version(), meta.version());
    assert_eq!(index.revision().unwrap().as_str(), "4f2a9c1");
    assert_eq!(index.repository().unwrap().to_string(), "acme/app");
    assert_eq!(index.mark().unwrap().to_string(), "03".repeat(16));
    assert_eq!(index.previous(), Some(&Digest::of(b"0.3.1's index")));
    assert_eq!(index.causes().len(), 1);
    assert_eq!(index.private().len(), 1);
    assert_eq!(index.breaking(), Some(true));

    let named = artifact_name(&ecosystem, &name, meta.version());
    assert_eq!(store.resolve(&named).unwrap().as_str(), INDEX);
    let versions = store.versions(&ecosystem, &name).unwrap();
    assert_eq!(versions, [meta.version().clone()]);

    let [artifact] = index.artifacts() else {
        panic!("the index names other artifacts")
    };
    let layers = vec![Digest::of(PACKAGE)];
    assert_eq!(
        store.read(&artifact.digest),
        Ok(Held::Manifest(Manifest::Artifact {
            meta,
            layers: layers.clone()
        }))
    );
    assert_eq!(store.read(&layers[0]), Ok(Held::Bytes(PACKAGE.to_vec())));
}

/// The report on the version's index.
fn reads_the_report(store: &dyn Store) {
    version(store);
    let claims = store.claims_of(&Digest::parse(INDEX).unwrap()).unwrap();
    let [envelope] = &claims[..] else {
        panic!("the index has the claims {claims:?}")
    };
    let report = Reported::of(&Claim::from_envelope(envelope).unwrap()).unwrap();
    assert_eq!(report.installation.as_str(), "web-prod");
    assert_eq!(report.version.as_str(), "0.4.0");
    assert_eq!(report.index.as_str(), INDEX);
    assert_eq!(report.at, AT);
}

/// The cache entry by its name, its bytes and its moment.
fn reads_the_cache_entry(store: &dyn Store) {
    let digest = Digest::of(ENTRY);
    assert_eq!(store.resolve(&Name::new("cache/b7e1")), Ok(digest.clone()));
    assert_eq!(store.read(&digest), Ok(Held::Bytes(ENTRY.to_vec())));
    let at = Some(AT);
    assert_eq!(
        store.cache_entries(),
        Ok(vec![(BuildId::new("b7e1"), Ok(Pushed { digest, at }))])
    );
}

#[test]
fn a_version_pushed_before_reads_as_before_from_a_layout() {
    let (_dir, layout) = layout();
    reads_the_version(&layout);
}

#[test]
fn a_report_pushed_before_reads_as_before_from_a_layout() {
    let (_dir, layout) = layout();
    reads_the_report(&layout);
}

#[test]
fn a_cache_entry_pushed_before_reads_as_before_from_a_layout() {
    let (_dir, layout) = layout();
    reads_the_cache_entry(&layout);
}

#[test]
fn a_version_pushed_before_reads_as_before_from_a_registry() {
    reads_the_version(&store(&registry(false)));
}

#[test]
fn a_report_pushed_before_reads_as_before_from_a_registry() {
    for serves_referrers in [true, false] {
        reads_the_report(&store(&registry(serves_referrers)));
    }
}

#[test]
fn a_cache_entry_pushed_before_reads_as_before_from_a_registry() {
    reads_the_cache_entry(&store(&registry(false)));
}

/// The version after one pushed before names it as its previous index,
/// under the name that timber writes
/// (each-version-carries-the-path-of-what-caused-it).
#[test]
fn a_version_after_one_pushed_before_names_it() {
    let stub = registry(false);
    let store = store(&stub);
    let previous = Digest::parse(INDEX).unwrap();
    let next = IndexMeta::new(ComponentName::new("lib"), Version::new("0.5.0"), vec![]);
    let next = next.unwrap().caused(Caused {
        previous: Some(previous.clone()),
        ..Default::default()
    });
    let next = store.put_artifact(&Manifest::Index(next)).unwrap().digest;
    let held = stub.held("acme/store/acme/app").unwrap();
    let bytes: serde_json::Value = serde_json::from_slice(&held.manifests[&next].1).unwrap();
    assert_eq!(bytes["annotations"]["dev.timber.previous"], INDEX);
    let Ok(Held::Manifest(Manifest::Index(read))) = store.read(&next) else {
        panic!("the next version's index was read as another thing")
    };
    assert_eq!(read.previous(), Some(&previous));
}

/// The report attached again is held already, and nothing is pushed.
#[test]
fn a_report_pushed_before_is_attached_once() {
    let index = Digest::parse(INDEX).unwrap();
    let (_dir, layout) = layout();
    let stubs = [true, false].map(registry);
    let stores = stubs.each_ref().map(store);
    for store in [&layout as &dyn Store, &stores[0], &stores[1]] {
        version(store);
        let report = store.claims_of(&index).unwrap().remove(0);
        assert!(store.attach(&index, &report).unwrap().held_already);
        assert_eq!(store.claims_of(&index), Ok(vec![report]));
    }
}
