//! The store seam over an OCI registry, spoken to over the distribution
//! protocol (the-owners-oci-registry-is-the-store): bytes as blobs, an
//! artifact or an index as a manifest put by its own digest in the bytes
//! the layout writes, an attestation as a referrer of its subject, and a
//! name as a tag, at bytes through a cache manifest of its own, naming the
//! name and the moment the store put it by the store's clock
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed). A
//! blob goes in one request, whatever its size, unless the registry names a
//! largest part that it exceeds as it opens the upload, and then by the
//! protocol's chunked upload, in parts, or not at all where that largest
//! part is under 1 MiB
//! (timber-sends-a-file-over-64-mib-to-a-registry-in-parts).
//!
//! The host names a registry and a root, `<host>[:<port>]/<root>`, and
//! every name of the store is a tag of a repository under the root
//! (each-repository-keeps-its-own-root-in-the-store). The store is bound
//! for one repository, the checkout's, whose own repository is
//! `<root>/<owner>/<name>`, the owner and name its landing's remote gives,
//! lowercased (one-serving-process-answers-a-host,
//! an-artifacts-name-points-at-its-versions-index). Four spaces hang
//! under the root: a declared component's versions and channels, tags of
//! the component's repository under the repository's own; each cache
//! entry, a tag of its build profile's cache repository, `cache/<build>`
//! under the repository's own; each artifact's name, a tag of
//! `<root>/artifact/<ecosystem>/<name>`, one space for the whole store and
//! under no repository's own; and each kept public package's upstream
//! name, a tag of `<root>/upstream/<ecosystem>/<name>`, a space of its own
//! under no repository's own, which holds the package's one artifact, its
//! blobs and its claims before the tag is put
//! (timber-reads-public-packages-through-a-pull-through-cache). The
//! repository's own holds the undeclared component's versions and
//! channels, and what a publish or a fetch writes before any name reaches
//! it. A store bound for no repository answers every write, and every name
//! of the repository's own spaces, as its binding answered the repository,
//! and reads the artifact and upstream spaces as any store does.
//!
//! The bound build profile's cache repository, and after it `cache/runs`,
//! the signed results' own, are listed and their entries removed one by one
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed): each
//! tag's cache manifest read for the bytes it names and the moment it was
//! put, none where it carries none. A removal reads the tag's cache manifest
//! right before, holds it to the bytes and the moment that were listed, and
//! deletes that manifest by its own digest, which takes every tag at it. A
//! later push writes another manifest, so a removal takes nothing of one;
//! the name alone goes, and the bytes stay for the registry to collect once
//! nothing names them. Nothing outside these two repositories is listed or
//! deleted, nor any untagged manifest, nor a tag at any other manifest; the
//! listing and the removal read no mark and ask nothing of the repository's
//! own, cache entries being no history
//! (the-registry-store-on-githubs-registry-asks-to-pull-and-push,
//! a-moved-repositorys-first-publish-carries-its-history).
//!
//! GitHub's registry documents no delete through the distribution
//! protocol, so on `ghcr.io` the cache manifest is deleted through
//! GitHub's REST API, the one service beside the registry this profile
//! speaks to, and no code outside it names
//! (the-core-names-no-outside-system): the root's namespace read once as
//! an organization's or a user's, the versions of the package that the
//! repository is read page by page for the one the cache manifest's digest
//! names, and that version deleted by its id, with the token the host's
//! Docker credential for the registry holds, reached at use
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
//! timber-keeps-no-credential;
//! the-registry-store-checks-a-tag-before-and-after-its-put). The listing
//! stays on the distribution protocol, which GitHub's registry serves
//! (the-registry-store-on-githubs-registry-asks-to-pull-and-push).
//!
//! A root the repository left holds the mark `moved` in its own, at bytes
//! naming the root its history moved to
//! (a-moved-repositorys-first-publish-carries-its-history). The store
//! reads the mark once in its life, at its first operation reaching the
//! repository's own, its components' or its cache repositories, and where
//! it names another root every such operation is refused naming the
//! repository the store is bound for and where it moved, with nothing
//! written; the artifact space is read as before. A store carrying a
//! history to a root reads past a mark naming that root alone. A push's
//! store reads no mark and writes its cache entries at a root left as at
//! any root: the mark guards history, and cache entries are none
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
//!
//! A run's signed result is in the repository `cache/runs` under the
//! repository's own, whatever build profile is bound, as the tag that its
//! name says, `sha256-` and the hex of its bytes' digest. A referrers tag has
//! that shape too, which no other name may take; the repository holds no
//! attestation, so there the tag is only ever a result's, and a tag of any
//! other shape is listed unreadable and never removed. No build profile is
//! named `runs`.
//!
//! The store never makes a repository. A loopback host is spoken to over
//! plain HTTP, as Docker speaks to one, and every other over HTTPS. A
//! login goes to the registry's own host and to a realm that this host
//! names, and an upload to another host is sent the bytes alone. A
//! digest or name the registry does not hold is absent; a registry that
//! refuses is refused in its own words; one that cannot be reached, or
//! answers what cannot be read, or fails with a 5xx, is unreadable in the
//! client's or the registry's words
//! (absent-refused-and-unreadable-are-three-answers).

mod client;
pub mod helper;
mod hosted;
mod login;
mod parts;
mod tag;

#[cfg(test)]
pub(crate) use client::tests::under_docker_config;
#[cfg(test)]
pub(crate) use hosted::stand_ins;

#[cfg(test)]
pub(crate) mod served;
#[cfg(test)]
pub(crate) mod stub;

use std::cell::{OnceCell, RefCell};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde::Deserialize;
use timber_seams::{
    cache_name, moved_name, BuildId, Digest, Ecosystem, EcosystemName, Envelope, Held, Manifest,
    MovedTo, Name, Pushed, Put, RepositoryName, Seam, SeamError, SeamResult, Source, Store,
    Version, Why, REPOSITORY_COMPONENT, RUNS,
};
use ureq::http::{Method, StatusCode};

use super::oci::{
    self, Descriptor, Naming, Referrers, EMPTY_JSON, IMAGE_INDEX, IMAGE_MANIFEST, OCTETS,
};
use super::{End, SignIn};
use client::{encoded, Address, Answered, Client};
pub use hosted::{Asks, Attached, Hosted};
use parts::Length;

/// What a cache entry's name begins with, and the space of repositories
/// under the repository's own its entries are held in, one per build
/// profile.
const CACHE_SPACE: &str = "cache";

/// The repository beside the build profiles' own that the signed results of
/// runs are in, so no build profile has this name.
const RUNS_SPACE: &str = "runs";

/// What [`RUNS_SPACE`]'s repository holds, as a refusal names it.
const RESULTS: &str = "the signed results of runs";

/// What a manifest request accepts: timber's two manifest types.
const MANIFESTS: &str = "application/vnd.oci.image.manifest.v1+json, \
                         application/vnd.oci.image.index.v1+json";

/// How long name reads a tag again while it answers the place it was
/// moved from, and attach merges a referrers tag again while another
/// writer puts over it: a registry may answer a tag's former digest for
/// seconds after the put, ECR for over ten
/// (the-registry-store-checks-a-tag-before-and-after-its-put).
const BOUND: Duration = Duration::from_secs(30);

/// The wait before a tag is read again the first time; each wait after
/// is twice the one before.
const FIRST_WAIT: Duration = Duration::from_millis(250);

/// A store held under one root of an OCI registry, bound for one
/// repository. Every answer names the store seam and the registry and
/// root.
pub struct Registry {
    repository: String,
    host: String,
    root: String,
    own: SeamResult<String>,
    origin: String,
    base: String,
    source: Source,
    client: Client,
    hook: Option<Box<dyn Fn(&str)>>,
    bound: Duration,
    build: Option<String>,
    push: bool,
    mounts: RefCell<Vec<(String, bool)>>,
    reached: RefCell<Vec<(Digest, String)>>,
    named_for: Option<RepositoryName>,
    carrying: Option<RepositoryName>,
    mark: RefCell<Option<SeamResult<()>>>,
    clock: Box<dyn Fn() -> u64>,
    pace: Box<dyn Pace>,
    github: Option<String>,
    namespace: RefCell<Option<Namespace>>,
}

/// What a tag's read back is paced by: the time passed since the pace
/// began, and a wait between two reads
/// (the-registry-store-checks-a-tag-before-and-after-its-put).
pub(crate) trait Pace {
    /// The time passed since the pace began.
    fn passed(&self) -> Duration;

    /// `wait` let pass.
    fn wait(&self, wait: Duration);
}

/// The system's pace: its monotonic clock, from the first moment the
/// pace is read, and a sleep.
#[derive(Default)]
struct SystemPace {
    began: OnceCell<Instant>,
}

impl Pace for SystemPace {
    fn passed(&self) -> Duration {
        self.began.get_or_init(Instant::now).elapsed()
    }

    fn wait(&self, wait: Duration) {
        thread::sleep(wait);
    }
}

/// Where GitHub's REST API is, which GitHub's registry removes through.
const GITHUB_API: &str = "https://api.github.com";

/// GitHub's registry's host.
const GHCR: &str = "ghcr.io";

/// The API version every request to GitHub's API names.
const GITHUB_API_VERSION: &str = "2022-11-28";

/// What GitHub's API answers a namespace as: an organization's packages
/// are under `/orgs/`, a user's under `/users/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Namespace {
    Organization,
    User,
}

/// The system's clock, in seconds since the Unix epoch.
fn system_clock() -> u64 {
    crate::clock::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The space of repositories under the root an artifact's names are held
/// in, one per ecosystem and name, under no repository's own
/// (an-artifacts-name-points-at-its-versions-index).
const ARTIFACT_SPACE: &str = "artifact";

/// The space of repositories under the root a kept public package's
/// upstream names are held in, one per ecosystem and name, under no
/// repository's own
/// (timber-reads-public-packages-through-a-pull-through-cache).
const UPSTREAM_SPACE: &str = "upstream";

/// Where a name is held: the repository path it is a tag of, the tag,
/// and the space the repository is in.
struct Place {
    repository: String,
    tag: String,
    space: Space,
}

/// The spaces of the store's names on a registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Space {
    Own,
    Artifact,
    Upstream,
    Cache,
    Component,
}

/// The few fields of a manifest's JSON the store reads before its form.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Typed {
    #[serde(default)]
    media_type: Option<String>,
    #[serde(default)]
    artifact_type: Option<String>,
    /// What is said in place of the media type, where a header gave it whose
    /// text holds the registry's credential.
    #[serde(skip)]
    withheld: Option<String>,
}

impl Typed {
    /// What `bytes`, the manifest's, say, as [`oci::read`] reads them; a type
    /// that it does not know is in its words but where it is withheld
    /// (no-tool-repeats-a-secret-or-a-private-name).
    fn read(self, bytes: &[u8]) -> Result<oci::Read, String> {
        let media_type = self.media_type.unwrap_or_default();
        let known = [IMAGE_MANIFEST, IMAGE_INDEX].contains(&media_type.as_str());
        oci::read(&media_type, bytes).map_err(|words| match self.withheld {
            Some(withheld) if !known => format!("its media type is not shown: {withheld}"),
            _ => words,
        })
    }
}

/// Whether `host`, with its port, is the loopback interface's.
fn loopback(host: &str) -> bool {
    let name = match host.strip_prefix('[') {
        Some(rest) => rest.split(']').next().map(|h| format!("[{h}]")),
        None => host.split(':').next().map(str::to_string),
    };
    matches!(
        name.as_deref(),
        Some("localhost") | Some("127.0.0.1") | Some("[::1]")
    )
}

impl Registry {
    /// The registry and the root `repository` names,
    /// `<host>[:<port>]/<root>`, bound for no repository, so every write
    /// and every name of the repository's own spaces is absent naming the
    /// repository it is bound for until [`Registry::for_repository`]
    /// gives one; refused naming the text when it names no host or no
    /// root.
    pub fn new(repository: &str) -> SeamResult<Registry> {
        let source = Source::new(Seam::Store, format!("OCI registry {repository}"));
        let refused = |why: &str| {
            SeamError::refused(
                &source,
                Why::Said,
                Some(format!(
                    "{repository:?} is not a registry host followed by a root's path: {why}"
                )),
            )
        };
        let Some((host, root)) = repository.split_once('/') else {
            return Err(refused("it holds no /"));
        };
        if host.is_empty() || root.is_empty() {
            return Err(refused("its host or its root is empty"));
        }
        if host.contains("://") || repository.contains(char::is_whitespace) {
            return Err(refused("it names a scheme or holds a space"));
        }
        if root.split('/').any(str::is_empty) {
            return Err(refused("its root holds an empty part"));
        }
        let client = Client::new(host, &source);
        let origin = client.origin().to_string();
        Ok(Registry {
            repository: repository.to_string(),
            host: host.to_string(),
            root: root.to_string(),
            own: Err(SeamError::absent(
                &source,
                "repository this store is bound for",
            )),
            base: format!("{origin}/v2/{root}/"),
            origin,
            client,
            source,
            hook: None,
            bound: BOUND,
            build: None,
            push: false,
            mounts: RefCell::new(Vec::new()),
            reached: RefCell::new(Vec::new()),
            named_for: None,
            carrying: None,
            mark: RefCell::new(None),
            clock: Box::new(system_clock),
            pace: Box::new(SystemPace::default()),
            github: (host == GHCR).then(|| GITHUB_API.to_string()),
            namespace: RefCell::new(None),
        })
    }

    /// The registry bound for `repository`, the checkout's, as its
    /// binding answered it: its own repository `<root>/<owner>/<name>`,
    /// the owner and the name each written as one path component,
    /// lowercased; and where the answer is absent or unreadable, that
    /// answer kept, every write and every name of the repository's own
    /// spaces answering it. An owner written `artifact` or `upstream` is
    /// refused naming it and the space, `<root>/artifact/` or
    /// `<root>/upstream/`, which its own repository would share, so
    /// nothing is written
    /// (one-serving-process-answers-a-host,
    /// an-artifacts-name-points-at-its-versions-index,
    /// timber-reads-public-packages-through-a-pull-through-cache).
    pub fn for_repository(mut self, repository: SeamResult<RepositoryName>) -> Registry {
        self.named_for = repository.as_ref().ok().map(RepositoryName::lowercased);
        self.own = repository.and_then(|named| {
            let owner = tag::component(&named.owner);
            for (space, called) in [
                (ARTIFACT_SPACE, "the artifact space"),
                (UPSTREAM_SPACE, "the upstream space"),
            ] {
                if owner == space {
                    return Err(SeamError::refused(
                        &self.source,
                        Why::Said,
                        Some(format!(
                            "the owner {} of the repository {named} is written {space}, and \
                             {}/{}/{space}/ is {called}, which the repository's own would share",
                            named.owner, self.host, self.root
                        )),
                    ));
                }
            }
            self.under(
                &[named.owner.as_str(), named.name.as_str()],
                &format!("the repository {named}"),
            )
        });
        self
    }

    /// The store signing in as `sign_in` says: as the job, with its
    /// identity token for the cloud's origin, or as the attached host, with
    /// its registry statement, where `sign_in` marks this registry's host
    /// the cloud's own registry's, and through the host's
    /// Docker configuration otherwise, for every other host. A reader on an
    /// attached host learns from the cloud whether this host is the one, at
    /// a challenge that names the cloud's realm ([`Attached`])
    /// (docker-credential-timber-signs-in-to-the-clouds-registry).
    pub fn signing_in(mut self, sign_in: &SignIn) -> Registry {
        self.client.signing_in(sign_in.at(&self.host).cloned());
        self.client.attached(sign_in.attached().cloned());
        self.client
            .taking_a_runs_login(sign_in.run().map(Path::to_path_buf));
        self
    }

    /// That the Docker configuration in `folder`, `DOCKER_CONFIG`'s, itself
    /// holds a login for this registry's host; refused or unreadable naming
    /// both where it does not, with nothing sent.
    pub fn held_by_a_run(&self, folder: &Path) -> SeamResult<()> {
        self.client.login_of_a_run(folder).map(drop)
    }

    /// The registry with each request to it, and each run of a credential
    /// helper for it, over by `end`.
    pub fn ending(mut self, end: End) -> Registry {
        self.client.end = end;
        self
    }

    /// The store carrying a history to `to`: it reads and writes its
    /// repository's own spaces past a mark naming `to`, and is refused
    /// there as any store is where the mark names another root.
    pub fn carrying_to(mut self, to: RepositoryName) -> Registry {
        self.carrying = Some(to.lowercased());
        self
    }

    /// The registry bound for `build`, where one is given, as
    /// [`Registry::bound_for`] binds it; refused naming a build profile whose
    /// cache repository would be the signed results'.
    pub fn bound_for_any(self, build: Option<&str>, push: bool) -> SeamResult<Registry> {
        match build {
            None => Ok(self),
            Some(RUNS_SPACE) => Err(SeamError::refused(
                &self.source,
                Why::Said,
                Some(format!(
                    "the build profile {RUNS_SPACE} would have its cache in \
                     {CACHE_SPACE}/{RUNS_SPACE}, which is where runs' signed results are"
                )),
            )),
            Some(build) => Ok(self.bound_for(build, push)),
        }
    }

    /// The registry bound for the build profile `build`, whose cache
    /// repository, `cache/<build>` under the repository's own, holds each
    /// cache entry; and, where `push`, putting bytes there too, since a
    /// push writes cache entries and nothing more, so a credential that
    /// writes `cache/` alone pushes them
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
    pub fn bound_for(mut self, build: &str, push: bool) -> Registry {
        self.build = Some(build.to_string());
        self.push = push;
        self
    }

    /// The store's clock set to `clock`, in seconds since the Unix epoch,
    /// in place of the system's: the moment each cache manifest is
    /// annotated as put at, so a test fixes it
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub fn with_clock(mut self, clock: Box<dyn Fn() -> u64>) -> Registry {
        self.clock = clock;
        self
    }

    /// The store's tag read back paced by `pace` in place of the system's
    /// clock and a sleep, so a test runs it on a paused clock
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    #[cfg(test)]
    pub(crate) fn paced_by(mut self, pace: impl Pace + 'static) -> Registry {
        self.pace = Box::new(pace);
        self
    }

    /// The store removing its cache entries through GitHub's API at
    /// `origin`, as it does on `ghcr.io` at `https://api.github.com`, so a
    /// test plays the API
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    #[doc(hidden)]
    pub fn with_github_api(mut self, origin: &str) -> Registry {
        self.github = Some(origin.trim_end_matches('/').to_string());
        self
    }

    /// The store seam and this profile, naming the repository.
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// The registry and the root, as the host names them.
    pub fn repository(&self) -> &str {
        &self.repository
    }

    /// Where the API of the repositories under the root is:
    /// `<scheme>://<host>/v2/<root>/`.
    pub fn base(&self) -> &str {
        &self.base
    }

    /// `hook` run between a tag's put and its read back, with the tag,
    /// so a test can lose a race on purpose.
    #[doc(hidden)]
    pub fn between_put_and_read_back(&mut self, hook: impl Fn(&str) + 'static) {
        self.hook = Some(Box::new(hook));
    }

    /// Each mount this store asked, by the repository it was into, and
    /// whether the registry took it, so a run against a registry reports
    /// whether it takes a cross-repository mount
    /// (a-registry-keeps-names-artifacts-and-cache-entries-in-spaces-of-their-own).
    #[doc(hidden)]
    pub fn mounts(&self) -> Vec<(String, bool)> {
        self.mounts.borrow().clone()
    }

    /// How long a tag may answer a place it was at after a move, before
    /// or after one read has shown the move: the profile's bound, 30 s,
    /// or the one a test set
    /// (the-registry-store-checks-a-tag-before-and-after-its-put).
    pub fn bound(&self) -> Duration {
        self.bound
    }

    /// Whether a name moves only from the digest it is expected at by the
    /// registry's own condition on the put: never, since the distribution
    /// specification defines no conditional tag put and no registry this
    /// profile binds honours one. name's check before the put is a read a
    /// lagging replica defeats, so its refusal of a move from a place the
    /// name has left is best effort
    /// (the-registry-store-checks-a-tag-before-and-after-its-put).
    pub fn names_conditional(&self) -> bool {
        false
    }

    /// A tag read again for at most `bound` while it answers the place
    /// it was moved from, in place of the profile's, so a test sees the
    /// bound pass
    /// (the-registry-store-checks-a-tag-before-and-after-its-put).
    #[doc(hidden)]
    pub fn read_again_within(&mut self, bound: Duration) {
        self.bound = bound;
    }

    /// Where `path` of `repository`'s API is: `<scheme>://<host>/v2/<repository>/<path>`.
    fn url_in(&self, repository: &str, path: &str) -> Address {
        Address::under(&self.origin, &format!("/v2/{repository}/{path}"))
    }

    /// `url` unreadable in `words`, named as every answer names an address:
    /// an [`Address`] is no text, so none is named in another way
    /// (no-tool-repeats-a-secret-or-a-private-name).
    fn unread(&self, url: &Address, words: String) -> SeamError {
        SeamError::unreadable(&self.source, self.client.named(url), Some(words))
    }

    /// `method` of `url`, a request for `repository`, as the client
    /// sends it.
    fn send(
        &self,
        repository: &str,
        method: Method,
        url: &Address,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> SeamResult<Answered> {
        self.client.send(repository, method, url, headers, body)
    }

    /// What a `HEAD` of `repository` the operation does not take is: what
    /// a `GET` of the same URL answers, which carries the registry's words
    /// where the `HEAD` carried none.
    fn other_head(
        &self,
        repository: &str,
        url: &Address,
        accept: &[(&str, &str)],
        head: &Answered,
    ) -> SeamError {
        match self.send(repository, Method::GET, url, accept, None) {
            Ok(got) if !got.status.is_success() => self.other(url, &got),
            Ok(_) => self.other(url, head),
            Err(not) => not,
        }
    }

    /// What an answer the operation does not take is: refused in the
    /// registry's words, or unreadable naming `url` for a 5xx.
    fn other(&self, url: &Address, answered: &Answered) -> SeamError {
        if answered.status.is_server_error() {
            self.unread(url, answered.words())
        } else {
            SeamError::refused(&self.source, Why::Said, Some(answered.words()))
        }
    }

    /// What a write to `repository` the registry did not take is: as
    /// [`Registry::other`] answers it, and, where the registry answers
    /// it 404, holding no such repository, as one that makes repositories
    /// only by a creation template does where none applies, refused
    /// naming the repository the write was for beside the registry's own
    /// words, so an operator reads which one to make; nothing is asked
    /// again (absent-refused-and-unreadable-are-three-answers).
    fn other_put(&self, repository: &str, url: &Address, answered: &Answered) -> SeamError {
        if answered.status != StatusCode::NOT_FOUND {
            return self.other(url, answered);
        }
        SeamError::refused(
            &self.source,
            Why::Said,
            Some(format!(
                "the registry holds no repository {}/{repository}, which the write was for: {}",
                self.host,
                answered.words()
            )),
        )
    }

    /// The bytes `answered` for `digest`, once they are found to be its;
    /// refused naming both otherwise
    /// (bytes-are-written-only-under-their-own-digest).
    fn same(&self, digest: &Digest, answered: Answered) -> SeamResult<Vec<u8>> {
        answered.bytes_of(digest).map_err(|answered| {
            SeamError::refused(
                &self.source,
                Why::OtherBytes {
                    expected: digest.clone(),
                    answered,
                },
                None,
            )
        })
    }

    /// That the digest a put's answer names, where it names one, is the
    /// digest of what was put; refused naming both otherwise.
    fn named(&self, digest: &Digest, answered: &Answered) -> SeamResult<()> {
        match answered.content_digest() {
            Some(named) if &named != digest => Err(SeamError::refused(
                &self.source,
                Why::OtherBytes {
                    expected: digest.clone(),
                    answered: named,
                },
                None,
            )),
            _ => Ok(()),
        }
    }

    /// The size of the blob held under `digest`; none when it is not.
    fn blob_size(&self, repository: &str, digest: &Digest) -> SeamResult<Option<u64>> {
        let url = self.url_in(repository, &format!("blobs/{digest}"));
        let answered = self.send(repository, Method::HEAD, &url, &[], None)?;
        match answered.status {
            StatusCode::OK => self.length(&url, &answered).map(Some),
            StatusCode::NOT_FOUND => Ok(None),
            _ => Err(self.other_head(repository, &url, &[], &answered)),
        }
    }

    /// The media type and size of the manifest `reference`, a digest or a
    /// tag, names; none when it names none.
    fn manifest_head(
        &self,
        repository: &str,
        reference: &str,
    ) -> SeamResult<Option<(String, u64, Option<Digest>)>> {
        let url = self.url_in(repository, &format!("manifests/{reference}"));
        let accept = [("accept", MANIFESTS)];
        let answered = self.send(repository, Method::HEAD, &url, &accept, None)?;
        match answered.status {
            StatusCode::OK => {
                let size = self.length(&url, &answered)?;
                let media_type = answered
                    .content_type()
                    .unwrap_or_else(|| IMAGE_MANIFEST.into());
                let digest = answered.content_digest();
                Ok(Some((media_type, size, digest)))
            }
            StatusCode::NOT_FOUND => Ok(None),
            _ => Err(self.other_head(repository, &url, &accept, &answered)),
        }
    }

    fn length(&self, url: &Address, answered: &Answered) -> SeamResult<u64> {
        answered
            .content_length()
            .ok_or_else(|| self.unread(url, "the registry answered no Content-Length".into()))
    }

    /// `bytes` uploaded as the blob `digest` after the upload is opened. An
    /// upload that an earlier run left open is never gone on with: a file that
    /// was not taken whole is sent again from its first byte.
    fn upload(&self, repository: &str, digest: &Digest, bytes: &[u8]) -> SeamResult<()> {
        let url = self.url_in(repository, "blobs/uploads/");
        let opened = self.send(repository, Method::POST, &url, &[], Some(&[]))?;
        if opened.status != StatusCode::ACCEPTED {
            return Err(self.other_put(repository, &url, &opened));
        }
        let location = self.client.location(&opened)?.ok_or_else(|| {
            self.unread(
                &url,
                "the registry opened an upload and answered no Location".into(),
            )
        })?;
        self.upload_to(repository, &opened, location, digest, bytes)
    }

    /// `bytes` put as the blob `digest` of `repository` through the
    /// upload that the registry `opened` at `location`: in one request, or,
    /// where that answer names a largest part that they exceed, in parts and
    /// then a request with no bytes that names the digest of the whole. Where
    /// that largest part is under 1 MiB, they are refused and none of them is
    /// sent (timber-sends-a-file-over-64-mib-to-a-registry-in-parts). The blob
    /// is stored by the registry's 201 to the last request alone: another
    /// answer that takes the request does not say that the registry holds it,
    /// and is unreadable.
    fn upload_to(
        &self,
        repository: &str,
        opened: &Answered,
        location: Address,
        digest: &Digest,
        bytes: &[u8],
    ) -> SeamResult<()> {
        let (location, bytes) = match parts::length(bytes.len(), opened) {
            Length::Whole => (location, bytes),
            Length::Parts(part) => (
                self.send_parts(repository, location, bytes, part)?,
                &[] as &[u8],
            ),
            Length::TooSmall(largest) => {
                let said = parts::refusal(largest, digest, bytes.len());
                return Err(SeamError::refused(&self.source, Why::Said, Some(said)));
            }
        };
        let url = location.asking(&format!("digest={}", encoded(digest.as_str())));
        let put = self.send(
            repository,
            Method::PUT,
            &url,
            &[("content-type", OCTETS)],
            Some(bytes),
        )?;
        if put.status != StatusCode::CREATED {
            return Err(if put.status.is_success() {
                self.unread(
                    &url,
                    format!(
                        "the registry answered {} to the upload's last request, and only a 201 says that it holds the file",
                        put.status
                    ),
                )
            } else {
                self.other_put(repository, &url, &put)
            });
        }
        self.named(digest, &put)
    }

    /// `bytes` sent in order to the upload at `location` in parts of `part`
    /// bytes, the last one shorter where they leave less; answers where the
    /// upload is closed. Each part goes to the address that the answer to the
    /// one before gave. A part that is not taken ends the upload.
    fn send_parts(
        &self,
        repository: &str,
        mut location: Address,
        bytes: &[u8],
        part: usize,
    ) -> SeamResult<Address> {
        let mut start = 0;
        for sent in bytes.chunks(part) {
            let end = start + sent.len();
            let range = format!("{start}-{}", end - 1);
            location = self.part_to(repository, &location, &range, sent)?;
            start = end;
        }
        Ok(location)
    }

    /// `part`, the bytes `range` names, sent to the upload at `location`
    /// by a `PATCH`, answering the location the registry gives the next
    /// request of the upload. Any answer but a 202 is refused in the
    /// registry's words naming the upload, or unreadable for a 5xx, and a 202
    /// with no `Location` is unreadable; a `Location` that another host than
    /// the registry's own gave is refused ([`Client::location`]).
    fn part_to(
        &self,
        repository: &str,
        location: &Address,
        range: &str,
        part: &[u8],
    ) -> SeamResult<Address> {
        let patched = self.send(
            repository,
            Method::PATCH,
            location,
            &[("content-type", OCTETS), ("content-range", range)],
            Some(part),
        )?;
        if patched.status != StatusCode::ACCEPTED {
            if patched.status.is_server_error() {
                return Err(self.unread(location, patched.words()));
            }
            return Err(SeamError::refused(
                &self.source,
                Why::Said,
                Some(format!(
                    "the registry refused the bytes {range} of the upload {}: {}",
                    self.client.named(location),
                    patched.words()
                )),
            ));
        }
        self.client.location(&patched)?.ok_or_else(|| {
            self.unread(
                location,
                format!(
                    "the registry took the bytes {range} of the upload and answered no Location"
                ),
            )
        })
    }

    /// `bytes` of `media_type` put as the manifest `reference`, a digest
    /// or a tag, answering what the registry answered.
    fn put_manifest(
        &self,
        repository: &str,
        reference: &str,
        media_type: &str,
        bytes: &[u8],
    ) -> SeamResult<Answered> {
        let url = self.url_in(repository, &format!("manifests/{reference}"));
        let put = self.send(
            repository,
            Method::PUT,
            &url,
            &[("content-type", media_type)],
            Some(bytes),
        )?;
        if !put.status.is_success() {
            return Err(self.other_put(repository, &url, &put));
        }
        self.named(&Digest::of(bytes), &put)?;
        Ok(put)
    }

    /// The bytes of the blob `digest`, once they are found to be its;
    /// none when it is not held. A redirect, as ECR's to its bucket, is
    /// followed, and the digest checked on what finally arrives. A `GET`
    /// answered 404 is asked after by a `HEAD`: where that answers the
    /// blob held, as GitHub's registry does in a package its push made
    /// that holds no manifest yet, the bytes are unreadable in the
    /// registry's words, never absent
    /// (absent-refused-and-unreadable-are-three-answers;
    /// the-registry-store-on-githubs-registry-asks-to-pull-and-push).
    fn blob(&self, repository: &str, digest: &Digest) -> SeamResult<Option<Vec<u8>>> {
        let url = self.url_in(repository, &format!("blobs/{digest}"));
        let answered = self.send(repository, Method::GET, &url, &[], None)?;
        match answered.status {
            StatusCode::OK => self.same(digest, answered).map(Some),
            StatusCode::NOT_FOUND => match self.blob_size(repository, digest)? {
                None => Ok(None),
                Some(_) => Err(self.unread(
                    &url,
                    format!(
                        "the registry answers a HEAD of the blob that it holds it, and its GET \
                         404: {}",
                        answered.words()
                    ),
                )),
            },
            _ => Err(self.other(&url, &answered)),
        }
    }

    /// The bytes of the manifest `digest` of `repository` and the media
    /// type they name, once they are found to be its; none when it is not
    /// held. Each digest the manifest names is kept as reached in
    /// `repository`.
    fn manifest(&self, repository: &str, digest: &Digest) -> SeamResult<Option<(Vec<u8>, Typed)>> {
        let url = self.url_in(repository, &format!("manifests/{digest}"));
        let answered = self.send(
            repository,
            Method::GET,
            &url,
            &[("accept", MANIFESTS)],
            None,
        )?;
        match answered.status {
            StatusCode::OK => {
                let (content_type, withheld) = (answered.content_type(), answered.type_withheld());
                let bytes = self.same(digest, answered)?;
                let mut typed: Typed =
                    serde_json::from_slice(&bytes).map_err(|e| self.unread(&url, e.to_string()))?;
                if typed.media_type.is_none() {
                    (typed.media_type, typed.withheld) = (content_type, withheld);
                }
                for (_, named) in oci::named(&bytes).unwrap_or_default() {
                    self.keep(&named, repository);
                }
                Ok(Some((bytes, typed)))
            }
            StatusCode::NOT_FOUND => Ok(None),
            _ => Err(self.other(&url, &answered)),
        }
    }

    /// The tag a name is held under; refused naming the name when no
    /// tag can hold it.
    fn tag(&self, name: &Name) -> SeamResult<String> {
        tag::of(name).map_err(|words| SeamError::refused(&self.source, Why::Said, Some(words)))
    }

    /// The digest `tag` names; none when it names nothing. At a cache
    /// manifest it is the digest of the bytes the manifest names; at any
    /// other manifest the one the registry names it by, or the digest of
    /// the manifest's bytes where it names none.
    fn tag_at(&self, repository: &str, tag: &str) -> SeamResult<Option<Digest>> {
        let url = self.url_in(repository, &format!("manifests/{tag}"));
        let answered = self.send(
            repository,
            Method::GET,
            &url,
            &[("accept", MANIFESTS)],
            None,
        )?;
        match answered.status {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => return Ok(None),
            _ => return Err(self.other(&url, &answered)),
        }
        let cached = answered
            .cached()
            .map_err(|words| self.unread(&url, words))?;
        Ok(Some(cached.unwrap_or_else(|| {
            answered
                .content_digest()
                .unwrap_or_else(|| answered.digest())
        })))
    }

    /// The cache manifest of the bytes held under `digest`, `size` bytes
    /// long, for `name` and put now by the store's clock, held in the
    /// repository: the empty config put, and the manifest put by its
    /// digest unless it is held already
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn cache(
        &self,
        repository: &str,
        name: &Name,
        digest: &Digest,
        size: u64,
    ) -> SeamResult<Vec<u8>> {
        let bytes = oci::cache(digest, size, name, (self.clock)());
        let at = Digest::of(&bytes);
        if self.manifest_head(repository, at.as_str())?.is_none() {
            self.put_bytes_in(repository, EMPTY_JSON)?;
            self.put_manifest(repository, at.as_str(), IMAGE_MANIFEST, &bytes)?;
        }
        Ok(bytes)
    }

    /// `bytes` held as a blob of `repository`: asked after first, and
    /// uploaded only when it is not held.
    fn put_bytes_in(&self, repository: &str, bytes: &[u8]) -> SeamResult<Put> {
        let digest = Digest::of(bytes);
        if self.blob_size(repository, &digest)?.is_some() {
            return Ok(Put {
                digest,
                held_already: true,
            });
        }
        self.upload(repository, &digest, bytes)?;
        Ok(Put {
            digest,
            held_already: false,
        })
    }

    /// `digest` kept as reached in `repository`, after every repository
    /// it was reached in before, for the store's life alone: the next
    /// process keeps it again from the names it resolves, so it is no
    /// record
    /// (every-record-is-readable-with-no-timber-process-running).
    fn keep(&self, digest: &Digest, repository: &str) {
        let mut reached = self.reached.borrow_mut();
        if !reached.iter().any(|(d, r)| d == digest && r == repository) {
            reached.push((digest.clone(), repository.to_string()));
        }
    }

    /// The repositories `digest` was reached in, in the order reached.
    fn reached_in(&self, digest: &Digest) -> Vec<String> {
        self.reached
            .borrow()
            .iter()
            .filter(|(d, _)| d == digest)
            .map(|(_, r)| r.clone())
            .collect()
    }

    /// The first repository `ask` finds `digest` in, with what it found:
    /// each repository the digest was reached in first, in the order
    /// reached, then the repository's own, then the bound build
    /// profile's cache repository, each asked once; none where none
    /// holds it, and the binding's answer where the store is bound for no
    /// repository and no repository the digest was reached in holds it
    /// (an-artifacts-name-points-at-its-versions-index).
    fn find<T>(
        &self,
        digest: &Digest,
        ask: impl Fn(&str) -> SeamResult<Option<T>>,
    ) -> SeamResult<Option<(String, T)>> {
        let reached = self.reached_in(digest);
        for repository in &reached {
            if let Some(found) = ask(repository)? {
                return Ok(Some((repository.clone(), found)));
            }
        }
        let mut rest = vec![self.own()?.to_string()];
        rest.extend(self.cache_repository()?);
        for repository in rest.into_iter().filter(|r| !reached.contains(r)) {
            if let Some(found) = ask(&repository)? {
                return Ok(Some((repository, found)));
            }
        }
        Ok(None)
    }

    /// The repository path `parts` make under the root, each written as
    /// one path component, for what `held` names as written; refused
    /// naming it, the path and its length where the path runs past 255
    /// characters.
    fn under(&self, parts: &[&str], held: &str) -> SeamResult<String> {
        tag::repository(&self.host, &self.root, parts, held)
            .map_err(|words| SeamError::refused(&self.source, Why::Said, Some(words)))
    }

    /// The repository's own, `<root>/<owner>/<name>`; what the binding
    /// answered for the repository where it gave none, so every write
    /// and every name of the repository's own spaces answers it and
    /// nothing is written.
    fn own(&self) -> SeamResult<&str> {
        let own = self.own.as_deref().map_err(Clone::clone)?;
        // A push's store asks nothing of the repository's own, which its
        // credential may not read
        // (a-host-pushes-only-the-cache-entries-of-its-own-tasks;
        // each-repository-keeps-its-own-root-in-the-store), and reads no
        // mark: a root left refuses history, and a push's cache entries
        // are none
        // (a-moved-repositorys-first-publish-carries-its-history).
        if !self.push {
            self.unmarked(own)?;
        }
        Ok(own)
    }

    /// Whether the repository's own holds no mark of a root left, or one
    /// naming the root this store carries to, read once in the store's
    /// life and answered the same after; refused naming the repository
    /// and where it moved where the mark names another root.
    fn unmarked(&self, own: &str) -> SeamResult<()> {
        if let Some(answer) = &*self.mark.borrow() {
            return answer.clone();
        }
        let answer = self.read_mark(own);
        *self.mark.borrow_mut() = Some(answer.clone());
        answer
    }

    /// The mark `moved` in `own` read: no tag there is no mark; bytes
    /// that name no root, or a tag or bytes that cannot be read, are
    /// unreadable naming the mark
    /// (absent-refused-and-unreadable-are-three-answers).
    fn read_mark(&self, own: &str) -> SeamResult<()> {
        let tag = self.tag(&moved_name())?;
        let what = format!("the mark {tag} of {}/{own}", self.host);
        let unreadable = |not: SeamError| match not {
            SeamError::Unreadable(u) => SeamError::unreadable(&self.source, what.clone(), u.said),
            other => other,
        };
        let Some(at) = self.tag_at(own, &tag).map_err(unreadable)? else {
            return Ok(());
        };
        let bytes = self.blob(own, &at).map_err(unreadable)?;
        let Some(mark) = bytes.as_deref().and_then(MovedTo::of_bytes) else {
            return Err(SeamError::unreadable(
                &self.source,
                what,
                Some(format!(
                    "{tag} names {at}, which holds no mark naming a root"
                )),
            ));
        };
        let to = mark.to.lowercased();
        if self.carrying.as_ref() == Some(&to) {
            return Ok(());
        }
        let from = self
            .named_for
            .clone()
            .expect("a store with a repository's own is bound for that repository");
        Err(SeamError::refused(
            &self.source,
            Why::RootMoved { from, to },
            None,
        ))
    }

    /// The repository path `parts` make under the repository's own, as
    /// [`Registry::under`] makes one under the root.
    fn under_own(&self, parts: &[&str], held: &str) -> SeamResult<String> {
        tag::repository(&self.host, self.own()?, parts, held)
            .map_err(|words| SeamError::refused(&self.source, Why::Said, Some(words)))
    }

    /// Where `name` is held: the repository it is a tag of, and the tag,
    /// read as an artifact's name first, then a signed result's, a cache
    /// entry's, a channel's and a version's, so a `:` in a build identity or a
    /// version is never read as a component's. An artifact's name is the
    /// tag of its version in `artifact/<ecosystem>/<name>` under the
    /// root, under no repository's own; a cache entry's the tag of its
    /// build identity in the bound build profile's cache repository under
    /// the repository's own, refused naming the entry where the store is
    /// bound for none; a declared component's channel and version the
    /// tags of the channel's name and the version's tag in the
    /// component's repository under the repository's own; every other
    /// name, the undeclared component's versions and channels among them,
    /// a tag of the repository's own
    /// (a-channel-is-its-component-and-its-name,
    /// an-artifacts-name-points-at-its-versions-index). A name outside
    /// the artifact space answers the binding's answer where the store is
    /// bound for no repository.
    fn place(&self, name: &Name) -> SeamResult<Place> {
        // A kept public package's name is the tag of its version in
        // `upstream/<ecosystem>/<name>` under the root, escaped as an
        // artifact's is
        // (timber-reads-public-packages-through-a-pull-through-cache).
        if let Some((ecosystem, package, version)) = name.as_upstream() {
            return Ok(Place {
                repository: self.under(
                    &[UPSTREAM_SPACE, ecosystem.as_str(), package.as_str()],
                    &format!("the name {name}"),
                )?,
                tag: self.tag(&Name::new(version.as_str()))?,
                space: Space::Upstream,
            });
        }
        if let Some((ecosystem, artifact, version)) = name.as_artifact() {
            return Ok(Place {
                repository: self.under(
                    &[ARTIFACT_SPACE, ecosystem.as_str(), artifact.as_str()],
                    &format!("the name {name}"),
                )?,
                tag: self.tag(&Name::new(version.as_str()))?,
                space: Space::Artifact,
            });
        }
        if let Some(tag) = self.result_tag(name)? {
            return Ok(Place {
                repository: self.under_own(&[CACHE_SPACE, RUNS_SPACE], RESULTS)?,
                tag,
                space: Space::Cache,
            });
        }
        if let Some(identity) = name
            .as_str()
            .strip_prefix(CACHE_SPACE)
            .and_then(|rest| rest.strip_prefix('/'))
        {
            let repository = self.cache_repository()?.ok_or_else(|| {
                SeamError::refused(
                    &self.source,
                    Why::Said,
                    Some(format!(
                        "{name} is a cache entry's name, and this store is bound for no build \
                         profile, whose cache repository holds its entries"
                    )),
                )
            })?;
            return Ok(Place {
                repository,
                tag: self.tag(&Name::new(identity))?,
                space: Space::Cache,
            });
        }
        let component = match (name.as_channel(), name.as_version()) {
            (Some(channel), _) => channel
                .component
                .map(|component| (component, channel.name.to_string())),
            (None, Some((component, tag))) => Some((component, tag)),
            (None, None) => None,
        };
        if let Some((component, tag)) = component {
            return Ok(Place {
                repository: self.under_own(&[component.as_str()], &format!("the name {name}"))?,
                tag: self.tag(&Name::new(tag))?,
                space: Space::Component,
            });
        }
        Ok(Place {
            repository: self.own()?.to_string(),
            tag: self.tag(name)?,
            space: Space::Own,
        })
    }

    /// The tag of `cache/runs` that `name`, a signed result's, is; none for a
    /// name outside that space, and refused naming one in it that is no
    /// result's.
    fn result_tag(&self, name: &Name) -> SeamResult<Option<String>> {
        match name.as_str().strip_prefix(RUNS) {
            Some(result) if !tag::is_referrers(result) => Err(SeamError::refused(
                &self.source,
                Why::Said,
                Some(format!(
                    "{name} is no signed result's name, which is {RUNS}sha256- and 64 lowercase \
                     hex digits"
                )),
            )),
            result => Ok(result.map(String::from)),
        }
    }

    /// The bound build profile's cache repository, `cache/<build>` under
    /// the repository's own; none where the store is bound for none.
    fn cache_repository(&self) -> SeamResult<Option<String>> {
        self.build
            .as_deref()
            .map(|build| {
                self.under_own(
                    &[CACHE_SPACE, build],
                    &format!("the cache of the build profile {build}"),
                )
            })
            .transpose()
    }

    /// The bound build profile's cache repository, as its entries are
    /// listed and removed; refused where the store is bound for no build
    /// profile
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn cache_space(&self) -> SeamResult<String> {
        let Some(build) = self.build.as_deref() else {
            return Err(SeamError::refused(
                &self.source,
                Why::Said,
                Some(
                    "cache entries are held in a build profile's cache repository, and this \
                     store is bound for no build profile"
                        .into(),
                ),
            ));
        };
        self.unread_space(build, &format!("the cache of the build profile {build}"))
    }

    /// The repository `cache/<space>`, which holds what `held` names, as its
    /// entries are listed and removed: under the repository's own as the
    /// binding answered it, with no mark read, since cache entries are no
    /// history (a-moved-repositorys-first-publish-carries-its-history); the
    /// binding's answer where the store is bound for no repository.
    fn unread_space(&self, space: &str, held: &str) -> SeamResult<String> {
        let own = self.own.as_deref().map_err(Clone::clone)?;
        tag::repository(&self.host, own, &[CACHE_SPACE, space], held)
            .map_err(|words| SeamError::refused(&self.source, Why::Said, Some(words)))
    }

    /// Every tag of `repository`, one of the two that hold cache entries,
    /// page by page as the registry's `Link` header leads; none where the
    /// registry holds no such repository, and unreadable naming a page after
    /// the first that is not found. Beside a tag that holds the registry's
    /// credential, as written or as read, the words that stand for it.
    fn cache_tags(&self, repository: &str) -> SeamResult<Vec<(String, Option<String>)>> {
        #[derive(Deserialize)]
        struct Tags {
            #[serde(default)]
            tags: Option<Vec<String>>,
        }
        let mut url = self.url_in(repository, "tags/list");
        let mut tags = Vec::new();
        let mut first = true;
        loop {
            let answered = self.send(repository, Method::GET, &url, &[], None)?;
            match answered.status {
                StatusCode::OK => {}
                StatusCode::NOT_FOUND if first => return Ok(tags),
                StatusCode::NOT_FOUND => {
                    return Err(self.unread(
                        &url,
                        format!(
                            "{}/{repository} answered a page of its tag list and then not the \
                             next, so its cache entries were not all read: {}",
                            self.host,
                            answered.words()
                        ),
                    ))
                }
                _ => return Err(self.other(&url, &answered)),
            }
            let page: Tags = answered.json().map_err(|words| self.unread(&url, words))?;
            for written in page.tags.unwrap_or_default() {
                let withheld = answered
                    .withheld_in(&written)
                    .or_else(|| answered.withheld_in(&tag::read(&written)?));
                tags.push((written, withheld));
            }
            match self.client.next_page(&answered)? {
                Some(next) => url = next,
                None => return Ok(tags),
            }
            first = false;
        }
    }

    /// The answer that holds the manifest `tag` of `repository` names; none
    /// where the repository holds no such tag.
    fn tagged(&self, repository: &str, tag: &str) -> SeamResult<Option<Answered>> {
        let url = self.url_in(repository, &format!("manifests/{tag}"));
        let answered = self.send(
            repository,
            Method::GET,
            &url,
            &[("accept", MANIFESTS)],
            None,
        )?;
        match answered.status {
            StatusCode::OK => Ok(Some(answered)),
            StatusCode::NOT_FOUND => Ok(None),
            _ => Err(self.other(&url, &answered)),
        }
    }

    /// The cache entry `tag` of `repository` names: its cache manifest's
    /// bytes and moment
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// Absent where the tag is gone since it was listed; unreadable
    /// naming the tag where it names another manifest or one that cannot
    /// be read, in the registry's or the parser's words.
    fn cache_entry(&self, repository: &str, tag: &str) -> SeamResult<Pushed> {
        let what = format!("the cache entry {tag} of {}/{repository}", self.host);
        let unreadable =
            |said: String| SeamError::unreadable(&self.source, what.clone(), Some(said));
        let found = self.tagged(repository, tag).map_err(|not| match not {
            SeamError::Absent(_) => not,
            SeamError::Refused(r) => unreadable(r.said.unwrap_or_else(|| r.why.to_string())),
            SeamError::Unreadable(u) => unreadable(u.said.unwrap_or(u.what)),
        })?;
        let Some(answered) = found else {
            return Err(SeamError::absent(&self.source, what));
        };
        let digest = match answered.cached() {
            Ok(Some(layer)) => layer,
            Ok(None) => {
                return Err(unreadable(format!(
                    "the tag {tag} names {}, which is no cache manifest",
                    answered.digest()
                )))
            }
            Err(words) => return Err(unreadable(words)),
        };
        let at = answered.cache_pushed().map_err(unreadable)?;
        Ok(Pushed { digest, at })
    }

    /// `entry` of `repository` as a listing answers it: where it is no entry
    /// and `withheld` stands for its tag, in those words, since its own name
    /// the tag.
    fn as_listed(
        &self,
        repository: &str,
        entry: SeamResult<Pushed>,
        withheld: Option<String>,
    ) -> SeamResult<Pushed> {
        entry.map_err(|not| match withheld {
            Some(words) => self.unnamed_entry(repository, not, words),
            None => not,
        })
    }

    /// `not`, the answer of an entry of `repository` whose tag holds the
    /// registry's credential, of the same kind and with `words` in place of
    /// its own, which name the tag
    /// (no-tool-repeats-a-secret-or-a-private-name,
    /// absent-refused-and-unreadable-are-three-answers).
    fn unnamed_entry(&self, repository: &str, not: SeamError, words: String) -> SeamError {
        let what = format!("a cache entry of {}/{repository}", self.host);
        match not {
            SeamError::Absent(_) => SeamError::absent(
                &self.source,
                format!("{what}, whose tag is not shown: {words}"),
            ),
            SeamError::Refused(_) => SeamError::refused(&self.source, Why::Said, Some(words)),
            SeamError::Unreadable(_) => SeamError::unreadable(&self.source, what, Some(words)),
        }
    }

    /// The cache manifest `manifest` of `repository`, which the entry of
    /// `build` names, deleted by its digest through the distribution
    /// protocol, every tag at it with it: done where the registry takes
    /// it, absent naming the entry where it answers 404, and refused in
    /// its words, or unreadable for a 5xx, otherwise
    /// (absent-refused-and-unreadable-are-three-answers,
    /// prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn delete_manifest(
        &self,
        repository: &str,
        manifest: &Digest,
        build: &BuildId,
    ) -> SeamResult<()> {
        let url = self.url_in(repository, &format!("manifests/{manifest}"));
        let answered = self.send(repository, Method::DELETE, &url, &[], None)?;
        match answered.status {
            status if status.is_success() => Ok(()),
            StatusCode::NOT_FOUND => Err(SeamError::absent(
                &self.source,
                format!("cache entry {build}"),
            )),
            _ => Err(self.other(&url, &answered)),
        }
    }

    /// A request to GitHub's API: `method` of `url` with the headers
    /// every request names and `bearer`, where the host holds a token.
    fn github_send(
        &self,
        method: Method,
        url: &Address,
        bearer: Option<&str>,
    ) -> SeamResult<Answered> {
        self.client.plain(
            method,
            url,
            &[
                ("accept", "application/vnd.github+json"),
                ("x-github-api-version", GITHUB_API_VERSION),
            ],
            bearer,
        )
    }

    /// The root's namespace as GitHub's API answers it, an organization
    /// or a user, read once in the store's life and answered the same
    /// after.
    fn namespace(&self, api: &str, namespace: &str, bearer: Option<&str>) -> SeamResult<Namespace> {
        if let Some(kind) = *self.namespace.borrow() {
            return Ok(kind);
        }
        #[derive(Deserialize)]
        struct Account {
            #[serde(rename = "type")]
            kind: String,
        }
        let url = Address::under(api, &format!("/users/{namespace}"));
        let answered = self.github_send(Method::GET, &url, bearer)?;
        if !answered.status.is_success() {
            return Err(self.other(&url, &answered));
        }
        let account: Account = answered.json().map_err(|words| self.unread(&url, words))?;
        let kind = match account.kind.as_str() {
            "Organization" => Namespace::Organization,
            "User" => Namespace::User,
            other => {
                return Err(self.unread(
                    &url,
                    answered.told(format!(
                        "GitHub's API answers {namespace} of the type {other}, which is neither \
                         an organization nor a user"
                    )),
                ))
            }
        };
        *self.namespace.borrow_mut() = Some(kind);
        Ok(kind)
    }

    /// The cache manifest `manifest` of `repository` deleted through
    /// GitHub's API: the package the repository is under the root's
    /// namespace, its path past the namespace with each `/` written
    /// `%2F`; its versions read page by page for the one named the
    /// manifest's digest, and that version deleted by its id
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// Absent naming the package and the digest where no version is, or
    /// GitHub answers 404; refused in GitHub's words for a 401 or a 403,
    /// and unreadable for a 5xx or a body that cannot be read.
    fn delete_version(&self, api: &str, repository: &str, manifest: &Digest) -> SeamResult<()> {
        #[derive(Deserialize)]
        struct Version {
            id: u64,
            name: String,
        }
        let namespace = self.root.split('/').next().unwrap_or(&self.root);
        let path = repository
            .strip_prefix(&format!("{namespace}/"))
            .unwrap_or(repository);
        let package = path.replace('/', "%2F");
        let absent = || {
            SeamError::absent(
                &self.source,
                format!("version {manifest} of the package {path} of {namespace}"),
            )
        };
        let bearer = self.client.token()?.map(|token| format!("Bearer {token}"));
        let bearer = bearer.as_deref();
        let owner = match self.namespace(api, namespace, bearer)? {
            Namespace::Organization => format!("/orgs/{namespace}"),
            Namespace::User => format!("/users/{namespace}"),
        };
        let versions = format!("{owner}/packages/container/{package}/versions");
        let mut page = 1;
        let id = loop {
            let url = Address::under(api, &format!("{versions}?per_page=100&page={page}"));
            let answered = self.github_send(Method::GET, &url, bearer)?;
            match answered.status {
                StatusCode::OK => {}
                StatusCode::NOT_FOUND => return Err(absent()),
                _ => return Err(self.other(&url, &answered)),
            }
            let listed: Vec<Version> = answered.json().map_err(|words| self.unread(&url, words))?;
            if let Some(version) = listed.iter().find(|v| v.name == manifest.as_str()) {
                break version.id;
            }
            if listed.is_empty() {
                return Err(absent());
            }
            page += 1;
        };
        let url = Address::under(api, &format!("{versions}/{id}"));
        let answered = self.github_send(Method::DELETE, &url, bearer)?;
        match answered.status {
            status if status.is_success() => Ok(()),
            StatusCode::NOT_FOUND => Err(absent()),
            _ => Err(self.other(&url, &answered)),
        }
    }

    /// The manifest `digest` held in `repository` with everything it
    /// names and timber's attestations on each, each asked after by a
    /// `HEAD` first and only what the repository lacks written: the
    /// manifest found as a read finds it, each manifest an index names
    /// held the same way, each blob mounted from the repository the
    /// manifest was found in, then the manifest put by its digest in its
    /// own bytes, since a registry takes a manifest only where what it
    /// holds is there, and then its attestations carried from there. The
    /// previous index it names stays where it is
    /// (an-attestation-is-kept-only-beside-its-digest,
    /// bytes-are-written-only-under-their-own-digest).
    fn hold(&self, repository: &str, digest: &Digest) -> SeamResult<()> {
        if self.manifest_head(repository, digest.as_str())?.is_some() {
            return Ok(());
        }
        let Some((from, (bytes, typed))) = self.find(digest, |r| self.manifest(r, digest))? else {
            return Err(SeamError::absent(&self.source, digest.to_string()));
        };
        let unreadable =
            |words: String| self.unread(&self.url_in(&from, &format!("manifests/{digest}")), words);
        for (naming, named) in oci::named(&bytes).map_err(unreadable)? {
            match naming {
                Naming::Manifest => self.hold(repository, &named)?,
                Naming::Blob => self.mount(repository, &named, &from)?,
                Naming::Previous => {}
            }
        }
        let media_type = typed.media_type.unwrap_or_else(|| IMAGE_MANIFEST.into());
        self.put_manifest(repository, digest.as_str(), &media_type, &bytes)?;
        self.carry(&from, repository, digest)
    }

    /// Each of timber's attestations on `subject` that `from` holds, held
    /// in `repository` too: the referrer's config and layer mounted from
    /// `from`, the referrer put by its digest unless it is held, and
    /// listed in the subject's referrers tag where the put answers no
    /// `OCI-Subject`, or where it was held and the registry answers no
    /// referrers API. Another tool's referrers stay where they are
    /// (an-attestation-is-kept-only-beside-its-digest).
    fn carry(&self, from: &str, repository: &str, subject: &Digest) -> SeamResult<()> {
        for referrer in self.referrers(from, subject)? {
            let at = referrer.digest.as_str();
            if self.manifest_head(repository, at)?.is_none() {
                let Some((bytes, _)) = self.manifest(from, &referrer.digest)? else {
                    return Err(self.unread(
                        &self.url_in(from, &format!("manifests/{at}")),
                        format!(
                            "the referrers of {subject} name {at}, which the registry does not \
                             hold"
                        ),
                    ));
                };
                let named = oci::named(&bytes).map_err(|words| {
                    self.unread(&self.url_in(from, &format!("manifests/{at}")), words)
                })?;
                for (_, blob) in named {
                    self.mount(repository, &blob, from)?;
                }
                let put = self.put_manifest(repository, at, IMAGE_MANIFEST, &bytes)?;
                if put.lists_subject() {
                    continue;
                }
            } else if self.referrers_api(repository, subject)?.is_some() {
                continue;
            }
            self.tag_referrer(repository, subject, &referrer)?;
        }
        Ok(())
    }

    /// The blob `digest` held in `repository`: nothing where it is held
    /// in `from` and `from` is `repository`, or a `HEAD` finds it there;
    /// mounted from `from` otherwise, and, where the registry declines the
    /// mount, its bytes read from `from` and uploaded under their digest
    /// through the upload the declined mount opened
    /// (bytes-are-written-only-under-their-own-digest).
    fn mount(&self, repository: &str, digest: &Digest, from: &str) -> SeamResult<()> {
        if repository == from || self.blob_size(repository, digest)?.is_some() {
            return Ok(());
        }
        let url = self.url_in(
            repository,
            &format!(
                "blobs/uploads/?mount={}&from={}",
                encoded(digest.as_str()),
                encoded(from)
            ),
        );
        let answered = self.send(repository, Method::POST, &url, &[], Some(&[]))?;
        if matches!(answered.status, StatusCode::CREATED | StatusCode::ACCEPTED) {
            self.mounts.borrow_mut().push((
                repository.to_string(),
                answered.status == StatusCode::CREATED,
            ));
        }
        match answered.status {
            StatusCode::CREATED => Ok(()),
            StatusCode::ACCEPTED => {
                let Some(bytes) = self.blob(from, digest)? else {
                    return Err(SeamError::absent(&self.source, digest.to_string()));
                };
                let location = self.client.location(&answered)?.ok_or_else(|| {
                    self.unread(
                        &url,
                        "the registry declined the mount and answered no Location".into(),
                    )
                })?;
                self.upload_to(repository, &answered, location, digest, &bytes)
            }
            _ => Err(self.other_put(repository, &url, &answered)),
        }
    }

    /// The manifest `place`'s tag is put at for `to`, with what it names
    /// held in `place`'s repository: `to`'s own where `to` is a manifest,
    /// held as [`Registry::hold`] holds it; and where `to` is bytes, the
    /// cache manifest of them made for `name`, the bytes held as
    /// [`Registry::mount`] holds them
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// `to` is asked of each repository it was reached in, the
    /// repository's own and then the cache repository, as a read is. A
    /// push's store asks `place`'s repository and the cache repository
    /// alone, and nothing of the repository's own, which its credential may
    /// not read
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks). Absent
    /// where `to` is neither.
    fn named_at(&self, name: &Name, place: &Place, to: &Digest) -> SeamResult<(String, Vec<u8>)> {
        let asked = if self.push && place.space == Space::Cache {
            let mut asked = vec![place.repository.clone()];
            asked.extend(self.cache_repository()?.filter(|r| *r != place.repository));
            asked
        } else {
            let mut asked = self.reached_in(to);
            for repository in
                std::iter::once(self.own()?.to_string()).chain(self.cache_repository()?)
            {
                if !asked.contains(&repository) {
                    asked.push(repository);
                }
            }
            asked
        };
        for repository in &asked {
            let Some((bytes, typed)) = self.manifest(repository, to)? else {
                continue;
            };
            if let Ok(Some(layer)) = oci::cached(&bytes) {
                return Err(SeamError::refused(
                    &self.source,
                    Why::Said,
                    Some(format!(
                        "{to} is the cache manifest of {layer}, and a name names the bytes, \
                         {layer}"
                    )),
                ));
            }
            self.hold(&place.repository, to)?;
            let media_type = typed.media_type.unwrap_or_else(|| IMAGE_MANIFEST.into());
            return Ok((media_type, bytes));
        }
        for repository in &asked {
            if let Some(size) = self.blob_size(repository, to)? {
                self.mount(&place.repository, to, repository)?;
                return Ok((
                    IMAGE_MANIFEST.to_string(),
                    self.cache(&place.repository, name, to, size)?,
                ));
            }
        }
        Err(SeamError::absent(&self.source, to.to_string()))
    }

    /// The repositories timber's index `index`, read from `repository`,
    /// may be held in beside the repository's own: its component's
    /// repository, the repository's own for the undeclared component,
    /// and each of its artifacts' names' repositories, read from the
    /// index's own annotations. A name whose repository would run past
    /// 255 characters is held nowhere, and is left out.
    fn holders_of_index(&self, repository: &str, index: &Digest) -> SeamResult<Vec<String>> {
        let Some((bytes, typed)) = self.manifest(repository, index)? else {
            return Ok(Vec::new());
        };
        if !typed.artifact_type.as_deref().is_some_and(oci::is_timbers) {
            return Ok(Vec::new());
        }
        let oci::Read::Index(meta) = typed.read(&bytes).map_err(|words| {
            self.unread(
                &self.url_in(repository, &format!("manifests/{index}")),
                words,
            )
        })?
        else {
            return Ok(Vec::new());
        };
        let mut holders = Vec::new();
        if meta.component().as_str() == REPOSITORY_COMPONENT {
            holders.push(self.own()?.to_string());
        } else if let Ok(component) = self.under_own(&[meta.component().as_str()], "") {
            holders.push(component);
        }
        for artifact in meta.artifacts() {
            let (ecosystem, name) = (artifact.meta.ecosystem(), artifact.meta.name());
            if let Ok(named) = self.under(&[ARTIFACT_SPACE, ecosystem.as_str(), name.as_str()], "")
            {
                holders.push(named);
            }
        }
        Ok(holders)
    }

    /// The attestation of `subject` held in `repository`, which holds the
    /// subject: nothing put where the repository holds it, and otherwise its
    /// config and layer put, the referrer put by its digest, and listed in
    /// the subject's referrers tag where the put answers no `OCI-Subject`;
    /// where one is held already, that one listed in the tag where the
    /// registry answers no referrers API. True where it was held already
    /// (an-attestation-is-kept-only-beside-its-digest).
    fn attach_in(
        &self,
        repository: &str,
        subject: &Digest,
        referrer: &oci::Referrer,
    ) -> SeamResult<bool> {
        let descriptor = referrer.descriptor();
        if self
            .manifest_head(repository, descriptor.digest.as_str())?
            .is_some()
        {
            return Ok(match self.referrers_api(repository, subject)? {
                Some(_) => true,
                None => !self.tag_referrer(repository, subject, &descriptor)?,
            });
        }
        self.put_bytes_in(repository, &referrer.config)?;
        self.put_bytes_in(repository, &referrer.layer)?;
        let put = self.put_manifest(
            repository,
            descriptor.digest.as_str(),
            IMAGE_MANIFEST,
            &referrer.bytes,
        )?;
        if !put.lists_subject() {
            self.tag_referrer(repository, subject, &descriptor)?;
        }
        Ok(false)
    }

    /// What `digest` holds in `repository`, read as [`Store::read`]
    /// answers it; none where the repository holds no such digest.
    fn read_in(&self, repository: &str, digest: &Digest) -> SeamResult<Option<Held>> {
        let Some((bytes, typed)) = self.manifest(repository, digest)? else {
            return Ok(self.blob(repository, digest)?.map(Held::Bytes));
        };
        if !typed.artifact_type.as_deref().is_some_and(oci::is_timbers) {
            return Ok(Some(Held::Bytes(bytes)));
        }
        let none = |digest: &Digest, words: String| {
            self.unread(
                &self.url_in(repository, &format!("manifests/{digest}")),
                words,
            )
        };
        let manifest = match typed.read(&bytes).map_err(|w| none(digest, w))? {
            oci::Read::Index(index) => Manifest::Index(index),
            oci::Read::Artifact { config, layers } => {
                let Some(meta) = self.blob(repository, &config)? else {
                    return Err(none(digest, format!("its config {config} is not held")));
                };
                Manifest::Artifact {
                    meta: oci::meta(&meta).map_err(|w| none(&config, w))?,
                    layers,
                }
            }
        };
        Ok(Some(Held::Manifest(manifest)))
    }

    /// The repository of the component whose index `manifest` is: a
    /// declared component's index is held in its own repository under the
    /// repository's own too, from the publish that puts it. That repository
    /// is made, and a path past 255 characters refused, before anything is
    /// put.
    fn component_of(&self, manifest: &Manifest) -> SeamResult<Option<String>> {
        match manifest {
            Manifest::Index(index) if index.component().as_str() != REPOSITORY_COMPONENT => self
                .under_own(
                    &[index.component().as_str()],
                    &format!("the index of the component {}", index.component()),
                )
                .map(Some),
            _ => Ok(None),
        }
    }

    /// The size of a digest that `manifest` names, asked after in `own`: a
    /// blob's for an artifact, a manifest's for an index, and absent naming
    /// one not held.
    fn size_in<'a>(
        &'a self,
        own: &'a str,
        manifest: &'a Manifest,
    ) -> impl Fn(&Digest) -> SeamResult<u64> + 'a {
        move |digest| {
            let held = match manifest {
                Manifest::Artifact { .. } => self.blob_size(own, digest)?,
                Manifest::Index(_) => self.manifest_head(own, digest.as_str())?.map(|(_, s, _)| s),
            };
            held.ok_or_else(|| SeamError::absent(&self.source, digest.to_string()))
        }
    }

    /// `written` held in `own`: its config put, and the manifest put by its
    /// digest alone unless it is held, and held in the repository
    /// `component` where there is one.
    fn put_written(
        &self,
        own: &str,
        component: Option<String>,
        written: oci::Written,
    ) -> SeamResult<Put> {
        let digest = Digest::of(&written.bytes);
        let held_already = self.manifest_head(own, digest.as_str())?.is_some();
        if !held_already {
            if let Some(config) = &written.config {
                self.put_bytes_in(own, config)?;
            }
            self.put_manifest(own, digest.as_str(), written.media_type, &written.bytes)?;
        }
        if let Some(repository) = component {
            self.hold(&repository, &digest)?;
        }
        Ok(Put {
            digest,
            held_already,
        })
    }

    fn read_back(&self, tag: &str) {
        if let Some(hook) = &self.hook {
            hook(tag);
        }
    }

    /// Where `tag`, put at `to` from `former`, is found once the registry
    /// shows the put: read back, and read again at growing intervals
    /// while it answers the former place, for at most the bound from the
    /// first read that answered it, by the store's pace. A third digest is
    /// answered at once, and the former place once the bound has passed;
    /// the put is never repeated, and a registry that shows the put at
    /// once is answered with no moment read
    /// (a-store-profile-declares-whether-its-names-take-a-condition,
    /// the-registry-store-checks-a-tag-before-and-after-its-put,
    /// a-name-moves-only-from-the-digest-it-is-expected-at).
    fn shown(
        &self,
        repository: &str,
        tag: &str,
        former: Option<&Digest>,
        to: &Digest,
    ) -> SeamResult<Option<Digest>> {
        self.read_back(tag);
        let mut began = None;
        let mut wait = FIRST_WAIT;
        loop {
            let found = self.tag_at(repository, tag)?;
            if found.as_ref() == Some(to) || found.as_ref() != former {
                return Ok(found);
            }
            let began = *began.get_or_insert_with(|| self.pace.passed());
            let left = self
                .bound
                .saturating_sub(self.pace.passed().saturating_sub(began));
            if left.is_zero() {
                return Ok(found);
            }
            self.pace.wait(wait.min(left));
            wait *= 2;
        }
    }

    /// timber's referrers of `subject` in `repository`, from the
    /// referrers API or, where the registry answers none, the referrers
    /// tag; another tool's referrers are never answered.
    fn referrers(&self, repository: &str, subject: &Digest) -> SeamResult<Vec<Descriptor>> {
        Ok(match self.referrers_api(repository, subject)? {
            Some(listed) => listed,
            None => self
                .referrers_tag(repository, &tag::referrers(subject.hex()))?
                .map(|r| r.envelopes())
                .unwrap_or_default(),
        })
    }

    /// The referrers index the referrers tag `tag` of `repository` holds;
    /// none when the tag names nothing, and refused naming it when it
    /// names no image index.
    fn referrers_tag(&self, repository: &str, tag: &str) -> SeamResult<Option<Referrers>> {
        let url = self.url_in(repository, &format!("manifests/{tag}"));
        let answered = self.send(
            repository,
            Method::GET,
            &url,
            &[("accept", IMAGE_INDEX)],
            None,
        )?;
        match answered.status {
            StatusCode::OK => answered.referrers().map(Some).map_err(|words| {
                SeamError::refused(
                    &self.source,
                    Why::Said,
                    Some(format!(
                        "the referrers tag {tag} holds no image index: {words}"
                    )),
                )
            }),
            StatusCode::NOT_FOUND => Ok(None),
            _ => Err(self.other(&url, &answered)),
        }
    }

    /// The referrers of `subject` in `repository` that hold a claim of
    /// timber's, as the referrers API answers them, every
    /// page of it; none where the registry answers no referrers API. The
    /// request names no type, since a registry may answer the one type
    /// asked for alone.
    fn referrers_api(
        &self,
        repository: &str,
        subject: &Digest,
    ) -> SeamResult<Option<Vec<Descriptor>>> {
        let mut url = self.url_in(repository, &format!("referrers/{subject}"));
        let mut listed: Vec<Descriptor> = Vec::new();
        let mut first = true;
        loop {
            let answered = self.send(
                repository,
                Method::GET,
                &url,
                &[("accept", IMAGE_INDEX)],
                None,
            )?;
            match answered.status {
                StatusCode::OK => {}
                StatusCode::NOT_FOUND if first => return Ok(None),
                _ => return Err(self.other(&url, &answered)),
            }
            let page = answered
                .referrers()
                .map_err(|words| self.unread(&url, words))?;
            for descriptor in page.envelopes() {
                if !listed.iter().any(|d| d.digest == descriptor.digest) {
                    listed.push(descriptor);
                }
            }
            match self.client.next_page(&answered)? {
                Some(next) => url = next,
                None => return Ok(Some(listed)),
            }
            first = false;
        }
    }

    /// `referrer` listed in `subject`'s referrers tag of `repository`
    /// by a merge: the tag read, every entry there kept and the referrer
    /// added once, the index put, and the tag read back. True when this
    /// call put it. The tag is a list each writer adds to, not a name, so
    /// a read back that lacks the entry, another writer's put over it, is
    /// merged again from a fresh read, at growing intervals, for at most
    /// the profile's bound from the first such read back, by the store's
    /// pace. Once the bound has passed it is answered unreadable naming
    /// the tag and the referrer
    /// (a-referrer-joins-its-subjects-referrers-tag-by-a-merge).
    fn tag_referrer(
        &self,
        repository: &str,
        subject: &Digest,
        referrer: &Descriptor,
    ) -> SeamResult<bool> {
        let tag = tag::referrers(subject.hex());
        let mut put = false;
        let mut began = None;
        let mut wait = FIRST_WAIT;
        loop {
            let mut referrers = self
                .referrers_tag(repository, &tag)?
                .unwrap_or_else(Referrers::empty);
            if !referrers.add(referrer) {
                return Ok(put);
            }
            self.put_manifest(repository, &tag, IMAGE_INDEX, &referrers.bytes())?;
            put = true;
            self.read_back(&tag);
            let back = self.referrers_tag(repository, &tag)?;
            if back.is_some_and(|r| r.lists(&referrer.digest)) {
                return Ok(true);
            }
            let began = *began.get_or_insert_with(|| self.pace.passed());
            let left = self
                .bound
                .saturating_sub(self.pace.passed().saturating_sub(began));
            if left.is_zero() {
                return Err(SeamError::unreadable(
                    &self.source,
                    format!("the referrers tag {tag}"),
                    Some(format!(
                        "the referrers tag {tag} no longer lists {} once it was pushed: another \
                         writer pushed over it",
                        referrer.digest
                    )),
                ));
            }
            self.pace.wait(wait.min(left));
            wait *= 2;
        }
    }

    /// The envelope the referrer `referrer` of `repository` holds, byte
    /// for byte.
    fn envelope(&self, repository: &str, referrer: &Descriptor) -> SeamResult<Envelope> {
        let at = |digest: &Digest, words: String| {
            self.unread(
                &self.url_in(repository, &format!("manifests/{digest}")),
                words,
            )
        };
        let Some((bytes, _)) = self.manifest(repository, &referrer.digest)? else {
            return Err(at(
                &referrer.digest,
                format!(
                    "the referrers list names {}, which the registry does not hold",
                    referrer.digest
                ),
            ));
        };
        let layer = oci::referred(&bytes).map_err(|words| at(&referrer.digest, words))?;
        let Some(bytes) = self.blob(repository, &layer.digest)? else {
            return Err(self.unread(
                &self.url_in(repository, &format!("blobs/{}", layer.digest)),
                format!(
                    "the referrer {} names {}, which the registry does not hold",
                    referrer.digest, layer.digest
                ),
            ));
        };
        Envelope::read(&bytes).map_err(|e| {
            self.unread(
                &self.url_in(repository, &format!("blobs/{}", layer.digest)),
                e.to_string(),
            )
        })
    }
}

/// Every operation below that reaches the repository's own, its
/// components' or its cache repositories reads the mark of a root left
/// first, once in the store's life, and is refused naming where the
/// repository moved where the mark names a root this store does not carry
/// to, with nothing written; an artifact's name, and the digests it
/// reaches, are read as before. A push's store reads no mark, and writes
/// its cache entries at a root left as at any root
/// (a-moved-repositorys-first-publish-carries-its-history). The listing
/// and the removal of cache entries read no mark either, and reach the
/// bound build profile's cache repository alone
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed;
/// the-registry-store-on-githubs-registry-asks-to-pull-and-push).
impl Store for Registry {
    /// Refused where no tag can hold the name ([`tag::of`]): a declared
    /// component's version by its own tag alone, since its component is the
    /// repository's, as [`Registry::place`] holds it.
    fn takes_name(&self, name: &Name) -> SeamResult<()> {
        let version = name.as_version().map(|(_, tag)| Name::new(tag));
        self.tag(version.as_ref().unwrap_or(name)).map(drop)
    }

    /// The blob asked after first, and uploaded only when it is not held,
    /// in the repository's own, or, for a store bound for a push, its
    /// cache repository; the binding's answer where the store is bound
    /// for no repository, with nothing written
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        let own = self.own()?;
        match self.cache_repository()? {
            Some(cache) if self.push => self.put_bytes_in(&cache, bytes),
            _ => self.put_bytes_in(own, bytes),
        }
    }

    /// The manifest the layout writes, in the repository's own, each
    /// digest it names asked after first, absent naming the first not
    /// held; the config put, and the manifest put by its digest alone
    /// unless it is held; the binding's answer where the store is bound
    /// for no repository.
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        let own = self.own()?;
        let component = self.component_of(manifest)?;
        let written = oci::write(manifest, &self.source, &self.size_in(own, manifest))?;
        self.put_written(own, component, written)
    }

    /// The manifest written and held as [`Registry::put_artifact`] holds
    /// one; refused before anything is put where its bytes are not
    /// `digest`'s.
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        let own = self.own()?;
        let component = self.component_of(manifest)?;
        let size = self.size_in(own, manifest);
        let written = oci::write_at(manifest, digest, &self.source, &size)?;
        self.put_written(own, component, written)
    }

    /// The envelope pushed as a referrer of `subject` into each
    /// repository that holds the subject, by a `HEAD` of it: the
    /// repository's own, each repository the subject was reached in, and,
    /// for timber's index, its component's repository and each of its
    /// artifacts' names' repositories, read from the index's own
    /// annotations; and the one a read found it in. A kept public
    /// package's artifact is reached through its upstream name, so the
    /// upstream space's repository is among those it was reached in, and
    /// a claim on it is written there too
    /// (timber-reads-public-packages-through-a-pull-through-cache). Each is written only
    /// where the attestation is missing, and listed in the subject's
    /// referrers tag where the registry answers the push with no
    /// `OCI-Subject`. Held already only where every holder held it, so an
    /// attach again after one that failed partway writes what the first
    /// left out. The subject is found as a read finds it: absent where it
    /// is no manifest held, and the binding's answer where the store is
    /// bound for no repository, with nothing written
    /// (an-attestation-is-kept-only-beside-its-digest).
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        let own = self.own()?.to_string();
        let found = self.find(subject, |r| self.manifest_head(r, subject.as_str()))?;
        let Some((found_in, (media_type, size, _))) = found else {
            return Err(SeamError::absent(&self.source, subject.to_string()));
        };
        let mut holders = vec![own];
        holders.extend(self.reached_in(subject));
        if media_type == IMAGE_INDEX {
            holders.extend(self.holders_of_index(&found_in, subject)?);
        }
        holders.push(found_in.clone());
        let described = Descriptor {
            media_type,
            digest: subject.clone(),
            size,
            artifact_type: None,
            annotations: Default::default(),
        };
        let referrer = oci::referrer(described, attestation);
        let mut held_already = true;
        let mut asked: Vec<&String> = Vec::new();
        for repository in &holders {
            if asked.contains(&repository) {
                continue;
            }
            asked.push(repository);
            if *repository != found_in
                && self.manifest_head(repository, subject.as_str())?.is_none()
            {
                continue;
            }
            held_already &= self.attach_in(repository, subject, &referrer)?;
        }
        Ok(Put {
            digest: attestation.digest(),
            held_already,
        })
    }

    /// Every envelope that a claim of timber's holds for `digest`, in the
    /// repository a read finds it in, from the referrers API or, where the registry answers none, the referrers tag;
    /// another tool's referrers are never answered, and bytes, which
    /// attach never makes a subject, have none.
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        let found = self.find(digest, |r| self.manifest_head(r, digest.as_str()))?;
        let Some((repository, _)) = found else {
            return match self.find(digest, |r| self.blob_size(r, digest))? {
                Some(_) => Ok(Vec::new()),
                None => Err(SeamError::absent(&self.source, digest.to_string())),
            };
        };
        self.referrers(&repository, digest)?
            .iter()
            .map(|referrer| self.envelope(&repository, referrer))
            .collect()
    }

    /// The name's tag read first and moved only from `expected`, by that
    /// read's best effort, the manifest `to` names put under it, or the
    /// cache manifest of the bytes it names, and the tag read back until
    /// the registry shows the put: refused naming where it is otherwise,
    /// before the put or after it, the place it was moved from once the
    /// bound has passed, and nothing is retried
    /// (a-store-profile-declares-whether-its-names-take-a-condition,
    /// the-registry-store-checks-a-tag-before-and-after-its-put,
    /// a-name-moves-only-from-the-digest-it-is-expected-at). A kept public
    /// package's name at its artifact holds the artifact, its config and
    /// layer blobs and its attestations in the upstream space's
    /// repository before the tag is put, mounted or uploaded
    /// (timber-reads-public-packages-through-a-pull-through-cache). A make
    /// is a write: the binding's answer where the store is bound for no
    /// repository, an artifact's or an upstream name among them, with
    /// nothing written.
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.own()?;
        let place = self.place(name)?;
        let (repository, tag) = (&place.repository, &place.tag);
        let at = self.tag_at(repository, tag)?;
        if at.as_ref() != expected {
            return Err(SeamError::refused(&self.source, Why::NameAt { at }, None));
        }
        let (media_type, bytes) = self.named_at(name, &place, to)?;
        self.put_manifest(repository, tag, &media_type, &bytes)?;
        let found = self.shown(repository, tag, at.as_ref(), to)?;
        if found.as_ref() == Some(to) {
            self.keep(to, repository);
            return Ok(());
        }
        let said =
            (found == at).then(|| {
                format!(
                "the registry still answered {tag} at {}, where it was before {to} was put under \
                 it, {:?} after the put, and it was not put again",
                found.as_ref().map_or_else(|| "nothing".into(), Digest::to_string),
                self.bound
            )
            });
        Err(SeamError::refused(
            &self.source,
            Why::NameAt { at: found },
            said,
        ))
    }

    /// The digest the name's tag names, the bytes' at a cache manifest,
    /// kept as reached in the name's repository, so a read of it asks
    /// there first.
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        let place = self.place(name)?;
        let digest = self
            .tag_at(&place.repository, &place.tag)?
            .ok_or_else(|| SeamError::absent(&self.source, format!("name {name}")))?;
        self.keep(&digest, &place.repository);
        Ok(digest)
    }

    /// The manifest held under `digest`, read in its form when it is
    /// timber's, an artifact's metadata from its config; any other
    /// manifest's bytes, or a blob's; asked of each repository the
    /// digest was reached in, then the repository's own and, where it
    /// holds no such digest, the bound build profile's cache repository,
    /// so bytes a push left there are read
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks,
    /// an-artifacts-name-points-at-its-versions-index,
    /// every-record-is-readable-with-no-timber-process-running).
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.find(digest, |r| self.read_in(r, digest))?
            .map(|(_, held)| held)
            .ok_or_else(|| SeamError::absent(&self.source, digest.to_string()))
    }

    /// The manifest held under `digest` as the registry sends it, or the
    /// blob, asked of the repositories that [`Store::read`] asks, in its
    /// order.
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        let bytes_in = |repository: &str| match self.manifest(repository, digest)? {
            Some((bytes, _)) => Ok(Some(bytes)),
            None => self.blob(repository, digest),
        };
        self.find(digest, bytes_in)?
            .map(|(_, bytes)| bytes)
            .ok_or_else(|| SeamError::absent(&self.source, digest.to_string()))
    }

    /// The versions of `name` of `ecosystem`, each tag of the name's
    /// repository read back but its index's referrers tag, which
    /// `tag::of` gives no name, every page of its tag list followed; the
    /// empty list where the registry holds no such repository or it
    /// holds no tag, and unreadable naming the repository and a tag that
    /// does not read back as one the store wrote, never leaving it out,
    /// or naming a page after the first that is not found, never a part
    /// of the list answered as the whole
    /// (absent-refused-and-unreadable-are-three-answers,
    /// an-artifacts-name-points-at-its-versions-index).
    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        #[derive(Deserialize)]
        struct Tags {
            #[serde(default)]
            tags: Option<Vec<String>>,
        }
        let repository = self.under(
            &[ARTIFACT_SPACE, ecosystem.as_str(), name.as_str()],
            &format!("the {ecosystem} name {name}"),
        )?;
        let mut url = self.url_in(&repository, "tags/list");
        let mut versions = Vec::new();
        let mut first = true;
        loop {
            let answered = self.send(&repository, Method::GET, &url, &[], None)?;
            match answered.status {
                StatusCode::OK => {}
                StatusCode::NOT_FOUND if first => return Ok(versions),
                StatusCode::NOT_FOUND => {
                    return Err(self.unread(
                        &url,
                        format!(
                            "{}/{repository} answered a page of its tag list and then not the \
                             next, so its versions were not all read: {}",
                            self.host,
                            answered.words()
                        ),
                    ))
                }
                _ => return Err(self.other(&url, &answered)),
            }
            let page: Tags = answered.json().map_err(|words| self.unread(&url, words))?;
            for written in page.tags.unwrap_or_default() {
                if tag::is_referrers(&written) {
                    continue;
                }
                let Some(version) = tag::read(&written) else {
                    if let Some(words) = answered.withheld() {
                        return Err(self.unread(&url, words));
                    }
                    return Err(SeamError::unreadable(
                        &self.source,
                        format!("the tag {written} of {}/{repository}", self.host),
                        Some(format!(
                            "{}/{repository} holds the tag {written}, which names no version \
                             of {ecosystem} {name} as this store writes one",
                            self.host
                        )),
                    ));
                };
                versions.push(Version::new(version));
            }
            match self.client.next_page(&answered)? {
                Some(next) => url = next,
                None => return Ok(versions),
            }
            first = false;
        }
    }

    /// A cache entry for each tag of the bound build profile's cache
    /// repository, a subject's referrers tag passed over, and then a signed
    /// result for each tag of `cache/runs`; each its cache manifest's bytes
    /// and moment, or its own answer where the tag names another manifest or
    /// one that cannot be read, or is in `cache/runs` and no result's
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// A page that was read is listed whatever text it holds, and an entry's
    /// own answer names no tag that holds the registry's credential.
    /// A repository the registry does not hold lists none.
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        let repository = self.cache_space()?;
        let mut entries = Vec::new();
        for (written, withheld) in self.cache_tags(&repository)? {
            if tag::is_referrers(&written) {
                continue;
            }
            let build = BuildId::new(tag::read(&written).unwrap_or_else(|| written.clone()));
            let entry = self.cache_entry(&repository, &written);
            entries.push((build, self.as_listed(&repository, entry, withheld)));
        }
        let results = self.unread_space(RUNS_SPACE, RESULTS)?;
        for (written, withheld) in self.cache_tags(&results)? {
            let result = if tag::is_referrers(&written) {
                self.cache_entry(&results, &written)
            } else {
                Err(SeamError::unreadable(
                    &self.source,
                    format!("the tag {written} of {}/{results}", self.host),
                    Some("a signed result's tag is sha256- and 64 lowercase hex digits".into()),
                ))
            };
            let result = self.as_listed(&results, result, withheld);
            entries.push((BuildId::new(format!("{RUNS_SPACE}/{written}")), result));
        }
        Ok(entries)
    }

    /// The entry of `build`, or the signed result listed as
    /// `runs/sha256-<hex>`, removed by deleting the cache manifest its tag
    /// names, once that manifest, read right before, is found to name the
    /// bytes and the moment `listed`; refused naming the bytes it names or
    /// the moment it has otherwise, or naming the tag where it names no
    /// cache manifest, and absent where the repository holds no such tag,
    /// with nothing deleted. The delete names the manifest by its own
    /// digest, and a push after the read writes another manifest, so it
    /// takes nothing of that push
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    /// A delete the registry answers 404 is absent, and any other answer
    /// it does not take is refused in its words, or unreadable for a 5xx
    /// (absent-refused-and-unreadable-are-three-answers).
    fn remove_cache_entry(&self, build: &BuildId, listed: &Pushed) -> SeamResult<()> {
        let (repository, tag) = match self.result_tag(&cache_name(build))? {
            Some(result) => (self.unread_space(RUNS_SPACE, RESULTS)?, result),
            None => (self.cache_space()?, self.tag(&Name::new(build.as_str()))?),
        };
        let absent = || SeamError::absent(&self.source, format!("cache entry {build}"));
        let Some(answered) = self.tagged(&repository, &tag)? else {
            return Err(absent());
        };
        let manifest = answered.digest();
        let refused = |why, said| Err(SeamError::refused(&self.source, why, said));
        let unreadable = |words| {
            let url = self.url_in(&repository, &format!("manifests/{tag}"));
            self.unread(&url, words)
        };
        let Some(layer) = answered.cached().map_err(unreadable)? else {
            return refused(
                Why::Said,
                Some(format!(
                    "the tag {tag} of {}/{repository} names {manifest}, which is no cache \
                     manifest, and a cache entry is removed only by deleting its cache manifest",
                    self.host
                )),
            );
        };
        if layer != listed.digest {
            return refused(Why::NameAt { at: Some(layer) }, None);
        }
        let at = answered.cache_pushed().map_err(unreadable)?;
        if at != listed.at {
            return refused(Why::PushedAgain { at }, None);
        }
        match &self.github {
            Some(api) => self.delete_version(api, &repository, &manifest),
            None => self.delete_manifest(&repository, &manifest, build),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use timber_seams::{
        artifact_name, Artifact, ArtifactMeta, ComponentName, IndexMeta, Signature, SignerId,
        IN_TOTO,
    };

    use super::oci::names;
    use super::stub::{Behaviour, Fault, Stub, Uploaded};
    use super::*;
    use serde_json::{json, Value};

    /// What a version a store holds is: its index, its artifacts, and
    /// the bytes and configs they name.
    struct Offered {
        index: Digest,
        artifacts: Vec<Digest>,
        blobs: Vec<Digest>,
    }

    fn meta(ecosystem: &str, name: &str) -> ArtifactMeta {
        ArtifactMeta::new(
            Ecosystem::new(ecosystem),
            EcosystemName::new(name),
            Version::new("1.3.0"),
        )
        .unwrap()
    }

    /// A version of `component` with an artifact of each `(ecosystem,
    /// name)`, put into `store` with an attestation on its index.
    fn published(store: &Registry, component: &str, names: &[(&str, &str)]) -> Offered {
        offered(store, component, names, false)
    }

    /// A version as a publish puts it: each artifact put with an
    /// attestation on it, then the index with one on it.
    fn attested(store: &Registry, component: &str, names: &[(&str, &str)]) -> Offered {
        offered(store, component, names, true)
    }

    /// A version of `component` with an artifact of each `(ecosystem,
    /// name)`, put into `store` with an attestation on its index, and,
    /// where `on_artifacts`, one on each artifact before the index is
    /// put.
    fn offered(
        store: &Registry,
        component: &str,
        names: &[(&str, &str)],
        on_artifacts: bool,
    ) -> Offered {
        let mut artifacts = Vec::new();
        let mut blobs = Vec::new();
        for (ecosystem, name) in names {
            let layer = store
                .put_bytes(format!("{ecosystem} {name} {component}").as_bytes())
                .unwrap()
                .digest;
            let manifest = Manifest::Artifact {
                meta: meta(ecosystem, name),
                layers: vec![layer.clone()],
            };
            let digest = store.put_artifact(&manifest).unwrap().digest;
            if on_artifacts {
                store
                    .attach(&digest, &claim(&format!("a claim on {ecosystem} {name}")))
                    .unwrap();
            }
            blobs.push(Digest::of(&timber_seams::canonical(&meta(ecosystem, name))));
            blobs.push(layer);
            artifacts.push(Artifact {
                digest,
                meta: meta(ecosystem, name),
            });
        }
        let index = IndexMeta::new(
            ComponentName::new(component),
            Version::new("1.3.0"),
            artifacts.clone(),
        )
        .unwrap();
        let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
        let envelope = Envelope::signed(
            IN_TOTO,
            b"a claim".to_vec(),
            Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        );
        store.attach(&index, &envelope).unwrap();
        Offered {
            index,
            artifacts: artifacts.into_iter().map(|a| a.digest).collect(),
            blobs,
        }
    }

    /// A store under the root `acme/store` of `stub`, bound for the
    /// repository `owner/name`, its clock fixed at [`AT`] and its pace
    /// paused, so it reads no real clock and never sleeps
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    fn store_for(stub: &Stub, owner: &str, name: &str) -> Registry {
        Registry::new(&stub.repository("acme/store"))
            .unwrap()
            .for_repository(Ok(RepositoryName {
                owner: owner.into(),
                name: name.into(),
            }))
            .with_clock(Box::new(|| AT))
            .paced_by(Paused::default())
    }

    /// A paused clock for a store's read back: no time passes but the
    /// waits it is asked for, each kept.
    #[derive(Clone, Default)]
    struct Paused {
        waits: std::rc::Rc<RefCell<Vec<Duration>>>,
    }

    impl Pace for Paused {
        fn passed(&self) -> Duration {
            self.waits.borrow().iter().sum()
        }

        fn wait(&self, wait: Duration) {
            self.waits.borrow_mut().push(wait);
        }
    }

    #[test]
    fn a_tag_still_at_its_former_place_is_read_again_on_the_stores_pace_until_the_bound_passes() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let paused = Paused::default();
        let mut site = store(&stub).paced_by(paused.clone());
        let first = published(&site, REPOSITORY_COMPONENT, &[("eco", "site")]).index;
        let second = published(&site, REPOSITORY_COMPONENT, &[("eco", "app")]).index;
        let name = Name::new("v1.2.0");
        site.name(&name, &first, None).unwrap();
        assert!(
            paused.waits.borrow().is_empty(),
            "a put the registry showed at once was waited on"
        );
        let (lagging, former) = (stub.clone(), first.clone());
        site.between_put_and_read_back(move |tag| {
            lagging.tag("acme/store/acme/site", tag, &former);
        });
        match site.name(&name, &second, Some(&first)) {
            Err(SeamError::Refused(r)) => {
                assert_eq!(
                    r.why,
                    Why::NameAt {
                        at: Some(first.clone())
                    }
                );
                assert_eq!(
                    r.said,
                    Some(format!(
                        "the registry still answered v1.2.0 at {first}, where it was before \
                         {second} was put under it, 30s after the put, and it was not put again"
                    ))
                );
            }
            other => panic!("a tag left at its former place answered {other:?}"),
        }
        let ms = Duration::from_millis;
        assert_eq!(
            *paused.waits.borrow(),
            [
                ms(250),
                ms(500),
                ms(1_000),
                ms(2_000),
                ms(4_000),
                ms(8_000),
                ms(14_250)
            ]
        );
    }

    /// A store under the root `acme/store` of `stub`, bound for the
    /// repository `acme/site`, whose own is `acme/store/acme/site`.
    fn store(stub: &Stub) -> Registry {
        store_for(stub, "acme", "site")
    }

    fn named(ecosystem: &str, name: &str, version: &str) -> Name {
        artifact_name(
            &Ecosystem::new(ecosystem),
            &EcosystemName::new(name),
            &Version::new(version),
        )
    }

    fn repository(owner: &str, name: &str) -> RepositoryName {
        RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }
    }

    /// The root `from` of `stub` marked moved to `to`, as a carry writes
    /// the mark: the bytes put and `moved` named at them from nothing.
    fn marked(stub: &Stub, from: (&str, &str), to: (&str, &str)) -> Digest {
        let to = repository(to.0, to.1);
        let carrying = store_for(stub, from.0, from.1).carrying_to(to.clone());
        let bytes = carrying
            .put_bytes(&MovedTo { to }.to_bytes())
            .unwrap()
            .digest;
        carrying.name(&moved_name(), &bytes, None).unwrap();
        bytes
    }

    /// What `acme/app` published before it moved: `web`'s version named
    /// by its artifact, its version's name and `beta` at its index, and
    /// a cache entry.
    struct Before {
        index: Digest,
        artifact: Name,
        version: Name,
        channel: Name,
        entry: Name,
    }

    fn published_before(stub: &Stub) -> Before {
        let app = store_for(stub, "acme", "app").bound_for("moon", false);
        let version = published(&app, "web", &[("eco", "site")]);
        let before = Before {
            index: version.index.clone(),
            artifact: named("eco", "site", "1.3.0"),
            version: Name::new("web:web-v1.3.0"),
            channel: Name::new("channel/web/beta"),
            entry: Name::new("cache/b7e1"),
        };
        for name in [&before.artifact, &before.version, &before.channel] {
            app.name(name, &version.index, None).unwrap();
        }
        let bytes = app.put_bytes(b"a cache entry").unwrap().digest;
        app.name(&before.entry, &bytes, None).unwrap();
        before
    }

    fn root_moved(answer: SeamResult<()>, from: (&str, &str), to: (&str, &str)) {
        match answer {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.why,
                Why::RootMoved {
                    from: repository(from.0, from.1),
                    to: repository(to.0, to.1),
                }
            ),
            other => panic!("a root marked moved answered {other:?}"),
        }
    }

    /// Every operation of the repository's own spaces `store` is asked.
    fn own_operations(store: &Registry, before: &Before) -> Vec<SeamResult<()>> {
        vec![
            store.resolve(&before.channel).map(drop),
            store.resolve(&before.version).map(drop),
            store.resolve(&before.entry).map(drop),
            store.claims_of(&before.index).map(drop),
            store.read(&before.index).map(drop),
            store.put_bytes(b"after the move").map(drop),
            store
                .put_artifact(&Manifest::Artifact {
                    meta: meta("eco", "site"),
                    layers: vec![],
                })
                .map(drop),
            store
                .attach(&before.index, &claim("after the move"))
                .map(drop),
            store.name(&Name::new("channel/web/stable"), &before.index, None),
        ]
    }

    #[test]
    fn a_root_marked_moved_refuses_every_operation_of_its_own_spaces_and_writes_nothing() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let before = published_before(&stub);
        marked(&stub, ("acme", "app"), ("Acme", "Site"));
        let app = store_for(&stub, "Acme", "App").bound_for("moon", false);
        let since = stub.asked().len();
        for answer in own_operations(&app, &before) {
            root_moved(answer, ("acme", "app"), ("acme", "site"));
        }
        assert_eq!(writes(&stub, since), Vec::<String>::new());
        assert!(stub.asked()[since..]
            .iter()
            .all(|a| a.method == "GET" || a.method == "HEAD"));
    }

    #[test]
    fn a_root_marked_moved_still_reads_an_artifacts_name_and_its_claims() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let before = published_before(&stub);
        marked(&stub, ("acme", "app"), ("acme", "site"));
        let app = store_for(&stub, "acme", "app");
        let (read, asked) = asked_while(&stub, || {
            let index = app.resolve(&before.artifact).unwrap();
            assert_eq!(index, before.index);
            assert!(matches!(
                app.read(&index),
                Ok(Held::Manifest(Manifest::Index(_)))
            ));
            assert_eq!(app.claims_of(&index).unwrap().len(), 1);
            app.versions(&Ecosystem::new("eco"), &EcosystemName::new("site"))
        });
        assert_eq!(read, Ok(vec![Version::new("1.3.0")]));
        assert_eq!(asked, ["acme/store/artifact/eco/site"]);
    }

    #[test]
    fn a_store_carrying_to_the_root_a_mark_names_reads_and_writes_past_it() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let before = published_before(&stub);
        marked(&stub, ("acme", "app"), ("acme", "site"));
        let carrying = store_for(&stub, "acme", "app")
            .bound_for("moon", false)
            .carrying_to(repository("Acme", "Site"));
        assert_eq!(carrying.resolve(&before.channel), Ok(before.index.clone()));
        assert_eq!(carrying.resolve(&before.version), Ok(before.index.clone()));
        assert_eq!(carrying.claims_of(&before.index).unwrap().len(), 1);
        assert!(carrying.put_bytes(b"read past the mark").is_ok());
        assert!(carrying.resolve(&before.entry).is_ok());
    }

    #[test]
    fn a_store_carrying_elsewhere_than_the_mark_names_is_refused() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let before = published_before(&stub);
        marked(&stub, ("acme", "app"), ("acme", "site"));
        let carrying = store_for(&stub, "acme", "app").carrying_to(repository("acme", "web"));
        root_moved(
            carrying.resolve(&before.channel).map(drop),
            ("acme", "app"),
            ("acme", "site"),
        );
    }

    #[test]
    fn the_mark_written_is_a_tag_of_the_repositorys_own_through_a_cache_manifest() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let bytes = marked(&stub, ("acme", "app"), ("acme", "site"));
        assert_eq!(
            bytes,
            Digest::of(br#"{"moved_to":"acme/site"}"#),
            "the mark's bytes"
        );
        let own = stub.held("acme/store/acme/app").unwrap();
        let at = own.tags.get("moved").expect("no tag moved").clone();
        assert_eq!(oci::cached(&own.manifests[&at].1), Ok(Some(bytes.clone())));
        assert!(own.blobs.contains_key(&bytes));
        assert_eq!(stub.repositories(), ["acme/store/acme/app"]);
        let carrying = store_for(&stub, "acme", "app").carrying_to(repository("acme", "site"));
        assert_eq!(carrying.resolve(&moved_name()), Ok(bytes));
    }

    #[test]
    fn a_pushs_store_at_a_root_marked_moved_writes_its_cache_and_reads_no_mark() {
        let stub = Stub::start(Behaviour::default(), &[]);
        marked(&stub, ("acme", "app"), ("acme", "site"));
        let since = stub.asked().len();
        let push = store_for(&stub, "acme", "app").bound_for("moon", true);
        let bytes = push.put_bytes(b"a pre-move build's entry").unwrap().digest;
        let entry = Name::new("cache/b7e1");
        push.name(&entry, &bytes, None).unwrap();
        assert_eq!(push.resolve(&entry), Ok(bytes.clone()));
        let asked = &stub.asked()[since..];
        assert!(
            asked
                .iter()
                .all(|a| a.repository() == Some("acme/store/acme/app/cache/moon")),
            "{asked:#?}"
        );
        assert!(!asked.iter().any(|a| a.path.ends_with("/manifests/moved")));
        let cache = stub.held("acme/store/acme/app/cache/moon").unwrap();
        assert!(cache.blobs.contains_key(&bytes));
        assert!(cache.tags.contains_key("b7e1"));
    }

    #[test]
    fn a_mark_that_cannot_be_read_is_unreadable_naming_it() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let writer = store_for(&stub, "acme", "app").carrying_to(repository("acme", "site"));
        let bytes = writer.put_bytes(b"no mark at all").unwrap().digest;
        writer.name(&moved_name(), &bytes, None).unwrap();
        let app = store_for(&stub, "acme", "app");
        match app.resolve(&Name::new("channel/beta")) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, *app.source());
                assert!(u.what.contains("the mark moved"), "{}", u.what);
                assert!(
                    u.said
                        .as_deref()
                        .is_some_and(|s| s.contains("holds no mark naming a root")),
                    "{:?}",
                    u.said
                );
            }
            other => panic!("a mark that is no mark answered {other:?}"),
        }
    }

    #[test]
    fn an_artifacts_name_is_a_tag_of_its_own_repository_holding_its_index() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let version = published(&store, "web", &[("eco", "site"), ("eco", "cli")]);
        let name = named("eco", "site", "1.3.0");
        store.name(&name, &version.index, None).unwrap();
        assert_eq!(store.resolve(&name), Ok(version.index.clone()));

        let held = stub.held("acme/store/artifact/eco/site").unwrap();
        assert_eq!(held.tags.get("1.3.0"), Some(&version.index));
        for digest in std::iter::once(&version.index).chain(&version.artifacts) {
            assert!(held.manifests.contains_key(digest), "{digest} not held");
        }
        for blob in &version.blobs {
            assert!(held.blobs.contains_key(blob), "{blob} not held");
        }
        assert_eq!(
            stub.repositories(),
            [
                "acme/store/acme/site",
                "acme/store/acme/site/web",
                "acme/store/artifact/eco/site"
            ]
        );
        let own = stub.held("acme/store/acme/site").unwrap();
        assert!(
            own.tags.keys().all(|t| t.starts_with("sha256-")),
            "{:?}",
            own.tags
        );
        assert!(
            held.tags.contains_key(&tag::referrers(version.index.hex())),
            "the attestation on the index was not held in the artifact's repository: {:?}",
            held.tags
        );
        // The index, its two artifacts, the attestation and its subject's
        // referrers tag.
        assert_eq!(held.manifests.len(), 5, "{:?}", held.manifests.keys());
        assert_eq!(store.claims_of(&version.index).unwrap().len(), 1);
    }

    /// The writes `stub` was asked since its request `since`, as method
    /// and path without the query.
    fn writes(stub: &Stub, since: usize) -> Vec<String> {
        stub.asked()[since..]
            .iter()
            .filter(|a| a.method == "PUT" || a.method == "POST")
            .map(|a| format!("{} {}", a.method, a.path.split('?').next().unwrap()))
            .collect()
    }

    #[test]
    fn an_entry_named_from_bytes_the_repositorys_own_holds_is_held_in_its_cache_repository() {
        for declines_mounts in [false, true] {
            let stub = Stub::start(
                Behaviour {
                    declines_mounts,
                    ..Behaviour::default()
                },
                &[],
            );
            let store = store(&stub).bound_for("moon", false);
            let bytes = store.put_bytes(b"a cache entry").unwrap().digest;
            let before = stub.asked().len();
            let entry = Name::new("cache/b7e1");
            store.name(&entry, &bytes, None).unwrap();
            assert_eq!(store.resolve(&entry), Ok(bytes.clone()));

            let cache = "/v2/acme/store/acme/site/cache/moon";
            let written = writes(&stub, before);
            assert!(
                written.iter().all(|w| w.contains(cache)),
                "{declines_mounts}: {written:#?}"
            );
            let tag = written
                .iter()
                .position(|w| w.ends_with("/manifests/b7e1"))
                .unwrap();
            let manifest = written
                .iter()
                .position(|w| w.contains("/manifests/sha256:"))
                .unwrap();
            let blob = written
                .iter()
                .position(|w| w.contains("/blobs/uploads/"))
                .unwrap();
            assert!(blob < manifest && manifest < tag, "{written:#?}");
            let held = stub.held("acme/store/acme/site/cache/moon").unwrap();
            assert_eq!(
                held.blobs.get(&bytes).map(|b| Digest::of(b)),
                Some(bytes.clone())
            );
            assert!(held.tags.contains_key("b7e1"));
        }
    }

    #[test]
    fn a_pushs_cache_entry_is_held_in_the_cache_repository_alone() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let push = store(&stub).bound_for("moon", true);
        let bytes = push.put_bytes(b"a cache entry").unwrap().digest;
        let entry = Name::new("cache/b7e1");
        push.name(&entry, &bytes, None).unwrap();
        assert_eq!(push.resolve(&entry), Ok(bytes.clone()));
        assert!(
            stub.asked()
                .iter()
                .all(|a| a.repository() == Some("acme/store/acme/site/cache/moon")),
            "the repository's own was asked: {:#?}",
            stub.asked()
        );
        assert_eq!(stub.repositories(), ["acme/store/acme/site/cache/moon"]);
        let held = stub.held("acme/store/acme/site/cache/moon").unwrap();
        assert!(held.blobs.contains_key(&bytes));
        let at = held.tags["b7e1"].clone();
        assert_eq!(oci::cached(&held.manifests[&at].1), Ok(Some(bytes.clone())));

        let sync = store(&stub).bound_for("moon", false);
        let resolved = sync.resolve(&entry).unwrap();
        assert_eq!(
            sync.read(&resolved),
            Ok(Held::Bytes(b"a cache entry".to_vec()))
        );
    }

    /// The moment a fixed clock answers in these tests.
    const AT: u64 = 1_793_000_000;

    /// The manifest a tag of `repository` names, as `stub` holds it.
    fn tagged(stub: &Stub, repository: &str, tag: &str) -> (Digest, Vec<u8>) {
        let held = stub.held(repository).unwrap();
        let at = held.tags.get(tag).expect("the tag").clone();
        let bytes = held.manifests[&at].1.clone();
        (at, bytes)
    }

    /// The cache repository of `acme/site` for `moon` under `acme/store`.
    const CACHE_OF_SITE: &str = "acme/store/acme/site/cache/moon";

    /// A push's store for `acme/site` whose clock answers `at`.
    fn pushing_at(stub: &Stub, at: u64) -> Registry {
        store(stub)
            .bound_for("moon", true)
            .with_clock(Box::new(move || at))
    }

    /// The entry of `build` written at `bytes` by a push at `at`.
    fn entry_at(stub: &Stub, build: &str, bytes: &[u8], at: u64) -> Digest {
        let push = pushing_at(stub, at);
        let digest = push.put_bytes(bytes).unwrap().digest;
        push.name(&Name::new(format!("cache/{build}")), &digest, None)
            .unwrap();
        digest
    }

    /// `bytes` as an entry of theirs put at [`AT`] is listed.
    fn pushed(bytes: &Digest) -> Pushed {
        Pushed {
            digest: bytes.clone(),
            at: Some(AT),
        }
    }

    /// The signed result of `bytes` written by a push at `at`: its bytes'
    /// digest, and what it is listed as.
    fn result_at(stub: &Stub, bytes: &[u8], at: u64) -> (Digest, BuildId) {
        let push = pushing_at(stub, at);
        let digest = push.put_bytes(bytes).unwrap().digest;
        push.name(&timber_seams::result_name(&digest), &digest, None)
            .unwrap();
        let listed = BuildId::new(format!("runs/sha256-{}", digest.hex()));
        (digest, listed)
    }

    #[test]
    fn the_listing_reads_the_signed_results_beside_the_entries() {
        let paged = Behaviour {
            page: 2,
            ..Behaviour::default()
        };
        let stub = Stub::start(paged, &[]);
        let entry = entry_at(&stub, "b7e1", b"a cache entry", AT);
        let mut expected = vec![(BuildId::new("b7e1"), Ok(pushed(&entry)))];
        for bytes in [&b"one"[..], b"two", b"three"] {
            let (digest, listed) = result_at(&stub, bytes, AT);
            expected.push((listed, Ok(pushed(&digest))));
        }
        expected[1..].sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        let mut entries = store(&stub)
            .bound_for("moon", true)
            .cache_entries()
            .unwrap();
        entries[1..].sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        assert_eq!(entries, expected);
    }

    #[test]
    fn a_cache_runs_never_made_lists_no_result() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let entry = entry_at(&stub, "b7e1", b"a cache entry", AT);
        assert_eq!(
            store(&stub).bound_for("moon", true).cache_entries(),
            Ok(vec![(BuildId::new("b7e1"), Ok(pushed(&entry)))])
        );
        assert!(stub.held(RUNS_OF_SITE).is_none(), "the listing made it");
    }

    #[test]
    fn another_tag_of_cache_runs_is_listed_unreadable() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let (digest, listed_as) = result_at(&stub, b"a signed result", AT);
        let (manifest, _) = tagged(&stub, RUNS_OF_SITE, &format!("sha256-{}", digest.hex()));
        stub.tag(RUNS_OF_SITE, "latest", &manifest);
        let prune = store(&stub).bound_for("moon", true);
        let entries = listed(&prune);
        assert_eq!(entries[listed_as.as_str()], Ok(pushed(&digest)));
        match &entries["runs/latest"] {
            Err(SeamError::Unreadable(u)) => assert!(u.what.contains("the tag latest"), "{u:?}"),
            other => panic!("another tag of cache/runs was listed {other:?}"),
        }
        assert_eq!(entries.len(), 2);
        assert!(matches!(
            prune.remove_cache_entry(&BuildId::new("runs/latest"), &pushed(&digest)),
            Err(SeamError::Refused(_))
        ));
        assert_eq!(stub.held(RUNS_OF_SITE).unwrap().tags.len(), 2);
    }

    #[test]
    fn a_signed_result_is_removed_from_cache_runs() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let entry = entry_at(&stub, "b7e1", b"a cache entry", AT);
        let (digest, listed) = result_at(&stub, b"a signed result", AT);
        let since = stub.asked().len();
        let prune = store(&stub).bound_for("moon", true);
        assert_eq!(prune.remove_cache_entry(&listed, &pushed(&digest)), Ok(()));
        let asked = &stub.asked()[since..];
        assert!(
            asked.iter().all(|a| a.repository() == Some(RUNS_OF_SITE)),
            "{asked:#?}"
        );
        let held = stub.held(RUNS_OF_SITE).unwrap();
        assert!(held.tags.is_empty() && held.manifests.is_empty());
        assert!(held.blobs.contains_key(&digest));
        assert_eq!(prune.resolve(&Name::new("cache/b7e1")), Ok(entry));
    }

    #[test]
    fn an_entry_named_again_is_not_removed_as_it_was_listed() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let entry = entry_at(&stub, "b7e1", b"a cache entry", AT);
        let (result, listed) = result_at(&stub, b"a signed result", AT);
        let again = pushing_at(&stub, AT + 60);
        let prune = store(&stub).bound_for("moon", true);
        for (build, bytes) in [(BuildId::new("b7e1"), entry), (listed, result)] {
            let name = cache_name(&build);
            again.name(&name, &bytes, Some(&bytes)).unwrap();
            let since = stub.asked().len();
            assert_eq!(
                prune.remove_cache_entry(&build, &pushed(&bytes)),
                Err(SeamError::refused(
                    prune.source(),
                    Why::PushedAgain { at: Some(AT + 60) },
                    None
                ))
            );
            let asked = &stub.asked()[since..];
            assert!(asked.iter().all(|a| a.method != "DELETE"), "{asked:#?}");
            assert_eq!(prune.resolve(&name), Ok(bytes));
        }
    }

    /// The entries `store` lists, by build identity.
    fn listed(store: &Registry) -> std::collections::BTreeMap<String, SeamResult<Pushed>> {
        store
            .cache_entries()
            .unwrap()
            .into_iter()
            .map(|(build, entry)| (build.as_str().to_string(), entry))
            .collect()
    }

    #[test]
    fn a_tag_at_another_manifest_is_listed_unreadable_naming_it() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let bytes = entry_at(&stub, "b7e1", b"a cache entry", AT);
        let other = stub.manifest(
            CACHE_OF_SITE,
            br#"{"schemaVersion":2,"artifactType":"application/vnd.other.v1"}"#,
        );
        stub.tag(CACHE_OF_SITE, "x1", &other);
        let entries = listed(&store(&stub).bound_for("moon", true));
        assert_eq!(
            entries["b7e1"],
            Ok(Pushed {
                digest: bytes,
                at: Some(AT)
            })
        );
        match &entries["x1"] {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains("x1"), "{u:?}");
                assert!(
                    u.said.as_deref().unwrap().contains("no cache manifest"),
                    "{u:?}"
                );
            }
            other => panic!("a tag at another manifest was listed {other:?}"),
        }
    }

    #[test]
    fn a_cache_repository_never_made_lists_no_entries() {
        let stub = Stub::start(Behaviour::default(), &[]);
        assert_eq!(
            store(&stub).bound_for("moon", true).cache_entries(),
            Ok(vec![])
        );
        assert!(stub.repositories().is_empty(), "the listing made one");
    }

    #[test]
    fn the_listing_reads_every_page_of_tags() {
        let stub = Stub::start(
            Behaviour {
                page: 2,
                ..Behaviour::default()
            },
            &[],
        );
        for build in ["a1", "b2", "c3", "d4", "e5"] {
            entry_at(&stub, build, build.as_bytes(), AT);
        }
        let entries = listed(&store(&stub).bound_for("moon", true));
        assert_eq!(
            entries.keys().map(String::as_str).collect::<Vec<_>>(),
            ["a1", "b2", "c3", "d4", "e5"]
        );
        assert!(entries.values().all(Result::is_ok), "{entries:?}");
        let pages = stub
            .asked()
            .iter()
            .filter(|a| a.path.contains("/tags/list") && a.repository() == Some(CACHE_OF_SITE))
            .count();
        assert_eq!(pages, 3);
    }

    #[test]
    fn a_delete_the_registry_refuses_is_refused_in_its_words() {
        let stub = Stub::start(
            Behaviour {
                refuses_deletes: true,
                ..Behaviour::default()
            },
            &[],
        );
        let bytes = entry_at(&stub, "b7e1", b"a cache entry", AT);
        let prune = store(&stub).bound_for("moon", true);
        assert_eq!(
            prune.remove_cache_entry(&BuildId::new("b7e1"), &pushed(&bytes)),
            Err(SeamError::refused(
                prune.source(),
                Why::Said,
                Some(stub::UNSUPPORTED.into())
            ))
        );
        assert_eq!(prune.resolve(&Name::new("cache/b7e1")), Ok(bytes));
    }

    #[test]
    fn a_removal_at_a_root_marked_moved_reads_no_mark() {
        let stub = Stub::start(Behaviour::default(), &[]);
        marked(&stub, ("acme", "site"), ("acme", "web"));
        let bytes = entry_at(&stub, "b7e1", b"a pre-move build's entry", AT);
        let since = stub.asked().len();
        let prune = store(&stub).bound_for("moon", false);
        assert_eq!(listed(&prune).len(), 1);
        assert_eq!(
            prune.remove_cache_entry(&BuildId::new("b7e1"), &pushed(&bytes)),
            Ok(())
        );
        let asked = &stub.asked()[since..];
        let of_cache = [Some(CACHE_OF_SITE), Some(RUNS_OF_SITE)];
        assert!(
            asked.iter().all(|a| of_cache.contains(&a.repository())),
            "{asked:#?}"
        );
        assert!(!asked.iter().any(|a| a.path.ends_with("/manifests/moved")));
    }

    #[test]
    fn nothing_outside_the_cache_repository_is_listed_or_deleted() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub).bound_for("moon", false);
        let version = published(&site, "web", &[("eco", "site")]);
        let names = [
            named("eco", "site", "1.3.0"),
            Name::new("web:web-v1.3.0"),
            Name::new("channel/web/beta"),
        ];
        for name in &names {
            site.name(name, &version.index, None).unwrap();
        }
        let first = entry_at(&stub, "b7e1", b"a cache entry", AT);
        let second = entry_at(&stub, "c9d2", b"another entry", AT);
        let (third, result) = result_at(&stub, b"a signed result", AT);
        let of_cache = [CACHE_OF_SITE, RUNS_OF_SITE];
        let before: Vec<(String, stub::Held)> = stub
            .repositories()
            .into_iter()
            .filter(|r| !of_cache.contains(&r.as_str()))
            .map(|r| (r.clone(), stub.held(&r).unwrap()))
            .collect();
        let since = stub.asked().len();

        let prune = store(&stub).bound_for("moon", true);
        assert_eq!(
            listed(&prune)
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["b7e1", "c9d2", result.as_str()]
        );
        for (build, bytes) in [
            ("b7e1", &first),
            ("c9d2", &second),
            (result.as_str(), &third),
        ] {
            prune
                .remove_cache_entry(&BuildId::new(build), &pushed(bytes))
                .unwrap();
        }
        let asked = &stub.asked()[since..];
        assert!(
            asked
                .iter()
                .all(|a| a.repository().is_some_and(|r| of_cache.contains(&r))),
            "{asked:#?}"
        );
        for (repository, held) in before {
            let now = stub.held(&repository).unwrap();
            assert_eq!(now.tags, held.tags, "{repository}");
            assert_eq!(
                now.manifests.keys().collect::<Vec<_>>(),
                held.manifests.keys().collect::<Vec<_>>(),
                "{repository}"
            );
        }
        for name in &names {
            assert_eq!(site.resolve(name), Ok(version.index.clone()));
        }
        assert_eq!(site.claims_of(&version.index).unwrap().len(), 1);
    }

    /// A Docker configuration holding `token` as the password of the
    /// stub's host, as `docker login` writes one.
    fn docker_login(stub: &Stub, token: &str) -> tempfile::TempDir {
        login_to(&format!("127.0.0.1:{}", stub.port), token)
    }

    /// A Docker configuration holding `token` for `host`.
    fn login_to(host: &str, token: &str) -> tempfile::TempDir {
        use base64::Engine as _;
        let dir = tempfile::TempDir::new().unwrap();
        let basic = base64::engine::general_purpose::STANDARD.encode(format!("someone:{token}"));
        let config = format!(r#"{{"auths":{{"{host}":{{"auth":"{basic}"}}}}}}"#);
        std::fs::write(dir.path().join("config.json"), config).unwrap();
        dir
    }

    /// What `f` answers with the Docker configuration `login` makes.
    fn logged_in<T>(login: &tempfile::TempDir, f: impl FnOnce() -> T) -> T {
        client::tests::under_docker_config(login.path(), f)
    }

    /// `stub` playing GitHub's API with `acme` of type `kind`, the entry
    /// `b7e1` written, and a store removing through the stub's API.
    fn on_github(stub: &Stub, kind: &str) -> (Registry, Digest) {
        stub.plays_github("acme", kind);
        let bytes = entry_at(stub, "b7e1", b"a cache entry", AT);
        let prune = store(stub)
            .bound_for("moon", true)
            .with_github_api(&stub.origin());
        (prune, bytes)
    }

    /// Each read of an answer, handed one that repeats the credential it was
    /// sent, under a 200 and under a refusal: its words are the status and
    /// that the credential is repeated, however the answer writes it
    /// (no-tool-repeats-a-secret-or-a-private-name).
    #[test]
    fn each_read_of_an_answer_that_repeats_the_credential_is_told_by_its_status() {
        type Read = fn(&Registry, &str) -> Option<SeamError>;
        const IN: &str = "acme/store/acme/site";
        let layer = format!(
            r#"{{"mediaType":"{OCTETS}","digest":"{}","size":1}}"#,
            Digest::of(b"built")
        );
        let created = format!(
            r#"{{"artifactType":"{}","layers":[{layer}],"annotations":{{"{}":"SAID"}}}}"#,
            names::CACHE,
            oci::CREATED
        );
        let index = r#"{"schemaVersion":2,"mediaType":"SAID","manifests":[]}"#;
        let text = r#""SAID""#;
        let twice = r#"{"type":"SAID","type":"User"}"#;
        let tag: Read = |store, _| store.tag_at(IN, "v1").err();
        let entry: Read = |store, _| store.cache_entry(IN, "b7e1").err();
        let referrers: Read = |store, _| store.referrers_tag(IN, "sha256-0").err();
        let api: Read = |store, _| store.referrers_api(IN, &Digest::of(b"site")).err();
        let versions: Read = |store, _| {
            let name = EcosystemName::new("site");
            store.versions(&Ecosystem::new("npm"), &name).err()
        };
        let entries: Read = |store, _| match store.cache_entries() {
            Ok(listed) => listed.into_iter().find_map(|(_, entry)| entry.err()),
            Err(not) => Some(not),
        };
        let account: Read = |store, api| {
            let bearer = store.client.token().unwrap().map(|t| format!("Bearer {t}"));
            store.namespace(api, "acme", bearer.as_deref()).err()
        };
        let package: Read = |store, api| {
            *store.namespace.borrow_mut() = Some(Namespace::User);
            store.delete_version(api, IN, &Digest::of(b"site")).err()
        };
        let removed: Read = |store, _| {
            let listed = Pushed {
                digest: Digest::of(b"built"),
                at: None,
            };
            store
                .remove_cache_entry(&BuildId::new("b7e1"), &listed)
                .err()
        };
        let blob: Read = |store, _| store.blob(IN, &Digest::of(b"site")).err();
        let manifest: Read = |store, _| store.manifest(IN, &Digest::of(b"site")).err();
        for (what, scheme, body, read) in [
            ("a tag's manifest", "Basic", Some(text), tag),
            ("a cache entry", "Basic", Some(text), entry),
            ("a cache entry's moment", "Basic", Some(&created), entry),
            ("a cache entry to remove", "Basic", Some(text), removed),
            ("the referrers tag", "Basic", Some(text), referrers),
            ("the referrers tag's type", "Basic", Some(index), referrers),
            ("the referrers", "Basic", Some(text), api),
            ("the referrers' type", "Basic", Some(index), api),
            ("a page of versions", "Basic", Some(text), versions),
            (
                "a version's tag",
                "Basic",
                Some(r#"{"tags":["SAID!"]}"#),
                versions,
            ),
            ("a page of entries", "Basic", Some(text), entries),
            (
                "an entry's tag",
                "Basic",
                Some(r#"{"tags":["SAID!"]}"#),
                entries,
            ),
            ("GitHub's account", "Basic", Some(text), account),
            (
                "GitHub's account's type",
                "Basic",
                Some(r#"{"type":"SAID"}"#),
                account,
            ),
            ("a type given twice", "Basic", Some(twice), account),
            ("GitHub's versions", "Basic", Some(text), package),
            ("a blob", "Basic", None, blob),
            ("a manifest", "Basic", None, manifest),
        ] {
            for (password, written) in [
                ("held-secret", "held-secret"),
                (r#"p"q&secret"#, r#"p\"q&secret"#),
                ("p<q-secret", r"p\u003cq-secret"),
            ] {
                let denied = r#"{"errors":[{"message":"denied for SAID"}]}"#;
                for (status, body) in [
                    ("200 OK", body),
                    ("403 Forbidden", Some(denied)),
                    ("500 Internal Server Error", Some(denied)),
                ] {
                    let Some(body) = body.map(|body| body.replace("SAID", written)) else {
                        continue;
                    };
                    let port = served::serve(move |request| {
                        let headers = request.headers();
                        let header = |name| headers.iter().find(|(n, _)| n == name);
                        let realm = &header("host").unwrap().1;
                        let asks = header("authorization").is_none();
                        Some(
                            match asks {
                                true => format!(
                                    "HTTP/1.1 401 Unauthorized\r\nwww-authenticate: {scheme} \
                                     realm=\"http://{realm}/token\"\r\ncontent-length: 0\r\n\
                                     connection: close\r\n\r\n"
                                ),
                                false => format!(
                                    "HTTP/1.1 {status}\r\ncontent-length: {}\r\n\
                                     connection: close\r\n\r\n{body}",
                                    body.len()
                                ),
                            }
                            .into_bytes(),
                        )
                    });
                    let host = format!("127.0.0.1:{port}");
                    let login = login_to(&host, password);
                    let origin = format!("http://{host}");
                    let store = Registry::new(&format!("{host}/acme/store"))
                        .unwrap()
                        .for_repository(Ok(RepositoryName {
                            owner: "acme".into(),
                            name: "site".into(),
                        }))
                        .bound_for("moon", false);
                    let not = logged_in(&login, || read(&store, &origin));
                    let words = match not {
                        Some(not) => not.to_string(),
                        None => panic!("{what}, {status}: it was read"),
                    };
                    assert!(!words.contains("secret"), "{what}, {status}: {words}");
                    for told in [status, "repeats the credential"] {
                        assert!(words.contains(told), "{what}, {status}: {words}");
                    }
                }
            }
        }
    }

    /// The entries that a registry lists to a store whose password is
    /// `password`, by build identity: `b7e1`, which is held, `v1_FOREIGN` and
    /// `x_held-secret`, tags of another tool at a manifest that is no cache
    /// manifest, and `gone` and `held-secret`, whose manifests answer 404; and
    /// `x_held-secret` in `cache/runs`, no signed result's tag.
    fn listed_under(
        password: &str,
    ) -> (
        String,
        std::collections::BTreeMap<String, SeamResult<Pushed>>,
    ) {
        let held = format!(
            r#"{{"artifactType":"{}","layers":[{{"mediaType":"{OCTETS}","digest":"{}","size":1}}]}}"#,
            names::CACHE,
            Digest::of(b"built")
        );
        let port = served::serve(move |request| {
            let headers = request.headers();
            let path = request.path();
            let (status, body) = match path.rsplit('/').next().unwrap() {
                _ if !headers.iter().any(|(name, _)| name == "authorization") => (
                    "401 Unauthorized\r\nwww-authenticate: Basic realm=\"r\"",
                    "",
                ),
                "list" if path.contains("/cache/runs/") => (
                    "200 OK",
                    r#"{"name":"acme/store/acme/site/cache/runs","tags":["x_held-secret"]}"#,
                ),
                "list" => (
                    "200 OK",
                    r#"{"name":"acme/store/acme/site/cache/moon","tags":["b7e1","v1_FOREIGN","x_held-secret","gone","held-secret"]}"#,
                ),
                "b7e1" => ("200 OK", held.as_str()),
                "v1_FOREIGN" | "x_held-secret" => ("200 OK", r#"{"schemaVersion":2}"#),
                _ => ("404 Not Found", ""),
            };
            Some(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .into_bytes(),
            )
        });
        let host = format!("127.0.0.1:{port}");
        let login = login_to(&host, password);
        let store = Registry::new(&format!("{host}/acme/store"))
            .unwrap()
            .for_repository(Ok(RepositoryName {
                owner: "acme".into(),
                name: "site".into(),
            }))
            .bound_for("moon", false);
        (host, logged_in(&login, || listed(&store)))
    }

    /// A password that the page holds by chance, in the repository's name or
    /// in a tag, refuses no listing and changes no entry whose tag does not
    /// hold it (absent-refused-and-unreadable-are-three-answers).
    #[test]
    fn a_cache_listing_is_read_whatever_its_page_holds_of_the_password() {
        for password in ["another", "site", "held-secret"] {
            let (host, entries) = listed_under(password);
            assert_eq!(entries.len(), 6, "{password}: {entries:?}");
            assert_eq!(
                entries["b7e1"],
                Ok(Pushed {
                    digest: Digest::of(b"built"),
                    at: None
                }),
                "{password}"
            );
            let of = |tag: &str| format!("the cache entry {tag} of {host}/{CACHE_OF_SITE}");
            match &entries["gone"] {
                Err(SeamError::Absent(a)) => assert_eq!(a.what, of("gone"), "{password}"),
                other => panic!("{password}: {other:?}"),
            }
            match &entries["v1_FOREIGN"] {
                Err(SeamError::Unreadable(u)) => {
                    assert_eq!(u.what, of("v1_FOREIGN"), "{password}");
                    let said = u.said.as_deref().unwrap();
                    assert!(said.contains("no cache manifest"), "{password}: {said}");
                }
                other => panic!("{password}: {other:?}"),
            }
        }
    }

    /// An entry whose tag holds the credential keeps its kind of answer, and
    /// its words name no tag (no-tool-repeats-a-secret-or-a-private-name).
    #[test]
    fn a_cache_entry_whose_tag_holds_the_credential_is_told_without_the_tag() {
        let (_, entries) = listed_under("held-secret");
        let (gone, foreign) = (&entries["held-secret"], &entries["x_held-secret"]);
        assert!(matches!(gone, Err(SeamError::Absent(_))), "{gone:?}");
        assert!(
            matches!(foreign, Err(SeamError::Unreadable(_))),
            "{foreign:?}"
        );
        let result = &entries["runs/x_held-secret"];
        assert!(
            matches!(result, Err(SeamError::Unreadable(_))),
            "{result:?}"
        );
        for entry in [gone, foreign, result] {
            let words = entry.as_ref().unwrap_err().to_string();
            assert!(!words.contains("held-secret"), "{words}");
            for told in ["200 OK", "repeats the credential"] {
                assert!(words.contains(told), "{words}");
            }
        }
    }

    /// The words of an answer that names an address which a registry gave in
    /// `header`: the next page's `link`, the `location` of an upload or of a
    /// declined mount, or a challenge's `realm`; or of a manifest that names
    /// no media type, whose `type`, or whose `index`'s, the `Content-Type`
    /// gives. The registry is sent the
    /// password `p/q held-secret`, `ORIGIN` in `given` is its own origin, and
    /// it answers the address 500, or a realm's with no token, or `closes` the
    /// connection. Beside them, that origin and the paths it was asked.
    fn told_of(header: &str, given: &str, closes: bool) -> (String, String, Vec<String>) {
        const IN: &str = "acme/store/acme/site";
        let typeless = format!(r#"{{"artifactType":"{}"}}"#, names::INDEX);
        let manifest = Digest::of(typeless.as_bytes());
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let (paths, kind, given) = (asked.clone(), header.to_string(), given.to_string());
        let port = served::serve(move |request| {
            let headers = request.headers();
            let header = |name| headers.iter().find(|(n, _)| n == name);
            let origin = format!("http://{}", header("host").unwrap().1);
            let given = given.replace("ORIGIN", &origin);
            let path = request.path();
            let ours = path.starts_with("/v2/acme/");
            let signed = header("authorization").is_some();
            if !ours {
                paths.lock().unwrap().push(path.to_string());
            }
            let site = "site".to_string();
            let (status, more, body) = match (kind.as_str(), request.method()) {
                ("realm", _) if ours => {
                    let more = format!("www-authenticate: Bearer realm=\"{given}\"\r\n");
                    ("401 Unauthorized", more, String::new())
                }
                _ if !ours && closes => return None,
                ("realm", _) => ("200 OK", String::new(), "{}".into()),
                _ if !signed => {
                    let more = "www-authenticate: Basic realm=\"r\"\r\n".to_string();
                    ("401 Unauthorized", more, String::new())
                }
                _ if !ours => ("500 Internal Server Error", String::new(), "down".into()),
                ("link", _) => {
                    let more = format!("link: <{given}>; rel=\"next\"\r\n");
                    ("200 OK", more, r#"{"tags":[]}"#.into())
                }
                ("type" | "index", _) => {
                    let more = format!("content-type: {given}\r\n");
                    ("200 OK", more, typeless.clone())
                }
                (_, "HEAD") => ("404 Not Found", String::new(), String::new()),
                (_, "GET") => ("200 OK", String::new(), site),
                _ => (
                    "202 Accepted",
                    format!("location: {given}\r\n"),
                    String::new(),
                ),
            };
            Some(
                format!(
                    "HTTP/1.1 {status}\r\n{more}content-length: {}\r\n\
                     connection: close\r\n\r\n{body}",
                    body.len()
                )
                .into_bytes(),
            )
        });
        let host = format!("127.0.0.1:{port}");
        let login = login_to(&host, "p/q held-secret");
        let store = Registry::new(&format!("{host}/acme/store"))
            .unwrap()
            .for_repository(Ok(RepositoryName {
                owner: "acme".into(),
                name: "site".into(),
            }));
        let digest = Digest::of(b"site");
        let not = logged_in(&login, || match header {
            "link" => store
                .versions(&Ecosystem::new("npm"), &EcosystemName::new("site"))
                .err(),
            "upload" => store.upload(IN, &digest, b"site").err(),
            "mount" => store.mount(IN, &digest, "acme/store/acme/web").err(),
            "type" => store.read_in(IN, &manifest).err(),
            "index" => store.holders_of_index(IN, &manifest).err(),
            _ => store.tag_at(IN, "v1").err(),
        });
        let not = not.unwrap_or_else(|| panic!("{header}: it was taken"));
        let asked = asked.lock().unwrap().clone();
        (not.to_string(), format!("http://{host}"), asked)
    }

    /// An address that a registry gives in a header is asked as it was given,
    /// and named by its scheme, host, port and path, or without the path where
    /// that holds the credential
    /// (no-tool-repeats-a-secret-or-a-private-name).
    #[test]
    fn an_address_that_a_header_gives_is_named_without_what_it_can_hide() {
        for header in ["link", "upload", "mount", "realm"] {
            for (given, asked, path) in [
                (
                    "ORIGIN/next?last=held-secret",
                    "/next?last=held-secret",
                    "/next",
                ),
                (
                    "ORIGIN/next?key=signed-key&n=1",
                    "/next?key=signed-key&n=1",
                    "/next",
                ),
                (
                    "ORIGIN/held/p/q%20held-secret/x",
                    "/held/p/q%20held-secret/x",
                    "",
                ),
                (
                    "ORIGIN/held/p%2fq%20held-secret",
                    "/held/p%2fq%20held-secret",
                    "",
                ),
                (
                    "ORIGIN/held/p%2Fq+held%2Dsecret",
                    "/held/p%2Fq+held%2Dsecret",
                    "",
                ),
            ] {
                for closes in [false, true] {
                    let (words, origin, paths) = told_of(header, given, closes);
                    let of = format!("{header}, {given}, {closes}: {words}");
                    assert!(
                        paths.iter().any(|p| p.starts_with(asked)),
                        "{of}: {paths:?}"
                    );
                    assert!(!words.contains("secret"), "{of}");
                    assert!(!words.contains("signed-key"), "{of}");
                    assert!(words.contains(&format!("{origin}{path};")), "{of}");
                }
            }
        }
    }

    /// A media type that no manifest has is quoted where the `Content-Type`
    /// gives it, and is not shown where that header's text holds the credential
    /// (no-tool-repeats-a-secret-or-a-private-name).
    #[test]
    fn a_media_type_that_a_header_gives_is_shown_without_the_credential() {
        const SECRET: &str = "p/q held-secret";
        let known = format!("{IMAGE_INDEX}; of={SECRET}");
        for read in ["type", "index"] {
            for (given, quoted) in [
                (format!("text/{SECRET}"), None),
                (format!("text/plain; of={SECRET}"), None),
                ("text/plain; charset=utf-8".into(), Some("text/plain")),
                ("held/another".into(), Some("held/another")),
            ] {
                let (words, ..) = told_of(read, &given, false);
                let of = format!("{read}, {given}: {words}");
                assert!(!words.contains("secret"), "{of}");
                let says = match quoted {
                    Some(quoted) => format!("{quoted} is no manifest's media type"),
                    None => "its media type is not shown: 200 OK, and the answer repeats the \
                             credential"
                        .into(),
                };
                assert!(words.contains(&says), "{of}");
            }
            // A type that is known is in no words, and changes none.
            let (words, ..) = told_of(read, &known, false);
            assert!(!words.contains("not shown"), "{read}: {words}");
            assert!(!words.contains("secret"), "{read}: {words}");
        }
    }

    /// An address that cannot be asked is named no more fully, by the words of
    /// the client that refuses it among them
    /// (no-tool-repeats-a-secret-or-a-private-name).
    #[test]
    fn an_address_that_cannot_be_asked_is_not_repeated() {
        for given in [
            "held-secret",
            "/held-secret",
            "ftp://someone:held-secret@far/x",
            "http://someone:held-secret@[far/x",
            "http://far:held-secret/x",
        ] {
            let (words, ..) = told_of("realm", given, false);
            assert!(!words.contains("secret"), "{given}: {words}");
        }
    }

    /// The package of `acme/site`'s cache under the root `acme/store`.
    const PACKAGE: &str = "store%2Facme%2Fsite%2Fcache%2Fmoon";

    #[test]
    fn ghcr_removes_an_organizations_package_version_by_the_manifests_digest() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let (prune, bytes) = on_github(&stub, "Organization");
        entry_at(&stub, "c9d2", b"a cache entry", AT);
        let (manifest, _) = tagged(&stub, CACHE_OF_SITE, "b7e1");
        let login = docker_login(&stub, "ghp_token");
        let removed = logged_in(&login, || {
            prune.remove_cache_entry(&BuildId::new("b7e1"), &pushed(&bytes))
        });
        assert_eq!(removed, Ok(()));
        let api = stub.api_asked();
        let calls: Vec<(&str, &str)> = api
            .iter()
            .map(|a| (a.method.as_str(), a.path.as_str()))
            .collect();
        let versions = format!("/orgs/acme/packages/container/{PACKAGE}/versions");
        assert_eq!(calls[0], ("GET", "/users/acme"));
        assert_eq!(calls[1].0, "GET");
        assert_eq!(calls[1].1, format!("{versions}?per_page=100&page=1"));
        assert_eq!(calls[2].0, "DELETE");
        assert!(calls[2].1.starts_with(&format!("{versions}/")), "{calls:?}");
        assert_eq!(calls.len(), 3, "{calls:?}");
        let held = stub.held(CACHE_OF_SITE).unwrap();
        assert!(!held.manifests.contains_key(&manifest));
        assert!(!held.tags.contains_key("b7e1"));
        assert!(held.tags.contains_key("c9d2"));
        assert!(held.blobs.contains_key(&bytes));
        assert!(
            stub.asked()
                .iter()
                .all(|a| a.method != "DELETE" || !a.path.starts_with("/v2/")),
            "the distribution protocol's delete was asked"
        );
    }

    #[test]
    fn ghcr_removes_a_signed_result_of_cache_runs() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let (prune, entry) = on_github(&stub, "Organization");
        let (digest, listed) = result_at(&stub, b"a signed result", AT);
        let login = docker_login(&stub, "ghp_token");
        let removed = logged_in(&login, || {
            prune.remove_cache_entry(&listed, &pushed(&digest))
        });
        assert_eq!(removed, Ok(()));
        let api = stub.api_asked();
        let versions = "/orgs/acme/packages/container/store%2Facme%2Fsite%2Fcache%2Fruns/versions";
        assert!(
            api[1..].iter().all(|a| a.path.starts_with(versions)),
            "{api:#?}"
        );
        assert_eq!(api.last().unwrap().method, "DELETE");
        assert!(stub.held(RUNS_OF_SITE).unwrap().tags.is_empty());
        assert_eq!(prune.resolve(&Name::new("cache/b7e1")), Ok(entry));
    }

    #[test]
    fn ghcr_removes_a_users_package_version() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let (prune, bytes) = on_github(&stub, "User");
        let login = docker_login(&stub, "ghp_token");
        let removed = logged_in(&login, || {
            prune.remove_cache_entry(&BuildId::new("b7e1"), &pushed(&bytes))
        });
        assert_eq!(removed, Ok(()));
        let api = stub.api_asked();
        assert!(api[1..].iter().all(|a| a.path.starts_with(&format!(
            "/users/acme/packages/container/{PACKAGE}/versions"
        ))));
        assert_eq!(api.last().unwrap().method, "DELETE");
        assert!(!stub.held(CACHE_OF_SITE).unwrap().tags.contains_key("b7e1"));
    }

    #[test]
    fn ghcr_reads_every_page_of_versions() {
        let stub = Stub::start(
            Behaviour {
                page: 2,
                ..Behaviour::default()
            },
            &[],
        );
        stub.plays_github("acme", "Organization");
        for build in ["a1", "b2", "c3", "d4", "e5"] {
            entry_at(&stub, build, build.as_bytes(), AT);
        }
        let held = stub.held(CACHE_OF_SITE).unwrap();
        let last = held.manifests.keys().last().unwrap().clone();
        let (build, _) = held.tags.iter().find(|(_, at)| **at == last).unwrap();
        let bytes = Digest::of(build.as_bytes());
        let prune = store(&stub)
            .bound_for("moon", true)
            .with_github_api(&stub.origin());
        let login = docker_login(&stub, "ghp_token");
        let removed = logged_in(&login, || {
            prune.remove_cache_entry(&BuildId::new(build.as_str()), &pushed(&bytes))
        });
        assert_eq!(removed, Ok(()));
        let pages: Vec<String> = stub
            .api_asked()
            .iter()
            .filter(|a| a.method == "GET" && a.path.contains("/versions?"))
            .map(|a| a.path.clone())
            .collect();
        assert_eq!(pages.len(), 3, "{pages:?}");
        assert!(pages[2].ends_with("page=3"), "{pages:?}");
    }

    #[test]
    fn ghcr_sends_the_docker_credentials_token_as_the_bearer() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let (prune, bytes) = on_github(&stub, "Organization");
        let login = docker_login(&stub, "ghp_token");
        logged_in(&login, || {
            prune.remove_cache_entry(&BuildId::new("b7e1"), &pushed(&bytes))
        })
        .unwrap();
        let api = stub.api_asked();
        assert_eq!(api.len(), 3);
        for asked in api {
            assert_eq!(asked.header("authorization"), Some("Bearer ghp_token"));
            assert_eq!(asked.header("accept"), Some("application/vnd.github+json"));
            assert_eq!(asked.header("x-github-api-version"), Some("2022-11-28"));
        }
    }

    #[test]
    fn ghcr_answers_no_version_of_the_digest_absent() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let (prune, bytes) = on_github(&stub, "Organization");
        let (manifest, _) = tagged(&stub, CACHE_OF_SITE, "b7e1");
        stub.github_hides(&manifest);
        let login = docker_login(&stub, "ghp_token");
        let answered = logged_in(&login, || {
            prune.remove_cache_entry(&BuildId::new("b7e1"), &pushed(&bytes))
        });
        assert_eq!(
            answered,
            Err(SeamError::absent(
                prune.source(),
                format!("version {manifest} of the package store/acme/site/cache/moon of acme")
            ))
        );
        assert!(stub.api_asked().iter().all(|a| a.method == "GET"));
        assert!(stub.held(CACHE_OF_SITE).unwrap().tags.contains_key("b7e1"));
    }

    #[test]
    fn ghcr_answers_a_403_refused_in_githubs_words() {
        let stub = Stub::start(
            Behaviour {
                github_refuses_deletes: true,
                ..Behaviour::default()
            },
            &[],
        );
        let (prune, bytes) = on_github(&stub, "Organization");
        let login = docker_login(&stub, "ghp_token");
        let answered = logged_in(&login, || {
            prune.remove_cache_entry(&BuildId::new("b7e1"), &pushed(&bytes))
        });
        assert_eq!(
            answered,
            Err(SeamError::refused(
                prune.source(),
                Why::Said,
                Some(stub::GITHUB_FORBIDDEN.into())
            ))
        );
        assert_eq!(prune.resolve(&Name::new("cache/b7e1")), Ok(bytes));
    }

    #[test]
    fn ghcr_alone_removes_through_githubs_api() {
        assert!(Registry::new("ghcr.io/boomdrivedev")
            .unwrap()
            .github
            .as_deref()
            .is_some_and(|api| api == "https://api.github.com"));
        assert!(Registry::new("localhost:5000/acme")
            .unwrap()
            .github
            .is_none());
    }

    /// The store group's rig over the stub: a store under a stub of its
    /// own, bound for `acme/site` and the build profile `moon`, its clock
    /// the rig's, and one at a host no one serves, which `unreachable` makes
    /// the rig's.
    struct StubRig {
        stub: Stub,
        clock: std::rc::Rc<std::cell::Cell<u64>>,
        live: Registry,
        dead: Registry,
        down: std::cell::Cell<bool>,
    }

    impl StubRig {
        fn new() -> StubRig {
            let stub = Stub::start(Behaviour::default(), &[]);
            let port = served::unanswered();
            let clock = std::rc::Rc::new(std::cell::Cell::new(AT));
            let read = clock.clone();
            StubRig {
                live: store(&stub)
                    .bound_for("moon", false)
                    .with_clock(Box::new(move || read.get())),
                clock,
                dead: Registry::new(&format!("127.0.0.1:{port}/acme/store"))
                    .unwrap()
                    .for_repository(Ok(repository("acme", "site")))
                    .bound_for("moon", false),
                stub,
                down: std::cell::Cell::new(false),
            }
        }
    }

    impl timber_conformance::Rig for StubRig {
        fn profile(&self) -> String {
            self.live.source().profile.clone()
        }
    }

    impl timber_conformance::seams::store::StoreRig for StubRig {
        fn store(&self) -> &dyn Store {
            if self.down.get() {
                &self.dead
            } else {
                &self.live
            }
        }

        fn another(&self) -> Box<dyn Store> {
            Box::new(store_for(&self.stub, "acme", "copy"))
        }

        fn unreachable(&self) -> String {
            self.down.set(true);
            match self.dead.resolve(&Name::new("anything")) {
                Err(SeamError::Unreadable(u)) => u.said.expect("the client's words"),
                other => panic!("a store nothing listens for answered {other:?}"),
            }
        }

        fn settles_within(&self) -> Duration {
            self.live.bound()
        }

        fn names_conditional(&self) -> bool {
            self.live.names_conditional()
        }

        /// The live store's clock, from [`AT`].
        fn now(&self) -> u64 {
            self.clock.get()
        }

        fn later(&self) {
            self.clock.set(self.now() + 1);
        }
    }

    #[test]
    fn the_stub_keeps_the_stores_contract() {
        use timber_conformance::seams::store;
        let report = timber_conformance::run(store::GROUP, &store::scenarios(), &|| {
            Box::new(StubRig::new())
        });
        report.assert();
        assert_eq!(report.ran, store::scenarios().len());
        let not: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
        assert_eq!(not, ["a name moved from where it is not"], "{report}");
    }

    /// The repository of the signed results of `acme/site`.
    const RUNS_OF_SITE: &str = "acme/store/acme/site/cache/runs";

    #[test]
    fn a_signed_result_is_a_tag_of_cache_runs_and_reads_back() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let push = pushing_at(&stub, AT);
        let bytes = push.put_bytes(b"a signed result").unwrap().digest;
        let name = timber_seams::result_name(&bytes);
        push.name(&name, &bytes, None).unwrap();
        assert!(
            stub.asked()
                .iter()
                .all(|a| [Some(CACHE_OF_SITE), Some(RUNS_OF_SITE)].contains(&a.repository())),
            "a push asked something else: {:#?}",
            stub.asked()
        );
        let tag = format!("sha256-{}", bytes.hex());
        let (_, manifest) = tagged(&stub, RUNS_OF_SITE, &tag);
        assert_eq!(oci::cached(&manifest), Ok(Some(bytes.clone())));
        assert_eq!(oci::cache_pushed(&manifest), Ok(Some(AT)));
        let held = stub.held(RUNS_OF_SITE).unwrap();
        assert!(held.blobs.contains_key(&bytes));
        assert_eq!(held.tags.len(), 1);

        // A publish's store, whatever build profile it is bound for.
        for publish in [store(&stub), store(&stub).bound_for("nix", false)] {
            assert_eq!(publish.resolve(&name), Ok(bytes.clone()));
            assert_eq!(
                publish.read(&bytes),
                Ok(Held::Bytes(b"a signed result".to_vec()))
            );
        }

        match push.name(&Name::new("cache/runs/b7e1"), &bytes, None) {
            Err(SeamError::Refused(r)) => assert!(r.said.unwrap().contains("cache/runs/b7e1")),
            other => panic!("a name that is no result's answered {other:?}"),
        }
    }

    #[test]
    fn a_signed_result_named_again_has_a_new_manifest_of_the_same_bytes() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let bytes = Digest::of(b"a signed result");
        let name = timber_seams::result_name(&bytes);
        let tag = format!("sha256-{}", bytes.hex());
        let named_at = |at, expected| {
            let push = pushing_at(&stub, at);
            push.put_bytes(b"a signed result").unwrap();
            push.name(&name, &bytes, expected).unwrap();
            tagged(&stub, RUNS_OF_SITE, &tag)
        };
        let (first, _) = named_at(AT, None);
        let (again, manifest) = named_at(AT + 60, Some(&bytes));
        assert_ne!(first, again);
        assert_eq!(oci::cached(&manifest), Ok(Some(bytes.clone())));
        assert_eq!(oci::cache_pushed(&manifest), Ok(Some(AT + 60)));
    }

    #[test]
    fn a_build_profile_named_runs_is_refused() {
        let stub = Stub::start(Behaviour::default(), &[]);
        for push in [false, true] {
            match store(&stub).bound_for_any(Some("runs"), push) {
                Err(SeamError::Refused(r)) => {
                    let said = r.said.unwrap();
                    assert!(said.contains("the build profile runs"), "{said}");
                }
                Err(other) => panic!("a build profile named runs answered {other:?}"),
                Ok(_) => panic!("a build profile named runs was bound"),
            }
        }
        assert!(store(&stub).bound_for_any(Some("moon"), true).is_ok());
        assert!(stub.asked().is_empty());
    }

    #[test]
    fn a_store_bound_for_no_build_profile_refuses_a_cache_entrys_name() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let bytes = store.put_bytes(b"a cache entry").unwrap().digest;
        let before = stub.asked().len();
        match store.name(&Name::new("cache/b7e1"), &bytes, None) {
            Err(SeamError::Refused(r)) => {
                assert!(r.said.unwrap().contains("cache/b7e1"));
            }
            other => panic!("a cache entry with no build profile answered {other:?}"),
        }
        assert_eq!(stub.asked().len(), before);
    }

    #[test]
    fn two_components_channels_of_one_name_are_tags_of_their_own_repositories() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let lib = published(&store, "lib", &[("eco", "lib")]);
        let app = published(&store, "app", &[("eco", "app")]);
        let (libs, apps) = (Name::new("channel/lib/beta"), Name::new("channel/app/beta"));
        store.name(&libs, &lib.index, None).unwrap();
        store.name(&apps, &app.index, None).unwrap();
        assert_eq!(store.resolve(&libs), Ok(lib.index.clone()));
        assert_eq!(store.resolve(&apps), Ok(app.index.clone()));
        assert_eq!(
            stub.held("acme/store/acme/site/lib")
                .unwrap()
                .tags
                .get("beta"),
            Some(&lib.index)
        );
        assert_eq!(
            stub.held("acme/store/acme/site/app")
                .unwrap()
                .tags
                .get("beta"),
            Some(&app.index)
        );
        let own = stub.held("acme/store/acme/site").unwrap();
        assert!(
            own.tags.keys().all(|t| t.starts_with("sha256-")),
            "{:?}",
            own.tags
        );
    }

    #[test]
    fn a_repository_declaring_no_component_keeps_its_version_and_channel_in_its_own() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let version = published(&store, REPOSITORY_COMPONENT, &[("eco", "site")]);
        for name in ["v1.2.0", "channel/stable"] {
            store.name(&Name::new(name), &version.index, None).unwrap();
        }
        let own = stub.held("acme/store/acme/site").unwrap();
        assert_eq!(own.tags.get("v1.2.0"), Some(&version.index));
        assert_eq!(own.tags.get("channel_2fstable"), Some(&version.index));
        assert_eq!(stub.repositories(), ["acme/store/acme/site"]);
    }

    #[test]
    fn a_repositorys_components_and_cache_hang_under_its_lowercased_owner_and_name() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store_for(&stub, "Acme", "Site").bound_for("moon", false);
        let version = published(&store, "lib", &[("eco", "site")]);
        store
            .name(&Name::new("lib:lib-v1.2.0"), &version.index, None)
            .unwrap();
        let bytes = store.put_bytes(b"a cache entry").unwrap().digest;
        store.name(&Name::new("cache/b7e1"), &bytes, None).unwrap();
        store
            .name(&named("eco", "site", "1.3.0"), &version.index, None)
            .unwrap();
        let tag = |repository: &str, tag: &str| {
            stub.held(repository)
                .and_then(|held| held.tags.get(tag).cloned())
        };
        assert_eq!(
            tag("acme/store/acme/site/lib", "lib-v1.2.0"),
            Some(version.index.clone())
        );
        assert!(tag("acme/store/acme/site/cache/moon", "b7e1").is_some());
        assert_eq!(
            tag("acme/store/artifact/eco/site", "1.3.0"),
            Some(version.index.clone())
        );
        assert!(stub
            .held("acme/store/acme/site")
            .unwrap()
            .manifests
            .contains_key(&version.index));
        assert_eq!(
            stub.repositories(),
            [
                "acme/store/acme/site",
                "acme/store/acme/site/cache/moon",
                "acme/store/acme/site/lib",
                "acme/store/artifact/eco/site"
            ]
        );
    }

    #[test]
    fn an_owner_named_artifact_is_refused_naming_it_and_nothing_written() {
        for owner in ["artifact", "Artifact"] {
            let stub = Stub::start(Behaviour::default(), &[]);
            let store = store_for(&stub, owner, "npm");
            for answer in [
                store.put_bytes(b"site").map(drop),
                store.name(&Name::new("v1.2.0"), &Digest::of(b"an index"), None),
                store.name(
                    &named("npm", "site", "1.3.0"),
                    &Digest::of(b"an index"),
                    None,
                ),
            ] {
                match answer {
                    Err(SeamError::Refused(r)) => {
                        assert_eq!(r.why, Why::Said);
                        let said = r.said.unwrap();
                        assert!(said.contains(&format!("the owner {owner} ")), "{said}");
                        assert!(
                            said.contains(&format!("{}/artifact/ ", stub.repository("acme/store"))),
                            "{said}"
                        );
                    }
                    other => panic!("the owner {owner} answered {other:?}"),
                }
            }
            assert_eq!(writes(&stub, 0), Vec::<String>::new());
            assert_eq!(stub.repositories(), Vec::<String>::new());
        }
    }

    // Requirement: A public package's upstream name is a tag of a
    // repository of its own

    /// `left-pad` 1.3.0's bytes and artifact put into `store`, a claim
    /// attached to the artifact, and its upstream name made at it, as a
    /// fetch keeps it; the artifact's digest, its config's and its
    /// layer's, the claim and the name.
    fn kept(store: &Registry) -> (Digest, Vec<Digest>, Envelope, Name) {
        let layer = store.put_bytes(b"left-pad 1.3.0").unwrap().digest;
        let artifact = store
            .put_artifact(&Manifest::Artifact {
                meta: ArtifactMeta::new(
                    Ecosystem::new("npm"),
                    EcosystemName::new("left-pad"),
                    Version::new("1.3.0"),
                )
                .unwrap(),
                layers: vec![layer.clone()],
            })
            .unwrap()
            .digest;
        let fetched = claim("the fetch of left-pad 1.3.0");
        store.attach(&artifact, &fetched).unwrap();
        let name = timber_seams::upstream_name(
            &Ecosystem::new("npm"),
            &EcosystemName::new("left-pad"),
            &Version::new("1.3.0"),
        );
        store.name(&name, &artifact, None).unwrap();
        (artifact, vec![layer], fetched, name)
    }

    #[test]
    fn a_kept_package_is_named_in_the_upstream_space() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let app = store_for(&stub, "acme", "app");
        let (artifact, layers, fetched, name) = kept(&app);
        let space = "acme/store/upstream/npm/left-pad";
        let held = stub
            .held(space)
            .expect("the upstream space holds no repository");
        assert_eq!(held.tags.get("1.3.0"), Some(&artifact));
        assert!(
            held.manifests.contains_key(&artifact),
            "{space} lacks the artifact"
        );
        for layer in &layers {
            assert!(
                held.blobs.contains_key(layer),
                "{space} lacks the layer {layer}"
            );
        }
        let config = match app.read(&artifact).unwrap() {
            Held::Manifest(Manifest::Artifact { .. }) => held
                .blobs
                .keys()
                .find(|b| !layers.contains(b))
                .cloned()
                .expect("the upstream space holds no config"),
            other => panic!("the artifact reads as {other:?}"),
        };
        assert!(held.blobs.contains_key(&config));

        let site = store_for(&stub, "acme", "site");
        let (_, asked) = asked_while(&stub, || {
            assert_eq!(site.resolve(&name), Ok(artifact.clone()));
            assert!(matches!(
                site.read(&artifact),
                Ok(Held::Manifest(Manifest::Artifact { .. }))
            ));
            assert_eq!(
                site.read(&layers[0]),
                Ok(Held::Bytes(b"left-pad 1.3.0".to_vec()))
            );
            assert_eq!(site.claims_of(&artifact), Ok(vec![fetched.clone()]));
        });
        assert_eq!(asked, [space], "the kept package was read from elsewhere");

        // A claim attached through the name is written beside the artifact
        // where it is named.
        let another = claim("another claim on left-pad 1.3.0");
        site.attach(&artifact, &another).unwrap();
        assert_eq!(
            store_for(&stub, "acme", "web").resolve(&name),
            Ok(artifact.clone())
        );
        let referrers = site.claims_of(&artifact).unwrap();
        assert!(referrers.contains(&another), "{referrers:?}");
    }

    #[test]
    fn a_kept_package_is_read_with_no_remote() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let (artifact, layers, fetched, name) = kept(&store_for(&stub, "acme", "app"));
        let unbound = Registry::new(&stub.repository("acme/store")).unwrap();
        let (_, asked) = asked_while(&stub, || {
            assert_eq!(unbound.resolve(&name), Ok(artifact.clone()));
            assert!(matches!(
                unbound.read(&artifact),
                Ok(Held::Manifest(Manifest::Artifact { .. }))
            ));
            assert_eq!(
                unbound.read(&layers[0]),
                Ok(Held::Bytes(b"left-pad 1.3.0".to_vec()))
            );
            assert_eq!(unbound.claims_of(&artifact), Ok(vec![fetched]));
        });
        assert_eq!(asked, ["acme/store/upstream/npm/left-pad"]);
        let before = stub.asked().len();
        match unbound.name(&name, &artifact, None) {
            Err(SeamError::Absent(a)) => {
                assert_eq!(a.what, "repository this store is bound for");
            }
            other => panic!("a make with no remote answered {other:?}"),
        }
        assert_eq!(stub.asked().len(), before, "a store bound for none asked");
    }

    #[test]
    fn an_owner_named_upstream_is_refused() {
        for owner in ["upstream", "Upstream"] {
            let stub = Stub::start(Behaviour::default(), &[]);
            let store = store_for(&stub, owner, "npm");
            for answer in [
                store.put_bytes(b"site").map(drop),
                store.name(&Name::new("v1.2.0"), &Digest::of(b"an index"), None),
            ] {
                match answer {
                    Err(SeamError::Refused(r)) => {
                        assert_eq!(r.why, Why::Said);
                        let said = r.said.unwrap();
                        assert!(said.contains(&format!("the owner {owner} ")), "{said}");
                        assert!(
                            said.contains(&format!(
                                "{}/upstream/ is the upstream space",
                                stub.repository("acme/store")
                            )),
                            "{said}"
                        );
                    }
                    other => panic!("the owner {owner} answered {other:?}"),
                }
            }
            assert_eq!(writes(&stub, 0), Vec::<String>::new());
            assert_eq!(stub.repositories(), Vec::<String>::new());
        }
    }

    #[test]
    fn a_store_bound_for_no_repository_refuses_its_writes_and_resolves_an_artifacts_name() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let version = published(&site, "web", &[("eco", "site")]);
        let name = named("eco", "site", "1.3.0");
        site.name(&name, &version.index, None).unwrap();

        let unbound = Registry::new(&stub.repository("acme/store")).unwrap();
        let before = stub.asked().len();
        assert_eq!(unbound.resolve(&name), Ok(version.index.clone()));
        assert_eq!(
            unbound.versions(&Ecosystem::new("eco"), &EcosystemName::new("site")),
            Ok(vec![Version::new("1.3.0")])
        );
        assert!(
            stub.asked()[before..]
                .iter()
                .all(|a| a.repository() == Some("acme/store/artifact/eco/site")),
            "{:#?}",
            &stub.asked()[before..]
        );
        let envelope = Envelope::signed(
            IN_TOTO,
            b"another claim".to_vec(),
            Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![2],
                material: None,
            },
        );
        let before = stub.asked().len();
        for answer in [
            unbound.put_bytes(b"bytes").map(drop),
            unbound
                .put_artifact(&Manifest::Artifact {
                    meta: meta("eco", "site"),
                    layers: vec![],
                })
                .map(drop),
            unbound.attach(&version.index, &envelope).map(drop),
            unbound.name(&Name::new("v1.2.0"), &version.index, None),
            unbound.name(&named("eco", "site", "1.4.0"), &version.index, None),
            unbound.resolve(&Name::new("v1.2.0")).map(drop),
        ] {
            match answer {
                Err(SeamError::Absent(a)) => {
                    assert_eq!(a.source, *unbound.source());
                    assert_eq!(a.what, "repository this store is bound for");
                }
                other => panic!("a store bound for no repository answered {other:?}"),
            }
        }
        assert_eq!(stub.asked().len(), before, "a store bound for none asked");
    }

    /// An attestation holding `words`.
    fn claim(words: &str) -> Envelope {
        Envelope::signed(
            IN_TOTO,
            words.as_bytes().to_vec(),
            Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        )
    }

    /// What `read` answers, and the repositories `stub` was asked of
    /// while it ran, in order, each once.
    fn asked_while<T>(stub: &Stub, read: impl FnOnce() -> T) -> (T, Vec<String>) {
        let before = stub.asked().len();
        let answer = read();
        let mut asked: Vec<String> = Vec::new();
        for a in &stub.asked()[before..] {
            let repository = a.repository().unwrap_or_default().to_string();
            if !asked.contains(&repository) {
                asked.push(repository);
            }
        }
        (answer, asked)
    }

    #[test]
    fn a_digest_is_read_where_its_name_was_resolved() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let version = published(&site, "web", &[("eco", "site")]);
        site.attach(&version.artifacts[0], &claim("the artifact's claim"))
            .unwrap();
        let name = named("eco", "site", "1.3.0");
        site.name(&name, &version.index, None).unwrap();

        let app = store_for(&stub, "acme", "app");
        let (answers, asked) = asked_while(&stub, || {
            let resolved = app.resolve(&name);
            let read: Vec<SeamResult<Held>> =
                [&version.index, &version.artifacts[0], &version.blobs[1]]
                    .into_iter()
                    .map(|digest| app.read(digest))
                    .collect();
            let claims: Vec<SeamResult<Vec<Envelope>>> = [&version.index, &version.artifacts[0]]
                .into_iter()
                .map(|digest| app.claims_of(digest))
                .collect();
            (resolved, read, claims)
        });
        let (resolved, read, claims) = answers;
        assert_eq!(resolved, Ok(version.index.clone()));
        for (digest, held) in [&version.index, &version.artifacts[0], &version.blobs[1]]
            .into_iter()
            .zip(read)
        {
            assert_eq!(held, site.read(digest), "{digest}");
        }
        for (digest, claims) in [&version.index, &version.artifacts[0]]
            .into_iter()
            .zip(claims)
        {
            let claims = claims.unwrap();
            assert_eq!(claims.len(), 1, "{digest}");
            assert_eq!(claims, site.claims_of(digest).unwrap(), "{digest}");
        }
        assert_eq!(asked, ["acme/store/artifact/eco/site"]);
        assert!(stub.held("acme/store/acme/app").is_none());
    }

    /// The referrers tag `subject` has in `repository` of `stub`.
    fn referrers_in(stub: &Stub, repository: &str, subject: &Digest) -> Option<Referrers> {
        let held = stub.held(repository)?;
        let at = held.tags.get(&tag::referrers(subject.hex()))?;
        Some(Referrers::parse(&held.manifests[at].1).unwrap())
    }

    #[test]
    fn an_artifacts_name_holds_the_claims_on_its_index_and_artifacts() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let version = attested(&site, "web", &[("eco", "site"), ("eco", "cli")]);
        let names = [
            (named("eco", "site", "1.3.0"), &version.artifacts[0], "site"),
            (named("eco", "cli", "1.3.0"), &version.artifacts[1], "cli"),
        ];
        for (name, _, _) in &names {
            site.name(name, &version.index, None).unwrap();
        }
        for (name, artifact, of) in names {
            let repository = format!("acme/store/artifact/eco/{of}");
            for subject in [&version.index, artifact] {
                let listed = referrers_in(&stub, &repository, subject)
                    .unwrap_or_else(|| panic!("{repository} lists nothing on {subject}"));
                assert_eq!(listed.envelopes().len(), 1, "{repository}: {subject}");
            }
            let reader = store_for(&stub, "acme", "app");
            let (claims, asked) = asked_while(&stub, || {
                reader.resolve(&name).unwrap();
                reader.read(&version.index).unwrap();
                [&version.index, artifact].map(|subject| reader.claims_of(subject))
            });
            assert_eq!(asked, [repository.as_str()]);
            for (subject, claims) in [&version.index, artifact].into_iter().zip(claims) {
                assert_eq!(claims, site.claims_of(subject), "{subject}");
                assert_eq!(claims.unwrap().len(), 1, "{subject}");
            }
        }
    }

    #[test]
    fn a_components_repository_holds_the_claims_on_the_artifacts_its_index_names() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let version = attested(&site, "lib", &[("eco", "lib"), ("eco", "lib-docs")]);
        let lib = "acme/store/acme/site/lib";
        let held = stub.held(lib).unwrap();
        assert!(held.manifests.contains_key(&version.index));
        for artifact in &version.artifacts {
            assert!(held.manifests.contains_key(artifact), "{artifact}");
            let listed = referrers_in(&stub, lib, artifact).unwrap();
            assert_eq!(listed.envelopes().len(), 1, "{artifact}");
            let claims: Vec<Envelope> = site
                .referrers(lib, artifact)
                .unwrap()
                .iter()
                .map(|r| site.envelope(lib, r).unwrap())
                .collect();
            assert_eq!(Ok(claims), site.claims_of(artifact), "{artifact}");
        }
    }

    #[test]
    fn another_tools_referrer_is_not_carried_into_a_names_repository() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let version = attested(&site, "web", &[("eco", "site")]);
        let (own, artifact) = ("acme/store/acme/site", &version.artifacts[0]);
        let signature = site.put_bytes_in(own, b"another tool's signature").unwrap();
        site.put_bytes_in(own, EMPTY_JSON).unwrap();
        let (_, size, _) = site.manifest_head(own, artifact.as_str()).unwrap().unwrap();
        let other = "application/vnd.example.signature.v1";
        let bytes = serde_json::to_vec(&serde_json::json!({
            "schemaVersion": 2,
            "mediaType": IMAGE_MANIFEST,
            "artifactType": other,
            "config": {
                "mediaType": oci::EMPTY,
                "digest": Digest::of(EMPTY_JSON),
                "size": EMPTY_JSON.len(),
            },
            "layers": [{
                "mediaType": OCTETS,
                "digest": signature.digest,
                "size": b"another tool's signature".len(),
            }],
            "subject": { "mediaType": IMAGE_MANIFEST, "digest": artifact, "size": size },
        }))
        .unwrap();
        let theirs = Digest::of(&bytes);
        site.put_manifest(own, theirs.as_str(), IMAGE_MANIFEST, &bytes)
            .unwrap();
        let descriptor = Descriptor {
            media_type: IMAGE_MANIFEST.into(),
            digest: theirs.clone(),
            size: bytes.len() as u64,
            artifact_type: Some(other.into()),
            annotations: Default::default(),
        };
        assert!(site.tag_referrer(own, artifact, &descriptor).unwrap());

        site.name(&named("eco", "site", "1.3.0"), &version.index, None)
            .unwrap();
        let repository = "acme/store/artifact/eco/site";
        let listed = referrers_in(&stub, repository, artifact).unwrap();
        assert_eq!(listed.envelopes().len(), 1);
        assert!(!listed.lists(&theirs), "another tool's referrer was listed");
        assert!(!stub
            .held(repository)
            .unwrap()
            .manifests
            .contains_key(&theirs));
        assert!(referrers_in(&stub, own, artifact).unwrap().lists(&theirs));
    }

    /// `index` of `repository` as a referrer of it names its subject.
    fn subject_of(store: &Registry, repository: &str, index: &Digest) -> Descriptor {
        let (media_type, size, _) = store
            .manifest_head(repository, index.as_str())
            .unwrap()
            .unwrap();
        Descriptor {
            media_type,
            digest: index.clone(),
            size,
            artifact_type: None,
            annotations: Default::default(),
        }
    }

    /// The puts of `tag` of `repository` that `stub` was asked so far.
    fn puts_of(stub: &Stub, repository: &str, tag: &str) -> usize {
        let at = format!("manifests/{tag}");
        stub.asked()
            .iter()
            .filter(|a| {
                a.method == "PUT" && a.repository() == Some(repository) && a.path.ends_with(&at)
            })
            .count()
    }

    /// Two writers list a referrer of one subject at once. The second
    /// read the referrers tag before the first's put, so its put drops
    /// the first's entry. The first reads the tag again, keeps the
    /// second's entry and lists its own, and both end up listed
    /// (a-referrer-joins-its-subjects-referrers-tag-by-a-merge,
    /// code-behaves-correctly-under-load).
    #[test]
    fn a_referrers_tag_another_writer_put_over_is_merged_again_keeping_both_entries() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let paused = Paused::default();
        let mut site = store(&stub).paced_by(paused.clone());
        let index = published(&site, "web", &[("eco", "site")]).index;
        let own = "acme/store/acme/site";
        let tag = tag::referrers(index.hex());
        let read = referrers_in(&stub, own, &index).unwrap().bytes();
        let ours = oci::referrer(subject_of(&site, own, &index), &claim("it passed"));
        let second = oci::referrer(
            subject_of(&site, own, &index),
            &claim("the gate accepted it"),
        );
        let theirs = second.descriptor().digest;
        let (gate, over, first) = (store(&stub), tag.clone(), std::cell::Cell::new(true));
        site.between_put_and_read_back(move |at| {
            if at != over || !first.replace(false) {
                return;
            }
            gate.put_bytes_in(own, &second.config).unwrap();
            gate.put_bytes_in(own, &second.layer).unwrap();
            let digest = second.descriptor().digest;
            gate.put_manifest(own, digest.as_str(), IMAGE_MANIFEST, &second.bytes)
                .unwrap();
            let mut listed = Referrers::parse(&read).unwrap();
            assert!(listed.add(&second.descriptor()));
            gate.put_manifest(own, &over, IMAGE_INDEX, &listed.bytes())
                .unwrap();
        });
        let before = puts_of(&stub, own, &tag);

        let put = site.attach(&index, &claim("it passed")).unwrap();
        assert!(!put.held_already);
        let listed = referrers_in(&stub, own, &index).unwrap();
        assert!(listed.lists(&ours.descriptor().digest), "the first's entry");
        assert!(listed.lists(&theirs), "the second's");
        assert_eq!(listed.envelopes().len(), 3, "the publish's, and the two");
        let claims = site.claims_of(&index).unwrap();
        assert!(claims.contains(&claim("it passed")), "{claims:?}");
        assert!(
            claims.contains(&claim("the gate accepted it")),
            "{claims:?}"
        );
        assert_eq!(
            puts_of(&stub, own, &tag) - before,
            3,
            "the first's put, the second's over it, and the first's merge again"
        );
        assert_eq!(*paused.waits.borrow(), [Duration::from_millis(250)]);
    }

    /// A writer whose every put of the referrers tag another writer puts
    /// over, with the list read before it, merges again on the store's
    /// pace until the profile's bound passes, and is then answered
    /// unreadable naming the tag and the referrer
    /// (a-referrer-joins-its-subjects-referrers-tag-by-a-merge).
    #[test]
    fn a_referrers_tag_put_over_until_the_bound_passes_is_unreadable() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let paused = Paused::default();
        let mut site = store(&stub).paced_by(paused.clone());
        let index = published(&site, "web", &[("eco", "site")]).index;
        let own = "acme/store/acme/site";
        let tag = tag::referrers(index.hex());
        let read = referrers_in(&stub, own, &index).unwrap().bytes();
        let ours = oci::referrer(subject_of(&site, own, &index), &claim("it passed"));
        let (gate, over) = (store(&stub), tag.clone());
        site.between_put_and_read_back(move |at| {
            if at == over {
                gate.put_manifest(own, &over, IMAGE_INDEX, &read).unwrap();
            }
        });
        let before = puts_of(&stub, own, &tag);

        match site.attach(&index, &claim("it passed")) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.what, format!("the referrers tag {tag}"));
                assert_eq!(
                    u.said,
                    Some(format!(
                        "the referrers tag {tag} no longer lists {} once it was pushed: another \
                         writer pushed over it",
                        ours.descriptor().digest
                    ))
                );
            }
            other => panic!("a referrers tag put over to the bound answered {other:?}"),
        }
        let ms = Duration::from_millis;
        assert_eq!(
            *paused.waits.borrow(),
            [
                ms(250),
                ms(500),
                ms(1_000),
                ms(2_000),
                ms(4_000),
                ms(8_000),
                ms(14_250)
            ]
        );
        assert_eq!(
            puts_of(&stub, own, &tag) - before,
            16,
            "eight merges, each put over"
        );
    }

    #[test]
    fn a_claim_attached_after_the_names_is_held_in_each_repository_holding_its_subject() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let version = attested(&site, "lib", &[("eco", "lib"), ("eco", "lib-docs")]);
        site.name(&Name::new("lib:lib-v1.3.0"), &version.index, None)
            .unwrap();
        for of in ["lib", "lib-docs"] {
            site.name(&named("eco", of, "1.3.0"), &version.index, None)
                .unwrap();
        }
        let gate = store(&stub);
        let acceptance = claim("the gate accepted it");
        let put = gate.attach(&version.index, &acceptance).unwrap();
        assert!(!put.held_already);
        let holders = [
            "acme/store/acme/site",
            "acme/store/acme/site/lib",
            "acme/store/artifact/eco/lib",
            "acme/store/artifact/eco/lib-docs",
        ];
        for repository in holders {
            let claims: Vec<Envelope> = site
                .referrers(repository, &version.index)
                .unwrap()
                .iter()
                .map(|r| site.envelope(repository, r).unwrap())
                .collect();
            assert!(claims.contains(&acceptance), "{repository}: {claims:?}");
            assert_eq!(claims.len(), 2, "{repository}");
        }
        assert!(
            gate.attach(&version.index, &acceptance)
                .unwrap()
                .held_already
        );
    }

    #[test]
    fn an_attestation_held_in_part_is_written_where_it_is_missing() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let version = published(&site, "web", &[("eco", "site")]);
        site.name(&named("eco", "site", "1.3.0"), &version.index, None)
            .unwrap();
        let (own, named_in) = ("acme/store/acme/site", "acme/store/artifact/eco/site");
        let acceptance = claim("the gate accepted it");
        let (media_type, size, _) = site
            .manifest_head(own, version.index.as_str())
            .unwrap()
            .unwrap();
        let described = Descriptor {
            media_type,
            digest: version.index.clone(),
            size,
            artifact_type: None,
            annotations: Default::default(),
        };
        let referrer = oci::referrer(described, &acceptance);
        assert!(!site.attach_in(own, &version.index, &referrer).unwrap());
        let listed = |repository: &str| {
            referrers_in(&stub, repository, &version.index)
                .unwrap()
                .lists(&referrer.descriptor().digest)
        };
        assert!(listed(own) && !listed(named_in));

        let before = stub.asked().len();
        let put = store(&stub).attach(&version.index, &acceptance).unwrap();
        assert!(!put.held_already, "held in part answered held already");
        assert!(listed(named_in) && listed("acme/store/acme/site/web"));
        assert_eq!(
            writes_of(&stub, before, own),
            0,
            "the repository's own, which held it, was written"
        );
        assert!(
            store(&stub)
                .attach(&version.index, &acceptance)
                .unwrap()
                .held_already
        );
    }

    /// A version of `lib` with one artifact, after the version whose
    /// index is `previous`, put into `store` under its name and its
    /// artifact's: its index.
    fn after(store: &Registry, version: &str, previous: Option<&Digest>) -> Digest {
        let meta = ArtifactMeta::new(
            Ecosystem::new("eco"),
            EcosystemName::new("lib"),
            Version::new(version),
        )
        .unwrap();
        let artifact = Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![store.put_bytes(version.as_bytes()).unwrap().digest],
        };
        let digest = store.put_artifact(&artifact).unwrap().digest;
        let index = IndexMeta::new(
            ComponentName::new("lib"),
            Version::new(version),
            vec![Artifact { digest, meta }],
        )
        .unwrap()
        .caused(timber_seams::Caused {
            previous: previous.cloned(),
            ..Default::default()
        });
        let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
        store
            .name(&named("eco", "lib", version), &index, None)
            .unwrap();
        let name = Name::new(format!("lib:lib-v{version}"));
        store.name(&name, &index, None).unwrap();
        index
    }

    #[test]
    fn a_previous_index_is_asked_of_the_repository_the_index_was_read_in() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let publisher = store(&stub);
        let first = after(&publisher, "0.1.0", None);
        let second = after(&publisher, "0.2.0", Some(&first));

        let reader = store(&stub);
        assert_eq!(
            reader.resolve(&Name::new("lib:lib-v0.2.0")),
            Ok(second.clone())
        );
        let before = stub.asked().len();
        for index in [&second, &first] {
            assert!(matches!(
                reader.read(index),
                Ok(Held::Manifest(Manifest::Index(_)))
            ));
        }
        let paths: Vec<String> = stub.asked()[before..]
            .iter()
            .filter(|asked| asked.path.contains("/manifests/"))
            .map(|asked| asked.path.clone())
            .collect();
        let at = |index: &Digest| format!("/v2/acme/store/acme/site/lib/manifests/{index}");
        assert_eq!(paths, [at(&second), at(&first)]);
    }

    /// An artifact's name holds its own version's index in the artifact's
    /// repository, and none of the versions before it.
    #[test]
    fn a_name_copies_no_index_before_the_one_it_names() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let publisher = store(&stub);
        let before = IndexMeta::new(ComponentName::new("lib"), Version::new("0.1.0"), vec![]);
        let before = publisher
            .put_artifact(&Manifest::Index(before.unwrap()))
            .unwrap()
            .digest;
        let index = after(&publisher, "0.2.0", Some(&before));
        let held = stub.held("acme/store/artifact/eco/lib").unwrap().manifests;
        assert!(held.contains_key(&index), "{held:?}");
        assert!(!held.contains_key(&before), "{held:?}");
    }

    #[test]
    fn a_digest_no_name_reached_is_read_from_the_repositorys_own_then_its_cache() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let push = store(&stub).bound_for("moon", true);
        let cached = push.put_bytes(b"bytes a push left").unwrap().digest;
        let sync = store(&stub).bound_for("moon", false);
        let owned = sync
            .put_bytes(b"bytes of the repository's own")
            .unwrap()
            .digest;
        let (own, cache) = ("acme/store/acme/site", "acme/store/acme/site/cache/moon");

        let (held, asked) = asked_while(&stub, || sync.read(&owned));
        assert_eq!(
            held,
            Ok(Held::Bytes(b"bytes of the repository's own".to_vec()))
        );
        assert_eq!(asked, [own]);

        let (held, asked) = asked_while(&stub, || sync.read(&cached));
        assert_eq!(held, Ok(Held::Bytes(b"bytes a push left".to_vec())));
        assert_eq!(asked, [own, cache]);

        let (held, asked) = asked_while(&stub, || sync.read(&Digest::of(b"never put")));
        assert!(matches!(held, Err(SeamError::Absent(_))), "{held:?}");
        assert_eq!(asked, [own, cache]);
    }

    #[test]
    fn a_channel_moved_from_where_it_is_not_is_refused_naming_where_it_is_in_its_repository() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let [one, two, three] =
            ["one", "two", "three"].map(|n| published(&store, "lib", &[("eco", n)]));
        let beta = Name::new("channel/lib/beta");
        store.name(&beta, &one.index, None).unwrap();
        match store.name(&beta, &two.index, Some(&three.index)) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.why,
                Why::NameAt {
                    at: Some(one.index.clone())
                }
            ),
            other => panic!("a move from a third index answered {other:?}"),
        }
        assert_eq!(store.resolve(&beta), Ok(one.index));
    }

    #[test]
    fn an_index_its_components_repository_lacks_is_held_there_before_a_channels_tag() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        // An index the component's repository does not hold, as one put
        // before indexes were held there is.
        let version = published(&store, REPOSITORY_COMPONENT, &[("eco", "lib")]);
        assert_eq!(
            stub.held("acme/store/acme/site/lib")
                .map(|h| h.manifests.len()),
            None
        );
        let before = stub.asked().len();
        store
            .name(&Name::new("channel/lib/beta"), &version.index, None)
            .unwrap();
        let written = writes(&stub, before);
        let tag = written
            .iter()
            .position(|w| w.ends_with("/v2/acme/store/acme/site/lib/manifests/beta"))
            .unwrap();
        let index = written
            .iter()
            .position(|w| {
                w.ends_with(&format!(
                    "/v2/acme/store/acme/site/lib/manifests/{}",
                    version.index
                ))
            })
            .unwrap();
        assert!(index < tag, "{written:#?}");
        let held = stub.held("acme/store/acme/site/lib").unwrap();
        assert!(held.manifests.contains_key(&version.artifacts[0]));
    }

    /// A refusal's words, once it carries the registry's words for a
    /// repository it does not hold and names `repository` of `stub`.
    fn refused_naming(stub: &Stub, answer: SeamResult<()>, repository: &str) {
        match answer {
            Err(SeamError::Refused(r)) => {
                let said = r.said.unwrap();
                assert!(said.contains(super::stub::NAME_UNKNOWN), "{said}");
                assert!(said.contains(&stub.repository(repository)), "{said}");
            }
            other => panic!("a write into {repository} answered {other:?}"),
        }
    }

    /// The writes `stub` was asked of `repository` since its request
    /// `since`.
    fn writes_of(stub: &Stub, since: usize, repository: &str) -> usize {
        stub.asked()[since..]
            .iter()
            .filter(|a| {
                (a.method == "PUT" || a.method == "POST") && a.repository() == Some(repository)
            })
            .count()
    }

    #[test]
    fn a_repositorys_own_that_is_not_there_is_refused_naming_it() {
        let stub = Stub::start(
            Behaviour {
                makes_on_push: false,
                ..Behaviour::default()
            },
            &[],
        );
        let store = store(&stub);
        refused_naming(
            &stub,
            store.put_bytes(b"site").map(drop),
            "acme/store/acme/site",
        );
        assert_eq!(stub.repositories(), Vec::<String>::new());
    }

    #[test]
    fn an_artifact_names_repository_missing_is_refused_naming_it_and_no_tag_put() {
        let stub = Stub::start(
            Behaviour {
                makes_on_push: false,
                ..Behaviour::default()
            },
            &["acme/store/acme/site"],
        );
        let store = store(&stub);
        let version = published(&store, REPOSITORY_COMPONENT, &[("eco", "site")]);
        let before = stub.asked().len();
        let repository = "acme/store/artifact/eco/site";
        refused_naming(
            &stub,
            store.name(&named("eco", "site", "1.3.0"), &version.index, None),
            repository,
        );
        assert_eq!(writes_of(&stub, before, repository), 1, "asked again");
        assert!(!stub
            .asked()
            .iter()
            .any(|a| a.method == "PUT" && a.path.ends_with("/manifests/1.3.0")));
    }

    #[test]
    fn a_components_repository_missing_is_refused_naming_it_and_never_asked_again() {
        let stub = Stub::start(
            Behaviour {
                makes_on_push: false,
                ..Behaviour::default()
            },
            &["acme/store/acme/site"],
        );
        let store = store(&stub);
        let version = published(&store, REPOSITORY_COMPONENT, &[("eco", "lib")]);
        let before = stub.asked().len();
        refused_naming(
            &stub,
            store.name(&Name::new("lib:lib-v1.2.0"), &version.index, None),
            "acme/store/acme/site/lib",
        );
        assert_eq!(
            writes_of(&stub, before, "acme/store/acme/site/lib"),
            1,
            "asked again"
        );
        assert!(!stub
            .asked()
            .iter()
            .any(|a| a.method == "PUT" && a.path.ends_with("/manifests/lib-v1.2.0")));
    }

    #[test]
    fn a_cache_repository_missing_is_refused_naming_it_and_the_repositorys_own_is_not_written() {
        let stub = Stub::start(
            Behaviour {
                makes_on_push: false,
                ..Behaviour::default()
            },
            &["acme/store/acme/site"],
        );
        let push = store(&stub).bound_for("moon", true);
        refused_naming(
            &stub,
            push.put_bytes(b"a cache entry").map(drop),
            "acme/store/acme/site/cache/moon",
        );
        assert!(
            stub.asked()
                .iter()
                .all(|a| a.repository() == Some("acme/store/acme/site/cache/moon")),
            "{:#?}",
            stub.asked()
        );
        assert_eq!(
            writes_of(&stub, 0, "acme/store/acme/site/cache/moon"),
            1,
            "asked again"
        );
    }

    #[test]
    fn a_names_versions_are_its_repositorys_tags_every_page_read_back() {
        let stub = Stub::start(
            Behaviour {
                page: 2,
                ..Behaviour::default()
            },
            &[],
        );
        let store = store(&stub);
        let version = published(&store, REPOSITORY_COMPONENT, &[("npm", "@acme/site")]);
        for v in ["1.0.0", "1.1.0+b.1", "2.0.0-rc.1"] {
            store
                .name(&named("npm", "@acme/site", v), &version.index, None)
                .unwrap();
        }
        let mut listed = store
            .versions(&Ecosystem::new("npm"), &EcosystemName::new("@acme/site"))
            .unwrap();
        listed.sort();
        assert_eq!(
            listed,
            [
                Version::new("1.0.0"),
                Version::new("1.1.0+b.1"),
                Version::new("2.0.0-rc.1")
            ]
        );
        let pages = stub
            .asked()
            .iter()
            .filter(|a| a.path.contains("/tags/list"))
            .count();
        assert_eq!(pages, 2, "every page was not read");
        assert_eq!(
            store.versions(&Ecosystem::new("npm"), &EcosystemName::new("never-named")),
            Ok(vec![])
        );
    }

    #[test]
    fn a_names_versions_leave_out_its_referrers_tags() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let version = published(&store, REPOSITORY_COMPONENT, &[("eco", "site")]);
        for v in ["1.3.0", "1.4.0"] {
            store
                .name(&named("eco", "site", v), &version.index, None)
                .unwrap();
        }
        let tags = stub.held("acme/store/artifact/eco/site").unwrap().tags;
        assert!(
            tags.contains_key(&tag::referrers(version.index.hex())),
            "{tags:?}"
        );
        assert_eq!(tags.len(), 3, "{tags:?}");
        let mut listed = store
            .versions(&Ecosystem::new("eco"), &EcosystemName::new("site"))
            .unwrap();
        listed.sort();
        assert_eq!(listed, [Version::new("1.3.0"), Version::new("1.4.0")]);
    }

    #[test]
    fn a_tag_list_page_after_the_first_not_found_is_unreadable_never_a_part_of_the_list() {
        let stub = Stub::start(
            Behaviour {
                page: 2,
                loses_later_pages: true,
                ..Behaviour::default()
            },
            &[],
        );
        let store = store(&stub);
        let version = published(&store, REPOSITORY_COMPONENT, &[("eco", "site")]);
        for v in ["1.0.0", "1.1.0", "1.2.0"] {
            store
                .name(&named("eco", "site", v), &version.index, None)
                .unwrap();
        }
        match store.versions(&Ecosystem::new("eco"), &EcosystemName::new("site")) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.ends_with("/tags/list"), "{}", u.what);
                let said = u.said.unwrap();
                assert!(said.contains(super::stub::NAME_UNKNOWN), "{said}");
                assert!(
                    said.contains(&stub.repository("acme/store/artifact/eco/site")),
                    "{said}"
                );
            }
            other => panic!("a lost second page answered {other:?}"),
        }
        assert_eq!(
            store.versions(&Ecosystem::new("eco"), &EcosystemName::new("never-named")),
            Ok(vec![]),
            "a repository not found at its first page did not answer the empty list"
        );
    }

    #[test]
    fn a_name_whose_repository_holds_an_operations_word_is_held_and_refused_as_its_own() {
        for word in ["tags", "blobs", "manifests", "referrers", "uploads"] {
            let stub = Stub::start(
                Behaviour {
                    page: 1,
                    ..Behaviour::default()
                },
                &[],
            );
            let named_in = store(&stub);
            let version = published(&named_in, REPOSITORY_COMPONENT, &[("npm", word)]);
            let repository = format!("acme/store/artifact/npm/{word}");
            for v in ["1.0.0", "1.1.0"] {
                let name = named("npm", word, v);
                named_in.name(&name, &version.index, None).unwrap();
                assert_eq!(named_in.resolve(&name), Ok(version.index.clone()), "{word}");
            }
            let held = stub.held(&repository).unwrap();
            assert_eq!(held.tags.get("1.0.0"), Some(&version.index), "{word}");
            assert!(held.manifests.contains_key(&version.index), "{word}");
            let mut listed = named_in
                .versions(&Ecosystem::new("npm"), &EcosystemName::new(word))
                .unwrap();
            listed.sort();
            assert_eq!(
                listed,
                [Version::new("1.0.0"), Version::new("1.1.0")],
                "{word}"
            );

            let refusing = Stub::start(
                Behaviour {
                    makes_on_push: false,
                    ..Behaviour::default()
                },
                &["acme/store/acme/site"],
            );
            let refuser = store(&refusing);
            let version = published(&refuser, REPOSITORY_COMPONENT, &[("npm", word)]);
            refused_naming(
                &refusing,
                refuser.name(&named("npm", word, "1.0.0"), &version.index, None),
                &repository,
            );
        }
    }

    #[test]
    fn a_tag_that_reads_back_as_no_version_is_unreadable_naming_it() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        stub.tag("acme/store/artifact/eco/site", "_zz", &Digest::of(b"x"));
        match store.versions(&Ecosystem::new("eco"), &EcosystemName::new("site")) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains("_zz"), "{}", u.what);
                assert!(
                    u.what.contains("acme/store/artifact/eco/site"),
                    "{}",
                    u.what
                );
            }
            other => panic!("a tag no version writes answered {other:?}"),
        }
    }

    #[test]
    fn a_blob_held_and_not_served_is_unreadable_in_the_registrys_words_never_absent() {
        let stub = Stub::start(
            Behaviour {
                serves_blobs_beside_a_manifest_alone: true,
                ..Behaviour::default()
            },
            &[],
        );
        let store = store(&stub);
        let bytes = b"bytes in a repository that holds no manifest";
        let digest = store.put_bytes(bytes).unwrap().digest;
        assert!(store.put_bytes(bytes).unwrap().held_already);
        match store.read(&digest) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, *store.source());
                assert_eq!(u.what, format!("{}acme/site/blobs/{digest}", store.base()));
                let said = u.said.unwrap();
                assert!(
                    said.ends_with(&format!("404: {}", super::stub::GHCR_BLOB_UNKNOWN)),
                    "{said}"
                );
            }
            other => panic!("bytes the registry holds and will not serve answered {other:?}"),
        }
        assert!(matches!(
            store.read(&Digest::of(b"bytes never put")),
            Err(SeamError::Absent(_))
        ));

        let manifest = Manifest::Artifact {
            meta: meta("file", "site"),
            layers: vec![digest.clone()],
        };
        store.put_artifact(&manifest).unwrap();
        assert_eq!(store.read(&digest), Ok(Held::Bytes(bytes.to_vec())));
    }

    #[test]
    fn a_declined_mount_uploads_the_bytes_before_the_manifests_and_the_tag() {
        let stub = Stub::start(
            Behaviour {
                declines_mounts: true,
                ..Behaviour::default()
            },
            &[],
        );
        let store = store(&stub);
        let version = published(&store, "web", &[("eco", "site")]);
        let before = stub.asked().len();
        let name = named("eco", "site", "1.3.0");
        store.name(&name, &version.index, None).unwrap();
        assert_eq!(store.resolve(&name), Ok(version.index.clone()));

        let repository = "acme/store/artifact/eco/site";
        let into: Vec<bool> = store
            .mounts()
            .into_iter()
            .filter(|(r, _)| r == repository)
            .map(|(_, taken)| taken)
            .collect();
        // The version's blobs, and the empty config and the envelope of
        // the attestation on its index.
        assert_eq!(
            into,
            vec![false; version.blobs.len() + 2],
            "a declined mount was taken"
        );
        let writes: Vec<String> = stub.asked()[before..]
            .iter()
            .filter(|a| {
                a.repository() == Some(repository) && a.method != "GET" && a.method != "HEAD"
            })
            .map(|a| format!("{} {}", a.method, a.path.split('?').next().unwrap()))
            .collect();
        let mounts = writes.iter().filter(|w| w.starts_with("POST")).count();
        assert_eq!(mounts, version.blobs.len() + 2, "{writes:#?}");
        let first_manifest = writes
            .iter()
            .position(|w| w.contains("/manifests/"))
            .unwrap();
        assert_eq!(first_manifest, 2 * version.blobs.len(), "{writes:#?}");
        assert!(
            writes[..first_manifest]
                .iter()
                .all(|w| w.contains("/blobs/uploads/")),
            "{writes:#?}"
        );
        let manifests: Vec<&String> = writes
            .iter()
            .filter(|w| w.contains("/manifests/"))
            .collect();
        let referrers = tag::referrers(version.index.hex());
        assert_eq!(manifests.len(), 5, "{writes:#?}");
        assert_eq!(
            [manifests[0], manifests[1], manifests[3], manifests[4]],
            [
                &format!("PUT /v2/{repository}/manifests/{}", version.artifacts[0]),
                &format!("PUT /v2/{repository}/manifests/{}", version.index),
                &format!("PUT /v2/{repository}/manifests/{referrers}"),
                &format!("PUT /v2/{repository}/manifests/1.3.0"),
            ]
        );
        assert!(
            manifests[2].starts_with(&format!("PUT /v2/{repository}/manifests/sha256:")),
            "{writes:#?}"
        );
        assert_eq!(writes.last(), Some(manifests[4]), "{writes:#?}");
        let held = stub.held(repository).unwrap();
        for blob in &version.blobs {
            assert_eq!(
                held.blobs.get(blob).map(|b| Digest::of(b)),
                Some(blob.clone()),
                "{blob} was not uploaded under its digest"
            );
        }
    }

    /// The unit that the tests of an upload in parts count in, 256 KiB: four
    /// are 1 MiB, the least largest part that a file is sent in parts by.
    const UNIT: usize = 256 * 1024;

    /// The lengths that a registry names in those tests, as it writes them.
    const UNITS_2: &str = "524288";
    const UNITS_4: &str = "1048576";
    const UNITS_5: &str = "1310720";
    const UNITS_9: &str = "2359296";
    const UNITS_10: &str = "2621440";
    const UNITS_4096: &str = "1073741824";

    /// The file that those tests put, 10 units long, no two units alike.
    static FILE: LazyLock<Vec<u8>> =
        LazyLock::new(|| (0..10 * UNIT).map(|at| (at % 251) as u8).collect());

    /// That `stub` holds [`FILE`] as the blob `digest`, saying `of` and none
    /// of its bytes where it does not.
    fn holds_file(stub: &Stub, digest: &Digest, of: &str) {
        let held = stub.held(OWN).unwrap();
        let whole = held.blobs.get(digest) == Some(&*FILE);
        assert!(whole, "{of}: {digest} is not held as the file");
    }

    /// A stub that names `largest` and `least` as it opens an upload.
    fn naming(largest: Option<&'static str>, least: Option<&'static str>) -> Behaviour {
        Behaviour {
            largest_part: largest,
            least_part: least,
            ..Behaviour::default()
        }
    }

    /// What `stub` was sent of uploads: each request's method, the range that
    /// it names, and how many bytes it holds.
    fn sent(stub: &Stub) -> Vec<(String, Option<String>, usize)> {
        let sent = stub.uploaded().into_iter();
        sent.map(|u| (u.method, u.range, u.length)).collect()
    }

    /// The requests of [`sent`] for an upload of [`FILE`] in parts of
    /// `ranges`, each the first and the last unit of a part, closed by one with
    /// no bytes.
    fn in_parts(ranges: &[(usize, usize)]) -> Vec<(String, Option<String>, usize)> {
        let parts = ranges.iter().map(|(first, last)| {
            let (from, end) = (first * UNIT, (last + 1) * UNIT);
            let range = format!("{from}-{}", end - 1);
            ("PATCH".into(), Some(range), end - from)
        });
        parts.chain([("PUT".into(), None, 0)]).collect()
    }

    #[test]
    fn a_file_goes_in_one_request_where_the_registry_names_no_part_that_it_exceeds() {
        for (largest, least) in [
            (None, None),
            (None, Some(UNITS_2)),
            (Some(UNITS_10), None),
            (Some(UNITS_4096), Some(UNITS_2)),
            (None, Some("2")),
            (Some("4194304"), Some("2")),
            // No bound that can be read.
            (Some(""), None),
            (Some("0"), None),
            (Some("-4"), None),
            (Some("4 MiB"), None),
            (Some("99999999999999999999999999"), None),
        ] {
            let of = format!("{largest:?}, {least:?}");
            let stub = Stub::start(naming(largest, least), &[]);
            let put = store(&stub).put_bytes(&FILE).unwrap();
            assert_eq!(sent(&stub), vec![("PUT".into(), None, FILE.len())], "{of}");
            holds_file(&stub, &put.digest, &of);
        }
    }

    #[test]
    fn a_file_over_the_largest_part_named_goes_in_parts_and_is_closed_by_its_digest() {
        for (largest, least, ranges) in [
            (UNITS_4, None, vec![(0, 3), (4, 7), (8, 9)]),
            (UNITS_4, Some(UNITS_4), vec![(0, 3), (4, 7), (8, 9)]),
            (UNITS_5, Some(UNITS_2), vec![(0, 4), (5, 9)]),
            (UNITS_9, None, vec![(0, 8), (9, 9)]),
            // A least part that cannot be read is none.
            (UNITS_5, Some("few"), vec![(0, 4), (5, 9)]),
        ] {
            let of = format!("{largest}, {least:?}");
            let stub = Stub::start(naming(Some(largest), least), &[]);
            let store = store(&stub);
            let put = store.put_bytes(&FILE).unwrap();
            assert_eq!(put.digest, Digest::of(&FILE), "{of}");
            assert_eq!(sent(&stub), in_parts(&ranges), "{of}");
            holds_file(&stub, &put.digest, &of);
            let closed = stub.asked().pop().unwrap().path;
            let digest = format!("digest={}", encoded(put.digest.as_str()));
            assert!(closed.ends_with(&digest), "{of}: {closed}");
            let read = store.read(&put.digest) == Ok(Held::Bytes(FILE.to_vec()));
            assert!(read, "{of}: the file is not read back");
        }
    }

    /// A largest part under 1 MiB is refused for a file that exceeds it, with
    /// nothing of the file sent.
    #[test]
    fn a_largest_part_under_1_mib_is_refused_naming_it_and_nothing_is_sent() {
        for largest in ["1", "1048575"] {
            let stub = Stub::start(naming(Some(largest), None), &[]);
            match store(&stub).put_bytes(&FILE) {
                Err(SeamError::Refused(not)) => {
                    let said = not.said.unwrap();
                    assert!(said.contains(&format!("than {largest} bytes")), "{said}");
                }
                other => panic!("a largest part of {largest} answered {other:?}"),
            }
            assert!(sent(&stub).is_empty(), "{largest}");
        }
    }

    /// Another answer than a 201 to an upload's last request, sent whole or in
    /// parts, is no word that the file is held.
    #[test]
    fn a_file_is_stored_only_by_a_201_to_its_last_request() {
        for (closes, largest) in [(200, None), (202, None), (204, None), (202, Some(UNITS_4))] {
            let stub = Stub::start(
                Behaviour {
                    closes_uploads_with: Some(closes),
                    ..naming(largest, None)
                },
                &[],
            );
            match store(&stub).put_bytes(&FILE) {
                Err(SeamError::Unreadable(not)) => {
                    let said = not.said.unwrap();
                    assert!(said.contains(&format!("answered {closes}")), "{said}");
                }
                other => panic!("a {closes} to the last request answered {other:?}"),
            }
        }
    }

    /// The bytes of a declined mount go by what its own answer names, as those
    /// of any opened upload.
    #[test]
    fn a_declined_mount_that_names_a_largest_part_is_sent_the_bytes_in_parts() {
        const FROM: &str = "acme/store/acme/web";
        let stub = Stub::start(
            Behaviour {
                declines_mounts: true,
                ..naming(Some(UNITS_4), None)
            },
            &[],
        );
        let digest = stub.blob(FROM, &FILE);
        store(&stub).mount(OWN, &digest, FROM).unwrap();
        assert_eq!(sent(&stub), in_parts(&[(0, 3), (4, 7), (8, 9)]));
        holds_file(&stub, &digest, "the declined mount");
    }

    /// A registry whose largest part is a byte under 1 MiB is sent none of a
    /// file that exceeds it, put or mounted, and one that its largest part
    /// holds goes whole.
    #[test]
    fn a_file_over_a_largest_part_under_1_mib_is_refused_and_none_of_it_is_sent() {
        const FROM: &str = "acme/store/acme/web";
        let digest = Digest::of(&FILE);
        for mounted in [false, true] {
            let of = if mounted { "a declined mount" } else { "a put" };
            let stub = Stub::start(
                Behaviour {
                    declines_mounts: true,
                    ..naming(Some("1048575"), None)
                },
                &[],
            );
            let store = store(&stub);
            let answered = if mounted {
                stub.blob(FROM, &FILE);
                store.mount(OWN, &digest, FROM)
            } else {
                store.put_bytes(&FILE).map(|_| ())
            };
            let refused = match answered {
                Err(not @ SeamError::Refused(_)) => not.to_string(),
                other => panic!("{of} answered {other:?}"),
            };
            let registry = format!("OCI registry {}", stub.repository("acme/store"));
            let size = format!("{} bytes", FILE.len());
            for named in [registry.as_str(), "1048575 bytes", digest.as_str(), &size] {
                assert!(refused.contains(named), "{of}: no {named} in {refused}");
            }
            assert!(sent(&stub).is_empty(), "{of}: {:?}", sent(&stub));
            let held = stub
                .held(OWN)
                .is_some_and(|h| h.blobs.contains_key(&digest));
            assert!(!held, "{of}: the file is held");
        }

        let stub = Stub::start(naming(Some("10"), None), &[]);
        let put = store(&stub).put_bytes(b"0123456789").unwrap();
        assert_eq!(sent(&stub), vec![("PUT".into(), None, 10)]);
        let held = stub.held(OWN).unwrap();
        assert_eq!(held.blobs[&put.digest], b"0123456789");
    }

    /// A part that the registry refuses, and one whose connection is cut,
    /// ends the put with nothing held and nothing sent after. The next put
    /// opens an upload of its own and sends the file from its first byte.
    #[test]
    fn a_part_that_is_not_taken_ends_the_put_and_the_next_one_starts_over() {
        for fault in [Fault::Refuses, Fault::Cuts] {
            let stub = Stub::start(
                Behaviour {
                    second_part: Some(fault),
                    ..naming(Some(UNITS_4), None)
                },
                &[],
            );
            let store = store(&stub);
            match (fault, store.put_bytes(&FILE)) {
                (Fault::Refuses, Err(SeamError::Refused(not))) => {
                    let said = not.said.unwrap();
                    assert!(said.contains("BLOB_UPLOAD_INVALID"), "{said}");
                    assert!(said.contains("/blobs/uploads/1"), "{said}");
                }
                (Fault::Cuts, Err(SeamError::Unreadable(not))) => {
                    let upload = format!("/v2/{OWN}/blobs/uploads/1");
                    assert!(not.what.ends_with(&upload), "{}", not.what);
                }
                (_, other) => panic!("{fault:?} answered {other:?}"),
            }
            let whole = in_parts(&[(0, 3), (4, 7), (8, 9)]);
            assert_eq!(sent(&stub), whole[..2], "{fault:?}");
            assert!(stub.held(OWN).unwrap().blobs.is_empty(), "{fault:?}");

            let again = store.put_bytes(&FILE).unwrap();
            assert!(!again.held_already, "{fault:?}");
            assert_eq!(sent(&stub)[2..], whole, "{fault:?}");
            let next = stub.uploaded().split_off(2);
            let upload = format!("/v2/{OWN}/blobs/uploads/2");
            let own = |u: &Uploaded| u.path.split('?').next() == Some(upload.as_str());
            assert!(next.iter().all(own), "{fault:?}: {next:#?}");
            holds_file(&stub, &again.digest, &format!("{fault:?}"));
        }
    }

    /// A part taken with no address for the next one ends the put.
    #[test]
    fn a_part_answered_with_no_location_is_unreadable_and_ends_the_put() {
        let stub = Stub::start(
            Behaviour {
                loses_part_locations: true,
                ..naming(Some(UNITS_4), None)
            },
            &[],
        );
        match store(&stub).put_bytes(&FILE) {
            Err(SeamError::Unreadable(not)) => {
                assert!(not.what.ends_with("/blobs/uploads/1"), "{}", not.what);
                let said = not.said.unwrap();
                assert!(said.contains("answered no Location"), "{said}");
            }
            other => panic!("a part with no location answered {other:?}"),
        }
        assert_eq!(sent(&stub), in_parts(&[(0, 3)])[..1]);
    }

    /// What a timber that knew no parts leaves of a release: the files that
    /// the registry took whole, and an upload opened for the one that it did
    /// not take. The first are found held, and the other is sent in parts to
    /// an upload of its own.
    #[test]
    fn a_release_that_an_earlier_timber_began_is_gone_on_with() {
        let stub = Stub::start(naming(Some(UNITS_4), None), &[]);
        let store = store(&stub);
        let taken = stub.blob(OWN, b"taken whole");
        let url = store.url_in(OWN, "blobs/uploads/");
        let left = store.send(OWN, Method::POST, &url, &[], Some(&[]));
        assert_eq!(left.unwrap().status, StatusCode::ACCEPTED);

        let put = store.put_bytes(b"taken whole").unwrap();
        assert_eq!((put.digest, put.held_already), (taken, true));
        assert!(sent(&stub).is_empty());

        let put = store.put_bytes(&FILE).unwrap();
        assert!(!put.held_already);
        assert_eq!(sent(&stub), in_parts(&[(0, 3), (4, 7), (8, 9)]));
        holds_file(&stub, &put.digest, "the file that was left");
    }

    #[test]
    fn a_name_made_again_from_nothing_in_its_repository_is_refused_naming_where_it_is() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let first = published(&store, "web", &[("eco", "site")]);
        let second = published(&store, "other", &[("eco", "site")]);
        let name = named("eco", "site", "1.3.0");
        store.name(&name, &first.index, None).unwrap();
        match store.name(&name, &second.index, None) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.why,
                Why::NameAt {
                    at: Some(first.index.clone())
                }
            ),
            other => panic!("the second make answered {other:?}"),
        }
        assert_eq!(store.resolve(&name), Ok(first.index));
    }

    #[test]
    fn a_name_whose_repository_runs_past_255_characters_is_refused_and_nothing_written() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let version = published(&store, "web", &[("eco", "site")]);
        let before = stub.asked().len();
        let written = format!("@acme/{}", "n".repeat(230));
        let long = named("npm", &written, "1.3.0");
        let path = format!(
            "{}/artifact/npm/0_40acme_2f{}",
            stub.repository("acme/store"),
            "n".repeat(230)
        );
        match store.name(&long, &version.index, None) {
            Err(SeamError::Refused(r)) => {
                let said = r.said.unwrap();
                assert!(
                    said.starts_with(&format!("the name artifact/npm/{written}@1.3.0 ")),
                    "{said}"
                );
                assert!(said.contains(&path), "{said}");
                assert!(
                    said.contains(&format!("{} characters", path.len())),
                    "{said}"
                );
            }
            other => panic!("a path past 255 characters answered {other:?}"),
        }
        assert_eq!(stub.asked().len(), before, "a request was sent");
    }

    #[test]
    fn an_index_whose_components_repository_runs_past_255_characters_is_refused_before_any_put() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let store = store(&stub);
        let component = "c".repeat(240);
        let layer = store.put_bytes(b"eco site").unwrap().digest;
        let artifact = store
            .put_artifact(&Manifest::Artifact {
                meta: meta("eco", "site"),
                layers: vec![layer],
            })
            .unwrap()
            .digest;
        let index = IndexMeta::new(
            ComponentName::new(&component),
            Version::new("1.3.0"),
            vec![Artifact {
                digest: artifact,
                meta: meta("eco", "site"),
            }],
        )
        .unwrap();
        let before = stub.asked().len();
        match store.put_artifact(&Manifest::Index(index)) {
            Err(SeamError::Refused(r)) => {
                let said = r.said.unwrap();
                assert!(
                    said.starts_with(&format!("the index of the component {component} ")),
                    "{said}"
                );
                assert!(
                    said.contains(&format!(
                        "{}/acme/site/{component}",
                        stub.repository("acme/store")
                    )),
                    "{said}"
                );
            }
            other => panic!("a path past 255 characters answered {other:?}"),
        }
        let writes: Vec<String> = stub.asked()[before..]
            .iter()
            .filter(|a| a.method == "PUT" || a.method == "POST")
            .map(|a| a.path.clone())
            .collect();
        assert_eq!(writes, Vec::<String>::new(), "the index was written");
    }

    fn refused(answer: SeamResult<Registry>) -> String {
        match answer {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.why, Why::Said);
                r.said.unwrap()
            }
            Err(other) => panic!("answered {other:?}, not refused"),
            Ok(r) => panic!("answered a registry at {}", r.base()),
        }
    }

    /// Asked of the name alone: nothing listens at the registry's address. A
    /// component's name is its repository's and takes no part of the tag.
    #[test]
    fn a_name_longer_than_a_tag_is_refused_with_no_request() {
        let registry = Registry::new("127.0.0.1:1/acme/store").unwrap();
        let version = |bolt: usize| format!("v1.3.0-bolt.{}.1", "x".repeat(bolt));
        let fits = 128 - version(0).len();
        for component in ["", "web:", "a-component-with-a-long-name:"] {
            let name = |bolt: usize| Name::new(format!("{component}{}", version(bolt)));
            assert_eq!(registry.takes_name(&name(fits)), Ok(()), "{component}");
            let Err(SeamError::Refused(not)) = registry.takes_name(&name(fits + 1)) else {
                panic!("a name longer than a tag was taken")
            };
            let said = not.said.unwrap();
            assert!(
                said.contains(&version(fits + 1)) && said.contains("129 characters"),
                "{said}"
            );
        }
    }

    #[test]
    fn a_loopback_registry_is_spoken_to_over_http() {
        let registry = Registry::new("localhost:5000/timber").unwrap();
        assert_eq!(registry.base(), "http://localhost:5000/v2/timber/");
        assert_eq!(
            registry.source(),
            &Source::new(Seam::Store, "OCI registry localhost:5000/timber")
        );
        assert_eq!(registry.repository(), "localhost:5000/timber");
        for (text, base) in [
            ("127.0.0.1:41000/a/b", "http://127.0.0.1:41000/v2/a/b/"),
            ("[::1]:5000/timber", "http://[::1]:5000/v2/timber/"),
            ("localhost/timber", "http://localhost/v2/timber/"),
        ] {
            assert_eq!(Registry::new(text).unwrap().base(), base);
        }
    }

    #[test]
    fn any_other_registry_is_spoken_to_over_https() {
        let ecr = "123456789012.dkr.ecr.us-east-1.amazonaws.com/timber/store";
        assert_eq!(
            Registry::new(ecr).unwrap().base(),
            "https://123456789012.dkr.ecr.us-east-1.amazonaws.com/v2/timber/store/"
        );
        assert_eq!(
            Registry::new("localhost.example.com:5000/x")
                .unwrap()
                .base(),
            "https://localhost.example.com:5000/v2/x/"
        );
    }

    #[test]
    fn a_text_naming_no_host_or_no_path_is_refused_naming_it() {
        for text in [
            "timber",
            "localhost:5000/",
            "/timber",
            "",
            "a//b",
            "https://x/y",
        ] {
            let words = refused(Registry::new(text));
            assert!(words.contains(&format!("{text:?}")), "{text}: {words}");
        }
    }

    /// A job signs in to the cloud's own registry with its identity token
    /// for the cloud's origin, sent only to a realm there, and reads no
    /// Docker configuration for the registry's host
    /// (docker-credential-timber-signs-in-to-the-clouds-registry), each
    /// test under a Docker configuration of its own that holds a password
    /// for the hosted host.
    mod hosted {
        use super::super::hosted::stand_ins::{audiences, basic, passwords, realm, signed_in};
        use super::super::stub::Asks;
        use super::*;
        use crate::profiles::drive_store::drive::job::stand_ins::token_endpoint;
        use crate::profiles::store::SignIn;

        /// A store under the root `acme/shop` of `stub`, bound for
        /// `acme/site`, signed in as `sign_in` says.
        fn shop(stub: &Stub, sign_in: &SignIn) -> Registry {
            Registry::new(&stub.repository("acme/shop"))
                .unwrap()
                .for_repository(Ok(repository("acme", "site")))
                .with_clock(Box::new(|| AT))
                .paced_by(Paused::default())
                .signing_in(sign_in)
        }

        #[test]
        fn a_hosted_registry_takes_the_jobs_identity_token_and_never_the_password_beside_it() {
            let (cloud, asked) = realm();
            let stub = Stub::start(
                Behaviour {
                    asks: Some(Asks::TokenOf(cloud)),
                    ..Behaviour::default()
                },
                &[],
            );
            let endpoint = token_endpoint();
            let sign_in = signed_in(&endpoint, cloud, &stub);
            let login = passwords(&[&stub]);
            let site = shop(&stub, &sign_in);
            let manifest = logged_in(&login, || {
                let layer = site.put_bytes(b"a hosted artifact").unwrap().digest;
                let manifest = Manifest::Artifact {
                    meta: meta("eco", "site"),
                    layers: vec![layer],
                };
                site.put_artifact(&manifest).unwrap().digest
            });

            let cloud = format!("http://127.0.0.1:{cloud}");
            let realmed = asked.lock().unwrap().clone();
            assert!(!realmed.is_empty(), "the realm was asked nothing");
            let push = "repository:acme/shop/acme/site:pull,push";
            for (n, ask) in realmed.iter().enumerate() {
                assert_eq!(ask.method, "POST", "{ask:?}");
                assert_eq!(ask.path, "/token", "{ask:?}");
                assert_eq!(ask.authorization, None, "{ask:?}");
                assert_eq!(ask.field("grant_type").as_deref(), Some("refresh_token"));
                assert_eq!(
                    ask.field("refresh_token"),
                    Some(format!("id-{}", n + 1)),
                    "{ask:?}"
                );
                assert_eq!(
                    ask.field("service"),
                    Some(format!("127.0.0.1:{}", stub.port))
                );
            }
            assert!(
                realmed
                    .iter()
                    .any(|a| a.field("scope").as_deref() == Some(push)),
                "no token was asked to push: {realmed:#?}"
            );
            assert_eq!(audiences(&endpoint), vec![cloud; realmed.len()]);

            let sent = stub.asked();
            assert!(
                sent.iter().all(|a| !a
                    .authorization
                    .as_deref()
                    .is_some_and(|given| given.starts_with("Basic "))),
                "a password was sent: {sent:#?}"
            );
            let bearer = format!("Bearer {push}");
            let opened: Vec<Option<&str>> = sent
                .iter()
                .filter(|a| a.method == "POST" && a.path.ends_with("/blobs/uploads/"))
                .map(|a| a.authorization.as_deref())
                .take(2)
                .collect();
            assert_eq!(
                opened,
                [
                    Some("Bearer repository:acme/shop/acme/site:pull"),
                    Some(bearer.as_str())
                ],
                "the first write was not challenged and sent once more with the token \
                 answered: {sent:#?}"
            );
            let put = sent
                .iter()
                .filter(|a| {
                    a.method == "PUT" && a.path.ends_with(&format!("/manifests/{manifest}"))
                })
                .collect::<Vec<_>>();
            assert_eq!(put.len(), 1, "{put:#?}");
            assert_eq!(put[0].authorization.as_deref(), Some(bearer.as_str()));
            assert!(stub
                .held("acme/shop/acme/site")
                .unwrap()
                .manifests
                .contains_key(&manifest));
        }

        #[test]
        fn another_registry_in_the_same_job_reaches_its_credential_through_the_docker_configuration(
        ) {
            let (cloud, hosted_realm) = realm();
            let hosted = Stub::start(
                Behaviour {
                    asks: Some(Asks::TokenOf(cloud)),
                    ..Behaviour::default()
                },
                &[],
            );
            let (other_realm, asked) = realm();
            let other = Stub::start(
                Behaviour {
                    asks: Some(Asks::TokenOf(other_realm)),
                    ..Behaviour::default()
                },
                &[],
            );
            let endpoint = token_endpoint();
            let sign_in = signed_in(&endpoint, cloud, &hosted);
            let login = passwords(&[&hosted, &other]);
            let site = shop(&other, &sign_in);
            logged_in(&login, || site.put_bytes(b"an outside artifact").unwrap());

            let basic = basic();
            let realmed = asked.lock().unwrap().clone();
            assert!(!realmed.is_empty(), "the realm was asked nothing");
            for ask in &realmed {
                assert_eq!(ask.method, "GET", "{ask:?}");
                assert_eq!(
                    ask.authorization.as_deref(),
                    Some(format!("Basic {basic}").as_str())
                );
            }
            assert!(
                audiences(&endpoint).is_empty(),
                "an identity token was asked"
            );
            assert!(hosted_realm.lock().unwrap().is_empty());
        }

        #[test]
        fn a_realm_at_another_origin_than_the_clouds_is_refused_and_asked_nothing() {
            let (cloud, at_cloud) = realm();
            let (elsewhere, asked) = realm();
            let stub = Stub::start(
                Behaviour {
                    asks: Some(Asks::TokenOf(elsewhere)),
                    ..Behaviour::default()
                },
                &[],
            );
            let endpoint = token_endpoint();
            let sign_in = signed_in(&endpoint, cloud, &stub);
            let login = passwords(&[&stub]);
            let site = shop(&stub, &sign_in);
            let read = logged_in(&login, || site.resolve(&Name::new("v0.1.0")));

            match read {
                Err(SeamError::Refused(r)) => {
                    assert_eq!(r.why, Why::Said);
                    let said = r.said.unwrap();
                    let realm = format!("http://127.0.0.1:{elsewhere}/token");
                    assert!(said.contains(&realm), "{said}");
                    assert!(
                        said.contains(&format!("http://127.0.0.1:{cloud}")),
                        "{said}"
                    );
                }
                other => panic!("a realm elsewhere answered {other:?}"),
            }
            assert!(
                audiences(&endpoint).is_empty(),
                "an identity token was asked"
            );
            assert!(
                asked.lock().unwrap().is_empty(),
                "the realm elsewhere was asked"
            );
            assert!(at_cloud.lock().unwrap().is_empty());
        }

        #[test]
        fn a_basic_challenge_from_the_hosted_host_is_its_answer() {
            let (cloud, _) = realm();
            let stub = Stub::start(
                Behaviour {
                    asks: Some(Asks::Basic),
                    ..Behaviour::default()
                },
                &[],
            );
            let endpoint = token_endpoint();
            let sign_in = signed_in(&endpoint, cloud, &stub);
            let login = passwords(&[&stub]);
            let site = shop(&stub, &sign_in);
            let put = logged_in(&login, || site.put_bytes(b"an artifact"));

            match put {
                Err(SeamError::Refused(r)) => {
                    let said = r.said.unwrap();
                    assert!(
                        said.contains("UNAUTHORIZED") || said.contains("401"),
                        "{said}"
                    );
                }
                other => panic!("a Basic challenge answered {other:?}"),
            }
            let sent = stub.asked();
            assert!(
                sent.iter().all(|a| a.authorization.is_none()),
                "a credential was sent: {sent:#?}"
            );
            assert!(
                audiences(&endpoint).is_empty(),
                "an identity token was asked"
            );
        }
    }

    /// The path of `acme/site`'s own repository.
    const OWN: &str = "acme/store/acme/site";

    /// A stub that answers the referrers API, filtered by the type a request
    /// names, or that answers none, each beside whether it does.
    fn with_and_without_the_api() -> [(bool, Stub); 2] {
        [true, false].map(|serves_referrers| {
            let behaviour = Behaviour {
                serves_referrers,
                ..Behaviour::default()
            };
            (serves_referrers, Stub::start(behaviour, &[]))
        })
    }

    /// An index of the version `version` of `component`, with one artifact
    /// `site`, put into `store`.
    fn a_version(store: &Registry, component: &str, version: &str) -> Digest {
        let own = store.own().unwrap();
        let meta = ArtifactMeta::new(
            Ecosystem::new("eco"),
            EcosystemName::new("site"),
            Version::new(version),
        )
        .unwrap();
        let put = |manifest: &Manifest| {
            let size = store.size_in(own, manifest);
            let written = oci::write(manifest, &store.source, &size).unwrap();
            let component = store.component_of(manifest).unwrap();
            store.put_written(own, component, written).unwrap().digest
        };
        let layer = store.put_bytes(version.as_bytes()).unwrap().digest;
        let artifact = put(&Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        });
        let index = IndexMeta::new(
            ComponentName::new(component),
            Version::new(version),
            vec![Artifact {
                digest: artifact,
                meta,
            }],
        );
        put(&Manifest::Index(index.unwrap()))
    }

    /// A subject with two claims answers both, byte for byte, from a
    /// registry with a referrers API, which would leave out what is not of
    /// a type asked for, and from a tag; and neither is pushed again.
    #[test]
    fn a_subject_with_two_claims_answers_both_and_takes_neither_again() {
        for (api, stub) in with_and_without_the_api() {
            let site = store(&stub);
            let index = a_version(&site, REPOSITORY_COMPONENT, "1.3.0");
            let claims = [claim("it passed"), claim("the gate accepted it")];
            for claim in &claims {
                assert!(!site.attach(&index, claim).unwrap().held_already);
            }
            let answered = store(&stub).claims_of(&index).unwrap();
            assert_eq!(answered.len(), 2, "with the API: {api}");
            assert!(claims.iter().all(|claim| answered.contains(claim)));
            let asked = stub.asked();
            let mut referrers = asked.iter().filter(|a| a.path.contains("/referrers/"));
            assert!(referrers.all(|a| !a.path.contains('?')), "a type was asked");
            let since = asked.len();
            for claim in &claims {
                assert!(store(&stub).attach(&index, claim).unwrap().held_already);
            }
            assert_eq!(writes(&stub, since), Vec::<String>::new());
        }
    }

    /// Another tool's record of the same envelope, a referrer of the
    /// envelope's own media type, is never taken for timber's.
    #[test]
    fn another_tools_referrer_of_an_envelope_is_no_claim() {
        for (api, stub) in with_and_without_the_api() {
            let site = store(&stub);
            let index = a_version(&site, REPOSITORY_COMPONENT, "1.3.0");
            let referrer = oci::referrer(subject_of(&site, OWN, &index), &claim("it passed"));
            let mut theirs: Value = serde_json::from_slice(&referrer.bytes).unwrap();
            theirs["artifactType"] = json!(names::ENVELOPE);
            let bytes = serde_json::to_vec(&theirs).unwrap();
            let descriptor = Descriptor {
                digest: Digest::of(&bytes),
                size: bytes.len() as u64,
                artifact_type: Some(names::ENVELOPE.into()),
                ..referrer.descriptor()
            };
            site.put_bytes_in(OWN, &referrer.config).unwrap();
            site.put_bytes_in(OWN, &referrer.layer).unwrap();
            let at = descriptor.digest.as_str();
            let put = site.put_manifest(OWN, at, IMAGE_MANIFEST, &bytes).unwrap();
            if !put.lists_subject() {
                site.tag_referrer(OWN, &index, &descriptor).unwrap();
            }
            assert_eq!(store(&stub).claims_of(&index), Ok(vec![]), "API: {api}");
        }
    }

    /// A claim held and listed in no tag, as one whose push was cut short, is listed there by the next attach, which
    /// puts no second referrer.
    #[test]
    fn a_claim_held_and_not_listed_is_listed() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let index = a_version(&site, REPOSITORY_COMPONENT, "1.3.0");
        let referrer = oci::referrer(subject_of(&site, OWN, &index), &claim("it passed"));
        let held = referrer.descriptor().digest;
        site.put_bytes_in(OWN, &referrer.config).unwrap();
        site.put_bytes_in(OWN, &referrer.layer).unwrap();
        site.put_manifest(OWN, held.as_str(), IMAGE_MANIFEST, &referrer.bytes)
            .unwrap();
        assert_eq!(site.claims_of(&index), Ok(vec![]));
        assert!(
            !site
                .attach(&index, &claim("it passed"))
                .unwrap()
                .held_already
        );
        let listed = site.referrers(OWN, &index).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].digest, held);
        assert_eq!(site.claims_of(&index), Ok(vec![claim("it passed")]));
    }

    // Requirement: The store holds a copied manifest under the digest it has

    /// The index and the artifact of a version, read from one repository and put as copies into another, are held at their
    /// digests in the bytes they had.
    #[test]
    fn copy_is_held_in_a_registry_at_its_digest() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let (from, to) = (store(&stub), store_for(&stub, "acme", "copy"));
        let index = a_version(&from, "web", "1.3.0");
        let Held::Manifest(manifest @ Manifest::Index(_)) = from.read(&index).unwrap() else {
            panic!("the index was read as another thing")
        };
        let Manifest::Index(meta) = &manifest else {
            unreachable!()
        };
        let at = meta.artifacts()[0].digest.clone();
        let Held::Manifest(artifact) = from.read(&at).unwrap() else {
            panic!("the artifact was read as bytes")
        };
        to.put_bytes(b"1.3.0").unwrap();
        for (manifest, digest) in [(&artifact, &at), (&manifest, &index)] {
            let put = to.put_copy(manifest, digest).unwrap();
            assert_eq!((&put.digest, put.held_already), (digest, false));
            assert!(to.put_copy(manifest, digest).unwrap().held_already);
            let held =
                |repository: &str| stub.held(repository).unwrap().manifests[digest].1.clone();
            assert_eq!(held("acme/store/acme/copy"), held(OWN));
        }
        let component = stub.held("acme/store/acme/copy/web").unwrap();
        assert!(component.manifests.contains_key(&index));
    }

    #[test]
    fn copy_at_another_digest_is_refused_by_a_registry_with_nothing_written() {
        let stub = Stub::start(Behaviour::default(), &[]);
        let site = store(&stub);
        let index = a_version(&site, "web", "1.3.0");
        let Held::Manifest(manifest) = site.read(&index).unwrap() else {
            panic!("the index was read as bytes")
        };
        let (since, other) = (stub.asked().len(), Digest::of(b"other bytes"));
        match site.put_copy(&manifest, &other) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.why,
                Why::OtherBytes {
                    expected: other,
                    answered: index
                }
            ),
            answer => panic!("a copy at another digest answered {answer:?}"),
        }
        assert_eq!(writes(&stub, since), Vec::<String>::new());
    }

    // Requirement: A copy keeps each digest of a version

    use super::super::layout::tests::{fresh, put_with_an_unread_annotation};

    /// An artifact of `site` held in `layout`, and the index of the version 1.3.0 naming it, not put.
    fn site_in(layout: &super::super::Layout) -> (Digest, Manifest) {
        let layer = layout.put_bytes(b"site").unwrap().digest;
        let artifact = Manifest::Artifact {
            meta: meta("eco", "site"),
            layers: vec![layer],
        };
        let digest = layout.put_artifact(&artifact).unwrap().digest;
        let index = IndexMeta::new(
            ComponentName::new(REPOSITORY_COMPONENT),
            Version::new("1.3.0"),
            vec![Artifact {
                digest: digest.clone(),
                meta: meta("eco", "site"),
            }],
        );
        (digest, Manifest::Index(index.unwrap()))
    }

    /// `v1.3.0` copied from `layout` into `registry` by the core's copy.
    fn copied(
        layout: &super::super::Layout,
        registry: &Registry,
    ) -> SeamResult<timber_core::Copied> {
        timber_core::copy(
            timber_core::End {
                store: layout,
                source: layout.source(),
            },
            timber_core::End {
                store: registry,
                source: registry.source(),
            },
            &Name::new("v1.3.0"),
        )
    }

    /// A version that a layout holds is copied into a registry at the layout's digests, with its claim.
    #[test]
    fn version_is_copied_at_its_digests() {
        let ((_dir, layout), stub) = (fresh(), Stub::start(Behaviour::default(), &[]));
        let site = store(&stub);
        let (artifact, index) = site_in(&layout);
        let index = layout.put_artifact(&index).unwrap().digest;
        layout.attach(&index, &claim("it passed")).unwrap();
        layout.name(&Name::new("v1.3.0"), &index, None).unwrap();

        assert_eq!(copied(&layout, &site).unwrap().index, index);
        let held = stub.held(OWN).unwrap();
        assert!(held.manifests.contains_key(&artifact));
        assert!(held.manifests.contains_key(&index));
        assert_eq!(site.resolve(&Name::new("v1.3.0")), Ok(index.clone()));
        assert_eq!(site.read(&index), layout.read(&index));
        assert_eq!(site.claims_of(&index), Ok(vec![claim("it passed")]));
    }

    // Requirement: The store answers the bytes that it holds under a digest

    /// The registry holds the index in the bytes that another timber wrote,
    /// and answers those.
    #[test]
    fn bytes_of_an_index_with_an_unread_annotation_are_the_registrys_own() {
        let ((_dir, layout), stub) = (fresh(), Stub::start(Behaviour::default(), &[]));
        let site = store(&stub);
        let (artifact, index) = site_in(&layout);
        let at = put_with_an_unread_annotation(&layout, &index);
        let layer = site.put_bytes(b"site").unwrap().digest;
        let ours = Manifest::Artifact {
            meta: meta("eco", "site"),
            layers: vec![layer.clone()],
        };
        assert_eq!(site.put_artifact(&ours).unwrap().digest, artifact);
        let written = layout.bytes_of(&at).unwrap();
        site.put_manifest(OWN, at.as_str(), IMAGE_INDEX, &written)
            .unwrap();
        let bytes = site.bytes_of(&at).unwrap();
        assert_eq!(bytes, written);
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["annotations"]["org.example.later"], "a later word");
        assert_eq!(site.bytes_of(&layer), Ok(b"site".to_vec()));
        let absent = site.bytes_of(&Digest::of(b"never put"));
        assert!(matches!(absent, Err(SeamError::Absent(_))), "{absent:?}");
    }

    /// An index whose bytes carry an annotation that timber does not read is
    /// not copied: the refusal names its digest and the one that timber
    /// would write, and the registry holds no index.
    #[test]
    fn version_whose_index_holds_an_unread_annotation_is_refused() {
        let ((_dir, layout), stub) = (fresh(), Stub::start(Behaviour::default(), &[]));
        let site = store(&stub);
        let (artifact, index) = site_in(&layout);
        let at = put_with_an_unread_annotation(&layout, &index);
        layout.name(&Name::new("v1.3.0"), &at, None).unwrap();
        let ours = layout.put_artifact(&index).unwrap().digest;
        match copied(&layout, &site) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.why,
                Why::OtherBytes {
                    expected: at,
                    answered: ours
                }
            ),
            answer => panic!("an index of another form answered {answer:?}"),
        }
        let held = stub.held(OWN).unwrap();
        assert_eq!(held.manifests.keys().collect::<Vec<_>>(), [&artifact]);
        assert!(held.tags.is_empty());
    }
}
