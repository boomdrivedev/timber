//! The store seam over an OCI image layout on disk, each scenario on a
//! new layout in a temporary directory, its clock fixed so no scenario
//! reads the real one
//! (logic-is-tested-as-units-and-few-tests-run-the-binary): the
//! conformance suite's store group over a [`LayoutRig`], and the layout's
//! own cases, which the group does not play.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::sync::Barrier;
use std::time::Duration;

use crate::profiles::store::layout::Layout;
use serde_json::{json, Value};
use tempfile::TempDir;
use timber_conformance::seams::store::{self, StoreRig};
use timber_conformance::{run, Rig};
use timber_seams::{
    Artifact, ArtifactMeta, ComponentName, Digest, Ecosystem, EcosystemName, Envelope, Held,
    IndexMeta, Manifest, Name, Seam, SeamError, SeamResult, Signature, SignerId, Store, Version,
    Why, IN_TOTO,
};

const IMAGE_MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
const IMAGE_INDEX: &str = "application/vnd.oci.image.index.v1+json";
const SUBJECT: &str = "io.github.agentplot.timber.subject";

/// The moment every layout's clock answers in these scenarios.
const AT: u64 = 1_793_000_000;

/// A layout made in a new temporary directory, its clock at [`AT`].
fn fresh() -> (TempDir, Layout) {
    let dir = TempDir::new().expect("a temporary directory");
    let layout = Layout::create(dir.path().join("layout")).expect("a layout made");
    (dir, layout.with_clock(|| AT))
}

fn meta(name: &str) -> ArtifactMeta {
    ArtifactMeta::new(
        Ecosystem::new("npm"),
        EcosystemName::new(name),
        Version::new("1.3.0"),
    )
    .unwrap()
}

/// An artifact of `name` over `bytes`, its bytes put first.
fn artifact(store: &dyn Store, name: &str, bytes: &[u8]) -> Manifest {
    Manifest::Artifact {
        meta: meta(name),
        layers: vec![store.put_bytes(bytes).unwrap().digest],
    }
}

fn envelope(says: &str) -> Envelope {
    Envelope::signed(
        IN_TOTO,
        says.as_bytes().to_vec(),
        Signature {
            signer: SignerId::new("a tester"),
            keyid: String::new(),
            sig: vec![7, 7],
            material: None,
        },
    )
}

fn blob(layout: &Layout, digest: &Digest) -> PathBuf {
    layout.root().join("blobs/sha256").join(digest.hex())
}

fn index(layout: &Layout) -> Value {
    serde_json::from_slice(&fs::read(layout.root().join("index.json")).unwrap()).unwrap()
}

fn entries(layout: &Layout) -> Vec<Value> {
    index(layout)["manifests"].as_array().unwrap().clone()
}

/// Every file under `dir`, by its path from `dir`, with its bytes.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(at) = dirs.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                found.push((path.strip_prefix(dir).unwrap().to_path_buf(), bytes));
            }
        }
    }
    found.sort();
    found
}

fn copy(from: &Path, to: &Path) {
    for (path, bytes) in files(from) {
        let target = to.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, bytes).unwrap();
    }
}

fn refused(answer: SeamResult<impl std::fmt::Debug>) -> Why {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source.seam, Seam::Store);
            r.why
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

/// The store group's rig: a new layout in a new temporary directory.
struct LayoutRig {
    dir: TempDir,
    layout: Layout,
    clock: Arc<AtomicU64>,
}

impl LayoutRig {
    fn new() -> Self {
        let (dir, layout) = fresh();
        let clock = Arc::new(AtomicU64::new(AT));
        let read = clock.clone();
        LayoutRig {
            dir,
            layout: layout.with_clock(move || read.load(Ordering::Relaxed)),
            clock,
        }
    }
}

impl Rig for LayoutRig {
    fn profile(&self) -> String {
        self.layout.source().profile.clone()
    }
}

impl StoreRig for LayoutRig {
    fn store(&self) -> &dyn Store {
        &self.layout
    }

    fn another(&self) -> Box<dyn Store> {
        Box::new(Layout::create(self.dir.path().join("another")).expect("a layout made"))
    }

    /// The layout's directory removed: every operation answers with what
    /// opening its `oci-layout` answers.
    fn unreachable(&self) -> String {
        fs::remove_dir_all(self.layout.root()).expect("the layout removed");
        fs::File::open(self.layout.root().join("oci-layout"))
            .expect_err("the layout is gone")
            .to_string()
    }

    /// The layout reads its own index, so a read shows a move at once.
    fn settles_within(&self) -> Duration {
        Duration::ZERO
    }

    /// The layout moves a name inside its index's change, refusing it
    /// unless the name is at the expected digest.
    fn names_conditional(&self) -> bool {
        true
    }

    /// The layout's clock, from [`AT`].
    fn now(&self) -> u64 {
        self.clock.load(Ordering::Relaxed)
    }

    fn later(&self) {
        self.clock.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn the_layout_keeps_the_stores_contract() {
    let report = run(store::GROUP, &store::scenarios(), &|| {
        Box::new(LayoutRig::new())
    });
    report.assert();
    assert!(
        report.profile.starts_with("OCI layout "),
        "the report names {}",
        report.profile
    );
    assert_eq!(report.ran, store::scenarios().len());
    let not: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
    assert_eq!(
        not,
        ["a name moved from a stale place, repaired from the promotion chain"],
        "{report}"
    );
}

#[test]
fn a_layout_made() {
    let dir = TempDir::new().unwrap();
    let layout = Layout::create(dir.path()).unwrap();
    let marker: Value =
        serde_json::from_slice(&fs::read(dir.path().join("oci-layout")).unwrap()).unwrap();
    assert_eq!(marker, json!({"imageLayoutVersion": "1.0.0"}));
    let index = index(&layout);
    assert_eq!(index["schemaVersion"], 2);
    assert_eq!(index["mediaType"], IMAGE_INDEX);
    assert_eq!(index["manifests"], json!([]));
    let blobs = dir.path().join("blobs/sha256");
    assert!(blobs.is_dir());
    assert_eq!(fs::read_dir(blobs).unwrap().count(), 0);
}

#[test]
fn a_layout_another_tool_wrote() {
    let (_dir, theirs) = fresh();
    let (_other, plain) = fresh();
    let others = json!([
        {
            "mediaType": "application/vnd.docker.distribution.manifest.list.v2+json",
            "digest": Digest::of(b"their list"),
            "size": 10,
            "annotations": {"org.example.kept": "as written"},
        },
        {
            "mediaType": "application/vnd.example.thing+json",
            "digest": "sha512:00ff",
            "size": 2,
            "platform": {"architecture": "arm64", "os": "linux"},
        },
    ]);
    fs::write(
        theirs.root().join("index.json"),
        json!({"schemaVersion": 2, "mediaType": IMAGE_INDEX, "manifests": others}).to_string(),
    )
    .unwrap();
    let their_blob = theirs.root().join("blobs/sha256").join("0".repeat(64));
    fs::write(&their_blob, b"no entry names me").unwrap();

    let ask = |store: &dyn Store| {
        let put = store.put_bytes(b"site").unwrap();
        let manifest = artifact(store, "site", b"site");
        let artifact = store.put_artifact(&manifest).unwrap();
        let attached = store
            .attach(&artifact.digest, &envelope("it passed"))
            .unwrap();
        let name = Name::new("site-v1");
        let named = store.name(&name, &artifact.digest, None);
        let moved = store.name(&name, &put.digest, None);
        (
            put.clone(),
            artifact.clone(),
            attached,
            store.claims_of(&artifact.digest),
            named,
            moved,
            store.resolve(&name),
            store.read(&artifact.digest),
            store.read(&put.digest),
            store.resolve(&Name::new("never-made")),
        )
    };
    // Each answer as it reads with the layout's path, which every answer
    // names, put aside.
    let answers = |layout: &Layout| {
        format!("{:?}", ask(layout)).replace(&layout.root().display().to_string(), "<layout>")
    };
    assert_eq!(answers(&theirs), answers(&plain));

    let held = entries(&theirs);
    assert_eq!(held[..2], others.as_array().unwrap()[..]);
    assert_eq!(held.len(), 2 + entries(&plain).len());
    assert_eq!(fs::read(&their_blob).unwrap(), b"no entry names me");
}

#[test]
fn an_index_read_back() {
    let (_dir, layout) = fresh();
    let artifacts: Vec<Artifact> = ["web", "cli"]
        .into_iter()
        .map(|name| Artifact {
            digest: layout
                .put_artifact(&artifact(&layout, name, name.as_bytes()))
                .unwrap()
                .digest,
            meta: meta(name),
        })
        .collect();
    let index = Manifest::Index(
        IndexMeta::new(
            ComponentName::new("acme"),
            Version::new("1.3.0"),
            artifacts.clone(),
        )
        .unwrap(),
    );
    let put = layout.put_artifact(&index).unwrap();
    match layout.read(&put.digest).unwrap() {
        Held::Manifest(Manifest::Index(read)) => {
            assert_eq!(read.component(), &ComponentName::new("acme"));
            assert_eq!(read.version(), &Version::new("1.3.0"));
            assert_eq!(read.artifacts(), &artifacts[..]);
        }
        held => panic!("an index read back as {held:?}"),
    }
}

#[test]
fn an_artifact_a_registry_can_read() {
    let (_dir, layout) = fresh();
    let manifest = artifact(&layout, "site", b"site");
    let put = layout.put_artifact(&manifest).unwrap();
    let bytes = fs::read(blob(&layout, &put.digest)).unwrap();
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["schemaVersion"], 2);
    assert_eq!(json["mediaType"], IMAGE_MANIFEST);
    assert_eq!(
        json["artifactType"],
        "application/vnd.agentplot.timber.artifact.npm"
    );
    let named: Vec<&Value> = std::iter::once(&json["config"])
        .chain(json["layers"].as_array().unwrap())
        .collect();
    assert_eq!(named.len(), 2);
    for descriptor in named {
        let digest = Digest::parse(descriptor["digest"].as_str().unwrap()).unwrap();
        let held = fs::read(blob(&layout, &digest)).unwrap();
        assert_eq!(Digest::of(&held), digest);
        assert_eq!(descriptor["size"], held.len());
    }
    assert_eq!(
        json["config"]["mediaType"],
        "application/vnd.agentplot.timber.meta.v1+json"
    );
    assert_eq!(json["layers"][0]["digest"], Digest::of(b"site").as_str());
    assert_eq!(
        entries(&layout),
        [json!({
            "mediaType": IMAGE_MANIFEST,
            "digest": put.digest,
            "size": bytes.len(),
            "artifactType": "application/vnd.agentplot.timber.artifact.npm",
        })]
    );
}

#[test]
fn an_artifact_naming_bytes_not_held() {
    let (_dir, layout) = fresh();
    let missing = Digest::of(b"never put");
    let before = files(layout.root());
    let manifests = [
        Manifest::Artifact {
            meta: meta("site"),
            layers: vec![missing.clone()],
        },
        Manifest::Index(
            IndexMeta::new(
                ComponentName::new("acme"),
                Version::new("1.3.0"),
                vec![Artifact {
                    digest: missing.clone(),
                    meta: meta("site"),
                }],
            )
            .unwrap(),
        ),
    ];
    for manifest in manifests {
        assert_eq!(
            layout.put_artifact(&manifest),
            Err(SeamError::absent(layout.source(), missing.to_string()))
        );
        assert_eq!(files(layout.root()), before);
    }
}

#[test]
fn the_same_attestation_attached_twice() {
    let (_dir, layout) = fresh();
    let subject = layout.put_bytes(b"site").unwrap().digest;
    let attestation = envelope("it passed");
    let first = layout.attach(&subject, &attestation).unwrap();
    let second = layout.attach(&subject, &attestation).unwrap();
    assert_eq!(second.digest, first.digest);
    assert_eq!(second.digest, attestation.digest());
    assert!(second.held_already);
    assert_eq!(layout.claims_of(&subject), Ok(vec![attestation]));
    let attached: Vec<Value> = entries(&layout)
        .into_iter()
        .filter(|e| e["annotations"][SUBJECT] == subject.as_str())
        .collect();
    assert_eq!(attached.len(), 1);
}

#[test]
fn attestations_travel_with_a_copy_of_the_layout() {
    let (dir, layout) = fresh();
    let subject = layout
        .put_artifact(&artifact(&layout, "site", b"site"))
        .unwrap()
        .digest;
    let attached = [envelope("it passed"), envelope("it was reviewed")];
    for attestation in &attached {
        layout.attach(&subject, attestation).unwrap();
    }
    let elsewhere = dir.path().join("elsewhere");
    copy(layout.root(), &elsewhere);
    let copied = Layout::open(&elsewhere).unwrap();
    assert_eq!(copied.claims_of(&subject), layout.claims_of(&subject));
    assert_eq!(copied.claims_of(&subject).unwrap(), attached);
}

#[test]
fn two_writers_move_one_name() {
    let (_dir, layout) = fresh();
    let [at, a, b] =
        [b"at" as &[u8], b"a", b"b"].map(|bytes| layout.put_bytes(bytes).unwrap().digest);
    for round in 0..16 {
        let name = Name::new(format!("site-v{round}"));
        layout.name(&name, &at, None).unwrap();
        let start = Barrier::new(2);
        let answers: Vec<(Digest, SeamResult<()>)> = std::thread::scope(|s| {
            let moves: Vec<_> = [&a, &b]
                .map(|to| {
                    let (name, at, start) = (&name, &at, &start);
                    let handle = Layout::open(layout.root()).unwrap().with_clock(|| AT);
                    s.spawn(move || {
                        start.wait();
                        (to.clone(), handle.name(name, to, Some(at)))
                    })
                })
                .into();
            moves.into_iter().map(|m| m.join().unwrap()).collect()
        });
        let won: Vec<&Digest> = answers
            .iter()
            .filter(|(_, answer)| answer.is_ok())
            .map(|(to, _)| to)
            .collect();
        assert_eq!(won.len(), 1, "round {round}: {answers:?}");
        let winner = won[0].clone();
        let (_, lost) = answers.into_iter().find(|(to, _)| *to != winner).unwrap();
        assert_eq!(
            refused(lost),
            Why::NameAt {
                at: Some(winner.clone())
            }
        );
        assert_eq!(layout.resolve(&name), Ok(winner));
    }
}

#[test]
fn a_name_moved_to_a_digest_not_held() {
    let (_dir, layout) = fresh();
    let name = Name::new("site-v1");
    let at = layout.put_bytes(b"at").unwrap().digest;
    layout.name(&name, &at, None).unwrap();
    let missing = Digest::of(b"never put");
    assert_eq!(
        layout.name(&name, &missing, Some(&at)),
        Err(SeamError::absent(layout.source(), missing.to_string()))
    );
    assert_eq!(layout.resolve(&name), Ok(at));
}
