//! The moon build's one reader of moon's store of outputs by digest, which
//! moon fills in place of an archive where a workspace sets
//! `experiments.casOutputsCache`
//! (timber-reads-sluice-and-moon-and-neither-knows-timber): a manifest for
//! each task hash, `manifests/<2>/<rest of the hash>`, JSON that names each
//! file's path, mode, size and SHA-256, and each file's bytes at
//! `blobs/<2>/<rest of the digest>`. It is read with `serde_json` and never
//! by a run of moon (a-publish-runs-no-build-tool). Report and left read
//! through it where the outputs directory holds no archive of the hash, and
//! a push takes from it the archive that moon did not write.
//!
//! A manifest is this computer's own word, and no signature covers it. So
//! trust begins at the push that the landing's or the sign machine's
//! computer runs, which packs its own moon's files, and never at a restore,
//! which takes the bytes of a cache entry alone
//! (a-pass-names-the-digest-of-each-file-its-check-made).
//!
//! moon promises nothing of this layout, so a manifest that differs in any
//! field from the form of moon 2.3 to 2.6 is unreadable, and no file it
//! names is taken. Every blob is held to the manifest's digest and size
//! before a file is named. moon keeps no blob for an empty file.
//! A path that leaves the checkout, a link, and a file under `.moon/` are
//! treated as the archive's are.
//!
//! The archive packed here holds the files alone, sorted, with one owner and
//! one time, and of a file's mode only whether it runs, so the same files
//! give the same bytes on every computer. moon replays it whether or not the
//! workspace keeps outputs by digest (tried with moon 2.6.1).

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read as _, Write};
use std::path::{Path, PathBuf};

use flate2::write::GzEncoder;
use flate2::Compression;
use serde::de::IgnoredAny;
use serde::Deserialize;
use sha2::{Digest as _, Sha256};
use timber_seams::{BuildId, Digest, SeamError, SeamResult};

use super::archive::{checked, landing, refused, unreadable};
use super::source;

/// moon's cache directory, relative to the workspace's root, which holds
/// the store of a checkout that shares none.
const CACHE: &str = ".moon/cache";

/// The time of each file in an archive packed here, 1980-02-01T00:00:00Z:
/// a zip holds no time before 1980, in any time zone.
const PACKED_AT: u64 = 318_211_200;

/// A task's manifest, every field that moon writes named, so one that moon
/// adds is a form this reader does not know.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    files: Vec<Entry>,
    symlinks: Vec<Link>,
    #[serde(rename = "exit_code")]
    _exit_code: IgnoredAny,
    #[serde(rename = "stderr_digest")]
    _stderr_digest: IgnoredAny,
    #[serde(rename = "stdout_digest")]
    _stdout_digest: IgnoredAny,
    #[serde(rename = "upload_started_at")]
    _upload_started_at: IgnoredAny,
    #[serde(rename = "upload_completed_at")]
    _upload_completed_at: IgnoredAny,
}

/// One file of a manifest.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: PathBuf,
    digest: FileDigest,
    is_executable: bool,
    #[serde(rename = "unix_mode")]
    _unix_mode: Option<u32>,
    #[serde(rename = "modified_at")]
    _modified_at: IgnoredAny,
}

/// One link of a manifest.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Link {
    path: PathBuf,
    /// What it leads to, from the workspace's root.
    target: PathBuf,
    #[serde(rename = "unix_mode")]
    _unix_mode: IgnoredAny,
    #[serde(rename = "modified_at")]
    _modified_at: IgnoredAny,
}

/// A file's digest and its size, as moon writes them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileDigest {
    #[serde(deserialize_with = "sha256")]
    hash: Digest,
    size: u64,
}

/// A digest from its 64 lower-case hexadecimal digits alone, so none names
/// a path.
fn sha256<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Digest, D::Error> {
    let hex = String::deserialize(from)?;
    Digest::parse(&format!("sha256:{hex}")).map_err(serde::de::Error::custom)
}

/// A manifest found, with the store its blobs are in.
struct Found {
    store: PathBuf,
    /// Where the manifest is.
    at: PathBuf,
    /// Each file outside `.moon/` by its path from the checkout's root.
    files: BTreeMap<PathBuf, Entry>,
    /// What each link outside `.moon/` leads to, by the link's path.
    links: BTreeMap<PathBuf, PathBuf>,
}

/// Where moon may keep the outputs of a task it ran in `checkout`, in the
/// order they are read: the checkout's own cache; then the two places of
/// the store that linked worktrees share
/// (`cache.unstable_sharedWorktreeCache`), the cache of the repository that
/// `common`, git's common directory, belongs to, and `shared` in the cache
/// of moon's home. A link at any of them is followed.
pub(super) fn stores(checkout: &Path, common: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let repository = match common.parent() {
        Some(parent) if common.file_name() == Some(OsStr::new(".git")) => parent,
        _ => common,
    };
    let mut stores = vec![checkout.join(CACHE)];
    if repository != checkout {
        stores.push(repository.join(CACHE));
    }
    stores.extend(home.map(|home| checkout.join(home).join("cache/shared")));
    stores
}

/// The files the manifest of `build` names outside `.moon/`, as paths from
/// the checkout's root, sorted, each one's blob checked; `None` where none
/// of `stores` holds a manifest of `build`.
pub(super) fn files(stores: &[PathBuf], build: &BuildId) -> SeamResult<Option<Vec<PathBuf>>> {
    let Some(found) = find(stores, build)? else {
        return Ok(None);
    };
    found.check(build)?;
    Ok(Some(found.files.into_keys().collect()))
}

/// The files that `files` answers, with no blob read, for a caller that packs
/// the build next and so checks each one then.
pub(super) fn named(stores: &[PathBuf], build: &BuildId) -> SeamResult<Option<Vec<PathBuf>>> {
    let found = find(stores, build)?;
    Ok(found.map(|found| found.files.into_keys().collect()))
}

/// The archive of `build`, packed from the files its manifest names outside
/// `.moon/`, each one's bytes checked as they are read; `None` where none of
/// `stores` holds a manifest of `build`.
pub(super) fn packed(stores: &[PathBuf], build: &BuildId) -> SeamResult<Option<Vec<u8>>> {
    let Some(found) = find(stores, build)? else {
        return Ok(None);
    };
    let failed = |e: io::Error| unreadable(&found.at, &e);
    let mut tar = tar::Builder::new(Vec::new());
    for (path, entry) in found.contents(build)? {
        let mut bytes = Vec::new();
        found.copy(build, path, entry, &mut bytes)?;
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(tar::EntryType::Regular);
        header.set_size(bytes.len() as u64);
        header.set_mode(if entry.is_executable { 0o755 } else { 0o644 });
        header.set_uid(0);
        header.set_gid(0);
        header.set_mtime(PACKED_AT);
        tar.append_data(&mut header, path, bytes.as_slice())
            .map_err(failed)?;
    }
    let tar = tar.into_inner().map_err(failed)?;
    // Compressed in one write, since where a write ends can change the bytes.
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&tar).map_err(failed)?;
    gz.finish().map(Some).map_err(failed)
}

/// The manifest of `build` in the first of `stores` that holds one.
fn find(stores: &[PathBuf], build: &BuildId) -> SeamResult<Option<Found>> {
    let hash = checked(build)?;
    if hash.len() < 3 {
        return Ok(None);
    }
    let (shard, rest) = hash.split_at(2);
    for store in stores {
        let at = store.join("manifests").join(shard).join(rest);
        match fs::read(&at) {
            Ok(bytes) => return read(store, &at, &bytes).map(Some),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(unreadable(&at, &e)),
        }
    }
    Ok(None)
}

/// The manifest in `bytes`, read at `at` in `store`, every path it names
/// checked; unreadable naming it where it is not in the form moon writes.
fn read(store: &Path, at: &Path, bytes: &[u8]) -> SeamResult<Found> {
    let manifest: Manifest = serde_json::from_slice(bytes).map_err(|e| {
        SeamError::unreadable(
            &source(),
            at.display().to_string(),
            Some(format!(
                "moon's manifest is in a form that timber does not know: {e}"
            )),
        )
    })?;
    let land = |path: &Path| {
        landing(path).map_err(|how| {
            refused(format!(
                "moon's manifest {} holds the entry {}, whose path {how}",
                at.display(),
                path.display()
            ))
        })
    };
    let mut links = BTreeMap::new();
    for link in manifest.symlinks {
        if let Some(path) = land(&link.path)? {
            links.insert(path, link.target);
        }
    }
    let mut files = BTreeMap::new();
    for entry in manifest.files {
        if let Some(path) = land(&entry.path)? {
            files.insert(path, entry);
        }
    }
    Ok(Found {
        store: store.to_path_buf(),
        at: at.to_path_buf(),
        files,
        links,
    })
}

/// Where the bytes of `digest` are in `store`.
fn blob(store: &Path, digest: &Digest) -> PathBuf {
    let (shard, rest) = digest.hex().split_at(2);
    store.join("blobs").join(shard).join(rest)
}

impl Found {
    /// Every file's blob held to its digest and its size; refused naming
    /// the file and `build` at the first that is missing or differs.
    fn check(&self, build: &BuildId) -> SeamResult<()> {
        for (path, entry) in &self.files {
            self.copy(build, path, entry, &mut io::sink())?;
        }
        Ok(())
    }

    /// Each path that an archive of `build` holds, with the file whose bytes
    /// it has: a link holds those of the file it leads to, as moon's own
    /// archive does, and one that leads to no file of the manifest is refused
    /// naming it, since an archive without it replays as another build.
    fn contents(&self, build: &BuildId) -> SeamResult<BTreeMap<&Path, &Entry>> {
        let mut contents: BTreeMap<&Path, &Entry> =
            self.files.iter().map(|(p, e)| (p.as_path(), e)).collect();
        for (link, target) in &self.links {
            let to = landing(target).ok().flatten();
            let Some(entry) = to.and_then(|to| self.files.get(&to)) else {
                return Err(refused(format!(
                    "the link {} of the build {build} leads to {}, which is no file that \
                     moon's manifest {} names",
                    link.display(),
                    target.display(),
                    self.at.display()
                )));
            };
            contents.entry(link).or_insert(entry);
        }
        Ok(contents)
    }

    /// The bytes of `entry`, the file `path` of `build`, written to `to`;
    /// refused naming the file and `build` where its blob is missing or is
    /// not of the manifest's digest and size.
    fn copy(
        &self,
        build: &BuildId,
        path: &Path,
        entry: &Entry,
        to: &mut impl Write,
    ) -> SeamResult<()> {
        let FileDigest { hash, size } = &entry.digest;
        let of = format!("the file {} of the build {build}", path.display());
        let at = blob(&self.store, hash);
        let (held, answered) = if *size == 0 {
            (0, Digest::of(b""))
        } else {
            match File::open(&at).and_then(|file| copied(file, to)) {
                Ok(answer) => answer,
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    return Err(refused(format!(
                        "{of} is missing from moon's store: there is no {}",
                        at.display()
                    )))
                }
                Err(e) => return Err(unreadable(&at, &e)),
            }
        };
        if held != *size || answered != *hash {
            return Err(refused(format!(
                "{of} differs from moon's manifest: {} holds {held} bytes, {answered}, \
                 where the manifest names {size} bytes, {hash}",
                at.display()
            )));
        }
        Ok(())
    }
}

/// The size and the digest of what `file` holds, written to `to` in parts,
/// since an output can be large.
fn copied(mut file: File, to: &mut impl Write) -> io::Result<(u64, Digest)> {
    let mut hash = Sha256::new();
    let mut size = 0;
    let mut part = vec![0; 64 * 1024];
    loop {
        match file.read(&mut part) {
            Ok(0) => break,
            Ok(n) => {
                hash.update(&part[..n]);
                to.write_all(&part[..n])?;
                size += n as u64;
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    let hex: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    let digest = Digest::parse(&format!("sha256:{hex}")).map_err(io::Error::other)?;
    Ok((size, digest))
}

#[cfg(test)]
pub(super) mod tests {
    use std::os::unix::fs::symlink;

    use serde_json::{json, Value};
    use tempfile::TempDir;

    use super::super::archive::{self, tests::archived};
    use super::*;

    const HASH: &str = "2d0b92021fe57b605be721ea3e1c2cf94ae717484f6068f2ff7253d372dbcc0c";

    fn build() -> BuildId {
        BuildId::new(HASH)
    }

    /// The bytes `text` written in `store` as a blob, as moon writes one;
    /// where it is.
    fn blob_of(store: &Path, text: &str) -> PathBuf {
        let at = blob(store, &Digest::of(text.as_bytes()));
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(&at, text).unwrap();
        at
    }

    /// A manifest's entry for the file `path` holding `text`, in moon's
    /// form.
    fn entry(path: &str, text: &str) -> Value {
        json!({
            "digest": {
                "hash": Digest::of(text.as_bytes()).hex(),
                "size": text.len(),
            },
            "is_executable": false,
            "modified_at": {"secs_since_epoch": 1_767_225_600, "nanos_since_epoch": 0},
            "path": path,
            "unix_mode": 0o100_644,
        })
    }

    /// A manifest of `files` and `symlinks`, in moon 2.6.1's form.
    fn manifest(files: &[Value], symlinks: &[Value]) -> Value {
        json!({
            "files": files,
            "symlinks": symlinks,
            "exit_code": 0,
            "stderr_digest": null,
            "stdout_digest": {"hash": Digest::of(b"a log").hex(), "size": 5},
            "upload_started_at": null,
            "upload_completed_at": null,
        })
    }

    /// `text` written in `store` as the manifest of `hash`; where it is.
    fn kept(store: &Path, hash: &str, text: &str) -> PathBuf {
        let at = store.join("manifests").join(&hash[..2]).join(&hash[2..]);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(&at, text).unwrap();
        at
    }

    /// The outputs of `hash` kept in `store` as moon keeps them by digest:
    /// a manifest naming `files`, each a path and its text, and a blob for
    /// each that is not empty.
    pub(in crate::profiles) fn stored(store: &Path, hash: &str, files: &[(&str, &str)]) -> PathBuf {
        let mut entries = Vec::new();
        for (path, text) in files {
            if !text.is_empty() {
                blob_of(store, text);
            }
            entries.push(entry(path, text));
        }
        kept(store, hash, &manifest(&entries, &[]).to_string())
    }

    /// A store, and the stores that name it alone.
    fn place() -> (TempDir, Vec<PathBuf>) {
        let store = TempDir::new().unwrap();
        let stores = vec![store.path().to_path_buf()];
        (store, stores)
    }

    /// The read of `build`'s manifest, refused with words that hold each of
    /// `words`.
    fn is_refused(stores: &[PathBuf], words: &[&str]) {
        match files(stores, &build()) {
            Err(SeamError::Refused(r)) => {
                let said = r.said.unwrap();
                for word in words {
                    assert!(said.contains(word), "{said} holds no {word}");
                }
            }
            other => panic!("answered {other:?}"),
        }
    }

    #[test]
    fn a_manifests_files_are_named_as_an_archives_are() {
        let (store, stores) = place();
        let named = [
            ("web/dist/site.txt", "the site"),
            ("web/dist-more/run.sh", "#!/bin/sh"),
            ("web/dist/empty.txt", ""),
            ("web/Dist/site.txt", "another"),
            (".moon/cache/states/web/build/stdout.log", "a log"),
        ];
        stored(store.path(), HASH, &named);
        let checkout = TempDir::new().unwrap();
        archived(
            checkout.path(),
            HASH,
            &named.map(|(path, text)| (path, text.as_bytes())),
        );
        let answer = files(&stores, &build()).unwrap().unwrap();
        assert_eq!(answer.len(), 4);
        assert_eq!(Ok(Some(answer)), archive::files(checkout.path(), &build()));
    }

    #[test]
    fn no_manifest_of_the_hash_answers_none() {
        let (store, stores) = place();
        stored(store.path(), "b7e1", &[("web/dist/site.txt", "the site")]);
        for hash in [HASH, "b7", "b"] {
            let build = BuildId::new(hash);
            assert_eq!(files(&stores, &build), Ok(None));
        }
    }

    #[test]
    fn a_missing_blob_is_refused_naming_the_file_and_the_hash() {
        let (store, stores) = place();
        stored(
            store.path(),
            HASH,
            &[("web/dist/a.txt", "a"), ("web/dist/site.txt", "the site")],
        );
        fs::remove_file(blob(store.path(), &Digest::of(b"the site"))).unwrap();
        is_refused(&stores, &["web/dist/site.txt", HASH, "is missing"]);
    }

    #[test]
    fn a_blob_that_differs_is_refused_naming_the_file_and_the_hash() {
        let (store, stores) = place();
        stored(store.path(), HASH, &[("web/dist/site.txt", "the site")]);
        let at = blob(store.path(), &Digest::of(b"the site"));
        for other in ["the sitE", "the site, and more", ""] {
            fs::write(&at, other).unwrap();
            is_refused(&stores, &["web/dist/site.txt", HASH, "differs"]);
        }
    }

    #[test]
    fn a_size_that_is_not_the_blobs_is_refused() {
        let (store, stores) = place();
        blob_of(store.path(), "the site");
        for size in [0, 7] {
            let mut site = entry("web/dist/site.txt", "the site");
            site["digest"]["size"] = json!(size);
            kept(store.path(), HASH, &manifest(&[site], &[]).to_string());
            is_refused(&stores, &["web/dist/site.txt", HASH, "differs"]);
        }
    }

    #[test]
    fn a_manifest_in_another_form_is_unreadable_naming_it() {
        let (store, stores) = place();
        blob_of(store.path(), "the site");
        let site = || entry("web/dist/site.txt", "the site");
        let whole = || manifest(&[site()], &[]);
        let mut added = whole();
        added["directories"] = json!([]);
        let mut gone = whole();
        gone.as_object_mut().unwrap().remove("symlinks");
        let mut packed = site();
        packed["compression"] = json!("zstd");
        let mut bare = site();
        bare["digest"] = json!(null);
        let mut path = site();
        path["digest"]["hash"] = json!("../../../outside");
        for text in [
            "not json".to_string(),
            added.to_string(),
            gone.to_string(),
            manifest(&[packed], &[]).to_string(),
            manifest(&[bare], &[]).to_string(),
            manifest(&[path], &[]).to_string(),
        ] {
            let at = kept(store.path(), HASH, &text);
            match files(&stores, &build()) {
                Err(SeamError::Unreadable(u)) => {
                    assert_eq!(u.what, at.display().to_string());
                    assert!(
                        u.said
                            .as_deref()
                            .is_some_and(|s| s.contains("a form that timber does not know")),
                        "{u:?}"
                    );
                }
                other => panic!("{text} answered {other:?}"),
            }
        }
    }

    #[test]
    fn a_path_that_leaves_the_checkout_is_refused_a_file_or_a_link() {
        let (store, stores) = place();
        blob_of(store.path(), "the site");
        for path in ["../outside.txt", "web/../../outside.txt", "/outside.txt"] {
            let link = json!({
                "modified_at": null,
                "path": path,
                "target": "web/dist/site.txt",
                "unix_mode": null,
            });
            for text in [
                manifest(&[entry(path, "the site")], &[]),
                manifest(&[entry("web/dist/site.txt", "the site")], &[link]),
            ] {
                kept(store.path(), HASH, &text.to_string());
                is_refused(&stores, &[&format!("the entry {path},")]);
            }
        }
    }

    #[test]
    fn a_link_of_the_manifest_is_no_file_of_the_task() {
        let (store, stores) = place();
        blob_of(store.path(), "the site");
        let link = json!({
            "modified_at": null,
            "path": "web/dist/latest.txt",
            "target": "web/dist/site.txt",
            "unix_mode": 0o100_644,
        });
        let text = manifest(&[entry("web/dist/site.txt", "the site")], &[link]);
        kept(store.path(), HASH, &text.to_string());
        let named = vec![PathBuf::from("web/dist/site.txt")];
        assert_eq!(files(&stores, &build()), Ok(Some(named)));
    }

    /// The pack of `build`, refused with words that hold each of `words`.
    fn pack_is_refused(stores: &[PathBuf], words: &[&str]) {
        match packed(stores, &build()) {
            Err(SeamError::Refused(r)) => {
                let said = r.said.unwrap();
                for word in words {
                    assert!(said.contains(word), "{said} holds no {word}");
                }
            }
            other => panic!("answered {other:?}"),
        }
    }

    /// A link of a manifest, at `path` to `target`.
    fn link(path: &str, target: &str) -> Value {
        json!({
            "modified_at": null,
            "path": path,
            "target": target,
            "unix_mode": 0o100_644,
        })
    }

    /// Two files, one that runs, an empty one and a log, written as
    /// `modified` and `unix_mode` say and named in the order given.
    fn kept_on_a_computer(store: &Path, modified: u64, unix_mode: u32, reversed: bool) {
        let mut entries: Vec<Value> = [
            ("web/dist/run.sh", "#!/bin/sh"),
            ("web/dist/site.txt", "the site"),
            ("web/dist/empty.txt", ""),
            (".moon/cache/states/web/build/stdout.log", "a log"),
        ]
        .into_iter()
        .map(|(path, text)| {
            if !text.is_empty() {
                blob_of(store, text);
            }
            let mut entry = entry(path, text);
            entry["modified_at"]["secs_since_epoch"] = json!(modified);
            entry["unix_mode"] = json!(unix_mode);
            entry["is_executable"] = json!(path.ends_with(".sh"));
            entry
        })
        .collect();
        if reversed {
            entries.reverse();
        }
        kept(store, HASH, &manifest(&entries, &[]).to_string());
    }

    /// The digest is written here, so another system, another processor or a
    /// new version of a library that packs other bytes fails.
    #[test]
    fn the_same_files_pack_to_the_same_bytes_on_every_computer() {
        for (modified, unix_mode, reversed) in
            [(1_767_225_600, 0o100_644, false), (9, 0o100_664, true)]
        {
            let (store, stores) = place();
            kept_on_a_computer(store.path(), modified, unix_mode, reversed);
            let bytes = packed(&stores, &build()).unwrap().unwrap();
            assert_eq!(
                Digest::of(&bytes).as_str(),
                "sha256:b0ffc2717f6148a882f02bd2c3dda6550d97c4d1a4e19694d29a3fb9b2cb4ba3"
            );
        }
    }

    #[test]
    fn a_packed_archive_holds_each_file_and_nothing_of_moons() {
        let (store, stores) = place();
        kept_on_a_computer(store.path(), 9, 0o100_600, false);
        let bytes = packed(&stores, &build()).unwrap().unwrap();
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(bytes.as_slice()));
        let held: Vec<(String, u32, String)> = tar
            .entries()
            .unwrap()
            .map(|entry| {
                let mut entry = entry.unwrap();
                let mut text = String::new();
                entry.read_to_string(&mut text).unwrap();
                let path = entry.path().unwrap().display().to_string();
                (path, entry.header().mode().unwrap(), text)
            })
            .collect();
        assert_eq!(
            held,
            [
                ("web/dist/empty.txt".into(), 0o644, String::new()),
                ("web/dist/run.sh".into(), 0o755, "#!/bin/sh".into()),
                ("web/dist/site.txt".into(), 0o644, "the site".into()),
            ]
        );
    }

    #[test]
    fn a_pack_refuses_a_missing_or_different_blob_naming_the_file_and_the_hash() {
        let (store, stores) = place();
        stored(store.path(), HASH, &[("web/dist/site.txt", "the site")]);
        let at = blob(store.path(), &Digest::of(b"the site"));
        fs::write(&at, "the sitE").unwrap();
        pack_is_refused(&stores, &["web/dist/site.txt", HASH, "differs"]);
        fs::remove_file(&at).unwrap();
        pack_is_refused(&stores, &["web/dist/site.txt", HASH, "is missing"]);
    }

    #[test]
    fn a_link_packs_as_the_file_it_leads_to_or_is_refused() {
        let (store, stores) = place();
        blob_of(store.path(), "the site");
        let of = |target: &str| {
            let link = link("web/dist/latest.txt", target);
            let site = entry("web/dist/site.txt", "the site");
            kept(store.path(), HASH, &manifest(&[site], &[link]).to_string());
        };
        of("web/dist/site.txt");
        let bytes = packed(&stores, &build()).unwrap().unwrap();
        let checkout = TempDir::new().unwrap();
        let outputs = checkout.path().join(super::super::report::OUTPUTS);
        fs::create_dir_all(&outputs).unwrap();
        fs::write(outputs.join(format!("{HASH}.tar.gz")), bytes).unwrap();
        archive::restore(
            checkout.path(),
            &archive::tests::entry(checkout.path(), HASH),
        )
        .unwrap();
        let latest = checkout.path().join("web/dist/latest.txt");
        assert_eq!(fs::read_to_string(latest).unwrap(), "the site");

        for target in ["web/dist", "../outside.txt", "/etc/hosts", "web/gone.txt"] {
            of(target);
            pack_is_refused(&stores, &["web/dist/latest.txt", target, HASH]);
        }
    }

    #[test]
    fn the_stores_are_read_in_order_and_a_link_to_one_is_followed() {
        let (checkout, store) = (TempDir::new().unwrap(), TempDir::new().unwrap());
        let home = TempDir::new().unwrap();
        fs::create_dir_all(home.path().join("cache")).unwrap();
        symlink(store.path(), home.path().join("cache/shared")).unwrap();
        let repository = TempDir::new().unwrap();
        let common = repository.path().join(".git");
        let stores = stores(checkout.path(), &common, Some(home.path()));
        assert_eq!(
            stores,
            [
                checkout.path().join(".moon/cache"),
                repository.path().join(".moon/cache"),
                home.path().join("cache/shared"),
            ]
        );
        // Each store written later is read before the one before it.
        for (at, name) in stores.iter().zip(["own", "base", "home"]).rev() {
            stored(at, HASH, &[(name, "the site")]);
            assert_eq!(files(&stores, &build()), Ok(Some(vec![name.into()])));
        }
        assert!(store.path().join("manifests").is_dir());
    }

    #[test]
    fn a_plain_clone_and_a_bare_repository_name_their_own_stores() {
        let clone = Path::new("/work/clone");
        assert_eq!(
            stores(clone, &clone.join(".git"), None),
            [clone.join(".moon/cache")]
        );
        assert_eq!(
            stores(
                Path::new("/work/main"),
                Path::new("/work/project.git"),
                Some(Path::new("/home/moon"))
            ),
            [
                PathBuf::from("/work/main/.moon/cache"),
                PathBuf::from("/work/project.git/.moon/cache"),
                PathBuf::from("/home/moon/cache/shared"),
            ]
        );
    }
}
