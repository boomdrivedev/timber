//! The code's reads and writes of GitHub, behind a trait of the code's
//! own, which is no seam: the target seam stays the one interface
//! (each-seam-is-reached-through-one-interface). [`Gh`] runs each as the
//! run its definition names for the role, through the operation, as
//! every run of a definition is run, and reads what it printed; it builds
//! no command line, folder or variable, so timber's own definition, or a
//! host's or a repository's over it, says every program, argument,
//! variable and credential that reaches GitHub
//! (timber-meets-each-system-through-an-adapter). A test's scripted
//! GitHub answers in its place.
//!
//! A run that exits other than as its role allows is unreadable, naming
//! the command run and carrying `gh`'s standard error verbatim
//! (absent-refused-and-unreadable-are-three-answers); the command holds no
//! token, since the definition hands it in a variable alone. `gh: Not Found
//! (HTTP 404)` is none for a read of a path, and `release not found` for a
//! read of a release; an answer that is not GitHub's JSON is unreadable
//! naming the role and what it asked.

use std::path::Path;

use serde::Deserialize;
use timber_seams::{Digest, RepositoryName, Revision, SeamError, SeamResult};

use crate::profiles::target::adapter::code::Roles;
use crate::profiles::target::adapter::runs::{Answer, Fill};

/// The host every run names, as an answer names it.
pub(super) const HOST: &str = "github.com";

/// What `gh release view` says of a tag with no release.
const RELEASE_NOT_FOUND: &str = "release not found";

/// What `gh api` says of a path GitHub holds nothing at.
const API_NOT_FOUND: &str = "gh: Not Found (HTTP 404)";

/// How many tag objects a tag is peeled through before its commit.
const PEELS: usize = 8;

/// The object id GitHub's `updateRefs` reads as no ref: a `before` of it
/// makes the ref only where the repository holds none of its name.
pub(super) const NO_OBJECT: &str = "0000000000000000000000000000000000000000";

/// Where an operation reaches GitHub: the checkout's repository, as the
/// answers name it, and the operation's runs by role.
#[derive(Clone, Copy)]
pub(super) struct At<'a> {
    pub repository: &'a RepositoryName,
    pub roles: &'a Roles<'a>,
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

/// A tag's release, a draft or published, by the assets it holds, and
/// whether GitHub takes no change of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Release {
    pub draft: bool,
    pub immutable: bool,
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
pub(super) struct Tagged {
    pub name: String,
    pub commit: Option<Revision>,
}

/// A release of the repository, a draft or published, by its tag, and
/// when GitHub says it was last updated, where it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Listed {
    pub tag: String,
    pub draft: bool,
    pub updated_at: Option<String>,
}

/// What the `github_release` code asks of GitHub. The writes and the
/// reads of an apply alone are of the version's tag, which the operation
/// hands the runs, and its notes, in the file the operation hands them.
pub(super) trait Backend {
    /// The commit `tag` names in the repository on GitHub, peeled through
    /// any tag object; none where GitHub holds no such tag.
    fn tag(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Revision>>;

    /// `tag`'s release, a draft or published; none where it has none.
    fn release(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Release>>;

    /// A draft release of `tag`, titled by it, holding the version's notes
    /// as its text, made only where GitHub holds the tag.
    fn create(&self, at: &At<'_>, tag: &str) -> SeamResult<()>;

    /// Each of `files`, the version's file of an output, attached to
    /// `tag`'s release under its name, which is its output's, replacing
    /// one of that name, in one run.
    fn upload(&self, at: &At<'_>, tag: &str, files: &[&Path]) -> SeamResult<()>;

    /// `tag`'s release published, not a prerelease, marked latest, titled
    /// by the tag and holding the version's notes as its text.
    fn publish(&self, at: &At<'_>, tag: &str) -> SeamResult<()>;

    /// `tag`'s release titled by the tag and holding the version's notes
    /// as its text, and nothing more of it written. The run names no
    /// `--draft`, `--prerelease` or `--latest`, so GitHub keeps a draft a
    /// draft, and a release that a person published as they published it:
    /// an Action's release is listed only by a maintainer's publish of its
    /// draft
    /// (a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft).
    fn write(&self, at: &At<'_>, tag: &str) -> SeamResult<()>;

    /// The tag `name` as GitHub holds it now, by the object id it names,
    /// and the repository's node id, for a move from it.
    fn reference(&self, at: &At<'_>, name: &str) -> SeamResult<Reference>;

    /// The tag `name` set to the commit `to` in one call that names the
    /// object `reference` read, or none, so GitHub refuses it where the tag
    /// moved since; a refusal is the answer, and no second move is run
    /// (a-name-moves-only-from-the-digest-it-is-expected-at). The one tag a
    /// run sets is an Action's `v<major>`
    /// (a-github-release-is-made-only-for-its-versions-tag).
    fn set(&self, at: &At<'_>, reference: &Reference, name: &str, to: &Revision) -> SeamResult<()>;

    /// Every tag of the repository, each peeled to its commit, read a page
    /// of a hundred at a time in one run.
    fn tags(&self, at: &At<'_>) -> SeamResult<Vec<Tagged>>;

    /// Every release of the repository, drafts among them, each by its
    /// tag and when GitHub last updated it, read page by page in one run.
    fn releases(&self, at: &At<'_>) -> SeamResult<Vec<Listed>>;

    /// The release GitHub marks latest; none where it marks none.
    fn latest(&self, at: &At<'_>) -> SeamResult<Option<Latest>>;
}

/// GitHub through the definition's runs of `gh`, by role.
pub(super) struct Gh;

/// What `gh release view --json tagName,isDraft,isImmutable,isPrerelease,assets`
/// prints, by what the code reads of it; whether it is a prerelease, the
/// publish writes either way. A host's own run may not ask whether the release
/// is immutable, and GitHub then says so at the upload.
#[derive(Deserialize)]
struct Viewed {
    #[serde(rename = "isDraft")]
    draft: bool,
    #[serde(default, rename = "isImmutable")]
    immutable: bool,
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

/// The `data` of a read of a ref.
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

/// The `data` of a page of the repository's tags.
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
    draft: bool,
    #[serde(default)]
    updated_at: Option<String>,
}

/// The `data` of a move of a ref, whose payload the code reads nothing of.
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
    /// The run of `role`, filled with `fills`, which must exit 0.
    fn run(&self, at: &At<'_>, role: &str, fills: &[(&str, Fill)]) -> SeamResult<Answer> {
        let answer = at.roles.run(role, fills)?;
        if answer.ran.code == Some(0) {
            return Ok(answer);
        }
        Err(answer.failed())
    }

    /// The run of `role`, filled with `fills`, which must exit 0, or none
    /// where its standard error holds the line `missing`, as `gh` says
    /// GitHub holds nothing there.
    fn found(
        &self,
        at: &At<'_>,
        role: &str,
        fills: &[(&str, Fill)],
        missing: &str,
    ) -> SeamResult<Option<Answer>> {
        let answer = at.roles.run(role, fills)?;
        if answer.ran.code == Some(0) {
            return Ok(Some(answer));
        }
        let holds_none = |said: &str| said.lines().any(|line| line.trim() == missing);
        if answer.ran.facts.say(holds_none) {
            return Ok(None);
        }
        Err(answer.failed())
    }

    /// What `answer`, the run of `role`, printed, read as `T`; unreadable
    /// naming the role and `asking`, what it asked, where it is not the
    /// JSON GitHub answers there.
    fn read<T: for<'de> Deserialize<'de>>(
        &self,
        answer: &Answer,
        role: &str,
        asking: &str,
    ) -> SeamResult<T> {
        serde_json::from_slice(&answer.ran.stdout).map_err(|e| {
            answer.unreadable(
                format!("what runs.{role} printed for {asking}"),
                format!("it is not the JSON GitHub answers there: {e}"),
            )
        })
    }

    /// The commit `object`, which the tag `tag` names, peels to through
    /// each tag object it names, each read by the run of `tag_object`;
    /// what it peels to otherwise, a tree or a blob, which no commit is.
    fn peel(
        &self,
        at: &At<'_>,
        tag: &str,
        mut object: Object,
    ) -> SeamResult<Result<Revision, Object>> {
        let repository = at.repository;
        for _ in 0..PEELS {
            match object.kind.as_str() {
                "commit" => return Ok(Ok(Revision::new(object.sha))),
                "tag" => {
                    let fills = [("object", Fill::One(object.sha.clone()))];
                    let asking = format!("the tag object {} of {tag} in {repository}", object.sha);
                    let Some(answer) = self.found(at, "tag_object", &fills, API_NOT_FOUND)? else {
                        return Err(SeamError::unreadable(
                            at.roles.source(),
                            asking,
                            Some(format!("GitHub holds no tag object {}", object.sha)),
                        ));
                    };
                    object = self
                        .read::<Referred>(&answer, "tag_object", &asking)?
                        .object;
                }
                _ => return Ok(Err(object)),
            }
        }
        Err(SeamError::unreadable(
            at.roles.source(),
            format!("the tag {tag} in {repository}"),
            Some(format!(
                "it names more than {PEELS} tag objects before a commit"
            )),
        ))
    }
}

impl Backend for Gh {
    fn tag(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Revision>> {
        let repository = at.repository;
        let fills = [("ref", Fill::One(tag.to_string()))];
        let Some(answer) = self.found(at, "tag", &fills, API_NOT_FOUND)? else {
            return Ok(None);
        };
        let asking = format!("a read of the tag {tag} in {repository}");
        let referred: Referred = self.read(&answer, "tag", &asking)?;
        match self.peel(at, tag, referred.object)? {
            Ok(commit) => Ok(Some(commit)),
            Err(other) => Err(SeamError::unreadable(
                at.roles.source(),
                format!("the tag {tag} in {repository}"),
                Some(format!(
                    "it names a {} {}, and a tag names a commit",
                    other.kind, other.sha
                )),
            )),
        }
    }

    fn release(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Release>> {
        let Some(answer) = self.found(at, "release", &[], RELEASE_NOT_FOUND)? else {
            return Ok(None);
        };
        let asking = format!("a read of the release of {tag} in {}", at.repository);
        let viewed: Viewed = self.read(&answer, "release", &asking)?;
        Ok(Some(Release {
            draft: viewed.draft,
            immutable: viewed.immutable,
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

    fn create(&self, at: &At<'_>, _tag: &str) -> SeamResult<()> {
        self.run(at, "create", &[]).map(drop)
    }

    fn upload(&self, at: &At<'_>, _tag: &str, files: &[&Path]) -> SeamResult<()> {
        let files = files
            .iter()
            .map(|file| file.to_string_lossy().into_owned())
            .collect();
        self.run(at, "upload", &[("lacking", Fill::Each(files))])
            .map(drop)
    }

    fn publish(&self, at: &At<'_>, _tag: &str) -> SeamResult<()> {
        self.run(at, "publish", &[]).map(drop)
    }

    fn write(&self, at: &At<'_>, _tag: &str) -> SeamResult<()> {
        self.run(at, "write", &[]).map(drop)
    }

    fn reference(&self, at: &At<'_>, name: &str) -> SeamResult<Reference> {
        let fills = [("major", Fill::One(name.to_string()))];
        let answer = self.run(at, "reference", &fills)?;
        let asking = format!("a read of the tag {name} in {}", at.repository);
        let read: Graphed<Referenced> = self.read(&answer, "reference", &asking)?;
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
        let before = reference.oid.as_ref().map_or(NO_OBJECT, Revision::as_str);
        let fills = [
            ("major", Fill::One(name.to_string())),
            ("repository_id", Fill::One(reference.repository.clone())),
            ("before", Fill::One(before.to_string())),
            ("after", Fill::One(to.to_string())),
        ];
        let answer = self.run(at, "set", &fills)?;
        let asking = format!("a move of the tag {name} in {} to {to}", at.repository);
        self.read::<Graphed<Moved>>(&answer, "set", &asking)
            .map(drop)
    }

    fn tags(&self, at: &At<'_>) -> SeamResult<Vec<Tagged>> {
        let answer = self.run(at, "tags", &[])?;
        let asking = format!("a list of the tags of {}", at.repository);
        let pages: Vec<Graphed<Tags>> = self.read(&answer, "tags", &asking)?;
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
            let commit = self.peel(at, &node.name, object)?.ok();
            tagged.push(Tagged {
                name: node.name,
                commit,
            });
        }
        Ok(tagged)
    }

    fn releases(&self, at: &At<'_>) -> SeamResult<Vec<Listed>> {
        let answer = self.run(at, "releases", &[])?;
        let asking = format!("a list of the releases of {}", at.repository);
        let pages: Vec<Vec<ListedRelease>> = self.read(&answer, "releases", &asking)?;
        Ok(pages
            .into_iter()
            .flatten()
            .map(|release| Listed {
                tag: release.tag_name,
                draft: release.draft,
                updated_at: release.updated_at,
            })
            .collect())
    }

    fn latest(&self, at: &At<'_>) -> SeamResult<Option<Latest>> {
        let Some(answer) = self.found(at, "latest", &[], API_NOT_FOUND)? else {
            return Ok(None);
        };
        let asking = format!("a read of the release {} marks latest", at.repository);
        let latest: Latested = self.read(&answer, "latest", &asking)?;
        Ok(Some(Latest {
            tag: latest.tag_name,
            updated_at: latest.updated_at,
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    use serde_json::json;
    use tempfile::TempDir;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Installation, InstallationName, Seam, Source,
        Verified, Version,
    };

    use super::*;
    use crate::credentials::file::stand_in::given as handing;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call, Ran};
    use crate::profiles::target::adapter::definition::Definition;
    use crate::profiles::target::adapter::github_release::{DEFINITION, NAME};
    use crate::profiles::target::adapter::runs::{Applying, Runs};
    use crate::profiles::target::adapter::table::Table;
    use crate::profiles::target::read_shipped;

    /// The program timber's own definition names in each run.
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

    /// What one run of the stand-in was handed: its arguments, its
    /// environment, the folder it ran in, the configuration folder it was
    /// handed and what that held, and each file an argument names, each
    /// read while the run is running.
    #[derive(Debug)]
    struct Run {
        args: Vec<String>,
        env: Vec<String>,
        cwd: Option<PathBuf>,
        config_dir: String,
        config_held: String,
        files: String,
    }

    impl Run {
        /// What `call` was handed, its folders and files read as they are
        /// now.
        fn of(call: &Call) -> Run {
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
            for arg in call.args_text() {
                let file = Path::new(&arg);
                if file.is_absolute() && file.is_file() {
                    let name = file.file_name().unwrap().to_string_lossy();
                    let text = fs::read_to_string(file).unwrap();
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
                cwd: call.dir.clone(),
                config_dir,
                config_held: held.iter().map(|name| format!("{name}\n")).collect(),
                files,
            }
        }
    }

    /// `gh` played by a stand-in, which keeps what each run was handed,
    /// and answers the n-th run, from 0, with what the test sets for it,
    /// printing nothing and exiting 0 where it sets nothing
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary); timber's
    /// own definition, whose runs it answers; and a folder of the test's
    /// own holding the checkout, the version's files and
    /// its notes.
    struct Played {
        dir: TempDir,
        definition: Definition,
        runs: Rc<RefCell<Vec<Run>>>,
        answers: Rc<RefCell<BTreeMap<usize, Ran>>>,
        _gh: StandIn,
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
            let dir = TempDir::new().unwrap();
            for folder in ["checkout", "files", "notes"] {
                fs::create_dir(dir.path().join(folder)).unwrap();
            }
            Played {
                dir,
                definition: read_shipped(NAME, DEFINITION).unwrap(),
                runs,
                answers,
                _gh: gh,
            }
        }

        fn checkout(&self) -> PathBuf {
            self.dir.path().join("checkout")
        }

        fn files(&self) -> PathBuf {
            self.dir.path().join("files")
        }

        fn notes(&self) -> PathBuf {
            self.dir.path().join("notes").join("notes.md")
        }

        /// The version's notes are `text`.
        fn noted(&self, text: &str) {
            fs::write(self.notes(), text).unwrap();
        }

        /// The version's file of `output` holds `bytes`, and its path.
        fn file(&self, output: &str, bytes: &[u8]) -> PathBuf {
            let file = self.files().join(output);
            fs::write(&file, bytes).unwrap();
            file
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

        /// What `f` answers of [`Gh`] over an operation of timber's own
        /// definition for the installation `github` of `flume`, its
        /// credential the token and a newline, in a checkout of
        /// `boomdrivedev/flume`; an apply of `v0.31.0`'s where `apply`. The
        /// operation has ended once it answers.
        fn at<T>(&self, apply: bool, f: impl FnOnce(&Gh, &At<'_>) -> T) -> T {
            let installation = Installation {
                name: InstallationName::new("github"),
                channel: ChannelId::new(
                    Some(ComponentName::new("flume")),
                    ChannelName::new("stable"),
                ),
                waits: false,
                settings: json!({ "credential": "FLUME_RELEASES", "files": [] }),
            };
            let table = Table::read(&self.definition, &installation, &source()).unwrap();
            let given = handing(&[("FLUME_RELEASES", &format!("{TOKEN}\n"))]);
            let (named, source) = (repository(), source());
            let read = Ok(repository());
            let checkout = self.checkout();
            let runs = Runs {
                definition: &self.definition,
                table: &table,
                installation: &installation,
                checkout: checkout.clone(),
                repository: &read,
                given: &given,
                source: &source,
            };
            let operation = runs.begin().unwrap();
            let version = Verified::new(
                Digest::of(b"index"),
                Version::new("0.31.0"),
                TAG,
                timber_seams::Source::new(timber_seams::Seam::Store, timber_fakes::PROFILE),
            );
            let (files, notes) = (self.files(), self.notes());
            let applying = Applying {
                version: &version,
                files: &files,
                notes: Some(&notes),
                proof: Path::new("/tmp/the-proof/proof.json"),
                asks: false,
            };
            let roles = Roles::new(&operation, apply.then_some(&applying));
            let at = At {
                repository: &named,
                roles: &roles,
            };
            f(&Gh, &at)
        }

        /// `run`'s arguments, the version's files' folder written
        /// `<files>` and its notes' file `<notes>`.
        fn args(&self, run: &Run) -> Vec<String> {
            let (files, notes) = (self.files(), self.notes());
            run.args
                .iter()
                .map(|a| {
                    a.replace(&notes.display().to_string(), "<notes>")
                        .replace(&files.display().to_string(), "<files>")
                })
                .collect()
        }

        /// Each run ran in the checkout, handed an empty configuration
        /// folder of the operation's own under the temporary directory,
        /// removed once the operation ended, the token in `GH_TOKEN` and in
        /// no argument, no prompt and no update notice, and no `GH_*` or
        /// `GITHUB_*` variable of the host's.
        fn of_their_own(&self) {
            for run in self.runs().iter() {
                assert_eq!(
                    run.config_held, "",
                    "a run's configuration folder held something: {run:?}"
                );
                let config = Path::new(&run.config_dir);
                assert!(
                    config.starts_with(std::env::temp_dir()),
                    "{} is not under the temporary directory",
                    config.display()
                );
                assert!(!config.exists(), "{} was left behind", config.display());
                assert_eq!(run.cwd.as_deref(), Some(self.checkout().as_path()));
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

        /// The GraphQL document timber's own definition hands GitHub in
        /// the run of `role`.
        fn query(&self, role: &str) -> String {
            self.definition.runs[role]
                .iter()
                .find_map(|arg| arg.strip_prefix("query="))
                .unwrap()
                .to_string()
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

    fn graphql_args(flags: &[&str], query: &str, fields: &[(&str, &str)]) -> Vec<String> {
        let mut args: Vec<String> = ["api", "graphql", "--hostname", "github.com"]
            .iter()
            .chain(flags)
            .map(|a| a.to_string())
            .collect();
        for (name, text) in [("query", query)].iter().chain(fields) {
            args.extend(["-f".to_string(), format!("{name}={text}")]);
        }
        args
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
        let read = played.at(false, |gh, at| gh.tag(at, TAG));
        assert_eq!(read, Ok(Some(Revision::new(COMMIT))));
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            played.args(&runs[0]),
            api_args("repos/boomdrivedev/flume/git/ref/tags/v0.31.0")
        );
        drop(runs);
        played.of_their_own();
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
        let read = played.at(false, |gh, at| gh.tag(at, TAG));
        assert_eq!(read, Ok(Some(Revision::new(COMMIT))));
        let runs = played.runs();
        assert_eq!(runs.len(), 2);
        assert_eq!(
            played.args(&runs[1]),
            api_args(&format!("repos/boomdrivedev/flume/git/tags/{object}"))
        );
        drop(runs);
        played.of_their_own();
    }

    #[test]
    fn a_tag_github_does_not_hold_is_none() {
        let played = Played::new();
        let body = "{\"message\":\"Not Found\",\"status\":\"404\"}";
        played.answers(0, body, NOT_FOUND_API, 1);
        assert_eq!(played.at(false, |gh, at| gh.tag(at, TAG)), Ok(None));
    }

    // Requirement: Apply makes a release the tag lacks as a draft

    #[test]
    fn a_release_is_viewed_by_its_tag_with_each_assets_name_state_and_digest() {
        let played = Played::new();
        let digest = Digest::of(b"linux");
        let viewed = json!({
            "tagName": TAG,
            "isDraft": true,
            "isImmutable": false,
            "isPrerelease": false,
            "assets": [
                { "name": LINUX, "state": "uploaded", "digest": digest.as_str(), "size": 5 },
                { "name": DARWIN, "state": "starter", "digest": null },
                { "name": "checksums.txt", "state": "uploaded" },
            ],
        });
        played.answers(0, &viewed.to_string(), "", 0);
        let release = played.at(true, |gh, at| gh.release(at, TAG));
        let asset = |name: &str, state: &str, digest: Option<Digest>| Asset {
            name: name.into(),
            state: state.into(),
            digest,
        };
        assert_eq!(
            release,
            Ok(Some(Release {
                draft: true,
                immutable: false,
                assets: vec![
                    asset(LINUX, "uploaded", Some(digest)),
                    asset(DARWIN, "starter", None),
                    asset("checksums.txt", "uploaded", None),
                ],
            }))
        );
        let runs = played.runs();
        assert_eq!(
            played.args(&runs[0]),
            repo_args(
                &["release", "view", TAG],
                &["--json", "tagName,isDraft,isImmutable,isPrerelease,assets"]
            )
        );
        drop(runs);
        played.of_their_own();
    }

    // Requirement: The shipped definition asks what an apply needs of a release

    #[test]
    fn a_release_says_whether_it_is_immutable_and_is_not_where_it_does_not_say() {
        let answered = |viewed: serde_json::Value| {
            let played = Played::new();
            played.answers(0, &viewed.to_string(), "", 0);
            played.at(true, |gh, at| gh.release(at, TAG))
        };
        for (immutable, viewed) in [
            (true, json!({ "isDraft": false, "isImmutable": true })),
            (false, json!({ "isDraft": false, "isImmutable": false })),
            (false, json!({ "isDraft": false })),
        ] {
            let assets = vec![];
            let release = Release {
                draft: false,
                immutable,
                assets,
            };
            assert_eq!(answered(viewed), Ok(Some(release)));
        }
        let not = answered(json!({ "isImmutable": true, "assets": [] }));
        assert!(matches!(not, Err(SeamError::Unreadable(_))), "{not:?}");
    }

    #[test]
    fn a_tag_with_no_release_is_none() {
        let played = Played::new();
        played.answers(0, "", "release not found\n", 1);
        assert_eq!(played.at(true, |gh, at| gh.release(at, TAG)), Ok(None));
    }

    #[test]
    fn a_draft_is_made_only_on_the_tag_titled_by_it_with_the_notes() {
        let played = Played::new();
        let notes = "## 0.31.0\n\n- flume grows\n";
        played.noted(notes);
        let made = played.at(true, |gh, at| gh.create(at, TAG));
        assert_eq!(made, Ok(()));
        let runs = played.runs();
        assert_eq!(
            played.args(&runs[0]),
            repo_args(
                &["release", "create", TAG],
                &[
                    "--verify-tag",
                    "--draft",
                    "--title",
                    TAG,
                    "--notes-file",
                    "<notes>"
                ]
            )
        );
        assert_eq!(runs[0].files, format!("notes.md={}\n", notes.trim_end()));
        drop(runs);
        played.of_their_own();
    }

    // Requirement: Apply attaches each asset the release does not hold

    #[test]
    fn assets_are_uploaded_in_one_run_each_under_its_outputs_name() {
        let played = Played::new();
        let (linux, darwin) = (
            played.file(LINUX, b"linux bytes"),
            played.file(DARWIN, b"darwin bytes"),
        );
        let uploaded = played.at(true, |gh, at| {
            gh.upload(at, TAG, &[linux.as_path(), darwin.as_path()])
        });
        assert_eq!(uploaded, Ok(()));
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            played.args(&runs[0]),
            repo_args(
                &["release", "upload", TAG],
                &[
                    "--clobber",
                    &format!("<files>/{LINUX}"),
                    &format!("<files>/{DARWIN}"),
                ]
            )
        );
        assert_eq!(
            runs[0].files,
            format!("{LINUX}=linux bytes\n{DARWIN}=darwin bytes\n")
        );
        drop(runs);
        played.of_their_own();
    }

    // Requirement: Apply publishes the release last, marked latest

    #[test]
    fn a_release_is_published_on_the_tag_not_a_prerelease_and_marked_latest() {
        let played = Played::new();
        played.noted("## 0.31.0\n");
        let published = played.at(true, |gh, at| gh.publish(at, TAG));
        assert_eq!(published, Ok(()));
        let runs = played.runs();
        assert_eq!(
            played.args(&runs[0]),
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
                    "<notes>"
                ]
            )
        );
        assert_eq!(runs[0].files, "notes.md=## 0.31.0\n");
        drop(runs);
        played.of_their_own();
    }

    // Requirement: A draft table's apply leaves the release as a person
    // left it

    #[test]
    fn a_draft_is_written_on_the_tag_with_its_title_and_notes_alone() {
        let played = Played::new();
        let notes = "## 0.31.0\n\n- flume grows\n";
        played.noted(notes);
        let written = played.at(true, |gh, at| gh.write(at, TAG));
        assert_eq!(written, Ok(()));
        let runs = played.runs();
        assert_eq!(runs.len(), 1);
        assert_eq!(
            played.args(&runs[0]),
            repo_args(
                &["release", "edit", TAG],
                &["--verify-tag", "--title", TAG, "--notes-file", "<notes>"]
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
        drop(runs);
        played.of_their_own();
    }

    // Requirement: A draft table's apply sets v<major> to the version's
    // commit

    const MAJOR: &str = "v0";
    const NODE: &str = "R_kgDOJx0abc";
    const OBJECT: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d";

    fn referenced(oid: Option<&str>) -> String {
        let reference = match oid {
            Some(oid) => json!({ "target": { "oid": oid } }),
            None => serde_json::Value::Null,
        };
        json!({ "data": { "repository": { "id": NODE, "ref": reference } } }).to_string()
    }

    const MOVED: &str = "{\"data\":{\"updateRefs\":{\"clientMutationId\":null}}}";

    #[test]
    fn major_tag_is_read_with_the_repositorys_id() {
        let played = Played::new();
        played.answers(0, &referenced(Some(OBJECT)), "", 0);
        let read = played.at(true, |gh, at| gh.reference(at, MAJOR));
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
            played.args(&runs[0]),
            graphql_args(
                &[],
                &played.query("reference"),
                &[
                    ("owner", "boomdrivedev"),
                    ("name", "flume"),
                    ("ref", "refs/tags/v0")
                ]
            )
        );
        drop(runs);
        played.of_their_own();
    }

    #[test]
    fn major_tag_github_does_not_hold_is_none() {
        let played = Played::new();
        played.answers(0, &referenced(None), "", 0);
        let read = played.at(true, |gh, at| gh.reference(at, MAJOR));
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
        let args = played.args(&runs[0]);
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
        let read = Reference {
            repository: NODE.into(),
            oid: Some(Revision::new(OBJECT)),
        };
        let moved = played.at(true, |gh, at| {
            gh.set(at, &read, MAJOR, &Revision::new(COMMIT))
        });
        assert_eq!(moved, Ok(()));
        let fields = fields_of(&played);
        let set = played.query("set");
        assert_eq!(fields["query"], set);
        assert!(set.contains("updateRefs") && set.contains("force: true"));
        assert_eq!(fields["repository"], NODE);
        assert_eq!(fields["name"], "refs/tags/v0");
        assert_eq!(fields["before"], OBJECT);
        assert_eq!(fields["after"], COMMIT);
        assert_eq!(fields.len(), 5, "{fields:?}");
        played.of_their_own();
    }

    #[test]
    fn major_tag_is_made_from_no_object() {
        let played = Played::new();
        played.answers(0, MOVED, "", 0);
        let read = Reference {
            repository: NODE.into(),
            oid: None,
        };
        let made = played.at(true, |gh, at| {
            gh.set(at, &read, MAJOR, &Revision::new(COMMIT))
        });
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
        let read = Reference {
            repository: NODE.into(),
            oid: Some(Revision::new(OBJECT)),
        };
        match played.at(true, |gh, at| {
            gh.set(at, &read, MAJOR, &Revision::new(COMMIT))
        }) {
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
        let read = Reference {
            repository: NODE.into(),
            oid: None,
        };
        let answers = played.at(true, |gh, at| {
            [
                (
                    gh.reference(at, MAJOR).map(drop),
                    "what runs.reference printed for a read of the tag v0 in boomdrivedev/flume",
                ),
                (
                    gh.set(at, &read, MAJOR, &Revision::new(COMMIT)),
                    "what runs.set printed for a move of the tag v0 in boomdrivedev/flume to",
                ),
            ]
        });
        for (answer, what) in answers {
            match answer {
                Err(SeamError::Unreadable(u)) => {
                    assert!(u.what.starts_with(what), "{}", u.what);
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
        let node =
            |name: &str, target: serde_json::Value| json!({ "name": name, "target": target });
        let object = |kind: &str, oid: &str| json!({ "__typename": kind, "oid": oid });
        let tag_object = |oid: &str, names: serde_json::Value| json!({ "__typename": "Tag", "oid": oid, "target": names });
        let page = |nodes: Vec<serde_json::Value>, next: bool| {
            json!({ "data": { "repository": { "refs": {
                "nodes": nodes,
                "pageInfo": { "hasNextPage": next, "endCursor": if next { "Y3Vyc29y" } else { "" } },
            } } } })
        };
        let slurped = json!([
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
        let listed = played.at(false, |gh, at| gh.tags(at));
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
        let tags = played.query("tags");
        assert_eq!(
            played.args(&runs[0]),
            graphql_args(
                &["--paginate", "--slurp"],
                &tags,
                &[("owner", "boomdrivedev"), ("name", "flume")]
            )
        );
        assert!(tags.contains("$endCursor") && tags.contains("pageInfo { hasNextPage endCursor }"));
        assert_eq!(
            played.args(&runs[1]),
            api_args(&format!("repos/boomdrivedev/flume/git/tags/{inner}"))
        );
        drop(runs);
        played.of_their_own();
    }

    // Requirement: A draft table's report is the version that v<major>
    // names and when its release was updated

    #[test]
    fn listed_releases_are_read_on_every_page_drafts_among_them() {
        let played = Played::new();
        let slurped = json!([
            [
                { "tag_name": TAG, "draft": true, "updated_at": "2026-12-17T10:00:00Z" },
                { "tag_name": "v0.30.0", "draft": false, "updated_at": "2026-11-18T20:22:59Z" },
            ],
            [
                { "tag_name": "v0.29.0", "draft": false },
            ],
        ]);
        played.answers(0, &slurped.to_string(), "", 0);
        let listed = played.at(false, |gh, at| gh.releases(at));
        let release = |tag: &str, updated_at: Option<&str>| Listed {
            tag: tag.into(),
            draft: tag == TAG,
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
            played.args(&runs[0]),
            [
                "api",
                "--hostname",
                "github.com",
                "--paginate",
                "--slurp",
                "repos/boomdrivedev/flume/releases"
            ]
        );
        drop(runs);
        played.of_their_own();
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
        let read = played.at(false, |gh, at| {
            [gh.latest(at), gh.latest(at), gh.latest(at)]
        });
        assert_eq!(
            read,
            [
                Ok(Some(Latest {
                    tag: TAG.into(),
                    updated_at: Some("2026-11-18T20:22:59Z".into()),
                })),
                Ok(Some(Latest {
                    tag: "v0.30.0".into(),
                    updated_at: None,
                })),
                Ok(None),
            ]
        );
        let runs = played.runs();
        assert_eq!(
            played.args(&runs[0]),
            api_args("repos/boomdrivedev/flume/releases/latest")
        );
        drop(runs);
        played.of_their_own();
    }

    // Requirement: GitHub's words are the answer

    #[test]
    fn another_failure_is_unreadable_naming_the_command_and_carrying_ghs_words() {
        let played = Played::new();
        played.noted("notes");
        let words = "HTTP 403: Resource not accessible by personal access token \
                     (https://api.github.com/repos/boomdrivedev/flume/releases)";
        played.answers(0, "", &format!("{words}\n"), 1);
        played.answers(1, "", "gh: Bad credentials (HTTP 401)\n", 1);
        // Each wording of a missing thing is none only where its operation
        // answers it.
        played.answers(2, "", NOT_FOUND_API, 1);
        played.answers(3, "", "release not found\n", 1);
        let answers = played.at(true, |gh, at| {
            [
                (gh.create(at, TAG), words, "release create v0.31.0"),
                (
                    gh.tag(at, TAG).map(drop),
                    "gh: Bad credentials (HTTP 401)",
                    "api --hostname github.com",
                ),
                (
                    gh.release(at, TAG).map(drop),
                    "gh: Not Found (HTTP 404)",
                    "release view v0.31.0",
                ),
                (
                    gh.latest(at).map(drop),
                    "release not found",
                    "api --hostname github.com",
                ),
            ]
        });
        for (answer, said, command) in answers {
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
                    // The create alone was to put something there.
                    let tried = match command.starts_with("release create") {
                        true => timber_seams::Tried::Deploy,
                        false => timber_seams::Tried::Read,
                    };
                    assert_eq!(u.tried, tried, "{command}");
                }
                other => panic!("answered {other:?}, not unreadable"),
            }
        }
    }

    // Requirement: No run of `gh` reads the host's own settings

    #[test]
    fn the_hosts_own_gh_settings_reach_no_run() {
        let played = Played::new();
        played.noted("notes");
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
        let file = played.file(LINUX, b"bytes");
        under_env(&set, || {
            played.at(true, |gh, at| {
                gh.tag(at, TAG).unwrap();
                gh.release(at, TAG).unwrap();
                gh.create(at, TAG).unwrap();
                gh.upload(at, TAG, &[file.as_path()]).unwrap();
                gh.publish(at, TAG).unwrap();
                gh.latest(at).unwrap();
            })
        });
        let runs = played.runs();
        assert_eq!(runs.len(), 6, "{runs:?}");
        for run in runs.iter() {
            assert_ne!(run.config_dir, host_config, "{run:?}");
            for theirs in ["ghp_host", "ghe_host", "github.example.com", "someone/else"] {
                assert!(
                    !run.env.iter().any(|l| l.contains(theirs)),
                    "the run saw {theirs}: {run:?}"
                );
            }
        }
        drop(runs);
        played.of_their_own();
    }
}
