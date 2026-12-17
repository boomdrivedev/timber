//! The profile's runs of `gh`, GitHub's own CLI, behind a trait of the
//! profile's own, which is no seam: the target seam stays the one
//! interface (each-seam-is-reached-through-one-interface). [`Gh`] runs
//! `gh` as found on `PATH`, which where the host runs `timber apply` in
//! the repository's shell is the `gh` the repository pins. A test's
//! scripted GitHub answers in its place.
//!
//! `gh` reads no token file, so the target reads the credential's file
//! at the moment of use and hands the token to each run of the operation
//! in `GH_TOKEN` alone, never in an argument
//! (a-targets-credential-is-a-file-the-host-names,
//! timber-keeps-no-credential). Every run is given nothing of the host's:
//! it runs in a folder the operation makes under the system's temporary
//! directory and removes when it ends, holding an empty `config/`; every
//! variable whose name begins `GH_` or `GITHUB_` is removed from its
//! environment; and it is given
//!
//! ```text
//! GH_CONFIG_DIR=<run>/config GH_TOKEN=<token> GH_PROMPT_DISABLED=1 GH_NO_UPDATE_NOTIFIER=1
//! ```
//!
//! so no sign-in, host, alias or repository of the host's own `gh` is
//! read. Each run names the host: `--repo github.com/<owner>/<name>` for
//! `gh release`, and `--hostname github.com` for `gh api`, GraphQL's
//! among them. A run that
//! exits other than as its operation allows is unreadable, naming the
//! command run and carrying `gh`'s stderr verbatim
//! (absent-refused-and-unreadable-are-three-answers); the command holds no
//! token, since none is an argument.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use timber_seams::{Digest, OutputName, RepositoryName, Revision, SeamError, SeamResult, Source};

use crate::profiles::run::{Ran, Tool};
use crate::profiles::target::token::Token;

/// The variables removed from every run's environment: every one of the
/// host's own `gh` settings and GitHub tokens.
const GH_ENV: &[&str] = &["GH_*", "GITHUB_*"];

/// The host every run names.
pub(super) const HOST: &str = "github.com";

/// What `gh release view` says of a tag with no release.
const RELEASE_NOT_FOUND: &str = "release not found";

/// What `gh api` says of a path GitHub holds nothing at.
const API_NOT_FOUND: &str = "gh: Not Found (HTTP 404)";

/// How many tag objects a tag is peeled through before its commit.
const PEELS: usize = 8;

/// The object id GitHub's `updateRefs` reads as no ref: a `beforeOid` of
/// it makes the ref only where the repository holds none of its name.
pub(super) const NO_OBJECT: &str = "0000000000000000000000000000000000000000";

/// GitHub's GraphQL query for a repository's node id and the object id a
/// ref of it names, the ref's own: a tag object's where it is one, never
/// the commit it peels to.
const REFERENCE: &str = "query($owner: String!, $name: String!, $ref: String!) { \
                         repository(owner: $owner, name: $name) { id ref(qualifiedName: $ref) \
                         { target { oid } } } }";

/// GitHub's GraphQL query for a page of the repository's tags, each with
/// the object its ref names and, where that is a tag object, the object it
/// names in turn; `gh api graphql --paginate` hands each page's cursor.
const TAGS: &str = "query($owner: String!, $name: String!, $endCursor: String) { \
                    repository(owner: $owner, name: $name) { refs(refPrefix: \"refs/tags/\", \
                    first: 100, after: $endCursor) { nodes { name target { __typename oid ... \
                    on Tag { target { __typename oid } } } } pageInfo { hasNextPage endCursor \
                    } } } }";

/// GitHub's GraphQL mutation that sets one ref only where it names the
/// object `$before` names, or is not there where `$before` is
/// [`NO_OBJECT`]; GitHub refuses it otherwise, and it may move a ref
/// whatever the commits' order.
const SET: &str = "mutation($repository: ID!, $name: GitRefname!, $before: GitObjectID!, \
                   $after: GitObjectID!) { updateRefs(input: { repositoryId: $repository, \
                   refUpdates: [{ name: $name, beforeOid: $before, afterOid: $after, force: \
                   true }] }) { clientMutationId } }";

/// Where an operation reaches GitHub: the checkout's repository on
/// github.com, and the token it is handed.
#[derive(Clone, Copy, Debug)]
pub(super) struct At<'a> {
    pub repository: &'a RepositoryName,
    pub token: &'a Token,
}

/// An asset a release holds, as GitHub answers it: its name, its state,
/// `uploaded` once its bytes are all there, and the digest of its bytes,
/// none where GitHub answers none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Asset {
    pub name: String,
    pub state: String,
    pub digest: Option<Digest>,
}

/// A tag's release, a draft or published, by the assets it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Release {
    pub assets: Vec<Asset>,
}

/// The release GitHub marks latest: its tag, and when GitHub says it was
/// last updated, where it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Latest {
    pub tag: String,
    pub updated_at: Option<String>,
}

/// A ref read on GitHub: the repository's node id, which a move names, and
/// the object id the ref names, none where GitHub holds no such ref.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Reference {
    pub repository: String,
    pub oid: Option<Revision>,
}

/// A tag of the repository, by its name, and the commit it peels to, none
/// where it names a tree or a blob.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "a draft table's current reads it once mod.rs calls tags"
    )
)]
pub(super) struct Tagged {
    pub name: String,
    pub commit: Option<Revision>,
}

/// A release of the repository, a draft or published, by its tag, and
/// when GitHub says it was last updated, where it says.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "a draft table's report reads it once mod.rs calls releases"
    )
)]
pub(super) struct Listed {
    pub tag: String,
    pub updated_at: Option<String>,
}

/// An asset to upload: the output it is, whose name it takes, and its
/// bytes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Upload<'a> {
    pub output: &'a OutputName,
    pub bytes: &'a [u8],
}

/// What the GitHub release target asks of GitHub.
pub(super) trait Backend {
    /// The commit `tag` names in the repository on GitHub, peeled through
    /// any tag object; none where GitHub holds no such tag.
    fn tag(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Revision>>;

    /// `tag`'s release, a draft or published; none where it has none.
    fn release(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Release>>;

    /// A draft release of `tag`, titled by it, holding `notes` as its
    /// text, made only where GitHub holds the tag.
    fn create(&self, at: &At<'_>, tag: &str, notes: &[u8]) -> SeamResult<()>;

    /// `assets` attached to `tag`'s release, each under its output's name,
    /// replacing one of that name, in one run.
    fn upload(&self, at: &At<'_>, tag: &str, assets: &[Upload<'_>]) -> SeamResult<()>;

    /// `tag`'s release published, not a prerelease, marked latest, titled
    /// by the tag and holding `notes` as its text.
    fn publish(&self, at: &At<'_>, tag: &str, notes: &[u8]) -> SeamResult<()>;

    /// `tag`'s release titled by the tag and holding `notes` as its text,
    /// and nothing more of it written. The run names no `--draft`,
    /// `--prerelease` or `--latest`, so GitHub keeps a draft a draft, and
    /// a release that a person published as they published it: an Action's
    /// release is listed only by a maintainer's publish of its draft
    /// (a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "a draft table's apply runs it once mod.rs calls it"
        )
    )]
    fn write(&self, at: &At<'_>, tag: &str, notes: &[u8]) -> SeamResult<()>;

    /// The tag `name` as GitHub holds it now, by the object id it names,
    /// and the repository's node id, for a move from it.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "a draft table's apply runs it once mod.rs calls it"
        )
    )]
    fn reference(&self, at: &At<'_>, name: &str) -> SeamResult<Reference>;

    /// The tag `name` set to the commit `to` in one call that names the
    /// object `reference` read, or none, so GitHub refuses it where the tag
    /// moved since; a refusal is the answer, and no second move is run
    /// (a-name-moves-only-from-the-digest-it-is-expected-at). The one tag a
    /// run sets is an Action's `v<major>`
    /// (a-github-release-is-made-only-for-its-versions-tag).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "a draft table's apply runs it once mod.rs calls it"
        )
    )]
    fn set(&self, at: &At<'_>, reference: &Reference, name: &str, to: &Revision) -> SeamResult<()>;

    /// Every tag of the repository, each peeled to its commit, read a page
    /// of a hundred at a time in one run.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "a draft table's current runs it once mod.rs calls it"
        )
    )]
    fn tags(&self, at: &At<'_>) -> SeamResult<Vec<Tagged>>;

    /// Every release of the repository, drafts among them, each by its
    /// tag and when GitHub last updated it, read page by page in one run.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "a draft table's report runs it once mod.rs calls it"
        )
    )]
    fn releases(&self, at: &At<'_>) -> SeamResult<Vec<Listed>>;

    /// The release GitHub marks latest; none where it marks none.
    fn latest(&self, at: &At<'_>) -> SeamResult<Option<Latest>>;
}

/// GitHub's own CLI.
pub(super) struct Gh {
    gh: Tool,
    source: Source,
}

/// The folder of one operation, removed when it is dropped.
struct Folder(tempfile::TempDir);

impl Folder {
    fn path(&self) -> &Path {
        self.0.path()
    }

    fn config(&self) -> PathBuf {
        self.path().join("config")
    }
}

/// What `gh release view --json tagName,isDraft,isPrerelease,assets`
/// prints, by the assets the profile reads of it; whether it is a draft
/// or a prerelease, the publish writes either way.
#[derive(Deserialize)]
struct Viewed {
    #[serde(default)]
    assets: Vec<ViewedAsset>,
}

#[derive(Deserialize)]
struct ViewedAsset {
    name: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    digest: Option<String>,
}

/// What `gh api …/git/ref/tags/<tag>` and `…/git/tags/<sha>` print: the
/// object the tag names.
#[derive(Deserialize)]
struct Referred {
    object: Object,
}

#[derive(Deserialize)]
struct Object {
    sha: String,
    #[serde(rename = "type")]
    kind: String,
}

/// What `gh api graphql` prints where GitHub answers: its `data`.
#[derive(Deserialize)]
struct Graphed<T> {
    data: T,
}

/// [`REFERENCE`]'s `data`.
#[derive(Deserialize)]
struct Referenced {
    repository: Repository,
}

#[derive(Deserialize)]
struct Repository {
    id: String,
    #[serde(rename = "ref")]
    reference: Option<Ref>,
}

#[derive(Deserialize)]
struct Ref {
    target: Oid,
}

#[derive(Deserialize)]
struct Oid {
    oid: String,
}

/// [`TAGS`]'s `data`, a page of it.
#[derive(Deserialize)]
struct Tags {
    repository: TagsOf,
}

#[derive(Deserialize)]
struct TagsOf {
    refs: Refs,
}

#[derive(Deserialize)]
struct Refs {
    nodes: Vec<TagNode>,
}

#[derive(Deserialize)]
struct TagNode {
    name: String,
    target: Named,
}

/// A Git object as GraphQL answers one: its kind and id, and, where it is
/// a tag object, the object it names.
#[derive(Deserialize)]
struct Named {
    #[serde(rename = "__typename")]
    kind: String,
    oid: String,
    #[serde(default)]
    target: Option<Box<Named>>,
}

/// What `gh api …/releases` prints of each release, a page at a time.
#[derive(Deserialize)]
struct ListedRelease {
    tag_name: String,
    #[serde(default)]
    updated_at: Option<String>,
}

/// [`SET`]'s `data`, whose payload the profile reads nothing of.
#[derive(Deserialize)]
struct Moved {
    #[serde(rename = "updateRefs")]
    _update_refs: Payload,
}

#[derive(Deserialize)]
struct Payload {}

/// What `gh api …/releases/latest` prints.
#[derive(Deserialize)]
struct Latested {
    tag_name: String,
    #[serde(default)]
    updated_at: Option<String>,
}

impl Gh {
    /// `program`, `gh` as found on `PATH` or a path to it, answering as
    /// `source`.
    pub fn new(program: impl Into<PathBuf>, source: &Source) -> Gh {
        Gh {
            gh: Tool::new(program, source.clone()),
            source: source.clone(),
        }
    }

    /// Unreadable naming `what`, for `said`.
    fn unreadable(&self, what: impl Into<String>, said: String) -> SeamError {
        SeamError::unreadable(&self.source, what, Some(said))
    }

    /// A folder of the operation's own under the system's temporary
    /// directory, holding an empty `config/`.
    fn folder(&self) -> SeamResult<Folder> {
        let made = tempfile::Builder::new()
            .prefix("timber-gh-")
            .tempdir()
            .map_err(|e| {
                self.unreadable(
                    format!(
                        "a folder for a run of gh under {}",
                        std::env::temp_dir().display()
                    ),
                    e.to_string(),
                )
            })?;
        let folder = Folder(made);
        fs::create_dir(folder.config())
            .map_err(|e| self.unreadable(folder.config().display().to_string(), e.to_string()))?;
        Ok(folder)
    }

    /// `bytes` written at `path`.
    fn save(&self, path: &Path, bytes: &[u8]) -> SeamResult<()> {
        fs::write(path, bytes)
            .map_err(|e| self.unreadable(path.display().to_string(), e.to_string()))
    }

    /// The notes written into the operation's folder as `notes.md`, and
    /// that file.
    fn notes(&self, folder: &Folder, notes: &[u8]) -> SeamResult<PathBuf> {
        let file = folder.path().join("notes.md");
        self.save(&file, notes)?;
        Ok(file)
    }

    /// `--repo github.com/<owner>/<name>`, as every `gh release` names the
    /// repository.
    fn repo(at: &At<'_>) -> [OsString; 2] {
        ["--repo".into(), format!("{HOST}/{}", at.repository).into()]
    }

    /// A run in `folder` with no `GH_*` or `GITHUB_*` variable of the
    /// host's, handed the token and the folder's configuration, answering
    /// what it printed whatever it exits with.
    fn ran(&self, folder: &Folder, at: &At<'_>, args: &[OsString]) -> SeamResult<Ran> {
        let config = folder.config();
        let set: [(&str, &OsStr); 4] = [
            ("GH_CONFIG_DIR", config.as_os_str()),
            ("GH_TOKEN", OsStr::new(at.token.secret())),
            ("GH_PROMPT_DISABLED", OsStr::new("1")),
            ("GH_NO_UPDATE_NOTIFIER", OsStr::new("1")),
        ];
        self.gh.ran(Some(folder.path()), args, GH_ENV, &set)
    }

    /// A run in `folder` that must exit 0, answering what it printed.
    fn run(&self, folder: &Folder, at: &At<'_>, args: &[OsString]) -> SeamResult<Ran> {
        let ran = self.ran(folder, at, args)?;
        if ran.code == Some(0) {
            return Ok(ran);
        }
        Err(self.gh.failed(args, &ran))
    }

    /// A run in `folder` that must exit 0, or answers none where its
    /// stderr holds the line `missing`, as `gh` says GitHub holds nothing
    /// there.
    fn found(
        &self,
        folder: &Folder,
        at: &At<'_>,
        args: &[OsString],
        missing: &str,
    ) -> SeamResult<Option<Ran>> {
        let ran = self.ran(folder, at, args)?;
        if ran.code == Some(0) {
            return Ok(Some(ran));
        }
        let said = String::from_utf8_lossy(&ran.stderr);
        if said.lines().any(|line| line.trim() == missing) {
            return Ok(None);
        }
        Err(self.gh.failed(args, &ran))
    }

    /// `gh api --hostname github.com <path>`'s JSON, read as `T`; none
    /// where GitHub holds nothing at `path`.
    fn api<T: for<'de> Deserialize<'de>>(
        &self,
        folder: &Folder,
        at: &At<'_>,
        path: String,
    ) -> SeamResult<Option<T>> {
        let args: Vec<OsString> = ["api", "--hostname", HOST]
            .into_iter()
            .map(OsString::from)
            .chain([OsString::from(&path)])
            .collect();
        let Some(ran) = self.found(folder, at, &args, API_NOT_FOUND)? else {
            return Ok(None);
        };
        serde_json::from_slice(&ran.stdout).map(Some).map_err(|e| {
            self.unreadable(
                format!("what gh api --hostname {HOST} {path} printed"),
                format!("it is not the JSON GitHub answers there: {e}"),
            )
        })
    }

    /// `gh api graphql --hostname github.com`, given `flags`, of `query`
    /// with `fields`, each a variable's name and its text, and what it
    /// printed read as `T`. A run that `gh` fails, GraphQL's `errors` among
    /// them, is unreadable carrying `gh`'s words; JSON that is not GitHub's
    /// answer is unreadable naming the run, as `asking` says what it
    /// asked.
    fn graphql<T: for<'de> Deserialize<'de>>(
        &self,
        folder: &Folder,
        at: &At<'_>,
        flags: &[&str],
        query: &str,
        fields: &[(&str, &str)],
        asking: &str,
    ) -> SeamResult<T> {
        let mut args: Vec<OsString> = ["api", "graphql", "--hostname", HOST]
            .iter()
            .chain(flags)
            .map(OsString::from)
            .collect();
        for (name, text) in [("query", query)].iter().chain(fields) {
            args.extend(["-f".into(), format!("{name}={text}").into()]);
        }
        let ran = self.run(folder, at, &args)?;
        serde_json::from_slice::<T>(&ran.stdout).map_err(|e| {
            self.unreadable(
                format!("what gh api graphql --hostname {HOST} printed for {asking}"),
                format!("it is not the JSON GitHub answers there: {e}"),
            )
        })
    }

    /// The commit `object`, which the tag `tag` names, peels to through
    /// each tag object it names, each read by `gh api …/git/tags/<sha>`;
    /// what it peels to otherwise, a tree or a blob, which no commit is.
    fn peel(
        &self,
        folder: &Folder,
        at: &At<'_>,
        tag: &str,
        mut object: Object,
    ) -> SeamResult<Result<Revision, Object>> {
        let repository = at.repository;
        for _ in 0..PEELS {
            match object.kind.as_str() {
                "commit" => return Ok(Ok(Revision::new(object.sha))),
                "tag" => {
                    let path = format!("repos/{repository}/git/tags/{}", object.sha);
                    let peeled = self.api::<Referred>(folder, at, path)?.ok_or_else(|| {
                        self.unreadable(
                            format!("the tag object {} of {tag} in {repository}", object.sha),
                            format!("GitHub holds no tag object {}", object.sha),
                        )
                    })?;
                    object = peeled.object;
                }
                _ => return Ok(Err(object)),
            }
        }
        Err(self.unreadable(
            format!("the tag {tag} in {repository}"),
            format!("it names more than {PEELS} tag objects before a commit"),
        ))
    }
}

impl Backend for Gh {
    fn tag(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Revision>> {
        let folder = self.folder()?;
        let repository = at.repository;
        let path = format!("repos/{repository}/git/ref/tags/{tag}");
        let Some(referred) = self.api::<Referred>(&folder, at, path)? else {
            return Ok(None);
        };
        match self.peel(&folder, at, tag, referred.object)? {
            Ok(commit) => Ok(Some(commit)),
            Err(other) => Err(self.unreadable(
                format!("the tag {tag} in {repository}"),
                format!(
                    "it names a {} {}, and a tag names a commit",
                    other.kind, other.sha
                ),
            )),
        }
    }

    fn release(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Release>> {
        let folder = self.folder()?;
        let mut args: Vec<OsString> = vec!["release".into(), "view".into(), tag.into()];
        args.extend(Gh::repo(at));
        args.extend(["--json", "tagName,isDraft,isPrerelease,assets"].map(OsString::from));
        let Some(ran) = self.found(&folder, at, &args, RELEASE_NOT_FOUND)? else {
            return Ok(None);
        };
        let viewed: Viewed = serde_json::from_slice(&ran.stdout).map_err(|e| {
            self.unreadable(
                format!("the release of {tag} in {}", at.repository),
                format!("gh release view printed no release in JSON: {e}"),
            )
        })?;
        Ok(Some(Release {
            assets: viewed
                .assets
                .into_iter()
                .map(|asset| Asset {
                    name: asset.name,
                    state: asset.state,
                    digest: asset.digest.and_then(|d| Digest::parse(&d).ok()),
                })
                .collect(),
        }))
    }

    fn create(&self, at: &At<'_>, tag: &str, notes: &[u8]) -> SeamResult<()> {
        let folder = self.folder()?;
        let notes = self.notes(&folder, notes)?;
        let mut args: Vec<OsString> = vec!["release".into(), "create".into(), tag.into()];
        args.extend(Gh::repo(at));
        args.extend(
            ["--verify-tag", "--draft", "--title", tag, "--notes-file"].map(OsString::from),
        );
        args.push(notes.into());
        self.run(&folder, at, &args).map(drop)
    }

    fn upload(&self, at: &At<'_>, tag: &str, assets: &[Upload<'_>]) -> SeamResult<()> {
        let folder = self.folder()?;
        let dir = folder.path().join("assets");
        fs::create_dir(&dir)
            .map_err(|e| self.unreadable(dir.display().to_string(), e.to_string()))?;
        let mut args: Vec<OsString> = vec!["release".into(), "upload".into(), tag.into()];
        args.extend(Gh::repo(at));
        args.push("--clobber".into());
        for asset in assets {
            let file = dir.join(asset.output.as_str());
            self.save(&file, asset.bytes)?;
            args.push(file.into());
        }
        self.run(&folder, at, &args).map(drop)
    }

    fn publish(&self, at: &At<'_>, tag: &str, notes: &[u8]) -> SeamResult<()> {
        let folder = self.folder()?;
        let notes = self.notes(&folder, notes)?;
        let mut args: Vec<OsString> = vec!["release".into(), "edit".into(), tag.into()];
        args.extend(Gh::repo(at));
        args.extend(
            [
                "--verify-tag",
                "--draft=false",
                "--prerelease=false",
                "--latest",
                "--title",
                tag,
                "--notes-file",
            ]
            .map(OsString::from),
        );
        args.push(notes.into());
        self.run(&folder, at, &args).map(drop)
    }

    fn write(&self, at: &At<'_>, tag: &str, notes: &[u8]) -> SeamResult<()> {
        let folder = self.folder()?;
        let notes = self.notes(&folder, notes)?;
        let mut args: Vec<OsString> = vec!["release".into(), "edit".into(), tag.into()];
        args.extend(Gh::repo(at));
        args.extend(["--verify-tag", "--title", tag, "--notes-file"].map(OsString::from));
        args.push(notes.into());
        self.run(&folder, at, &args).map(drop)
    }

    fn reference(&self, at: &At<'_>, name: &str) -> SeamResult<Reference> {
        let folder = self.folder()?;
        let repository = at.repository;
        let qualified = format!("refs/tags/{name}");
        let fields = [
            ("owner", repository.owner.as_str()),
            ("name", repository.name.as_str()),
            ("ref", qualified.as_str()),
        ];
        let asking = format!("a read of the tag {name} in {repository}");
        let read: Graphed<Referenced> =
            self.graphql(&folder, at, &[], REFERENCE, &fields, &asking)?;
        let read = read.data;
        Ok(Reference {
            repository: read.repository.id,
            oid: read
                .repository
                .reference
                .map(|r| Revision::new(r.target.oid)),
        })
    }

    fn set(&self, at: &At<'_>, reference: &Reference, name: &str, to: &Revision) -> SeamResult<()> {
        let folder = self.folder()?;
        let qualified = format!("refs/tags/{name}");
        let before = reference.oid.as_ref().map_or(NO_OBJECT, Revision::as_str);
        let fields = [
            ("repository", reference.repository.as_str()),
            ("name", qualified.as_str()),
            ("before", before),
            ("after", to.as_str()),
        ];
        let asking = format!("a move of the tag {name} in {} to {to}", at.repository);
        self.graphql::<Graphed<Moved>>(&folder, at, &[], SET, &fields, &asking)
            .map(drop)
    }

    fn tags(&self, at: &At<'_>) -> SeamResult<Vec<Tagged>> {
        let folder = self.folder()?;
        let repository = at.repository;
        let fields = [
            ("owner", repository.owner.as_str()),
            ("name", repository.name.as_str()),
        ];
        let asking = format!("a list of the tags of {repository}");
        let pages: Vec<Graphed<Tags>> = self.graphql(
            &folder,
            at,
            &["--paginate", "--slurp"],
            TAGS,
            &fields,
            &asking,
        )?;
        let mut tagged = Vec::new();
        for node in pages
            .into_iter()
            .flat_map(|page| page.data.repository.refs.nodes)
        {
            // A ref names its object; a tag object's names the next.
            let named = match node.target.target {
                Some(inner) if node.target.kind == "Tag" => *inner,
                _ => node.target,
            };
            let object = Object {
                sha: named.oid,
                kind: named.kind.to_lowercase(),
            };
            let commit = self.peel(&folder, at, &node.name, object)?.ok();
            tagged.push(Tagged {
                name: node.name,
                commit,
            });
        }
        Ok(tagged)
    }

    fn releases(&self, at: &At<'_>) -> SeamResult<Vec<Listed>> {
        let folder = self.folder()?;
        let path = format!("repos/{}/releases", at.repository);
        let args: Vec<OsString> = ["api", "--hostname", HOST, "--paginate", "--slurp", &path]
            .map(OsString::from)
            .to_vec();
        let ran = self.run(&folder, at, &args)?;
        let pages: Vec<Vec<ListedRelease>> = serde_json::from_slice(&ran.stdout).map_err(|e| {
            self.unreadable(
                format!("what gh api --hostname {HOST} --paginate --slurp {path} printed"),
                format!("it is not the JSON GitHub answers there: {e}"),
            )
        })?;
        Ok(pages
            .into_iter()
            .flatten()
            .map(|release| Listed {
                tag: release.tag_name,
                updated_at: release.updated_at,
            })
            .collect())
    }

    fn latest(&self, at: &At<'_>) -> SeamResult<Option<Latest>> {
        let folder = self.folder()?;
        let path = format!("repos/{}/releases/latest", at.repository);
        Ok(self
            .api::<Latested>(&folder, at, path)?
            .map(|latest| Latest {
                tag: latest.tag_name,
                updated_at: latest.updated_at,
            }))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;

    use tempfile::TempDir;
    use timber_seams::Seam;

    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call};

    /// The program the profile is handed, as `GithubRelease::new` names it.
    const PROGRAM: &str = "gh";

    const TOKEN: &str = "ghp_0123456789secret";
    const TAG: &str = "v0.31.0";
    const REPO: &str = "github.com/boomdrivedev/flume";
    const COMMIT: &str = "4f2a9c1d8e0b7a6c5f4e3d2c1b0a998877665544";
    const LINUX: &str = "flume-x86_64-linux.tar.gz";
    const DARWIN: &str = "flume-aarch64-darwin.tar.gz";

    fn source() -> Source {
        Source::new(Seam::Target, "github_release")
    }

    fn repository() -> RepositoryName {
        RepositoryName {
            owner: "boomdrivedev".into(),
            name: "flume".into(),
        }
    }

    /// `gh` played by a stand-in, which keeps what each run was handed:
    /// its arguments, its environment, the folder it ran in, the
    /// configuration folder it was handed and what that held, and each
    /// file an argument names, each read while the run's folder is there;
    /// and answers the n-th run, from 0, with what the test sets for it,
    /// printing nothing and exiting 0 where it sets nothing
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary). A folder
    /// of the test's own holds what the host holds.
    struct Played {
        dir: TempDir,
        runs: Rc<RefCell<Vec<Run>>>,
        answers: Rc<RefCell<BTreeMap<usize, Ran>>>,
        _gh: StandIn,
    }

    /// What one run of the stand-in was handed.
    #[derive(Debug)]
    struct Run {
        args: Vec<String>,
        env: Vec<String>,
        cwd: String,
        config_dir: String,
        config_held: String,
        files: String,
    }

    impl Run {
        /// What `call` was handed, its folders and files read as they are
        /// now.
        fn of(call: &Call) -> Run {
            let dir = call.dir.as_deref().expect("the run was given no folder");
            let config_dir = call
                .var("GH_CONFIG_DIR")
                .map(|config| config.to_string_lossy().into_owned())
                .unwrap_or_default();
            let mut held: Vec<String> = fs::read_dir(&config_dir)
                .map(|entries| {
                    entries
                        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_else(|e| vec![e.to_string()]);
            held.sort();
            let mut files = String::new();
            for arg in &call.args {
                let file = dir.join(arg);
                if file.is_file() {
                    let name = file.file_name().unwrap().to_string_lossy();
                    let text = fs::read_to_string(&file).unwrap();
                    files.push_str(&format!("{name}={}\n", text.trim_end_matches('\n')));
                }
            }
            Run {
                args: call.args_text(),
                env: call
                    .env
                    .iter()
                    .map(|(name, value)| {
                        format!("{}={}", name.to_string_lossy(), value.to_string_lossy())
                    })
                    .collect(),
                cwd: fs::canonicalize(dir).unwrap().display().to_string(),
                config_dir,
                config_held: held.iter().map(|name| format!("{name}\n")).collect(),
                files,
            }
        }
    }

    impl Played {
        fn new() -> Played {
            let runs: Rc<RefCell<Vec<Run>>> = Rc::default();
            let answers: Rc<RefCell<BTreeMap<usize, Ran>>> = Rc::default();
            let gh = StandIn::new(PROGRAM, {
                let (runs, answers) = (runs.clone(), answers.clone());
                move |call: &Call| {
                    let n = runs.borrow().len();
                    runs.borrow_mut().push(Run::of(call));
                    let answer = answers.borrow().get(&n).cloned();
                    Ok(answer.unwrap_or_else(|| Ran::exited(0, "", "")))
                }
            });
            Played {
                dir: TempDir::new().unwrap(),
                runs,
                answers,
                _gh: gh,
            }
        }

        fn gh(&self) -> Gh {
            Gh::new(PROGRAM, &source())
        }

        /// Run `n` prints `out`, says `err` on its stderr and exits with
        /// `code`.
        fn answers(&self, n: usize, out: &str, err: &str, code: i32) {
            let ran = Ran::exited(code, out, err);
            self.answers.borrow_mut().insert(n, ran);
        }

        /// Every run, in order.
        fn runs(&self) -> std::cell::Ref<'_, Vec<Run>> {
            self.runs.borrow()
        }
    }

    fn token() -> Token {
        Token::new(TOKEN)
    }

    fn at<'a>(repository: &'a RepositoryName, token: &'a Token) -> At<'a> {
        At { repository, token }
    }

    /// The folder `run` was handed its configuration folder in, which the
    /// operation made.
    fn folder_of(run: &Run) -> PathBuf {
        let config = Path::new(&run.config_dir);
        assert_eq!(config.file_name().unwrap(), "config", "{run:?}");
        config.parent().unwrap().to_path_buf()
    }

    /// `run`'s arguments, its folder's paths written `<run>`.
    fn args(run: &Run) -> Vec<String> {
        let folder = folder_of(run).display().to_string();
        run.args
            .iter()
            .map(|a| a.replace(&folder, "<run>"))
            .collect()
    }

    /// Each of `runs` ran in a folder of its own under the temporary
    /// directory, removed once its operation ended, handed an empty
    /// configuration folder there, the token in `GH_TOKEN` and in no
    /// argument, no prompt and no update notice, and no `GH_*` or
    /// `GITHUB_*` variable of the host's.
    fn of_their_own(runs: &[Run]) {
        let temp = fs::canonicalize(std::env::temp_dir()).unwrap();
        for run in runs {
            assert_eq!(
                run.config_held, "",
                "a run's folder held something: {run:?}"
            );
            let folder = folder_of(run);
            assert!(
                folder.starts_with(std::env::temp_dir()),
                "{} is not under the temporary directory",
                folder.display()
            );
            assert!(
                Path::new(&run.cwd).starts_with(&temp),
                "the run ran in {}",
                run.cwd
            );
            assert!(!folder.exists(), "{} was left behind", folder.display());
            let mut theirs: Vec<&str> = run
                .env
                .iter()
                .map(String::as_str)
                .filter(|l| l.starts_with("GH_") || l.starts_with("GITHUB_"))
                .collect();
            theirs.sort();
            assert_eq!(
                theirs,
                [
                    format!("GH_CONFIG_DIR={}", run.config_dir).as_str(),
                    "GH_NO_UPDATE_NOTIFIER=1",
                    "GH_PROMPT_DISABLED=1",
                    format!("GH_TOKEN={TOKEN}").as_str(),
                ],
                "{run:?}"
            );
            assert!(!run.args.iter().any(|a| a.contains(TOKEN)), "{run:?}");
        }
    }

    fn repo_args(subcommand: &[&str], after: &[&str]) -> Vec<String> {
        let mut args: Vec<String> = subcommand.iter().map(|a| a.to_string()).collect();
        args.extend(["--repo", REPO].map(str::to_string));
        args.extend(after.iter().map(|a| a.to_string()));
        args
    }

    fn api_args(path: &str) -> Vec<String> {
        ["api", "--hostname", "github.com", path]
            .map(str::to_string)
            .to_vec()
    }

    const NOT_FOUND_API: &str = "gh: Not Found (HTTP 404)\n";

    fn ref_of(sha: &str, kind: &str) -> String {
        format!(
            "{{\"ref\":\"refs/tags/{TAG}\",\"object\":{{\"sha\":\"{sha}\",\"type\":\"{kind}\",\
             \"url\":\"https://api.github.com/x\"}}}}"
        )
    }

    // Requirement: Apply releases only the tag GitHub holds at the
    // version's revision

    #[test]
    fn a_lightweight_tag_is_read_by_its_ref_on_github_com() {
        let played = Played::new();
        played.answers(0, &ref_of(COMMIT, "commit"), "", 0);
        let (repository, token) = (repository(), token());
        let read = played.gh().tag(&at(&repository, &token), TAG);
        assert_eq!(read, Ok(Some(Revision::new(COMMIT))));
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            args(&runs[0]),
            api_args("repos/boomdrivedev/flume/git/ref/tags/v0.31.0")
        );
        of_their_own(&runs);
    }

    #[test]
    fn a_tag_object_is_peeled_to_its_commit() {
        let played = Played::new();
        let object = "1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d";
        played.answers(0, &ref_of(object, "tag"), "", 0);
        let peeled = format!(
            "{{\"sha\":\"{object}\",\"object\":{{\"sha\":\"{COMMIT}\",\"type\":\"commit\"}}}}"
        );
        played.answers(1, &peeled, "", 0);
        let (repository, token) = (repository(), token());
        let read = played.gh().tag(&at(&repository, &token), TAG);
        assert_eq!(read, Ok(Some(Revision::new(COMMIT))));
        let runs = played.runs();
        assert_eq!(runs.len(), 2);
        assert_eq!(
            args(&runs[1]),
            api_args(&format!("repos/boomdrivedev/flume/git/tags/{object}"))
        );
        of_their_own(&runs);
    }

    #[test]
    fn a_tag_github_does_not_hold_is_none() {
        let played = Played::new();
        let body = "{\"message\":\"Not Found\",\"status\":\"404\"}";
        played.answers(0, body, NOT_FOUND_API, 1);
        let (repository, token) = (repository(), token());
        assert_eq!(played.gh().tag(&at(&repository, &token), TAG), Ok(None));
    }

    // Requirement: Apply makes a release the tag lacks as a draft

    #[test]
    fn a_release_is_viewed_by_its_tag_with_each_assets_name_state_and_digest() {
        let played = Played::new();
        let digest = Digest::of(b"linux");
        let viewed = serde_json::json!({
            "tagName": TAG,
            "isDraft": true,
            "isPrerelease": false,
            "assets": [
                { "name": LINUX, "state": "uploaded", "digest": digest.as_str(), "size": 5 },
                { "name": DARWIN, "state": "starter", "digest": null },
                { "name": "checksums.txt", "state": "uploaded" },
            ],
        });
        played.answers(0, &viewed.to_string(), "", 0);
        let (repository, token) = (repository(), token());
        let release = played.gh().release(&at(&repository, &token), TAG);
        let asset = |name: &str, state: &str, digest: Option<Digest>| Asset {
            name: name.into(),
            state: state.into(),
            digest,
        };
        assert_eq!(
            release,
            Ok(Some(Release {
                assets: vec![
                    asset(LINUX, "uploaded", Some(digest)),
                    asset(DARWIN, "starter", None),
                    asset("checksums.txt", "uploaded", None),
                ],
            }))
        );
        let runs = played.runs();
        assert_eq!(
            args(&runs[0]),
            repo_args(
                &["release", "view", TAG],
                &["--json", "tagName,isDraft,isPrerelease,assets"]
            )
        );
        of_their_own(&runs);
    }

    #[test]
    fn a_tag_with_no_release_is_none() {
        let played = Played::new();
        played.answers(0, "", "release not found\n", 1);
        let (repository, token) = (repository(), token());
        assert_eq!(played.gh().release(&at(&repository, &token), TAG), Ok(None));
    }

    #[test]
    fn a_draft_is_made_only_on_the_tag_titled_by_it_with_the_notes() {
        let played = Played::new();
        let (repository, token) = (repository(), token());
        let notes = "## 0.31.0\n\n- flume grows\n";
        let made = played
            .gh()
            .create(&at(&repository, &token), TAG, notes.as_bytes());
        assert_eq!(made, Ok(()));
        let runs = played.runs();
        assert_eq!(
            args(&runs[0]),
            repo_args(
                &["release", "create", TAG],
                &[
                    "--verify-tag",
                    "--draft",
                    "--title",
                    TAG,
                    "--notes-file",
                    "<run>/notes.md"
                ]
            )
        );
        assert_eq!(runs[0].files, format!("notes.md={}\n", notes.trim_end()));
        of_their_own(&runs);
    }

    // Requirement: Apply attaches each asset the release does not hold

    #[test]
    fn assets_are_uploaded_in_one_run_each_under_its_outputs_name() {
        let played = Played::new();
        let (repository, token) = (repository(), token());
        let (linux, darwin) = (OutputName::new(LINUX), OutputName::new(DARWIN));
        let uploads = [
            Upload {
                output: &linux,
                bytes: b"linux bytes",
            },
            Upload {
                output: &darwin,
                bytes: b"darwin bytes",
            },
        ];
        let uploaded = played.gh().upload(&at(&repository, &token), TAG, &uploads);
        assert_eq!(uploaded, Ok(()));
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            args(&runs[0]),
            repo_args(
                &["release", "upload", TAG],
                &[
                    "--clobber",
                    &format!("<run>/assets/{LINUX}"),
                    &format!("<run>/assets/{DARWIN}"),
                ]
            )
        );
        assert_eq!(
            runs[0].files,
            format!("{LINUX}=linux bytes\n{DARWIN}=darwin bytes\n")
        );
        of_their_own(&runs);
    }

    // Requirement: Apply publishes the release last, marked latest

    #[test]
    fn a_release_is_published_on_the_tag_not_a_prerelease_and_marked_latest() {
        let played = Played::new();
        let (repository, token) = (repository(), token());
        let notes = "## 0.31.0\n";
        let published = played
            .gh()
            .publish(&at(&repository, &token), TAG, notes.as_bytes());
        assert_eq!(published, Ok(()));
        let runs = played.runs();
        assert_eq!(
            args(&runs[0]),
            repo_args(
                &["release", "edit", TAG],
                &[
                    "--verify-tag",
                    "--draft=false",
                    "--prerelease=false",
                    "--latest",
                    "--title",
                    TAG,
                    "--notes-file",
                    "<run>/notes.md"
                ]
            )
        );
        assert_eq!(runs[0].files, "notes.md=## 0.31.0\n");
        of_their_own(&runs);
    }

    // Requirement: A draft table's apply leaves the release as a person
    // left it

    #[test]
    fn a_draft_is_written_on_the_tag_with_its_title_and_notes_alone() {
        let played = Played::new();
        let (repository, token) = (repository(), token());
        let notes = "## 0.31.0\n\n- flume grows\n";
        let written = played
            .gh()
            .write(&at(&repository, &token), TAG, notes.as_bytes());
        assert_eq!(written, Ok(()));
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            args(&runs[0]),
            repo_args(
                &["release", "edit", TAG],
                &[
                    "--verify-tag",
                    "--title",
                    TAG,
                    "--notes-file",
                    "<run>/notes.md"
                ]
            )
        );
        assert_eq!(runs[0].files, format!("notes.md={}\n", notes.trim_end()));
        // A draft stays a draft, and a release a person published stays
        // as they left it, marked latest or not.
        for flag in ["--draft", "--prerelease", "--latest"] {
            assert!(
                !runs[0].args.iter().any(|a| a.starts_with(flag)),
                "{flag}: {:?}",
                runs[0]
            );
        }
        of_their_own(&runs);
    }

    // Requirement: A draft table's apply sets v<major> to the version's
    // commit

    const MAJOR: &str = "v0";
    const NODE: &str = "R_kgDOJx0abc";
    const OBJECT: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d";

    fn graphql_args(query: &str, fields: &[(&str, &str)]) -> Vec<String> {
        let mut args: Vec<String> = ["api", "graphql", "--hostname", "github.com"]
            .map(str::to_string)
            .to_vec();
        for (name, text) in [("query", query)].iter().chain(fields) {
            args.extend(["-f".to_string(), format!("{name}={text}")]);
        }
        args
    }

    fn referenced(oid: Option<&str>) -> String {
        let reference = match oid {
            Some(oid) => serde_json::json!({ "target": { "oid": oid } }),
            None => serde_json::Value::Null,
        };
        serde_json::json!({ "data": { "repository": { "id": NODE, "ref": reference } } })
            .to_string()
    }

    const MOVED: &str = "{\"data\":{\"updateRefs\":{\"clientMutationId\":null}}}";

    #[test]
    fn major_tag_is_read_with_the_repositorys_id() {
        let played = Played::new();
        played.answers(0, &referenced(Some(OBJECT)), "", 0);
        let (repository, token) = (repository(), token());
        let read = played.gh().reference(&at(&repository, &token), MAJOR);
        assert_eq!(
            read,
            Ok(Reference {
                repository: NODE.into(),
                oid: Some(Revision::new(OBJECT)),
            })
        );
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            args(&runs[0]),
            graphql_args(
                REFERENCE,
                &[
                    ("owner", "boomdrivedev"),
                    ("name", "flume"),
                    ("ref", "refs/tags/v0")
                ]
            )
        );
        of_their_own(&runs);
    }

    #[test]
    fn major_tag_github_does_not_hold_is_none() {
        let played = Played::new();
        played.answers(0, &referenced(None), "", 0);
        let (repository, token) = (repository(), token());
        let read = played.gh().reference(&at(&repository, &token), MAJOR);
        assert_eq!(
            read,
            Ok(Reference {
                repository: NODE.into(),
                oid: None,
            })
        );
    }

    /// The fields the one run of `played` was handed, by name.
    fn fields_of(played: &Played) -> BTreeMap<String, String> {
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        let args = args(&runs[0]);
        assert_eq!(args[..4], ["api", "graphql", "--hostname", "github.com"]);
        args[4..]
            .chunks(2)
            .map(|pair| {
                assert_eq!(pair[0], "-f", "{args:?}");
                let (name, text) = pair[1].split_once('=').unwrap();
                (name.to_string(), text.to_string())
            })
            .collect()
    }

    #[test]
    fn major_tag_is_moved_from_the_object_read() {
        let played = Played::new();
        played.answers(0, MOVED, "", 0);
        let (repository, token) = (repository(), token());
        let read = Reference {
            repository: NODE.into(),
            oid: Some(Revision::new(OBJECT)),
        };
        let moved = played.gh().set(
            &at(&repository, &token),
            &read,
            MAJOR,
            &Revision::new(COMMIT),
        );
        assert_eq!(moved, Ok(()));
        let fields = fields_of(&played);
        assert_eq!(fields["query"], SET);
        assert!(SET.contains("updateRefs") && SET.contains("force: true"));
        assert_eq!(fields["repository"], NODE);
        assert_eq!(fields["name"], "refs/tags/v0");
        assert_eq!(fields["before"], OBJECT);
        assert_eq!(fields["after"], COMMIT);
        assert_eq!(fields.len(), 5, "{fields:?}");
        of_their_own(&played.runs());
    }

    #[test]
    fn major_tag_is_made_from_no_object() {
        let played = Played::new();
        played.answers(0, MOVED, "", 0);
        let (repository, token) = (repository(), token());
        let read = Reference {
            repository: NODE.into(),
            oid: None,
        };
        let made = played.gh().set(
            &at(&repository, &token),
            &read,
            MAJOR,
            &Revision::new(COMMIT),
        );
        assert_eq!(made, Ok(()));
        let fields = fields_of(&played);
        assert_eq!(fields["before"], "0".repeat(40));
        assert_eq!(fields["after"], COMMIT);
    }

    #[test]
    fn major_tag_move_github_refuses_is_unreadable_in_its_words() {
        let played = Played::new();
        let words = "GraphQL: refs/tags/v0 is not at 1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d \
                     (updateRefs)";
        played.answers(
            0,
            "{\"data\":{\"updateRefs\":null}}",
            &format!("{words}\n"),
            1,
        );
        let (repository, token) = (repository(), token());
        let read = Reference {
            repository: NODE.into(),
            oid: Some(Revision::new(OBJECT)),
        };
        let at = at(&repository, &token);
        match played.gh().set(&at, &read, MAJOR, &Revision::new(COMMIT)) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, source());
                assert_eq!(u.said.as_deref(), Some(words));
                assert!(
                    u.what.starts_with("gh api graphql --hostname github.com"),
                    "{}",
                    u.what
                );
                assert!(!u.what.contains(TOKEN), "{}", u.what);
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
        assert_eq!(played.runs().len(), 1, "a second move was run");
    }

    #[test]
    fn major_tag_answer_that_is_not_githubs_is_unreadable_naming_the_run() {
        let played = Played::new();
        played.answers(0, "{\"data\":{\"repository\":null}}", "", 0);
        played.answers(1, "{\"data\":{\"updateRefs\":null}}", "", 0);
        let (repository, token) = (repository(), token());
        let at = at(&repository, &token);
        let gh = played.gh();
        let read = Reference {
            repository: NODE.into(),
            oid: None,
        };
        for (answer, asking) in [
            (
                gh.reference(&at, MAJOR).map(drop),
                "a read of the tag v0 in boomdrivedev/flume",
            ),
            (
                gh.set(&at, &read, MAJOR, &Revision::new(COMMIT)),
                "a move of the tag v0 in boomdrivedev/flume to",
            ),
        ] {
            match answer {
                Err(SeamError::Unreadable(u)) => {
                    assert!(
                        u.what.starts_with(&format!(
                            "what gh api graphql --hostname github.com printed for {asking}"
                        )),
                        "{}",
                        u.what
                    );
                    let said = u.said.unwrap();
                    assert!(
                        said.starts_with("it is not the JSON GitHub answers there"),
                        "{said}"
                    );
                }
                other => panic!("answered {other:?}, not unreadable"),
            }
        }
    }

    // Requirement: A draft table's current is the version that its
    // highest major version tag names

    #[test]
    fn listed_tags_are_read_on_every_page_each_peeled_to_its_commit() {
        let played = Played::new();
        let (nested, inner) = (
            "2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e",
            "3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f",
        );
        let (earlier, tree) = (
            "5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f7081",
            "6f708192a3b4c5d6e7f8091a2b3c4d5e6f708192",
        );
        let node = |name: &str, target: serde_json::Value| serde_json::json!({ "name": name, "target": target });
        let object = |kind: &str, oid: &str| serde_json::json!({ "__typename": kind, "oid": oid });
        let tag_object = |oid: &str, names: serde_json::Value| serde_json::json!({ "__typename": "Tag", "oid": oid, "target": names });
        let page = |nodes: Vec<serde_json::Value>, next: bool| {
            serde_json::json!({ "data": { "repository": { "refs": {
                "nodes": nodes,
                "pageInfo": { "hasNextPage": next, "endCursor": if next { "Y3Vyc29y" } else { "" } },
            } } } })
        };
        let slurped = serde_json::json!([
            page(
                vec![
                    node(MAJOR, object("Commit", COMMIT)),
                    node(TAG, tag_object(OBJECT, object("Commit", COMMIT))),
                ],
                true,
            ),
            page(
                vec![
                    node("v0.30.0", tag_object(nested, object("Tag", inner))),
                    node("tree", tag_object(OBJECT, object("Tree", tree))),
                ],
                false,
            ),
        ]);
        played.answers(0, &slurped.to_string(), "", 0);
        let peeled = format!(
            "{{\"sha\":\"{inner}\",\"object\":{{\"sha\":\"{earlier}\",\"type\":\"commit\"}}}}"
        );
        played.answers(1, &peeled, "", 0);
        let (repository, token) = (repository(), token());
        let listed = played.gh().tags(&at(&repository, &token));
        let tagged = |name: &str, commit: Option<&str>| Tagged {
            name: name.into(),
            commit: commit.map(Revision::new),
        };
        assert_eq!(
            listed,
            Ok(vec![
                tagged(MAJOR, Some(COMMIT)),
                tagged(TAG, Some(COMMIT)),
                tagged("v0.30.0", Some(earlier)),
                tagged("tree", None),
            ])
        );
        let runs = played.runs();
        assert_eq!(runs.len(), 2, "{runs:?}");
        let mut listing = graphql_args(TAGS, &[("owner", "boomdrivedev"), ("name", "flume")]);
        listing.splice(4..4, ["--paginate".to_string(), "--slurp".to_string()]);
        assert_eq!(args(&runs[0]), listing);
        assert!(TAGS.contains("$endCursor") && TAGS.contains("pageInfo { hasNextPage endCursor }"));
        assert_eq!(
            args(&runs[1]),
            api_args(&format!("repos/boomdrivedev/flume/git/tags/{inner}"))
        );
        of_their_own(&runs);
    }

    // Requirement: A draft table's report is the version that v<major>
    // names and when its release was updated

    #[test]
    fn listed_releases_are_read_on_every_page_drafts_among_them() {
        let played = Played::new();
        let slurped = serde_json::json!([
            [
                { "tag_name": TAG, "draft": true, "updated_at": "2026-12-17T10:00:00Z" },
                { "tag_name": "v0.30.0", "draft": false, "updated_at": "2026-11-18T20:22:59Z" },
            ],
            [
                { "tag_name": "v0.29.0", "draft": false },
            ],
        ]);
        played.answers(0, &slurped.to_string(), "", 0);
        let (repository, token) = (repository(), token());
        let listed = played.gh().releases(&at(&repository, &token));
        let release = |tag: &str, updated_at: Option<&str>| Listed {
            tag: tag.into(),
            updated_at: updated_at.map(str::to_string),
        };
        assert_eq!(
            listed,
            Ok(vec![
                release(TAG, Some("2026-12-17T10:00:00Z")),
                release("v0.30.0", Some("2026-11-18T20:22:59Z")),
                release("v0.29.0", None),
            ])
        );
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            args(&runs[0]),
            [
                "api",
                "--hostname",
                "github.com",
                "--paginate",
                "--slurp",
                "repos/boomdrivedev/flume/releases"
            ]
        );
        of_their_own(&runs);
    }

    // Requirement: current is the version of the release GitHub marks
    // latest

    #[test]
    fn the_latest_release_is_read_with_its_tag_and_when_it_was_updated() {
        let played = Played::new();
        let latest =
            "{\"tag_name\":\"v0.31.0\",\"updated_at\":\"2026-11-18T20:22:59Z\",\"draft\":false}";
        played.answers(0, latest, "", 0);
        played.answers(1, "{\"tag_name\":\"v0.30.0\"}", "", 0);
        played.answers(2, "{\"message\":\"Not Found\"}", NOT_FOUND_API, 1);
        let (repository, token) = (repository(), token());
        let gh = played.gh();
        let at = at(&repository, &token);
        assert_eq!(
            gh.latest(&at),
            Ok(Some(Latest {
                tag: TAG.into(),
                updated_at: Some("2026-11-18T20:22:59Z".into()),
            }))
        );
        assert_eq!(
            gh.latest(&at),
            Ok(Some(Latest {
                tag: "v0.30.0".into(),
                updated_at: None,
            }))
        );
        assert_eq!(gh.latest(&at), Ok(None));
        let runs = played.runs();
        assert_eq!(
            args(&runs[0]),
            api_args("repos/boomdrivedev/flume/releases/latest")
        );
        of_their_own(&runs);
    }

    // Requirement: GitHub's words are the answer

    #[test]
    fn another_failure_is_unreadable_naming_the_command_and_carrying_ghs_words() {
        let played = Played::new();
        let words = "HTTP 403: Resource not accessible by personal access token \
                     (https://api.github.com/repos/boomdrivedev/flume/releases)";
        played.answers(0, "", &format!("{words}\n"), 1);
        played.answers(1, "", "gh: Bad credentials (HTTP 401)\n", 1);
        // Each wording of a missing thing is none only where its operation
        // answers it.
        played.answers(2, "", NOT_FOUND_API, 1);
        played.answers(3, "", "release not found\n", 1);
        let (repository, token) = (repository(), token());
        let gh = played.gh();
        let at = at(&repository, &token);
        for (answer, said, command) in [
            (
                gh.create(&at, TAG, b"notes"),
                words,
                "release create v0.31.0",
            ),
            (
                gh.tag(&at, TAG).map(drop),
                "gh: Bad credentials (HTTP 401)",
                "api --hostname github.com",
            ),
            (
                gh.release(&at, TAG).map(drop),
                "gh: Not Found (HTTP 404)",
                "release view v0.31.0",
            ),
            (
                gh.latest(&at).map(drop),
                "release not found",
                "api --hostname github.com",
            ),
        ] {
            match answer {
                Err(SeamError::Unreadable(u)) => {
                    assert_eq!(u.source, source());
                    assert_eq!(u.said.as_deref(), Some(said));
                    assert!(
                        u.what.starts_with(&format!("{PROGRAM} {command}")),
                        "{}",
                        u.what
                    );
                    assert!(!u.what.contains(TOKEN), "{}", u.what);
                }
                other => panic!("answered {other:?}, not unreadable"),
            }
        }
    }

    // Requirement: No run of `gh` reads the host's own settings

    #[test]
    fn the_hosts_own_gh_settings_reach_no_run() {
        let played = Played::new();
        let hosts = played.dir.path().join("hosts-gh");
        fs::create_dir_all(&hosts).unwrap();
        fs::write(
            hosts.join("hosts.yml"),
            "github.com:\n  oauth_token: gho_host\n",
        )
        .unwrap();
        played.answers(0, &ref_of(COMMIT, "commit"), "", 0);
        played.answers(1, "", "release not found\n", 1);
        played.answers(5, "", NOT_FOUND_API, 1);
        let host_config = hosts.display().to_string();
        let set = [
            ("GITHUB_TOKEN", "ghp_host"),
            ("GH_ENTERPRISE_TOKEN", "ghe_host"),
            ("GH_HOST", "github.example.com"),
            ("GH_REPO", "someone/else"),
            ("GH_CONFIG_DIR", host_config.as_str()),
        ];
        let (repository, token) = (repository(), token());
        let gh = played.gh();
        let output = OutputName::new(LINUX);
        under_env(&set, || {
            let at = at(&repository, &token);
            gh.tag(&at, TAG).unwrap();
            gh.release(&at, TAG).unwrap();
            gh.create(&at, TAG, b"notes").unwrap();
            gh.upload(
                &at,
                TAG,
                &[Upload {
                    output: &output,
                    bytes: b"bytes",
                }],
            )
            .unwrap();
            gh.publish(&at, TAG, b"notes").unwrap();
            gh.latest(&at).unwrap();
        });
        let runs = played.runs();
        assert_eq!(runs.len(), 6, "{runs:?}");
        of_their_own(&runs);
        for run in runs.iter() {
            assert_ne!(run.config_dir, host_config, "{run:?}");
            for theirs in ["ghp_host", "ghe_host", "github.example.com", "someone/else"] {
                assert!(
                    !run.env.iter().any(|l| l.contains(theirs)),
                    "the run saw {theirs}: {run:?}"
                );
            }
        }
    }
}
