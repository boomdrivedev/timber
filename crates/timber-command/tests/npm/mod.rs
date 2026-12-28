//! The npm projection's rig for the conformance suite's projection
//! group, which both of the crate's test programs run: a checkout whose
//! `.npmrc` sends the family's scope to the host's serving process, the
//! package's tarballs made by the test and held in a fake store, and a
//! package whose `prepack` and `prepare` scripts would each leave a mark.
//! The seam program runs every scenario but the pack ones with no npm on
//! the projection's `PATH`, so the unreachable one finds none; the binary
//! tier runs the pack ones with the npm the tree pins, under the scratch
//! home. The rig serves an npm upstream on the loopback from a tarball
//! it makes, so the group's fetch scenarios run over npm
//! (timber-reads-public-packages-through-a-pull-through-cache).

#![allow(dead_code)]

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use flate2::write::GzEncoder;
use flate2::Compression;
use serde_json::{json, Value};
use tempfile::TempDir;
use timber_command::profiles::projection::npm::{NpmProjection, ECOSYSTEM};
use timber_conformance::seams::projection::{ProjectionRig, RigUpstream};
use timber_conformance::Rig;
use timber_fakes::FakeStore;
use timber_seams::{
    Artifact, ArtifactMeta, Checksum, Ecosystem, EcosystemName, Manifest, Output, OutputName,
    Pinned, Projection, Range, Requirement, Store, Upstream, Version,
};

use crate::upstream::Served;

/// The host's serving process, which the checkout's `.npmrc` sends the
/// family's scope to.
pub const ORIGIN: &str = "http://127.0.0.1:7420/";

/// The scenarios that run npm's own packager.
pub const PACK: [&str; 1] = ["packed the same again"];

/// A gzipped tar laid out as `npm pack` lays one out, holding
/// `manifest` as its `package/package.json` and an `index.js`.
pub fn tarball(manifest: &Value) -> Vec<u8> {
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    for (path, bytes) in [
        (
            "package/package.json",
            serde_json::to_vec_pretty(manifest).unwrap(),
        ),
        ("package/index.js", b"module.exports = {};\n".to_vec()),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        header.set_mtime(499_162_500);
        header.set_cksum();
        archive
            .append_data(&mut header, path, bytes.as_slice())
            .unwrap();
    }
    archive.into_inner().unwrap().finish().unwrap()
}

/// `manifest`'s package packed and put in `store`: its tarball and the
/// artifact's manifest naming it.
pub fn held(store: &dyn Store, manifest: &Value) -> Artifact {
    let meta = ArtifactMeta::new(
        Ecosystem::new(ECOSYSTEM),
        EcosystemName::new(manifest["name"].as_str().unwrap()),
        Version::new(manifest["version"].as_str().unwrap()),
    )
    .unwrap();
    let layer = store.put_bytes(&tarball(manifest)).unwrap().digest;
    let digest = store
        .put_artifact(&Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        })
        .unwrap()
        .digest;
    Artifact { digest, meta }
}

/// A checkout whose `.npmrc` sends `@family` to the host's serving
/// process, holding the output of a package `@family/widget` whose
/// scripts would leave their marks under `marks`; a fake store; and the
/// npm projection bound in the checkout, reaching the host's npm where
/// `npm`, and none otherwise, until it is made unreachable.
pub struct NpmRig {
    dir: TempDir,
    store: FakeStore,
    projection: NpmProjection,
    unreachable: NpmProjection,
    gone: Cell<bool>,
    empty: PathBuf,
    upstream: Served,
}

impl NpmRig {
    pub fn new(marks: &Path, npm: bool) -> NpmRig {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join(".npmrc"),
            "@family:registry=http://127.0.0.1:7420/agentplot/consumer/npm/\n",
        )
        .unwrap();
        let package = dir.path().join("dist");
        fs::create_dir_all(&package).unwrap();
        let mark = |script: &str| format!("echo ran > {}", marks.join(script).display());
        let manifest = json!({
            "name": "@family/widget",
            "version": "0.0.0",
            "main": "index.js",
            "scripts": { "prepack": mark("prepack"), "prepare": mark("prepare") },
        });
        fs::write(
            package.join("package.json"),
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        fs::write(package.join("index.js"), "module.exports = {};\n").unwrap();
        let empty = dir.path().join("bin");
        fs::create_dir_all(&empty).unwrap();
        let store = FakeStore::new();
        let bound = || NpmProjection::new(dir.path(), Box::new(store.clone()), ORIGIN);
        let projection = if npm {
            bound()
        } else {
            bound().with_path(&empty)
        };
        let unreachable = bound().with_path(&empty);
        NpmRig {
            dir,
            store,
            projection,
            unreachable,
            gone: Cell::new(false),
            empty,
            upstream: Served::start(),
        }
    }
}

impl Rig for NpmRig {
    fn profile(&self) -> String {
        ECOSYSTEM.into()
    }
}

impl ProjectionRig for NpmRig {
    fn fetches(&self) -> bool {
        true
    }

    /// An npm registry on the loopback whose packument of `left-pad`
    /// lists 1.3.0 alone, at a tarball the rig packs, with its sha512
    /// integrity; 9.9.9 it lists not.
    fn upstream(&self) -> RigUpstream {
        use base64::Engine as _;
        use sha2::Digest as _;
        let bytes = tarball(&json!({ "name": "left-pad", "version": "1.3.0" }));
        let sha512 = sha2::Sha512::digest(&bytes);
        let path = "/left-pad/-/left-pad-1.3.0.tgz";
        let address = format!("{}{path}", self.upstream.address());
        let packument = json!({
            "name": "left-pad",
            "versions": { "1.3.0": { "dist": {
                "tarball": address,
                "integrity": format!(
                    "sha512-{}",
                    base64::engine::general_purpose::STANDARD.encode(sha512)
                ),
            } } },
        });
        self.upstream
            .serve("/left-pad", serde_json::to_vec(&packument).unwrap());
        self.upstream.serve(path, bytes.clone());
        let pin = |version: &str| Pinned {
            name: EcosystemName::new("left-pad"),
            version: Version::new(version),
        };
        RigUpstream {
            upstream: Upstream::new(self.upstream.address()),
            ecosystem: Ecosystem::new(ECOSYSTEM),
            held: pin("1.3.0"),
            bytes,
            address,
            checksum: Checksum::Sha512(sha512.iter().map(|b| format!("{b:02x}")).collect()),
            lacked: pin("9.9.9"),
        }
    }

    fn upstream_down(&self) {
        self.upstream.down();
    }

    fn projection(&self) -> &dyn Projection {
        if self.gone.get() {
            &self.unreachable
        } else {
            &self.projection
        }
    }

    fn output(&self) -> Output {
        let at = |file: &str| {
            self.dir
                .path()
                .join("dist")
                .join(file)
                .display()
                .to_string()
        };
        Output {
            name: OutputName::new("widget"),
            files: vec![at("package.json"), at("index.js")],
        }
    }

    fn artifacts(&self, n: usize) -> Vec<Artifact> {
        (0..n)
            .map(|i| {
                held(
                    &self.store,
                    &json!({ "name": "@family/widget", "version": format!("1.{i}.0") }),
                )
            })
            .collect()
    }

    fn serves(&self) -> bool {
        true
    }

    /// npm's request for a version's tarball, by the path its packument
    /// names.
    fn request(&self, meta: &ArtifactMeta) -> String {
        let name = meta.name().as_str();
        let base = name.rsplit_once('/').map_or(name, |(_, base)| base);
        format!("{name}/-/{base}-{}.tgz", meta.version())
    }

    fn caches(&self) -> bool {
        false
    }

    fn has_lockfile(&self) -> bool {
        true
    }

    /// A checkout holding a `package-lock.json` npm 7 and later write,
    /// pinning `@family/widget` under two paths and `left-pad`, where
    /// `lockfile`; an empty one otherwise.
    fn checkout(&self, lockfile: bool) -> (String, Vec<Pinned>) {
        let at = self
            .dir
            .path()
            .join(if lockfile { "locked" } else { "unlocked" });
        fs::create_dir_all(&at).unwrap();
        if !lockfile {
            return (at.display().to_string(), Vec::new());
        }
        let lock = json!({
            "name": "consumer",
            "lockfileVersion": 3,
            "requires": true,
            "packages": {
                "": { "name": "consumer", "dependencies": { "@family/widget": "^1.4.0" } },
                "node_modules/@family/widget": { "version": "1.4.0" },
                "node_modules/@family/tool/node_modules/@family/widget": { "version": "1.4.0" },
                "node_modules/left-pad": { "version": "1.3.0" },
            },
        });
        fs::write(
            at.join("package-lock.json"),
            serde_json::to_vec_pretty(&lock).unwrap(),
        )
        .unwrap();
        let pin = |name: &str, version: &str| Pinned {
            name: EcosystemName::new(name),
            version: Version::new(version),
        };
        (
            at.display().to_string(),
            vec![pin("@family/widget", "1.4.0"), pin("left-pad", "1.3.0")],
        )
    }

    fn has_manifest(&self) -> bool {
        true
    }

    /// `@family/widget` requiring `@family/base` and `left-pad`, and the
    /// peer `@family/ui`: the family's two, as its `package.json` spells
    /// them.
    fn held(&self) -> (Artifact, Vec<Requirement>) {
        let artifact = held(
            &self.store,
            &json!({
                "name": "@family/widget",
                "version": "1.4.0",
                "dependencies": { "@family/base": "^2.1.0", "left-pad": "^1.3.0" },
                "peerDependencies": { "@family/ui": "^3.0.0" },
            }),
        );
        let required = |name: &str, range: &str| Requirement {
            name: EcosystemName::new(name),
            range: Range::new(range),
        };
        (
            artifact,
            vec![
                required("@family/base", "^2.1.0"),
                required("@family/ui", "^3.0.0"),
            ],
        )
    }

    /// A caret range, and versions npm orders otherwise than their
    /// spelling, a prerelease and a major beyond it among them.
    fn ranged(&self) -> (Range, Vec<Version>, Vec<Version>) {
        let versions = |spelled: &[&str]| spelled.iter().map(|v| Version::new(*v)).collect();
        (
            Range::new("^2.1.0"),
            versions(&["2.9.0", "2.10.0", "2.3.0", "3.0.0", "2.4.0-rc.1", "2.0.9"]),
            versions(&["2.10.0", "2.9.0", "2.3.0"]),
        )
    }

    /// The projection run under a `PATH` holding no npm, and the
    /// system's words for running one there.
    fn unreachable(&self) -> String {
        self.gone.set(true);
        Command::new("npm")
            .env("PATH", &self.empty)
            .output()
            .unwrap_err()
            .to_string()
    }
}

/// The marks the package's scripts would leave.
pub fn left(at: &Path) -> Vec<String> {
    fs::read_dir(at)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

/// Every path in the tarball `bytes`, and its `package/package.json`.
pub fn unpacked(bytes: &[u8]) -> (Vec<String>, Value) {
    use std::io::Read as _;
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes));
    let (mut paths, mut manifest) = (Vec::new(), Value::Null);
    for entry in archive.entries().unwrap() {
        let mut entry = entry.unwrap();
        let path = entry.path().unwrap().display().to_string();
        if path == "package/package.json" {
            let mut text = String::new();
            entry.read_to_string(&mut text).unwrap();
            manifest = serde_json::from_str(&text).unwrap();
        }
        paths.push(path);
    }
    paths.sort();
    (paths, manifest)
}
