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
//! such entry under the index's lock where it names the digest and has the
//! moment given, the blob left on disk: a layout keeps no count of what reaches a blob,
//! and the disk is the host's own
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed). A
//! name made again where it is has the new moment. A run's signed result,
//! under `cache/runs/`, is listed and removed as any such name is.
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
use super::End;

/// The layout version this store reads and writes.
const LAYOUT_VERSION: &str = "1.0.0";

/// `index.json` as a layout is made with it, naming no manifest.
const EMPTY_INDEX: &str =
    r#"{"schemaVersion":2,"mediaType":"application/vnd.oci.image.index.v1+json","manifests":[]}"#;

/// A store held in an OCI image layout at a path. Every answer names the
/// store seam and the layout by its path.
#[derive(Clone, Debug)]
pub struct Layout {
    root: PathBuf,
    source: Source,
    clock: Clock,
    end: End,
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

/// What a create is about to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Blobs,
    Index,
    Marker,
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
            end: End::default(),
        }
    }

    /// The layout with each read of its files over by `end`.
    pub fn ending(mut self, end: End) -> Layout {
        self.end = end;
        self
    }

    /// What the file at `path` holds, its read over by the layout's end.
    fn whole(&self, path: &Path) -> io::Result<Vec<u8>> {
        const PART: u64 = 1 << 20;
        if self.end.left()?.is_none() {
            return fs::read(path);
        }
        let mut file = File::open(path)?;
        let mut bytes = Vec::new();
        while (&mut file).take(PART).read_to_end(&mut bytes)? > 0 {
            self.end.left()?;
        }
        Ok(bytes)
    }

    /// The layout's clock set to `clock`, in seconds since the Unix epoch,
    /// in place of the system's: the moment each name made or moved at
    /// bytes is stamped with, so a test fixes it
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub fn with_clock(mut self, clock: impl Fn() -> u64 + Send + Sync + 'static) -> Layout {
        self.clock = Clock(Arc::new(clock));
        self
    }

    /// The layout at `path`, made there where it is not made yet:
    /// `blobs/sha256/`, `index.json` naming no manifest, and `oci-layout`
    /// last, so a layout half made is never read as one. Each file appears
    /// whole and only where there is none, so of two processes that make
    /// one layout at once neither writes over the other's, the second finds
    /// it made, and a layout that a process left half made is finished. A
    /// directory that holds anything else, and no layout, is refused,
    /// naming it, and left as it is.
    pub fn create(path: impl AsRef<Path>) -> SeamResult<Layout> {
        Layout::create_between(path.as_ref(), &mut |_| {})
    }

    /// [`Layout::create`], `between` called before each of its writes, where
    /// another process may act.
    fn create_between(path: &Path, between: &mut dyn FnMut(Step)) -> SeamResult<Layout> {
        let layout = Layout::at(path);
        let root = &layout.root;
        fs::create_dir_all(root).map_err(|e| layout.unreadable(root, &e))?;
        let foreign = layout.foreign().map_err(|e| layout.unreadable(root, &e))?;
        // Looked at after what the directory holds, since another process
        // may have made the layout and written to it meanwhile.
        if layout.is_made() {
            return Layout::open(path);
        }
        if let Some(foreign) = foreign {
            return Err(SeamError::refused(
                &layout.source,
                Why::Said,
                Some(format!(
                    "{} already holds {}, and a layout is made only in an empty directory",
                    root.display(),
                    foreign.display()
                )),
            ));
        }
        between(Step::Blobs);
        let blobs = layout.blobs_path();
        fs::create_dir_all(&blobs).map_err(|e| layout.unreadable(&blobs, &e))?;
        between(Step::Index);
        layout.link(EMPTY_INDEX.as_bytes(), &layout.index_path())?;
        between(Step::Marker);
        let marker = format!(r#"{{"imageLayoutVersion":"{LAYOUT_VERSION}"}}"#);
        layout.link(marker.as_bytes(), &layout.marker_path())?;
        Layout::open(path)
    }

    /// Whether [`Layout::create`] would make a layout at `path`: nothing is
    /// there, or an empty directory, or a layout half made. A directory that
    /// cannot be read is none of them, and its open says why.
    pub fn is_unmade(path: &Path) -> bool {
        let layout = Layout::at(path);
        match layout.foreign() {
            Ok(foreign) => foreign.is_none() && !layout.is_made(),
            Err(e) => e.kind() == io::ErrorKind::NotFound && !path.exists(),
        }
    }

    /// Whether the layout is made, which its `oci-layout`, written last,
    /// says.
    fn is_made(&self) -> bool {
        self.marker_path().exists()
    }

    /// The first thing in the directory, by its path under it, that a layout
    /// half made does not hold: anything but `oci-layout`, an `index.json`
    /// that names no manifest, an empty `blobs/sha256/` and the temporary
    /// files of a writer.
    fn foreign(&self) -> io::Result<Option<PathBuf>> {
        for entry in fs::read_dir(&self.root)? {
            let name = PathBuf::from(entry?.file_name());
            let half_made = match name.to_str() {
                Some("oci-layout") => true,
                Some("index.json") => fs::read(self.index_path())? == EMPTY_INDEX.as_bytes(),
                Some("blobs") => match self.foreign_blob()? {
                    Some(foreign) => return Ok(Some(foreign)),
                    None => true,
                },
                Some(name) => blobs::is_temporary(name),
                None => false,
            };
            if !half_made {
                return Ok(Some(name));
            }
        }
        Ok(None)
    }

    /// The first thing under `blobs/`, by its path in the directory, but an
    /// empty `sha256/`.
    fn foreign_blob(&self) -> io::Result<Option<PathBuf>> {
        let blobs = Path::new("blobs");
        let held = blobs.join(timber_seams::ALGORITHM);
        for (of, but) in [(blobs, Some(&held)), (held.as_path(), None)] {
            let at = self.root.join(of);
            if !at.exists() {
                continue;
            }
            if !at.is_dir() {
                return Ok(Some(of.to_path_buf()));
            }
            for entry in fs::read_dir(at)? {
                let found = of.join(entry?.file_name());
                if Some(&found) != but {
                    return Ok(Some(found));
                }
            }
        }
        Ok(None)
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

    fn blobs_path(&self) -> PathBuf {
        self.root.join("blobs").join(timber_seams::ALGORITHM)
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

impl Layout {
    /// The moment that `entry`, which `name` is, was stamped with, none
    /// where it carries none; unreadable naming the name where the moment is
    /// not written as `utc` writes one.
    fn moment(&self, name: &str, entry: &Descriptor) -> SeamResult<Option<u64>> {
        let Some(written) = entry.annotations.get(CREATED) else {
            return Ok(None);
        };
        utc_seconds(written).map(Some).ok_or_else(|| {
            SeamError::unreadable(
                &self.source,
                format!("the name {name}"),
                Some(format!(
                    "its entry's {CREATED} is \"{written}\", and a moment is written \
                     YYYY-MM-DDTHH:MM:SSZ"
                )),
            )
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
        let written = oci::write(manifest, &Names::BEFORE, &self.source, &|d| {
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
        self.attach_under(&Names::BEFORE, subject, attestation)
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

    /// Each entry of `index.json` whose ref name begins `cache/`, a signed
    /// result's among them, in its order, with the digest it names and its
    /// [`moment`](Layout::moment)
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        self.opened()?;
        Ok(self
            .read_index()?
            .name_entries()
            .filter_map(|(name, entry)| {
                let build = name.strip_prefix(CACHE)?;
                let pushed = self.moment(name, entry).map(|at| Pushed {
                    digest: entry.digest.clone(),
                    at,
                });
                Some((BuildId::new(build), pushed))
            })
            .collect())
    }

    /// The entry of `build`'s name removed from `index.json` under the
    /// lock its changes are written under, only where it names the digest
    /// and has the moment `listed`; refused naming where it is, or the
    /// moment that it has, otherwise, and absent where there is none, with
    /// nothing written
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// The blob stays on disk.
    fn remove_cache_entry(&self, build: &BuildId, listed: &Pushed) -> SeamResult<()> {
        let marker = self.opened()?;
        let name = cache_name(build);
        self.change_index(&marker, |index| {
            let Some(entry) = index.named(name.as_str()) else {
                return Err(SeamError::absent(
                    &self.source,
                    format!("cache entry {build}"),
                ));
            };
            let refused = |why| Err(SeamError::refused(&self.source, why, None));
            if entry.digest != listed.digest {
                let at = Some(entry.digest.clone());
                return refused(Why::NameAt { at });
            }
            let at = self.moment(name.as_str(), entry)?;
            if at != listed.at {
                return refused(Why::PushedAgain { at });
            }
            index.remove_name(name.as_str());
            Ok(())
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

    /// What a first publish does with the layout it made: `bytes` put and
    /// named `name`.
    fn publishes(layout: &Layout, name: &str, bytes: &[u8]) {
        let digest = layout.put_bytes(bytes).expect("bytes put").digest;
        layout
            .name(&Name::new(name), &digest, None)
            .expect("a name made");
    }

    /// `name` is at `bytes` in the layout at `root`.
    fn holds(root: &Path, name: &str, bytes: &[u8]) {
        let layout = Layout::open(root).expect("the layout is made");
        assert_eq!(
            layout.resolve(&Name::new(name)),
            Ok(Digest::of(bytes)),
            "{name} is lost"
        );
    }

    #[test]
    fn two_creates_of_one_layout_lose_no_name_wherever_the_one_overtakes_the_other() {
        for step in [Step::Blobs, Step::Index, Step::Marker] {
            let dir = TempDir::new().unwrap();
            let root = dir.path().join("layout");
            // The second create, and its publish, whole within the first's.
            let first = Layout::create_between(&root, &mut |at| {
                if at == step {
                    let second = Layout::create(&root)
                        .unwrap_or_else(|not| panic!("the second before {step:?}: {not}"));
                    publishes(&second, "second", b"second");
                }
            })
            .unwrap_or_else(|not| panic!("the first, overtaken before {step:?}: {not}"));
            publishes(&first, "first", b"first");
            holds(&root, "second", b"second");
            holds(&root, "first", b"first");
        }
    }

    #[test]
    fn a_layout_is_no_layout_until_it_is_whole_and_a_create_finishes_one_left_half_made() {
        for step in [Step::Blobs, Step::Index, Step::Marker] {
            let dir = TempDir::new().unwrap();
            let root = dir.path().join("layout");
            let stopped = std::panic::catch_unwind(|| {
                Layout::create_between(&root, &mut |at| {
                    assert!(!root.join("oci-layout").exists(), "a layout half made");
                    if at == step {
                        std::panic::resume_unwind(Box::new("stopped"));
                    }
                })
            });
            assert!(stopped.is_err());
            assert!(Layout::open(&root).is_err(), "open before {step:?}");
            let next =
                Layout::create(&root).unwrap_or_else(|not| panic!("left before {step:?}: {not}"));
            publishes(&next, "next", b"next");
            holds(&root, "next", b"next");
        }
    }

    #[test]
    fn a_create_of_a_layout_made_already_opens_it_as_it_is() {
        let (_dir, layout) = fresh();
        publishes(&layout, "held", b"held");
        let index = fs::read(layout.index_path()).unwrap();
        Layout::create(layout.root()).expect("the layout found made");
        assert_eq!(fs::read(layout.index_path()).unwrap(), index);
    }

    #[test]
    fn an_index_or_blobs_of_another_hand_with_no_oci_layout_are_refused_and_left() {
        for (at, bytes) in [
            ("index.json", &b"{\"mine\":1}"[..]),
            ("blobs/notes.txt", b"mine"),
            ("blobs/sha256/notes.txt", b"mine"),
        ] {
            let dir = TempDir::new().unwrap();
            let path = dir.path().join(at);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, bytes).unwrap();
            match Layout::create(dir.path()) {
                Err(SeamError::Refused(r)) => {
                    let said = r.said.unwrap();
                    assert!(said.contains(at), "{said}");
                }
                other => panic!("{at} answered {other:?}"),
            }
            assert_eq!(fs::read(&path).unwrap(), bytes);
            assert!(!dir.path().join("oci-layout").exists());
        }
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
        let index = Manifest::Index(site_index(&layout));
        let put = layout.put_artifact(&index).unwrap();
        // The digest under timber's annotation keys, which no index was
        // written under before
        // (the-tool-is-named-timber-and-its-family-boomdrive).
        assert_eq!(
            put.digest.as_str(),
            "sha256:5abd65dc3fa3f89148bdd482e0ae6f006ec77f62795050006a81d87c255b45b7"
        );
        let annotations = annotations_of(&layout, &put.digest);
        assert_eq!(
            annotations.as_object().unwrap().keys().collect::<Vec<_>>(),
            [
                "io.github.agentplot.timber.component",
                "org.opencontainers.image.version"
            ]
        );
        assert_eq!(layout.read(&put.digest), Ok(Held::Manifest(index.clone())));

        // The same index's digest under the names that stay, over an
        // artifact at the digest it has here.
        let stays = put_under(&layout, &Names::TIMBER, &index);
        assert_eq!(
            stays.as_str(),
            "sha256:cc56d08c87e34386e5db45ec146494d6d71134efde5d09a6dadb3be83ef0c7a4"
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
            // The index names the artifact under the names of before.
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
            "application/vnd.agentplot.timber.artifact.npm"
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

    #[test]
    fn a_signed_result_reads_back_and_is_listed_and_removed_by_its_name() {
        let (_dir, layout) = at(AT);
        let result = layout.put_bytes(b"a signed result").unwrap().digest;
        let name = timber_seams::result_name(&result);
        layout.name(&name, &result, None).unwrap();
        let entry = layout.put_bytes(b"a cache entry").unwrap().digest;
        layout.name(&Name::new("cache/b7e1"), &entry, None).unwrap();
        assert_eq!(layout.resolve(&name), Ok(result.clone()));
        assert_eq!(
            layout.read(&result),
            Ok(Held::Bytes(b"a signed result".to_vec()))
        );
        let written = entry_of(&layout, name.as_str()).unwrap();
        assert_eq!(written["annotations"][CREATED], utc(AT));
        let pushed = |digest: &Digest| Pushed {
            digest: digest.clone(),
            at: Some(AT),
        };
        let listed = BuildId::new(format!("runs/sha256-{}", result.hex()));
        let of_build = (BuildId::new("b7e1"), Ok(pushed(&entry)));
        assert_eq!(
            layout.cache_entries(),
            Ok(vec![
                (listed.clone(), Ok(pushed(&result))),
                of_build.clone()
            ])
        );
        layout
            .remove_cache_entry(&listed, &pushed(&result))
            .unwrap();
        assert_eq!(layout.cache_entries(), Ok(vec![of_build]));
        assert!(matches!(layout.resolve(&name), Err(SeamError::Absent(_))));
        assert!(layout.read(&result).is_ok(), "the bytes went too");
    }

    #[test]
    fn an_entry_named_again_is_not_removed_as_it_was_listed() {
        let (_dir, layout) = at(AT);
        let bytes = layout.put_bytes(b"a cache entry").unwrap().digest;
        let name = Name::new("cache/b7e1");
        layout.name(&name, &bytes, None).unwrap();
        let (build, listed) = layout.cache_entries().unwrap().remove(0);
        let later = layout.clone().with_clock(|| AT + 60);
        later.name(&name, &bytes, Some(&bytes)).unwrap();
        assert_eq!(
            layout.remove_cache_entry(&build, &listed.unwrap()),
            Err(SeamError::refused(
                layout.source(),
                Why::PushedAgain { at: Some(AT + 60) },
                None
            ))
        );
        assert_eq!(layout.resolve(&name), Ok(bytes));
    }

    #[test]
    fn an_entry_named_again_where_it_is_has_the_later_moment() {
        let (_dir, layout) = at(AT);
        let bytes = layout.put_bytes(b"a cache entry").unwrap().digest;
        let (name, other) = (Name::new("cache/b7e1"), Name::new("cache/c9d2"));
        layout.name(&name, &bytes, None).unwrap();
        layout.name(&other, &bytes, None).unwrap();
        let untouched = entry_of(&layout, "cache/c9d2");
        let an_hour_later = layout.clone().with_clock(|| AT + 3600);
        an_hour_later.name(&name, &bytes, Some(&bytes)).unwrap();
        let entry = entry_of(&layout, "cache/b7e1").unwrap();
        assert_eq!(entry["annotations"][CREATED], utc(AT + 3600));
        assert_eq!(entry_of(&layout, "cache/c9d2"), untouched);
        let (blobs, entries) = held(&layout);
        assert_eq!((blobs, entries.as_array().unwrap().len()), (1, 2));
    }
}
