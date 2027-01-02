//! The store seam's profiles, the binding of the one the host's
//! `[store]` names, and the opener of the one a version's record names
//! ([`recorded`]).

pub mod layout;
mod oci;
pub mod recorded;
pub mod registry;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use timber_seams::{
    BuildId, Digest, Ecosystem, EcosystemName, Envelope, Held, Manifest, Name, Pushed, Put,
    RepositoryName, Seam, SeamError, SeamResult, Source, Store, Version,
};

use crate::bindings::{self, Table};
use layout::Layout;
use registry::{Attached, Hosted, Registry};

/// How each registry a binding builds signs in: through the host's Docker
/// configuration, as the default signs in, or, at the host of the
/// cloud's own registry, as the job, with its identity token for
/// the cloud's origin, or as the attached host, with its registry statement
/// (docker-credential-timber-signs-in-to-the-clouds-registry,
/// a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
#[derive(Clone, Debug, Default)]
pub struct SignIn {
    hosted: Option<Hosted>,
    attached: Option<Attached>,
    run: Option<PathBuf>,
}

impl SignIn {
    /// The sign-in as the job or the host at `hosted`'s host, and through the host's
    /// Docker configuration at every other.
    pub fn hosted(hosted: Hosted) -> SignIn {
        SignIn {
            hosted: Some(hosted),
            ..SignIn::default()
        }
    }

    /// [`SignIn::hosted`] at `own`, the cloud's own registry, where there is
    /// one, and through the host's Docker configuration everywhere otherwise.
    pub fn at_own(own: Option<Hosted>) -> SignIn {
        own.map(SignIn::hosted).unwrap_or_default()
    }

    /// The sign-in of a reader on an attached host: as the host where a
    /// registry asks for a sign-in at the cloud and is the cloud's own, and
    /// through the host's Docker configuration at every other.
    pub fn attached_host(attached: Attached) -> SignIn {
        SignIn {
            attached: Some(attached),
            ..SignIn::default()
        }
    }

    /// The sign-in of a run's push, at every registry with the login that
    /// the Docker configuration in `folder` itself holds for its host, and
    /// with no other (a-run-ends-with-the-push-of-its-cache-entries).
    pub fn of_a_run(folder: PathBuf) -> SignIn {
        SignIn {
            run: Some(folder),
            ..SignIn::default()
        }
    }

    /// The folder of the Docker configuration that a run gives its push.
    pub fn run(&self) -> Option<&Path> {
        self.run.as_deref()
    }

    /// The sign-in of a reader on an attached host, where it is one.
    pub fn attached(&self) -> Option<&Attached> {
        self.attached.as_ref()
    }

    /// The job's or the host's sign-in at `host`, where it is the hosted registry's
    /// host; none at any other.
    pub fn at(&self, host: &str) -> Option<&Hosted> {
        self.hosted.as_ref().filter(|hosted| hosted.is_at(host))
    }
}

/// When a store's reads end, where they have an end: each request to a
/// registry, each run of a credential helper and each file of a layout is
/// ended by it, and none begins after it, so a read that is given up leaves
/// nothing running.
#[derive(Clone, Copy, Debug, Default)]
pub struct End(Option<Instant>);

impl End {
    /// The end that comes `limit` from now.
    pub fn after(limit: Duration) -> End {
        End(Some(Instant::now() + limit))
    }

    /// The time left until it, none where the reads have no end; an error
    /// of the kind `TimedOut` once it is over.
    fn left(self) -> std::io::Result<Option<Duration>> {
        let left = |until: Instant| until.saturating_duration_since(Instant::now());
        match self.0.map(left) {
            Some(Duration::ZERO) => Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "its time was over",
            )),
            left => Ok(left),
        }
    }
}

/// The keys of `[store]`, one per profile.
const KEYS: [&str; 2] = ["layout", "registry"];

/// Where the given layout is, under the user's data directory.
pub const GIVEN_LAYOUT: &str = "timber/layout";

/// The store a host binds where its file at `file` names no `[store]`
/// (the-host-binds-its-seams-in-one-file): the layout at
/// [`GIVEN_LAYOUT`] under the user's data directory, `xdg_data_home`
/// where it is set and not empty and `.local/share` under `home`
/// otherwise, as a `[store] layout` table the file left out, so it is
/// bound, named and made exactly as a written one is. Absent naming
/// both variables where neither is set, since no given layout can be
/// placed; nothing is read.
pub fn given(file: &Path, xdg_data_home: Option<&OsStr>, home: Option<&Path>) -> SeamResult<Table> {
    let data = bindings::data(xdg_data_home, home).ok_or_else(|| {
        SeamError::absent(
            &bindings::source(file),
            format!(
                "binding of the store: neither XDG_DATA_HOME nor HOME is set to place \
                 {GIVEN_LAYOUT}"
            ),
        )
    })?;
    let layout = data.join(GIVEN_LAYOUT);
    let text = layout.to_str().ok_or_else(|| {
        bindings::unreadable(
            file,
            Some("[store] layout (given)"),
            format!("{} is not a path in UTF-8", layout.display()),
        )
    })?;
    Ok(Table::given(file, "store", "layout", text.into()))
}

/// The store `[store]` names (the-host-binds-its-seams-in-one-file):
/// `layout`, the OCI layout at its path, made there when `make` and the
/// path is missing, an empty directory or a layout half made, as a
/// publish's is the first time, at the first operation asked of it and
/// never at its binding, so a publish refused before it asks the store
/// anything leaves nothing behind
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// publish-refuses-a-revision-that-has-not-landed); and opened otherwise,
/// one that nobody has made read as a layout that holds nothing, and one
/// that is there and cannot be read unreadable
/// (absent-refused-and-unreadable-are-three-answers); `registry`, the registry and the root it names,
/// `<host>/<root>`, which no binding makes, whatever `make`, bound for
/// `repository`, the checkout's as the binding answered it, whose own
/// repository under the root holds its versions, channels and cache
/// entries, and which a layout ignores
/// (one-serving-process-answers-a-host), signed in as `sign_in` says;
/// unreadable naming any other key.
pub fn bind(
    table: &Table,
    make: bool,
    repository: SeamResult<RepositoryName>,
    sign_in: &SignIn,
) -> SeamResult<Box<dyn Store>> {
    bind_for(table, make, None, false, repository, sign_in)
}

/// The store `[store]` names as [`bind`] binds it, bound for the build
/// profile `build`, whose cache repository under the repository's own on
/// a registry holds each cache entry, and, where `push`, putting bytes
/// there too and nothing in the repository's own, since a push writes
/// cache entries alone
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks,
/// only-the-gate-accepts-or-promotes). A registry is bound for
/// `repository` all the same where the binding answered it absent or
/// unreadable, that answer kept for every write and every name of the
/// repository's own spaces. A layout holds every name as written,
/// whatever it is bound for. A registry signs in as `sign_in` says: as
/// the job or the attached host at the cloud's own registry's host, and
/// through the host's Docker configuration at every other.
pub fn bind_for(
    table: &Table,
    make: bool,
    build: Option<&str>,
    push: bool,
    repository: SeamResult<RepositoryName>,
    sign_in: &SignIn,
) -> SeamResult<Box<dyn Store>> {
    match table.key() {
        "layout" => {
            let path = table.path()?;
            if make && Layout::is_unmade(&path) {
                return Ok(Box::new(Unmade {
                    path,
                    layout: OnceLock::new(),
                }));
            }
            if !make && Layout::is_nothing(&path) {
                return Ok(Box::new(Nothing { path }));
            }
            Ok(Box::new(Layout::open(&path)?))
        }
        "registry" => {
            let registry = registry(table)?
                .for_repository(repository)
                .signing_in(sign_in);
            Ok(Box::new(registry.bound_for_any(build, push)?))
        }
        _ => Err(table.unknown(&KEYS)),
    }
}

/// That the layout `[store]` names is there, unreadable in the opening's
/// words where it is not; a registry is asked nothing. A rebuild asks it, since
/// it writes the drive's record from what the store holds, and one from a store
/// that is gone would say that nothing was published.
pub fn is_there(table: &Table) -> SeamResult<()> {
    match table.key() {
        "layout" => Layout::open(table.path()?).map(|_| ()),
        _ => Ok(()),
    }
}

/// The store `[store]` names as [`bind_for`] opens it for the build profile
/// `build`, never made and put to by no push, a registry signing in as
/// `sign_in` says, and each read of it over by `end`.
fn opened(
    table: &Table,
    build: Option<&str>,
    repository: SeamResult<RepositoryName>,
    sign_in: &SignIn,
    end: End,
) -> SeamResult<Box<dyn Store>> {
    match table.key() {
        "layout" => Ok(Box::new(Layout::open(table.path()?)?.ending(end))),
        "registry" => {
            let registry = registry(table)?
                .for_repository(repository)
                .signing_in(sign_in)
                .ending(end);
            Ok(Box::new(registry.bound_for_any(build, false)?))
        }
        _ => Err(table.unknown(&KEYS)),
    }
}

/// The store `[store]` names bound for `from`, a root the repository left
/// for `to`: on a registry, the same registry and root bound for `from`
/// and carrying to `to`, so it reads and writes past a mark naming `to`
/// and is refused naming any other, its cache that of the build profile
/// `build`, signed in as `sign_in` says; absent
/// naming the table for a layout, which places no name by repository, and
/// unreadable naming any other key.
pub fn left(
    table: &Table,
    from: &RepositoryName,
    to: &RepositoryName,
    build: &str,
    sign_in: &SignIn,
) -> SeamResult<Box<dyn Store>> {
    match table.key() {
        "layout" => Err(table.absent(format!(
            "root left {from}: a layout places no name by repository"
        ))),
        "registry" => Ok(Box::new(
            registry(table)?
                .for_repository(Ok(from.clone()))
                .carrying_to(to.clone())
                .signing_in(sign_in)
                .bound_for_any(Some(build), false)?,
        )),
        _ => Err(table.unknown(&KEYS)),
    }
}

/// The store as the host's file names it, which the record keeps
/// (the-host-binds-its-seams-in-one-file): its key, and the layout's
/// path with `~/` expanded or the registry's host and root; nothing is
/// read or made.
pub fn named(table: &Table) -> SeamResult<Source> {
    let at = match table.key() {
        "layout" => table.path()?.display().to_string(),
        "registry" => registry(table)?.repository().to_string(),
        _ => return Err(table.unknown(&KEYS)),
    };
    Ok(Source::new(Seam::Store, format!("{} {at}", table.key())))
}

/// The registry `[store] registry` names by its host and root, bound for
/// no repository; unreadable naming the file, the key and the value when
/// it names none. The file names no credential: the host's Docker
/// configuration holds it (timber-keeps-no-credential).
fn registry(table: &Table) -> SeamResult<Registry> {
    let text = table.value().as_str().ok_or_else(|| {
        table.unreadable(format!(
            "{} is not a registry's host and root in a string",
            table.value()
        ))
    })?;
    Registry::new(text).map_err(|not| match not {
        SeamError::Refused(r) => table.unreadable(r.said.unwrap_or_else(|| r.why.to_string())),
        other => other,
    })
}

/// A layout a publish or a push makes at `path`, not made when it was
/// bound, at the first operation asked of it: made there where it is still
/// not made, and opened where another binding of it, or another process,
/// made it first.
struct Unmade {
    path: PathBuf,
    layout: OnceLock<SeamResult<Layout>>,
}

impl Unmade {
    fn layout(&self) -> SeamResult<&Layout> {
        self.layout
            .get_or_init(|| Layout::create(&self.path))
            .as_ref()
            .map_err(Clone::clone)
    }
}

impl Store for Unmade {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.layout()?.put_bytes(bytes)
    }

    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.layout()?.put_artifact(manifest)
    }

    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.layout()?.put_copy(manifest, digest)
    }

    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.layout()?.attach(subject, attestation)
    }

    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.layout()?.claims_of(digest)
    }

    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.layout()?.name(name, to, expected)
    }

    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.layout()?.resolve(name)
    }

    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.layout()?.read(digest)
    }

    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.layout()?.bytes_of(digest)
    }

    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        self.layout()?.versions(ecosystem, name)
    }

    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        self.layout()?.cache_entries()
    }

    fn remove_cache_entry(&self, build: &BuildId, listed: &Pushed) -> SeamResult<()> {
        self.layout()?.remove_cache_entry(build, listed)
    }
}

/// The layout at `path`, which nobody had made when a command that makes none
/// bound it: read as a layout that holds nothing until one is made there, and
/// then as it is. A write is unreadable in the opening's words, and makes none
/// (absent-refused-and-unreadable-are-three-answers).
struct Nothing {
    path: PathBuf,
}

impl Nothing {
    /// The layout, where one is made by now; none where nothing is there still.
    fn made(&self) -> SeamResult<Option<Layout>> {
        match Layout::is_nothing(&self.path) {
            true => Ok(None),
            false => Layout::open(&self.path).map(Some),
        }
    }

    /// What `read` answers of the layout, and absent naming `what` where nobody
    /// has made it.
    fn held<T>(
        &self,
        what: impl std::fmt::Display,
        read: impl FnOnce(&Layout) -> SeamResult<T>,
    ) -> SeamResult<T> {
        match self.made()? {
            Some(layout) => read(&layout),
            None => Err(SeamError::absent(
                &Source::new(Seam::Store, format!("OCI layout {}", self.path.display())),
                format!("{what}: nothing was published to it yet"),
            )),
        }
    }
}

impl Store for Nothing {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        Layout::open(&self.path)?.put_bytes(bytes)
    }

    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        Layout::open(&self.path)?.put_artifact(manifest)
    }

    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        Layout::open(&self.path)?.put_copy(manifest, digest)
    }

    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        Layout::open(&self.path)?.attach(subject, attestation)
    }

    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.held(digest, |layout| layout.claims_of(digest))
    }

    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        Layout::open(&self.path)?.name(name, to, expected)
    }

    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.held(format!("name {name}"), |layout| layout.resolve(name))
    }

    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.held(digest, |layout| layout.read(digest))
    }

    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.held(digest, |layout| layout.bytes_of(digest))
    }

    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        self.made()?
            .map_or(Ok(Vec::new()), |layout| layout.versions(ecosystem, name))
    }

    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        self.made()?
            .map_or(Ok(Vec::new()), |layout| layout.cache_entries())
    }

    fn remove_cache_entry(&self, build: &BuildId, listed: &Pushed) -> SeamResult<()> {
        self.held(format!("cache entry {build}"), |layout| {
            layout.remove_cache_entry(build, listed)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> PathBuf {
        PathBuf::from("/config/timber/config.toml")
    }

    #[test]
    fn the_given_layout_is_under_the_data_directory_or_the_home() {
        let home = Path::new("/home/a");
        for (xdg, layout) in [
            (Some(OsStr::new("/data")), "/data/timber/layout"),
            (Some(OsStr::new("")), "/home/a/.local/share/timber/layout"),
            (None, "/home/a/.local/share/timber/layout"),
        ] {
            let table = given(&file(), xdg, Some(home)).unwrap();
            assert_eq!(table.key(), "layout");
            assert_eq!(table.path(), Ok(PathBuf::from(layout)));
            assert_eq!(
                named(&table),
                Ok(Source::new(Seam::Store, format!("layout {layout}")))
            );
        }
        let table = given(&file(), Some(OsStr::new("/data")), None).unwrap();
        assert_eq!(table.path(), Ok(PathBuf::from("/data/timber/layout")));
    }

    #[test]
    fn a_publishs_layout_is_made_at_its_first_operation_and_never_at_its_binding() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("data/timber/layout");
        let text = path.to_str().unwrap();
        let table = Table::given(&file(), "store", "layout", text.into());
        let unnamed = || {
            Err(SeamError::absent(
                &Source::new(Seam::Store, "test"),
                "repository",
            ))
        };
        let store = bind(&table, true, unnamed(), &SignIn::default()).unwrap();
        let cache = bind(&table, true, unnamed(), &SignIn::default()).unwrap();
        assert!(!path.exists(), "binding made {}", path.display());
        assert!(matches!(
            cache.resolve(&Name::new("v0.1.0")),
            Err(SeamError::Absent(_))
        ));
        assert!(
            path.join("oci-layout").is_file(),
            "the first operation made no layout"
        );
        let put = store.put_bytes(b"abc").unwrap();
        assert_eq!(cache.read(&put.digest), Ok(Held::Bytes(b"abc".to_vec())));
        assert!(bind(&table, false, unnamed(), &SignIn::default()).is_ok());
    }

    /// The layout is made at the first operation, and then answers as one
    /// that was made does.
    #[test]
    fn bytes_of_a_layout_not_made_are_answered_once_it_is() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = Unmade {
            path: dir.path().join("layout"),
            layout: OnceLock::new(),
        };
        let digest = Digest::of(b"abc");
        assert_eq!(
            store.bytes_of(&digest),
            Layout::open(&store.path).unwrap().bytes_of(&digest)
        );
        store.put_bytes(b"abc").unwrap();
        assert_eq!(store.bytes_of(&digest), Ok(b"abc".to_vec()));
    }

    /// A layout that nobody has made holds nothing, whether its folder is not
    /// there or empty, and is read as it is once a publish makes it. A write
    /// makes none.
    #[test]
    fn a_layout_that_nobody_has_made_holds_nothing_and_no_read_makes_it() {
        let dir = tempfile::TempDir::new().unwrap();
        let empty = dir.path().join("empty");
        std::fs::create_dir(&empty).unwrap();
        for path in [dir.path().join("data/timber/layout"), empty.clone()] {
            let store = reading(&path).unwrap();
            let digest = Digest::of(b"abc");
            for read in [
                store.resolve(&Name::new("v0.1.0")).map(|_| ()),
                store.claims_of(&digest).map(|_| ()),
                store.read(&digest).map(|_| ()),
                store.bytes_of(&digest).map(|_| ()),
            ] {
                assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");
            }
            assert_eq!(store.cache_entries(), Ok(Vec::new()));
            assert!(matches!(
                store.put_bytes(b"abc"),
                Err(SeamError::Unreadable(_))
            ));
            assert!(!path.join("oci-layout").exists(), "{}", path.display());
            Layout::create(&path).unwrap().put_bytes(b"abc").unwrap();
            assert_eq!(store.bytes_of(&digest), Ok(b"abc".to_vec()));
        }
    }

    /// Something is there in each: a layout half made, a folder of another
    /// hand, a file, and a link to a folder that is gone.
    #[test]
    fn a_layout_that_is_there_and_is_none_is_unreadable() {
        let dir = tempfile::TempDir::new().unwrap();
        let at = |name: &str| dir.path().join(name);
        std::fs::create_dir_all(at("half/blobs/sha256")).unwrap();
        std::fs::create_dir(at("other")).unwrap();
        std::fs::write(at("other/notes.txt"), "a person's").unwrap();
        std::fs::write(at("file"), "a person's").unwrap();
        std::os::unix::fs::symlink(at("gone"), at("link")).unwrap();
        for name in [
            "half",
            "other",
            "file",
            "file/layout",
            "link",
            "link/layout",
        ] {
            let not = reading(&at(name)).err();
            assert!(
                matches!(not, Some(SeamError::Unreadable(_))),
                "{name}: {not:?}"
            );
        }
    }

    fn reading(path: &Path) -> SeamResult<Box<dyn Store>> {
        let table = Table::given(&file(), "store", "layout", path.to_str().unwrap().into());
        let unnamed = Err(SeamError::absent(
            &Source::new(Seam::Store, "test"),
            "repository",
        ));
        bind(&table, false, unnamed, &SignIn::default())
    }

    #[test]
    fn a_publish_that_finds_a_layout_half_made_by_another_finishes_it() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("layout");
        std::fs::create_dir_all(path.join("blobs/sha256")).unwrap();
        let table = Table::given(&file(), "store", "layout", path.to_str().unwrap().into());
        let unnamed = || {
            Err(SeamError::absent(
                &Source::new(Seam::Store, "test"),
                "repository",
            ))
        };
        assert!(
            bind(&table, false, unnamed(), &SignIn::default()).is_err(),
            "a read made it"
        );
        let store =
            bind(&table, true, unnamed(), &SignIn::default()).expect("bound while half made");
        store.put_bytes(b"abc").expect("made whole and written");
        assert!(bind(&table, false, unnamed(), &SignIn::default()).is_ok());
    }

    #[test]
    fn with_neither_the_data_directory_nor_the_home_the_given_layout_is_absent() {
        assert_eq!(
            given(&file(), None, None),
            Err(SeamError::absent(
                &Source::host(file()),
                "binding of the store: neither XDG_DATA_HOME nor HOME is set to place \
                 timber/layout"
            ))
        );
        assert!(given(&file(), Some(OsStr::new("")), None).is_err());
    }
}
