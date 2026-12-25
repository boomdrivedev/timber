//! The store seam over an OCI image layout on disk, read and written with
//! no server (the-owners-oci-registry-is-the-store): the `oci-layout`
//! file, `index.json`, and every blob at `blobs/sha256/<hex>`, as the OCI
//! image layout specification lays them out, so another tool can copy
//! what the layout holds to a registry and a copy of the directory
//! carries every artifact and attestation with it.
//!
//! A name made or moved at bytes, as a cache entry's is, has its entry
//! stamped `org.opencontainers.image.created` with the moment it was
//! written, by the layout's clock, the system's unless a test sets one.
//! The layout lists each name under `cache/` with the digest it names
//! and that moment, none where its entry carries none, and removes one
//! such entry under the index's lock where it names the digest given,
//! the blob left on disk: a layout keeps no count of what reaches a blob,
//! and the disk is the host's own
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
//!
//! A layout is made only by [`Layout::create`]. Every operation begins by
//! reading `oci-layout`, so a layout that is gone or unreadable is
//! answered unreadable with the operating system's words before anything
//! is read or written (absent-refused-and-unreadable-are-three-answers),
//! and nothing an operation does makes one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use serde::Deserialize;
use timber_seams::{
    cache_name, canonical, utc, utc_seconds, BuildId, Digest, Ecosystem, EcosystemName, Envelope,
    Held, Manifest, Name, Pushed, Put, Seam, SeamError, SeamResult, Source, Store, Version, Why,
    CACHE,
};

mod blobs;
#[cfg(test)]
mod conformance;
mod index;

use super::oci::{self, Descriptor, Names, CREATED, OCTETS, REF_NAME};

/// The layout version this store reads and writes.
const LAYOUT_VERSION: &str = "1.0.0";

/// A store held in an OCI image layout at a path. Every answer names the
/// store seam and the layout by its path.
#[derive(Clone, Debug)]
pub struct Layout {
    root: PathBuf,
    source: Source,
    clock: Clock,
}

/// The moment a name is stamped with, in seconds since the Unix epoch:
/// the system's, or one a test sets
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[derive(Clone)]
struct Clock(Arc<dyn Fn() -> u64 + Send + Sync>);

impl fmt::Debug for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Clock")
    }
}

impl Clock {
    fn system() -> Clock {
        Clock(Arc::new(|| {
            crate::clock::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs())
        }))
    }
}

#[derive(Deserialize)]
struct OciLayout {
    #[serde(rename = "imageLayoutVersion")]
    version: String,
}

impl Layout {
    fn at(root: &Path) -> Layout {
        Layout {
            root: root.to_path_buf(),
            source: Source::new(Seam::Store, format!("OCI layout {}", root.display())),
            clock: Clock::system(),
        }
    }

    /// The layout's clock set to `clock`, in seconds since the Unix epoch,
    /// in place of the system's: the moment each name made or moved at
    /// bytes is stamped with, so a test fixes it
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub fn with_clock(mut self, clock: impl Fn() -> u64 + Send + Sync + 'static) -> Layout {
        self.clock = Clock(Arc::new(clock));
        self
    }

    /// A layout made at `path`, which is missing or an empty directory:
    /// `blobs/sha256/`, `index.json` naming no manifest, and `oci-layout`
    /// last, so a layout half made is never read as one. A directory that
    /// already holds anything is refused, naming it.
    pub fn create(path: impl AsRef<Path>) -> SeamResult<Layout> {
        let layout = Layout::at(path.as_ref());
        let root = &layout.root;
        fs::create_dir_all(root).map_err(|e| layout.unreadable(root, &e))?;
        let first = fs::read_dir(root)
            .and_then(|mut entries| entries.next().transpose())
            .map_err(|e| layout.unreadable(root, &e))?;
        if let Some(entry) = first {
            return Err(SeamError::refused(
                &layout.source,
                Why::Said,
                Some(format!(
                    "{} already holds {}, and a layout is made only in an empty directory",
                    root.display(),
                    entry.file_name().to_string_lossy()
                )),
            ));
        }
        let blobs = root.join("blobs").join(timber_seams::ALGORITHM);
        fs::create_dir_all(&blobs).map_err(|e| layout.unreadable(&blobs, &e))?;
        let index = layout.index_path();
        fs::write(
            &index,
            r#"{"schemaVersion":2,"mediaType":"application/vnd.oci.image.index.v1+json","manifests":[]}"#,
        )
        .map_err(|e| layout.unreadable(&index, &e))?;
        let marker = layout.marker_path();
        fs::write(
            &marker,
            format!(r#"{{"imageLayoutVersion":"{LAYOUT_VERSION}"}}"#),
        )
        .map_err(|e| layout.unreadable(&marker, &e))?;
        Ok(layout)
    }

    /// The layout at `path`, once its `oci-layout` names the version this
    /// store reads.
    pub fn open(path: impl AsRef<Path>) -> SeamResult<Layout> {
        let layout = Layout::at(path.as_ref());
        layout.opened()?;
        Ok(layout)
    }

    /// The directory the layout is held in.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The store seam and this profile, naming the layout by its path.
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// What every operation begins with: `oci-layout` opened and read,
    /// naming the version this store reads; the open file is what a
    /// change to `index.json` locks.
    fn opened(&self) -> SeamResult<File> {
        let marker = self.marker_path();
        let mut file = File::open(&marker).map_err(|e| self.unreadable(&marker, &e))?;
        let mut text = String::new();
        file.read_to_string(&mut text)
            .map_err(|e| self.unreadable(&marker, &e))?;
        let read: OciLayout = serde_json::from_str(&text).map_err(|e| {
            SeamError::unreadable(&self.source, path_text(&marker), Some(e.to_string()))
        })?;
        if read.version != LAYOUT_VERSION {
            return Err(SeamError::unreadable(
                &self.source,
                path_text(&marker),
                Some(format!(
                    "imageLayoutVersion is \"{}\", and this store reads \"{LAYOUT_VERSION}\"",
                    read.version
                )),
            ));
        }
        Ok(file)
    }

    fn marker_path(&self) -> PathBuf {
        self.root.join("oci-layout")
    }

    fn index_path(&self) -> PathBuf {
        self.root.join("index.json")
    }

    /// `path` could not be read or written, in the operating system's
    /// words.
    fn unreadable(&self, path: &Path, error: &io::Error) -> SeamError {
        SeamError::unreadable(&self.source, path_text(path), Some(error.to_string()))
    }

    /// `written` held: its config, then its own bytes, and its entry in
    /// `index.json` last; held already when that entry is there.
    fn put_written(&self, marker: &File, written: oci::Written) -> SeamResult<Put> {
        if let Some(config) = &written.config {
            self.write_blob(config)?;
        }
        let digest = self.write_blob(&written.bytes)?.digest;
        let entry = Descriptor {
            media_type: written.media_type.into(),
            digest: digest.clone(),
            size: written.bytes.len() as u64,
            artifact_type: Some(written.artifact_type),
            annotations: BTreeMap::new(),
        };
        let held_already = self.change_index(marker, |index| {
            let held = index.manifest(&entry.digest).is_some();
            if !held {
                index.add(entry);
            }
            Ok(held)
        })?;
        Ok(Put {
            digest,
            held_already,
        })
    }

    /// [`Store::attach`], the entry written under `names`.
    fn attach_under(
        &self,
        names: &Names,
        subject: &Digest,
        attestation: &Envelope,
    ) -> SeamResult<Put> {
        let marker = self.opened()?;
        self.blob_size(subject)?;
        let bytes = canonical(attestation);
        let digest = self.write_blob(&bytes)?.digest;
        let held_already = self.change_index(&marker, |index| {
            let held = index.attestations(subject).any(|d| d.digest == digest);
            if !held {
                index.add(Descriptor {
                    media_type: names.envelope.into(),
                    digest: digest.clone(),
                    size: bytes.len() as u64,
                    artifact_type: None,
                    annotations: BTreeMap::from([(names.subject.into(), subject.to_string())]),
                });
            }
            Ok(held)
        })?;
        Ok(Put {
            digest,
            held_already,
        })
    }
}

impl Store for Layout {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.opened()?;
        self.write_blob(bytes)
    }

    /// The manifest's blobs first, its config and then itself, and its
    /// entry in `index.json` last; held already when that entry is
    /// there.
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        let marker = self.opened()?;
        let written = oci::write(manifest, &Names::TIMBER, &self.source, &|d| {
            self.blob_size(d)
        })?;
        self.put_written(&marker, written)
    }

    /// The manifest written under the set of names whose bytes are
    /// `digest`'s, as [`Layout::put_artifact`] writes one; refused before
    /// anything is written where neither set's are.
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        let marker = self.opened()?;
        let written = oci::write_at(manifest, digest, &self.source, &|d| self.blob_size(d))?;
        self.put_written(&marker, written)
    }

    /// The envelope's canonical JSON held under its own digest, and one
    /// entry in `index.json` naming it, annotated with `subject`; absent
    /// when `subject` is not held, since an attestation is never kept
    /// where its digest is not
    /// (an-attestation-is-kept-only-beside-its-digest). Held already where
    /// an entry of either set of names holds it.
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.attach_under(&Names::TIMBER, subject, attestation)
    }

    /// Every envelope whose entry names `digest` as its subject, each once,
    /// in the order of `index.json`, which is the order attached.
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.opened()?;
        self.blob_size(digest)?;
        let index = self.read_index()?;
        let mut answered = BTreeSet::new();
        index
            .attestations(digest)
            .filter(|entry| answered.insert(entry.digest.clone()))
            .map(|entry| {
                let bytes = self.read_blob(&entry.digest)?;
                serde_json::from_slice(&bytes).map_err(|e| {
                    SeamError::unreadable(
                        &self.source,
                        path_text(&self.blob_path(&entry.digest)),
                        Some(e.to_string()),
                    )
                })
            })
            .collect()
    }

    /// `name`'s one entry in `index.json` moved to `to`, only when it is
    /// at `expected`, read under the lock the change is written under, so
    /// two writers cannot both move it; refused naming where it is
    /// otherwise, with nothing written and nothing retried
    /// (a-name-moves-only-from-the-digest-it-is-expected-at). The entry
    /// carries the media type and size of the manifest `to` names, or of
    /// its bytes, stamped with the moment it was written by the layout's
    /// clock
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        let marker = self.opened()?;
        let size = self.blob_size(to)?;
        self.change_index(&marker, |index| {
            let at = index.named(name.as_str()).map(|d| d.digest.clone());
            if at.as_ref() != expected {
                return Err(SeamError::refused(&self.source, Why::NameAt { at }, None));
            }
            let mut entry = index.manifest(to).cloned().unwrap_or_else(|| Descriptor {
                media_type: OCTETS.into(),
                digest: to.clone(),
                size,
                artifact_type: None,
                annotations: BTreeMap::from([(CREATED.into(), utc((self.clock.0)()))]),
            });
            entry.annotations.insert(REF_NAME.into(), name.to_string());
            index.set_name(name.as_str(), entry);
            Ok(())
        })
    }

    /// The digest `name`'s entry names.
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.opened()?;
        self.read_index()?
            .named(name.as_str())
            .map(|d| d.digest.clone())
            .ok_or_else(|| SeamError::absent(&self.source, format!("name {name}")))
    }

    /// The manifest put-artifact held under `digest`, read by its entry's
    /// media type, its metadata from its config and never from its
    /// artifact type; any other blob's bytes.
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.opened()?;
        let bytes = self.read_blob(digest)?;
        let index = self.read_index()?;
        let Some(entry) = index.manifest(digest) else {
            return Ok(Held::Bytes(bytes));
        };
        let none = |digest: &Digest, words: String| {
            SeamError::unreadable(
                &self.source,
                path_text(&self.blob_path(digest)),
                Some(words),
            )
        };
        let manifest = match oci::read(&entry.media_type, &bytes).map_err(|w| none(digest, w))? {
            oci::Read::Index(index) => Manifest::Index(index),
            oci::Read::Artifact { config, layers } => Manifest::Artifact {
                meta: oci::meta(&self.read_blob(&config)?).map_err(|w| none(&config, w))?,
                layers,
            },
        };
        Ok(Held::Manifest(manifest))
    }

    /// The version of every ref name of `index.json` that reads back as
    /// an artifact's of `ecosystem` and `name`, in the order of
    /// `index.json`; nothing is written
    /// (an-artifacts-name-points-at-its-versions-index).
    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        self.opened()?;
        Ok(self
            .read_index()?
            .names()
            .filter_map(|n| Name::new(n).as_artifact())
            .filter(|(e, n, _)| e == ecosystem && n == name)
            .map(|(_, _, v)| v)
            .collect())
    }

    /// Each entry of `index.json` whose ref name begins `cache/`, in its
    /// order, with the digest it names and the moment its entry was
    /// stamped with, none where it carries none; unreadable naming the
    /// name where the moment is not written as `utc` writes one
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        self.opened()?;
        Ok(self
            .read_index()?
            .name_entries()
            .filter_map(|(name, entry)| {
                let build = name.strip_prefix(CACHE)?;
                let at = match entry.annotations.get(CREATED) {
                    None => Ok(None),
                    Some(written) => utc_seconds(written).map(Some).ok_or_else(|| {
                        SeamError::unreadable(
                            &self.source,
                            format!("the name {name}"),
                            Some(format!(
                                "its entry's {CREATED} is \"{written}\", and a moment is \
                                 written YYYY-MM-DDTHH:MM:SSZ"
                            )),
                        )
                    }),
                };
                let pushed = at.map(|at| Pushed {
                    digest: entry.digest.clone(),
                    at,
                });
                Some((BuildId::new(build), pushed))
            })
            .collect())
    }

    /// The entry of `build`'s name removed from `index.json` under the
    /// lock its changes are written under, only where it names `at`;
    /// refused naming where it is otherwise and absent where there is
    /// none, with nothing written
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// The blob stays on disk.
    fn remove_cache_entry(&self, build: &BuildId, at: &Digest) -> SeamResult<()> {
        let marker = self.opened()?;
        let name = cache_name(build);
        self.change_index(&marker, |index| {
            match index.named(name.as_str()).map(|d| d.digest.clone()) {
                None => Err(SeamError::absent(
                    &self.source,
                    format!("cache entry {build}"),
                )),
                Some(held) if &held != at => Err(SeamError::refused(
                    &self.source,
                    Why::NameAt { at: Some(held) },
                    None,
                )),
                Some(_) => {
                    index.remove_name(name.as_str());
                    Ok(())
                }
            }
        })
    }
}

fn path_text(path: &Path) -> String {
    path.display().to_string()
}

#[cfg(test)]
pub(super) mod tests {
    use tempfile::TempDir;
    use timber_seams::{
        Artifact, ArtifactMeta, ComponentName, Ecosystem, EcosystemName, IndexMeta, Version,
    };

    use super::*;

    /// A layout made in a new temporary directory, its clock at [`AT`],
    /// so a test reads no real clock
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    pub(crate) fn fresh() -> (TempDir, Layout) {
        let dir = TempDir::new().expect("a temporary directory");
        let layout = Layout::create(dir.path().join("layout")).expect("a layout made");
        (dir, layout.with_clock(|| AT))
    }

    fn unreadable(answer: SeamResult<Layout>) -> timber_seams::Unreadable {
        match answer {
            Err(SeamError::Unreadable(u)) => u,
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    #[test]
    fn a_layout_is_made_in_an_empty_directory_only() {
        let dir = TempDir::new().unwrap();
        Layout::create(dir.path()).expect("made in an empty directory");

        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("notes.txt"), b"mine").unwrap();
        match Layout::create(dir.path()) {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.why, Why::Said);
                let said = r.said.unwrap();
                assert!(said.contains("notes.txt"), "{said}");
                assert!(said.contains(&dir.path().display().to_string()), "{said}");
            }
            other => panic!("a directory holding a file answered {other:?}"),
        }
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn an_oci_layout_of_another_version_or_not_json_is_unreadable_naming_it() {
        let (_dir, layout) = fresh();
        let marker = layout.root().join("oci-layout");
        fs::write(&marker, r#"{"imageLayoutVersion":"2.0.0"}"#).unwrap();
        let u = unreadable(Layout::open(layout.root()));
        assert_eq!(u.what, marker.display().to_string());
        assert!(u.said.as_deref().unwrap().contains("2.0.0"), "{u:?}");

        fs::write(&marker, "not json").unwrap();
        let u = unreadable(Layout::open(layout.root()));
        assert_eq!(u.what, marker.display().to_string());
        let words = serde_json::from_str::<serde_json::Value>("not json")
            .unwrap_err()
            .to_string();
        assert_eq!(u.said.as_deref(), Some(words.as_str()));
    }

    fn meta(name: &str) -> ArtifactMeta {
        ArtifactMeta::new(
            Ecosystem::new("npm"),
            EcosystemName::new(name),
            Version::new("1.3.0"),
        )
        .unwrap()
    }

    /// The blobs a layout holds, and its `index.json` entries.
    fn held(layout: &Layout) -> (usize, serde_json::Value) {
        let blobs = fs::read_dir(layout.root().join("blobs/sha256"))
            .unwrap()
            .count();
        let index: serde_json::Value =
            serde_json::from_slice(&fs::read(layout.root().join("index.json")).unwrap()).unwrap();
        (blobs, index["manifests"].clone())
    }

    /// An index of one artifact, `site`, put into `layout`.
    fn site_index(layout: &Layout) -> IndexMeta {
        let layer = layout.put_bytes(b"site").unwrap().digest;
        let manifest = Manifest::Artifact {
            meta: meta("site"),
            layers: vec![layer],
        };
        let artifact = Artifact {
            digest: layout.put_artifact(&manifest).unwrap().digest,
            meta: meta("site"),
        };
        IndexMeta::new(
            ComponentName::new("acme"),
            Version::new("1.3.0"),
            vec![artifact],
        )
        .unwrap()
    }

    /// The annotations of the image index `digest` holds.
    fn annotations_of(layout: &Layout, digest: &Digest) -> serde_json::Value {
        let bytes = layout.read_blob(digest).unwrap();
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()["annotations"].clone()
    }

    #[test]
    fn an_index_naming_neither_keeps_the_digest_it_had_before_indexes_named_them() {
        let (_dir, layout) = fresh();
        // The version as a timber of before put it, its artifact's digest
        // among its bytes.
        let artifact = Manifest::Artifact {
            meta: meta("site"),
            layers: vec![layout.put_bytes(b"site").unwrap().digest],
        };
        let artifact = put_under(&layout, &Names::BEFORE, &artifact);
        let index = Manifest::Index(
            IndexMeta::new(
                ComponentName::new("acme"),
                Version::new("1.3.0"),
                vec![Artifact {
                    digest: artifact,
                    meta: meta("site"),
                }],
            )
            .unwrap(),
        );
        let digest = put_under(&layout, &Names::BEFORE, &index);
        assert_eq!(
            digest.as_str(),
            "sha256:5abd65dc3fa3f89148bdd482e0ae6f006ec77f62795050006a81d87c255b45b7"
        );
        let keys = |digest: &Digest| -> Vec<String> {
            let annotations = annotations_of(&layout, digest);
            annotations.as_object().unwrap().keys().cloned().collect()
        };
        assert_eq!(
            keys(&digest),
            [
                "io.github.agentplot.timber.component",
                "org.opencontainers.image.version"
            ]
        );
        let read = layout.read(&digest).unwrap();
        assert_eq!(read, Held::Manifest(index.clone()));
        assert_eq!(layout.put_copy(&index, &digest).unwrap().digest, digest);

        // The same index as timber writes it.
        let ours = layout.put_artifact(&index).unwrap().digest;
        assert_eq!(
            ours.as_str(),
            "sha256:cc56d08c87e34386e5db45ec146494d6d71134efde5d09a6dadb3be83ef0c7a4"
        );
        assert_eq!(
            keys(&ours),
            ["dev.timber.component", "org.opencontainers.image.version"]
        );
    }

    /// An index with every fact that one can name, its artifact, an
    /// attestation and a cache entry put: no file of the layout holds a name
    /// of before, and each has the name that timber writes.
    #[test]
    fn a_layout_holds_no_name_of_before_in_what_it_writes() {
        let (_dir, layout) = fresh();
        let mark = timber_seams::Mark::of([3; 16]);
        let cause =
            timber_seams::cause::Cause::new(Version::new("1.3.0"), vec![mark.clone()]).unwrap();
        let index = site_index(&layout)
            .published_from(
                timber_seams::Revision::new("4f2a9c1"),
                Some(timber_seams::RepositoryName {
                    owner: "acme".into(),
                    name: "site".into(),
                }),
            )
            .caused(timber_seams::Caused {
                mark: Some(mark.clone()),
                previous: Some(Digest::of(b"1.2.0's index")),
                causes: vec![cause],
                private: vec![mark],
            })
            .says_breaking(Some(true));
        let artifact = index.artifacts()[0].digest.clone();
        let index = layout.put_artifact(&Manifest::Index(index)).unwrap().digest;
        layout.attach(&index, &claim("it passed")).unwrap();
        let entry = layout.put_bytes(b"a cache entry").unwrap().digest;
        layout.name(&Name::new("cache/b7e1"), &entry, None).unwrap();

        for (path, bytes) in files(&layout) {
            let text = String::from_utf8(bytes).unwrap();
            for before in ["vnd.agentplot.", "io.github.agentplot."] {
                assert!(!text.contains(before), "{}: {text}", path.display());
            }
        }
        let json = |digest: &Digest| -> serde_json::Value {
            serde_json::from_slice(&layout.read_blob(digest).unwrap()).unwrap()
        };
        let artifact = json(&artifact);
        assert_eq!(
            artifact["artifactType"],
            "application/vnd.timber.artifact.npm.v1"
        );
        assert_eq!(
            artifact["config"]["mediaType"],
            "application/vnd.timber.meta.v1+json"
        );
        assert_eq!(
            json(&index)["artifactType"],
            "application/vnd.timber.index.v1"
        );
        let annotations = annotations_of(&layout, &index);
        let own: Vec<&str> = annotations
            .as_object()
            .unwrap()
            .keys()
            .filter_map(|key| key.strip_prefix("dev.timber."))
            .collect();
        assert_eq!(
            own,
            [
                "breaking",
                "causes",
                "component",
                "mark",
                "previous",
                "private",
                "repository"
            ]
        );
        let (_, manifests) = held(&layout);
        let attested = manifests.as_array().unwrap().iter();
        let attested: Vec<_> = attested
            .filter(|e| e["mediaType"] == "application/vnd.timber.envelope.v1+json")
            .collect();
        assert_eq!(attested.len(), 1, "{manifests}");
        assert_eq!(
            attested[0]["annotations"],
            serde_json::json!({"dev.timber.subject": index})
        );
    }

    /// `manifest` held in `layout` under `names`.
    pub(crate) fn put_under(layout: &Layout, names: &Names, manifest: &Manifest) -> Digest {
        let marker = layout.opened().unwrap();
        let written =
            oci::write(manifest, names, &layout.source, &|d| layout.blob_size(d)).unwrap();
        layout.put_written(&marker, written).unwrap().digest
    }

    /// The index `index` held in `layout` under `names`, its bytes carrying
    /// one annotation more, which timber does not read.
    pub(crate) fn put_with_an_unread_annotation(
        layout: &Layout,
        names: &Names,
        index: &Manifest,
    ) -> Digest {
        let marker = layout.opened().unwrap();
        let mut written =
            oci::write(index, names, &layout.source, &|d| layout.blob_size(d)).unwrap();
        let mut json: serde_json::Value = serde_json::from_slice(&written.bytes).unwrap();
        json["annotations"]["org.example.later"] = "a later word".into();
        written.bytes = serde_json::to_vec(&json).unwrap();
        layout.put_written(&marker, written).unwrap().digest
    }

    /// A manifest of either set of names, read from one layout and put as a
    /// copy into another, is held at its digest in the bytes it had.
    #[test]
    fn named_copy_of_either_set_is_held_in_a_layout_at_its_digest() {
        for names in Names::ALL {
            let ((_a, from), (_b, to)) = (fresh(), fresh());
            let index = Manifest::Index(site_index(&from));
            let Manifest::Index(meta) = &index else {
                unreachable!()
            };
            to.put_bytes(b"site").unwrap();
            let artifact = from.read(&meta.artifacts()[0].digest).unwrap();
            let Held::Manifest(artifact) = artifact else {
                panic!("the artifact was read as bytes")
            };
            // The index names the artifact at the digest that `from` put it at.
            to.put_artifact(&artifact).unwrap();
            for manifest in [&artifact, &index] {
                let at = put_under(&from, names, manifest);
                let read = from.read(&at).unwrap();
                assert_eq!(read, Held::Manifest(manifest.clone()));
                let put = to.put_copy(manifest, &at).unwrap();
                assert_eq!(put.digest, at);
                assert!(to.put_copy(manifest, &at).unwrap().held_already);
                assert_eq!(to.read_blob(&at), from.read_blob(&at));
                assert_eq!(to.read(&at), Ok(read));
            }
        }
    }

    #[test]
    fn named_copy_of_neither_set_is_refused_by_a_layout_with_nothing_written() {
        let (_dir, layout) = fresh();
        let index = Manifest::Index(site_index(&layout));
        let before = files(&layout);
        let other = Digest::of(b"other bytes");
        let answered = match layout.put_copy(&index, &other) {
            Err(SeamError::Refused(r)) => match r.why {
                Why::OtherBytes { expected, answered } => {
                    assert_eq!(expected, other);
                    answered
                }
                why => panic!("refused for {why:?}"),
            },
            answer => panic!("a copy at another digest answered {answer:?}"),
        };
        assert_eq!(files(&layout), before);
        assert_eq!(layout.put_artifact(&index).unwrap().digest, answered);
    }

    /// An envelope of the words `words`.
    fn claim(words: &str) -> Envelope {
        Envelope::signed(
            timber_seams::IN_TOTO,
            words.as_bytes().to_vec(),
            timber_seams::Signature {
                signer: timber_seams::SignerId::new("host"),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        )
    }

    /// Every file of `layout` with its bytes.
    fn files(layout: &Layout) -> BTreeMap<PathBuf, Vec<u8>> {
        let blobs = fs::read_dir(layout.root().join("blobs/sha256")).unwrap();
        blobs
            .map(|entry| entry.unwrap().path())
            .chain([layout.index_path(), layout.marker_path()])
            .map(|path| (path.clone(), fs::read(&path).unwrap()))
            .collect()
    }

    /// A version of two artifacts, with a claim on each, held in one layout
    /// under each set of names: opened and read, each answers what was put,
    /// at digests of its own, and no file of it changes.
    #[test]
    fn a_layout_in_each_set_of_names_answers_what_was_put() {
        let mut indexes = Vec::new();
        for names in Names::ALL {
            let (dir, layout) = fresh();
            let artifacts: Vec<(Manifest, Artifact)> = ["site", "app"]
                .into_iter()
                .map(|name| {
                    let manifest = Manifest::Artifact {
                        meta: meta(name),
                        layers: vec![layout.put_bytes(name.as_bytes()).unwrap().digest],
                    };
                    let digest = put_under(&layout, names, &manifest);
                    layout.attach_under(names, &digest, &claim(name)).unwrap();
                    let meta = meta(name);
                    (manifest, Artifact { digest, meta })
                })
                .collect();
            let index = Manifest::Index(
                IndexMeta::new(
                    ComponentName::new("web"),
                    Version::new("1.3.0"),
                    artifacts.iter().map(|(_, a)| a.clone()).collect(),
                )
                .unwrap(),
            );
            let at = put_under(&layout, names, &index);
            let name = Name::new("web-v1.3.0");
            layout.name(&name, &at, None).unwrap();

            let before = files(&layout);
            let opened = Layout::open(dir.path().join("layout")).unwrap();
            assert_eq!(opened.resolve(&name), Ok(at.clone()));
            assert_eq!(opened.read(&at), Ok(Held::Manifest(index)));
            for (manifest, artifact) in artifacts {
                let words = artifact.meta.name().to_string();
                assert_eq!(opened.read(&artifact.digest), Ok(Held::Manifest(manifest)));
                assert_eq!(opened.claims_of(&artifact.digest), Ok(vec![claim(&words)]));
            }
            assert_eq!(files(&layout), before);
            indexes.push(at);
        }
        assert_ne!(indexes[0], indexes[1]);
    }

    /// An attestation held under either set of names is held already where
    /// it is attached again under either: `index.json` is as it was, and the
    /// claims name it once.
    #[test]
    fn an_attestation_held_under_either_set_is_attached_once() {
        for held_as in Names::ALL {
            let (_dir, layout) = fresh();
            let subject = put_under(&layout, held_as, &Manifest::Index(site_index(&layout)));
            let first = layout.attach_under(held_as, &subject, &claim("it passed"));
            assert!(!first.unwrap().held_already);
            let before = fs::read(layout.index_path()).unwrap();
            for names in Names::ALL {
                let again = layout.attach_under(names, &subject, &claim("it passed"));
                assert!(again.unwrap().held_already);
            }
            let again = layout.attach(&subject, &claim("it passed")).unwrap();
            assert!(again.held_already);
            assert_eq!(fs::read(layout.index_path()).unwrap(), before);
            assert_eq!(layout.claims_of(&subject), Ok(vec![claim("it passed")]));
        }
    }

    /// One subject of either set of names, with a claim held under each: both
    /// are answered, each once.
    #[test]
    fn a_subject_with_a_claim_under_each_set_answers_both_once() {
        for names in [&Names::BEFORE, &Names::TIMBER] {
            let (_dir, layout) = fresh();
            let subject = put_under(&layout, names, &Manifest::Index(site_index(&layout)));
            let (first, second) = (claim("it passed"), claim("the gate accepted it"));
            for (held_as, claim) in [(&Names::BEFORE, &first), (&Names::TIMBER, &second)] {
                let put = layout.attach_under(held_as, &subject, claim).unwrap();
                assert!(!put.held_already);
            }
            let (_, manifests) = held(&layout);
            for held_as in [&Names::BEFORE, &Names::TIMBER] {
                let entries = manifests.as_array().unwrap().iter();
                let of_the_set = entries.filter(|e| e["mediaType"] == held_as.envelope);
                assert_eq!(of_the_set.count(), 1, "{manifests}");
            }
            let answered = layout.claims_of(&subject).unwrap();
            assert_eq!(answered.len(), 2, "{answered:?}");
            assert!(answered.contains(&first) && answered.contains(&second));
        }
    }

    /// An attestation's entry is read by the set of its own media type.
    #[test]
    fn an_entry_with_its_subject_under_the_other_set_is_no_attestation() {
        let (_dir, layout) = fresh();
        let subject = put_under(
            &layout,
            &Names::TIMBER,
            &Manifest::Index(site_index(&layout)),
        );
        layout
            .attach_under(&Names::TIMBER, &subject, &claim("it passed"))
            .unwrap();
        let written = fs::read_to_string(layout.index_path()).unwrap();
        fs::write(
            layout.index_path(),
            written.replace(Names::TIMBER.subject, Names::BEFORE.subject),
        )
        .unwrap();
        assert_eq!(layout.claims_of(&subject), Ok(vec![]));
    }

    /// The entries of `index.json` with `name` as their ref name.
    fn entries_named(layout: &Layout, name: &str) -> Vec<serde_json::Value> {
        held(layout)
            .1
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["annotations"][REF_NAME] == name)
            .cloned()
            .collect()
    }

    #[test]
    fn a_name_made_and_moved_is_held_in_one_entry() {
        let (_dir, layout) = fresh();
        let name = Name::new("site-v1");
        let bytes = layout.put_bytes(b"site").unwrap().digest;
        let artifact = layout
            .put_artifact(&Manifest::Artifact {
                meta: meta("site"),
                layers: vec![bytes.clone()],
            })
            .unwrap()
            .digest;
        layout.name(&name, &bytes, None).unwrap();
        assert_eq!(layout.resolve(&name), Ok(bytes.clone()));
        let entries = entries_named(&layout, "site-v1");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["mediaType"], OCTETS);
        assert_eq!(entries[0]["size"], 4);

        layout.name(&name, &artifact, Some(&bytes)).unwrap();
        assert_eq!(layout.resolve(&name), Ok(artifact.clone()));
        let entries = entries_named(&layout, "site-v1");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["digest"], artifact.as_str());
        assert_eq!(entries[0]["mediaType"], oci::IMAGE_MANIFEST);
        assert_eq!(
            entries[0]["artifactType"],
            "application/vnd.timber.artifact.npm.v1"
        );
    }

    /// The moment a fixed clock answers in these tests.
    const AT: u64 = 1_793_000_000;

    /// A fresh layout whose clock answers `at`.
    fn at(at: u64) -> (TempDir, Layout) {
        let (dir, layout) = fresh();
        (dir, layout.with_clock(move || at))
    }

    /// The entry of `name` in `index.json`, as written.
    fn entry_of(layout: &Layout, name: &str) -> Option<serde_json::Value> {
        let (_, manifests) = held(layout);
        manifests
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["annotations"][REF_NAME] == name)
            .cloned()
    }

    #[test]
    fn a_name_made_at_bytes_is_stamped() {
        let (_dir, layout) = at(AT);
        let bytes = layout.put_bytes(b"a cache entry").unwrap().digest;
        layout.name(&Name::new("cache/b7e1"), &bytes, None).unwrap();
        let entry = entry_of(&layout, "cache/b7e1").unwrap();
        assert_eq!(entry["annotations"][CREATED], utc(AT));
        assert_eq!(entry["digest"], serde_json::json!(bytes));

        let moved = layout.clone().with_clock(|| AT + 60);
        let other = moved.put_bytes(b"other bytes").unwrap().digest;
        moved
            .name(&Name::new("cache/b7e1"), &other, Some(&bytes))
            .unwrap();
        let entry = entry_of(&layout, "cache/b7e1").unwrap();
        assert_eq!(entry["annotations"][CREATED], utc(AT + 60), "a move stamps");
    }

    #[test]
    fn an_entry_from_before_lists_no_moment() {
        let (_dir, layout) = at(AT);
        let bytes = layout.put_bytes(b"a cache entry").unwrap().digest;
        layout.name(&Name::new("cache/b7e1"), &bytes, None).unwrap();
        let path = layout.root().join("index.json");
        let mut index: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        index["manifests"][0]["annotations"]
            .as_object_mut()
            .unwrap()
            .remove(CREATED);
        fs::write(&path, serde_json::to_vec(&index).unwrap()).unwrap();
        assert_eq!(
            layout.cache_entries(),
            Ok(vec![(
                BuildId::new("b7e1"),
                Ok(Pushed {
                    digest: bytes,
                    at: None
                })
            )])
        );
    }
}
