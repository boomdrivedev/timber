//! The moon build's one reader of moon's archives: the archive of a task
//! hash, `<hash>.tar.gz` in a checkout's outputs directory, read with
//! `flate2` and `tar` and never by a run of moon
//! (a-publish-runs-no-build-tool,
//! timber-reads-sluice-and-moon-and-neither-knows-timber). moon archives
//! a task that passes, holding the files the task declares at their paths
//! from the workspace's root and its own logs under `.moon/`; the task's
//! files are the archive's regular-file entries outside `.moon/`
//! (the-moon-build-reads-an-outputs-files-from-its-archive-in-the-checkout).
//! Report, left and restore read through it, and report and left read
//! moon's store by digest, through `manifest`, where there is no archive.
//!
//! Nothing is written outside the checkout: a build identity that is not a
//! task hash is refused naming it, and an archive with an entry whose path
//! is absolute or leaves the checkout is refused naming the entry, each
//! before any file is written.

use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Component, Path, PathBuf};

use flate2::read::GzDecoder;
use timber_seams::{BuildId, CacheEntry, Digest, SeamError, SeamResult, Why};

use super::report::OUTPUTS;
use super::source;

/// moon's own directory at the workspace's root, whose entries in an
/// archive are moon's logs and no task's files.
const MOON: &str = ".moon";

/// The files the archive of `build` in `checkout`'s outputs directory
/// holds outside `.moon/`, as paths from the checkout's root, sorted;
/// `None` where the directory holds no archive of `build`.
pub(super) fn files(checkout: &Path, build: &BuildId) -> SeamResult<Option<Vec<PathBuf>>> {
    let at = archive(checkout, build)?;
    let Some(file) = open(&at)? else {
        return Ok(None);
    };
    scan(&at, file).map(Some)
}

/// The files the archive of `entry`'s build in `checkout`'s outputs
/// directory holds outside `.moon/`, each written from the archive into
/// `checkout` over what is there, as `files` answers them; `None`, and
/// nothing written, where the directory holds no archive of the build. The
/// archive is read once, and refused naming both digests where its bytes are
/// not `entry`'s, so each file written is of the bytes that `entry` names. An
/// entry whose way into the checkout leads through a link is refused naming
/// it, and every entry is read before the first file is written.
pub(super) fn restore(checkout: &Path, entry: &CacheEntry) -> SeamResult<Option<Vec<PathBuf>>> {
    let at = archive(checkout, &entry.build)?;
    let bytes = match fs::read(&at) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(unreadable(&at, &e)),
    };
    let holds = Digest::of(&bytes);
    if holds != entry.digest {
        return Err(refused(format!(
            "the archive {} is {holds}, and the cache entry of its build is {}",
            at.display(),
            entry.digest
        )));
    }
    let files = scan(&at, bytes.as_slice())?;
    for file in &files {
        if let Some(link) = through_a_link(checkout, file) {
            return Err(refused(format!(
                "the archive {} holds the entry {}, which leads through the link {}",
                at.display(),
                file.display(),
                link.display()
            )));
        }
    }
    let mut tar = tar::Archive::new(GzDecoder::new(bytes.as_slice()));
    let entries = tar.entries().map_err(|e| unreadable(&at, &e))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| unreadable(&at, &e))?;
        let Some(path) = a_file(&at, &entry)? else {
            continue;
        };
        let to = checkout.join(&path);
        let mode = entry.header().mode().ok();
        write(&to, &mut entry, mode).map_err(|e| unreadable(&to, &e))?;
    }
    Ok(Some(files))
}

/// `build`, refused naming it where it is not a task hash, a non-empty
/// string of lower-case hexadecimal digits, so no build identity names a
/// path.
pub(super) fn checked(build: &BuildId) -> SeamResult<&str> {
    let hash = build.as_str();
    if hash.is_empty() || !hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(refused(format!(
            "the build identity {hash} is not a task hash"
        )));
    }
    Ok(hash)
}

/// Where the archive of `build` is in `checkout`, refused naming `build`
/// where it is not a task hash.
fn archive(checkout: &Path, build: &BuildId) -> SeamResult<PathBuf> {
    let hash = checked(build)?;
    Ok(checkout.join(OUTPUTS).join(format!("{hash}.tar.gz")))
}

/// Whether `checkout`'s outputs directory holds an archive of `build`.
pub(super) fn held(checkout: &Path, build: &BuildId) -> SeamResult<bool> {
    Ok(archive(checkout, build)?.is_file())
}

/// The archive at `at`, opened; `None` where there is none.
fn open(at: &Path) -> SeamResult<Option<File>> {
    match File::open(at) {
        Ok(file) => Ok(Some(file)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(unreadable(at, &e)),
    }
}

/// Every regular-file entry of the archive at `at` outside `.moon/`, as a
/// path from the checkout's root, sorted, once each, every entry's path
/// checked.
fn scan(at: &Path, file: impl io::Read) -> SeamResult<Vec<PathBuf>> {
    let mut tar = tar::Archive::new(GzDecoder::new(file));
    let entries = tar.entries().map_err(|e| unreadable(at, &e))?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| unreadable(at, &e))?;
        if let Some(path) = a_file(at, &entry)? {
            files.push(path);
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}

/// The path from the checkout's root of `entry`, where it is a regular
/// file outside `.moon/`; refused naming the entry where its path is
/// absolute or leaves the checkout, whatever the entry is.
fn a_file<R: io::Read>(at: &Path, entry: &tar::Entry<'_, R>) -> SeamResult<Option<PathBuf>> {
    let raw = entry.path().map_err(|e| unreadable(at, &e))?;
    let path = landing(&raw).map_err(|how| {
        refused(format!(
            "the archive {} holds the entry {}, whose path {how}",
            at.display(),
            raw.display()
        ))
    })?;
    Ok(path.filter(|_| entry.header().entry_type().is_file()))
}

/// Where the path `raw` that moon recorded lands, from the checkout's root;
/// none where it is under `.moon/` or the root itself, and how it is
/// outside the checkout where it is absolute or leaves it.
pub(super) fn landing(raw: &Path) -> Result<Option<PathBuf>, &'static str> {
    let mut path = PathBuf::new();
    for part in raw.components() {
        match part {
            Component::Normal(name) => path.push(name),
            Component::CurDir => {}
            Component::ParentDir => {
                if !path.pop() {
                    return Err("leaves the checkout");
                }
            }
            Component::RootDir | Component::Prefix(_) => return Err("is absolute"),
        }
    }
    let in_moon = path
        .components()
        .next()
        .is_some_and(|first| first.as_os_str() == MOON);
    Ok((!in_moon && !path.as_os_str().is_empty()).then_some(path))
}

/// The first of `file`'s directories in `checkout`, or `file` itself,
/// that is a link, where any is.
fn through_a_link(checkout: &Path, file: &Path) -> Option<PathBuf> {
    let mut at = checkout.to_path_buf();
    for part in file.components() {
        at.push(part);
        match fs::symlink_metadata(&at) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return (at.as_path() != checkout.join(file)).then(|| at.clone());
            }
            Ok(_) => {}
            Err(_) => return None,
        }
    }
    None
}

/// `from`'s bytes written at `to` over what is there, a link there
/// replaced and not followed, with `mode`'s permissions where the entry
/// gave them.
fn write(to: &Path, from: &mut impl io::Read, mode: Option<u32>) -> io::Result<()> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    match fs::symlink_metadata(to) {
        Ok(meta) if !meta.is_dir() => fs::remove_file(to)?,
        _ => {}
    }
    let mut file = File::create(to)?;
    io::copy(from, &mut file)?;
    if let Some(mode) = mode {
        fs::set_permissions(to, fs::Permissions::from_mode(mode & 0o777))?;
    }
    Ok(())
}

pub(super) fn refused(said: String) -> SeamError {
    SeamError::refused(&source(), Why::Said, Some(said))
}

pub(super) fn unreadable(at: &Path, e: &io::Error) -> SeamError {
    SeamError::unreadable(&source(), at.display().to_string(), Some(e.to_string()))
}

#[cfg(test)]
pub(super) mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use flate2::write::GzEncoder;
    use flate2::Compression;
    use tempfile::TempDir;
    use timber_seams::{BuildId, CacheEntry, Digest, SeamError};

    use super::super::report::OUTPUTS;
    use super::{files, restore};

    /// The archive of `hash` written in `checkout`'s outputs directory, as
    /// moon writes one: a gzipped tar of `entries`, each a path and its
    /// bytes, a path ending `/` a directory. A path is written as it is
    /// given, so a test can write one that leaves the checkout.
    pub(in crate::profiles::build::moon) fn archived(
        checkout: &Path,
        hash: &str,
        entries: &[(&str, &[u8])],
    ) -> PathBuf {
        let outputs = checkout.join(OUTPUTS);
        fs::create_dir_all(&outputs).unwrap();
        let at = outputs.join(format!("{hash}.tar.gz"));
        let gz = GzEncoder::new(fs::File::create(&at).unwrap(), Compression::default());
        let mut tar = tar::Builder::new(gz);
        for (path, bytes) in entries {
            let mut header = tar::Header::new_old();
            let name = path.as_bytes();
            header.as_old_mut().name[..name.len()].copy_from_slice(name);
            if path.ends_with('/') {
                header.set_entry_type(tar::EntryType::Directory);
                header.set_mode(0o755);
                header.set_size(0);
            } else {
                header.set_entry_type(tar::EntryType::Regular);
                header.set_mode(0o644);
                header.set_size(bytes.len() as u64);
            }
            header.set_cksum();
            tar.append(&header, *bytes).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
        at
    }

    /// The cache entry of `hash`, whose bytes are those of its archive in
    /// `checkout`'s outputs directory, or none where that holds no archive.
    pub(in crate::profiles::build::moon) fn entry(checkout: &Path, hash: &str) -> CacheEntry {
        let at = checkout.join(OUTPUTS).join(format!("{hash}.tar.gz"));
        CacheEntry {
            build: BuildId::new(hash),
            digest: Digest::of(&fs::read(at).unwrap_or_default()),
        }
    }

    const HASH: &str = "2d0b92021fe57b605be7";

    fn build(hash: &str) -> BuildId {
        BuildId::new(hash)
    }

    /// Every file under `root`, outside its `.moon/`, as a path from
    /// `root`, sorted.
    fn written(root: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut dirs = vec![root.to_path_buf()];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.starts_with(root.join(".moon")) {
                    continue;
                }
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    found.push(path.strip_prefix(root).unwrap().to_path_buf());
                }
            }
        }
        found.sort();
        found
    }

    #[test]
    fn an_archives_files_are_its_entries_outside_moon() {
        let checkout = TempDir::new().unwrap();
        archived(
            checkout.path(),
            HASH,
            &[
                ("web/", b""),
                ("web/dist/site.txt", b"the site"),
                ("./web/dist/more.txt", b"more"),
                (".moon/cache/states/web/build/stdout.log", b"a log"),
            ],
        );
        let named = vec![
            PathBuf::from("web/dist/more.txt"),
            PathBuf::from("web/dist/site.txt"),
        ];
        assert_eq!(
            files(checkout.path(), &build(HASH)),
            Ok(Some(named.clone()))
        );
        assert_eq!(written(checkout.path()), Vec::<PathBuf>::new());

        fs::create_dir_all(checkout.path().join("web/dist")).unwrap();
        fs::write(checkout.path().join("web/dist/site.txt"), "an older site").unwrap();
        assert_eq!(
            restore(checkout.path(), &entry(checkout.path(), HASH)),
            Ok(Some(named.clone()))
        );
        assert_eq!(written(checkout.path()), named);
        assert_eq!(
            fs::read_to_string(checkout.path().join("web/dist/site.txt")).unwrap(),
            "the site"
        );
        assert!(!checkout.path().join(".moon/cache/states").exists());
    }

    #[test]
    fn an_archive_of_other_bytes_than_the_entrys_is_refused_and_writes_nothing() {
        let checkout = TempDir::new().unwrap();
        archived(checkout.path(), HASH, &[("web/dist/site.txt", b"checked")]);
        let checked = entry(checkout.path(), HASH);
        let at = archived(checkout.path(), HASH, &[("web/dist/site.txt", b"built")]);
        let built = entry(checkout.path(), HASH);
        match restore(checkout.path(), &checked) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.said,
                Some(format!(
                    "the archive {} is {}, and the cache entry of its build is {}",
                    at.display(),
                    built.digest,
                    checked.digest
                ))
            ),
            other => panic!("answered {other:?}"),
        }
        assert_eq!(written(checkout.path()), Vec::<PathBuf>::new());
    }

    #[test]
    fn no_archive_of_the_hash_answers_none() {
        let checkout = TempDir::new().unwrap();
        assert_eq!(files(checkout.path(), &build(HASH)), Ok(None));
        archived(
            checkout.path(),
            "b7e1",
            &[("web/dist/site.txt", b"the site")],
        );
        assert_eq!(files(checkout.path(), &build(HASH)), Ok(None));
        assert_eq!(
            restore(checkout.path(), &entry(checkout.path(), HASH)),
            Ok(None)
        );
        assert_eq!(written(checkout.path()), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_build_identity_with_a_path_in_it_is_refused_and_writes_nothing() {
        let checkout = TempDir::new().unwrap();
        let outputs = checkout.path().join(OUTPUTS);
        archived(checkout.path(), HASH, &[("web/dist/site.txt", b"the site")]);
        fs::copy(
            outputs.join(format!("{HASH}.tar.gz")),
            checkout.path().join(".moon/cache/escape.tar.gz"),
        )
        .unwrap();
        for named in ["../escape", "", "B7E1", "b7e1/../b7e1"] {
            for answer in [
                files(checkout.path(), &build(named)),
                restore(checkout.path(), &entry(checkout.path(), named)),
            ] {
                match answer {
                    Err(SeamError::Refused(r)) => assert!(
                        r.said.as_deref().is_some_and(
                            |s| s.contains(&format!("the build identity {named} is not"))
                        ),
                        "{r:?}"
                    ),
                    other => panic!("{named} answered {other:?}"),
                }
            }
        }
        assert_eq!(written(checkout.path()), Vec::<PathBuf>::new());
    }

    #[test]
    fn an_entry_that_leaves_the_checkout_is_refused_and_writes_nothing() {
        let root = TempDir::new().unwrap();
        let checkout = root.path().join("checkout");
        fs::create_dir_all(&checkout).unwrap();
        for path in ["../outside.txt", "web/../../outside.txt", "/outside.txt"] {
            archived(
                &checkout,
                HASH,
                &[("web/dist/site.txt", b"the site"), (path, b"outside")],
            );
            for answer in [
                files(&checkout, &build(HASH)),
                restore(&checkout, &entry(&checkout, HASH)),
            ] {
                match answer {
                    Err(SeamError::Refused(r)) => assert!(
                        r.said
                            .as_deref()
                            .is_some_and(|s| s.contains(&format!("the entry {path},"))),
                        "{r:?}"
                    ),
                    other => panic!("{path} answered {other:?}"),
                }
            }
            assert_eq!(written(&checkout), Vec::<PathBuf>::new());
            assert!(!root.path().join("outside.txt").exists());
        }

        let away = TempDir::new().unwrap();
        std::os::unix::fs::symlink(away.path(), checkout.join("web")).unwrap();
        archived(&checkout, HASH, &[("web/dist/site.txt", b"the site")]);
        match restore(&checkout, &entry(&checkout, HASH)) {
            Err(SeamError::Refused(r)) => assert!(
                r.said
                    .as_deref()
                    .is_some_and(|s| s.contains("the entry web/dist/site.txt")),
                "{r:?}"
            ),
            other => panic!("answered {other:?}"),
        }
        assert_eq!(written(away.path()), Vec::<PathBuf>::new());
    }

    #[test]
    fn an_archive_that_is_no_gzip_is_unreadable_naming_it() {
        let checkout = TempDir::new().unwrap();
        let outputs = checkout.path().join(OUTPUTS);
        fs::create_dir_all(&outputs).unwrap();
        let at = outputs.join(format!("{HASH}.tar.gz"));
        fs::write(&at, "not a gzipped tar").unwrap();
        for answer in [
            files(checkout.path(), &build(HASH)),
            restore(checkout.path(), &entry(checkout.path(), HASH)),
        ] {
            match answer {
                Err(SeamError::Unreadable(u)) => {
                    assert_eq!(u.what, at.display().to_string());
                    assert!(u.said.is_some(), "{u:?}");
                }
                other => panic!("answered {other:?}"),
            }
        }
        assert_eq!(written(checkout.path()), Vec::<PathBuf>::new());
    }
}
