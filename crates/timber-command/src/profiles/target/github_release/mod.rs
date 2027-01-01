//! The GitHub release target's code, `github_release`: the GitHub
//! release of a version's tag made or updated in the checkout's repository
//! on github.com, the version's notes as its text and the outputs its
//! table names as its assets, from the host that holds a token that may
//! write the repository's releases. timber ships the definition that names
//! it, [`adapter::github_release`](super::adapter::github_release), bound
//! as `github_release` on every host; its runs of `gh`, their variables
//! and the token are the definition's, and this code picks each run by its
//! role and reads its answer where one run does not say enough
//! (timber-meets-each-system-through-an-adapter).
//!
//! An installation names it in its `target` table, which names the
//! credential, the component's outputs the release carries, `proof = true`
//! where the release carries the version's proof and, for a GitHub Action's
//! release, `draft = true`, and nothing else
//! (timber-keeps-no-credential):
//!
//! ```toml
//! [installations.flume.github]
//! channel = "stable"
//! target.github_release = { credential = "FLUME_RELEASES", files = ["flume-x86_64-linux.tar.gz"] }
//! ```
//!
//! The token is the installation's, which the core reads through SecretSpec
//! from the installation's own store
//! (timber-gets-each-credential-through-secretspec). The adapter hands it
//! to the runs of current, apply and report in `GH_TOKEN` alone, writing
//! it nowhere (timber-keeps-no-credential). Before the code is
//! handed an apply, the adapter reads the verified version's index, writes
//! its files and its notes, refused where they are not UTF-8, and finds
//! each output `files` names among its files
//! (a-reconciler-verifies-before-every-apply,
//! a-versions-notes-are-rendered-by-the-version-rules-tool).
//!
//! Apply runs these steps, and stops at the first that fails, answering
//! it:
//!
//! 1. For a draft table the version's major version tag, `v` and its
//!    major number, the version refused where it is no semantic version;
//!    the verified index refused where it names another publishing
//!    repository than the checkout's, or none, or no revision
//!    (an-artifacts-name-points-at-its-versions-index).
//! 2. The file of each output `files` names, read from the version's
//!    files, and the digest of its bytes; and beside each its checksum
//!    file, `<file>.sha256`, the line that `shasum -a 256` prints of those
//!    bytes, written into a folder of the apply's own. For a table that sets
//!    `proof = true`, last, the version's proof in the same folder,
//!    [`PROOF`], with every move of the channel, so a reader who took any
//!    earlier version finds the move that they took, and with the kinds of
//!    record that the guide lists and no other. No report is among them, so
//!    the report that an apply signs changes no byte of it. Nothing has
//!    reached GitHub yet.
//! 3. The tag the version was claimed under, read on GitHub and peeled
//!    to its commit; the version refused where GitHub holds no such tag,
//!    or holds it at another revision than the index's
//!    (the-version-is-derived-and-claimed-before-anything-is-packed,
//!    a-github-release-is-made-only-for-its-versions-tag).
//! 4. The tag's release, a draft or published.
//! 5. Where there is none, a draft made of the tag, titled by it, its
//!    text the notes.
//! 6. Each named asset and each one's checksum file that the release holds
//!    in no uploaded asset of its name with its bytes' digest uploaded, in
//!    one run, and the proof as they are; none where every one is held, and
//!    none removed. An immutable release takes no new file: its proof stays as
//!    it is, and the apply says so. To a release that a person published from
//!    a draft table's draft, nothing but the proof is uploaded.
//! 7. For a table without `draft`, the release published last, not a
//!    prerelease, marked latest, titled by its tag and its text the notes.
//!    For a table that sets `draft = true`, a draft titled by its tag and
//!    its text the notes, and nothing more of it written: it stays a
//!    draft for a maintainer to publish. One that a maintainer published
//!    stays as they left it
//!    (a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft).
//! 8. For a table that sets `draft = true`, `v<major>` read on GitHub and,
//!    where it names another object than the index's revision or none,
//!    set to the revision in one call from the object read, so GitHub
//!    refuses it where the tag moved since; that refusal is the answer,
//!    and no second move runs
//!    (a-name-moves-only-from-the-digest-it-is-expected-at). It is set
//!    last, so an apply that stops before leaves it where it was, and
//!    current reads no version whose release is unfinished.
//!
//! For a version that runs already, a table that sets `proof = true` has
//! steps 1 to 4 for the proof alone, which is uploaded where the release
//! lacks its bytes, and nothing else is written.
//!
//! No step makes, moves or deletes a version's tag. A draft table's apply
//! makes or moves `v<major>` alone, and no other major's
//! (a-github-release-is-made-only-for-its-versions-tag).
//!
//! For a table without `draft`, current and report read the release GitHub
//! marks latest, and answer the index the record of the installation's
//! component's version of its tag names, read in the store the record
//! names, or, where no record names it, the index the bound store resolves
//! the tag to (a-published-version-stays-where-it-was-published), and
//! report when GitHub says it was last updated; they answer absent where
//! GitHub lists no published release, unread where it marks none of them
//! latest, or where its tag names no version of the
//! component, and never guess.
//!
//! For a table that sets `draft = true`, current reads the repository's
//! tags and takes the highest major version tag, `v0` or `v` and a number
//! with no leading zero, and answers the index of the one version of the
//! component tagged at its commit whose index names that commit and that
//! major, each version found by its record as the latest release's is.
//! It answers absent where GitHub lists no major version tag, unread where
//! no such version is tagged there, a tag made by hand, and where several
//! are, naming each, and never guesses: what GitHub holds is the marker,
//! and timber keeps none of its own
//! (a-github-release-target-runs-gh-with-a-token-read-at-use). report
//! answers the same index, and when GitHub says that version's release,
//! a draft or published, was last updated, read from the list of the
//! repository's releases, since GitHub finds no draft by its tag; it is
//! unread where the tag has no release, or GitHub answers no time.
//!
//! desired answers the head the core hands it, and is the adapter's.

mod gh;
#[cfg(test)]
mod scripted;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use timber_core::stored;
use timber_seams::{
    canonical, Digest, Held, IndexMeta, Manifest, OutputName, RepositoryName, Revision, Running,
    SeamError, SeamResult, Source, Verified, Why,
};

use super::adapter::code::{Applied, Code, Declared, Handed, Role};
use super::adapter::definition::{Kind, Typed};
use super::adapter::proof::published;
use super::adapter::table::{Named, Table};
use super::nothing_live;
use gh::{Asset, At, Backend, Gh, Latest, Release, HOST};

/// The name of the code, and of timber's own definition that names it,
/// which an installation's `target` table names.
pub const PROFILE: &str = "github_release";

/// What the `github_release` code asks of its definition: each run that
/// reaches GitHub, by its role, the placeholders the code fills there, and
/// the settings it reads. The reads of a tag, of the latest release, of
/// every release and of every tag run outside an apply too; the rest, in
/// an apply alone, may name the version (timber-meets-each-system-through-an-adapter).
pub const DECLARED: Declared = Declared {
    name: PROFILE,
    roles: &[
        role("tag", &["ref"], &[], false),
        role("tag_object", &["object"], &[], false),
        role("latest", &[], &[], false),
        role("releases", &[], &[], false),
        role("tags", &[], &[], false),
        seen_by_an_apply("release", &[]),
        role("create", &[], &[], true),
        role("publish", &[], &[], true),
        role("write", &[], &[], true),
        role("upload", &["lacking"], &["lacking"], true),
        seen_by_an_apply("reference", &["major"]),
        role(
            "set",
            &["major", "repository_id", "before", "after"],
            &[],
            true,
        ),
    ],
    settings: &[
        ("files", Kind::Outputs),
        ("draft", Kind::Boolean),
        ("proof", Kind::Boolean),
    ],
    make: code,
};

/// A role of [`DECLARED`].
const fn role(
    name: &'static str,
    fills: &'static [&'static str],
    lists: &'static [&'static str],
    applies: bool,
) -> Role {
    Role {
        name,
        fills,
        lists,
        applies,
        writes: applies,
    }
}

/// A role of [`DECLARED`] that an apply alone runs, to see what is there.
const fn seen_by_an_apply(name: &'static str, fills: &'static [&'static str]) -> Role {
    Role {
        writes: false,
        ..role(name, fills, &[], true)
    }
}

/// The `github_release` code, as timber holds it, reaching GitHub through
/// its definition's runs of `gh`.
fn code() -> Box<dyn Code> {
    Box::new(GithubRelease::new())
}

/// The state GitHub answers an asset in once its bytes are all there.
const UPLOADED: &str = "uploaded";

/// What a checksum file's name has after the name of the file that it is of.
const CHECKSUM: &str = ".sha256";

/// The name of the asset that holds the version's proof
/// (a-github-release-is-made-only-for-its-versions-tag).
pub const PROOF: &str = "timber-proof.json";

/// The name of the checksum file of the file `name`.
fn checksum_name(name: &str) -> String {
    format!("{name}{CHECKSUM}")
}

/// The `github_release` code: the reconcile of a version's release, over
/// GitHub as its [`Backend`] asks it.
pub struct GithubRelease {
    backend: Box<dyn Backend>,
}

impl Default for GithubRelease {
    fn default() -> Self {
        GithubRelease::new()
    }
}

/// One thing that the release carries: its name on the release, which is
/// its file's too, since `gh` uploads a file under its own name; the path of
/// its bytes; and their digest.
struct Attachment {
    name: String,
    file: PathBuf,
    digest: Digest,
}

impl Attachment {
    /// The file `name` in `folder`, its bytes read for their digest;
    /// unreadable naming both where it cannot be read.
    fn read(source: &Source, folder: &Path, name: &str) -> SeamResult<Attachment> {
        let file = folder.join(name);
        let bytes = fs::read(&file).map_err(|e| {
            SeamError::unreadable(
                source,
                format!("the file {name} of the release at {}", file.display()),
                Some(e.to_string()),
            )
        })?;
        Ok(Attachment {
            name: name.to_string(),
            digest: Digest::of(&bytes),
            file,
        })
    }

    /// This one's checksum file, written into `folder` under this one's
    /// name with [`CHECKSUM`] after it: the line that `shasum -a 256` prints
    /// of the bytes; unreadable naming the file where it cannot be written.
    fn checksum(&self, source: &Source, folder: &Path) -> SeamResult<Attachment> {
        let name = checksum_name(&self.name);
        let file = folder.join(&name);
        let line = format!("{}  {}\n", self.digest.hex(), self.name);
        fs::write(&file, &line).map_err(|e| {
            SeamError::unreadable(
                source,
                format!(
                    "the checksum file {name} of the release at {}",
                    file.display()
                ),
                Some(e.to_string()),
            )
        })?;
        Ok(Attachment {
            name,
            digest: Digest::of(line.as_bytes()),
            file,
        })
    }

    /// The proof of `version` as everybody may read it ([`published`]), written
    /// into `folder` as [`PROOF`]; unreadable naming the proof where it is not whole
    /// or cannot be written. Its records carry their own signatures, so it has
    /// no checksum file.
    fn proof(source: &Source, folder: &Path, version: &Verified) -> SeamResult<Attachment> {
        let bytes = canonical(&published(version, source)?);
        let file = folder.join(PROOF);
        fs::write(&file, &bytes).map_err(|e| {
            SeamError::unreadable(
                source,
                format!(
                    "the proof {PROOF} of version {} at {}",
                    version.version(),
                    file.display()
                ),
                Some(e.to_string()),
            )
        })?;
        Ok(Attachment {
            name: PROOF.to_string(),
            digest: Digest::of(&bytes),
            file,
        })
    }

    /// Whether the release holds this among `assets`, uploaded under its
    /// name with its bytes' digest.
    fn held(&self, assets: &[Asset]) -> bool {
        assets.iter().any(|asset| {
            asset.name == self.name
                && asset.state == UPLOADED
                && asset.digest.as_ref() == Some(&self.digest)
        })
    }
}

/// What an installation's table gives the code: the outputs its release
/// carries as its assets, whether it is a GitHub Action's release, and whether
/// it carries the version's proof.
struct Settings {
    files: Vec<OutputName>,
    draft: bool,
    proof: bool,
}

impl GithubRelease {
    /// The code reaching GitHub through its definition's runs of `gh`.
    pub fn new() -> GithubRelease {
        GithubRelease {
            backend: Box::new(Gh),
        }
    }

    /// The code reaching GitHub through `backend`, as a test's scripted
    /// GitHub answers.
    #[cfg(test)]
    fn with_backend(backend: Box<dyn Backend>) -> GithubRelease {
        GithubRelease { backend }
    }

    /// `files`, `draft` and `proof` as the adapter read the table, of the kinds
    /// the code declares, which the one reader checked its definition
    /// against; unreadable where `files` names both an output and the name
    /// of its checksum file, since the release would hold two assets of one
    /// name, and where it names the proof's.
    fn settings(handed: &Handed<'_>) -> SeamResult<Settings> {
        let settings = &handed.table.settings;
        let of = |key: &str| settings.get(key);
        match (of("files"), of("draft"), of("proof")) {
            (
                Some(Typed::Outputs(files)),
                Some(Typed::Boolean(draft)),
                Some(Typed::Boolean(proof)),
            ) => {
                GithubRelease::unclashing(handed, files)?;
                Ok(Settings {
                    files: files.clone(),
                    draft: *draft,
                    proof: *proof,
                })
            }
            _ => Err(SeamError::unreadable(
                handed.source,
                format!("the {PROFILE} table of {}", Named(handed.installation)),
                Some(format!(
                    "the {PROFILE} code reads files, a list of outputs, and draft and proof, \
                     each a boolean, and the table gives no such three"
                )),
            )),
        }
    }

    /// Unreadable naming `files` and both names where `files` names an
    /// output and that output's name with [`CHECKSUM`] after it, and naming
    /// `files` and [`PROOF`] where it names that.
    fn unclashing(handed: &Handed<'_>, files: &[OutputName]) -> SeamResult<()> {
        let unreadable = |said: String| {
            SeamError::unreadable(
                handed.source,
                format!("setting files of {}", Named(handed.installation)),
                Some(said),
            )
        };
        for file in files {
            if file.as_str() == PROOF {
                return Err(unreadable(format!(
                    "files names {PROOF}, the name of the version's proof on a release; give \
                     that output another name, or take it out of files"
                )));
            }
            let checksum = checksum_name(file.as_str());
            if files.iter().any(|other| other.as_str() == checksum) {
                return Err(unreadable(format!(
                    "files names both {file} and {checksum}, and timber attaches the \
                     checksum file of {file} as {checksum}, so the release would hold two \
                     assets of that name; take {checksum} out of files"
                )));
            }
        }
        Ok(())
    }

    /// Refused, by the adapter, for `said`.
    fn refused(handed: &Handed<'_>, said: String) -> SeamError {
        SeamError::refused(handed.source, Why::Said, Some(said))
    }

    /// Unread naming what `installation` runs, for `said`.
    fn unread(handed: &Handed<'_>, said: String) -> SeamError {
        SeamError::unreadable(
            handed.source,
            format!("what {} runs", Named(handed.installation)),
            Some(said),
        )
    }

    /// Where the operation reaches GitHub.
    fn at<'a>(handed: &'a Handed<'a>) -> At<'a> {
        At {
            repository: handed.repository,
            roles: &handed.roles,
        }
    }

    /// For a draft table, the highest major version tag GitHub holds in
    /// the checkout's repository, and the index of the one version of the
    /// installation's component tagged at its commit whose index names
    /// that commit and that major, with that version's tag; absent where
    /// GitHub lists the tags and no major version tag is among them, since an
    /// apply makes that one; unread naming why where no such version
    /// is tagged there, and where several are, naming each
    /// (a-github-release-target-runs-gh-with-a-token-read-at-use).
    fn majored(&self, handed: &Handed<'_>) -> SeamResult<(Digest, String)> {
        let at = GithubRelease::at(handed);
        let repository = at.repository;
        let tags = self.backend.tags(&at)?;
        let highest = tags
            .iter()
            .filter_map(|tagged| major_number(&tagged.name).map(|number| (number, tagged)))
            .max_by_key(|(number, _)| *number);
        let Some((number, major)) = highest else {
            return Err(nothing_live(handed.source, handed.installation));
        };
        let Some(commit) = &major.commit else {
            return Err(GithubRelease::unread(
                handed,
                format!(
                    "{HOST}/{repository} holds the major version tag {} at no commit",
                    major.name
                ),
            ));
        };
        let component = handed.installation.channel.component_name();
        let mut kept: Vec<(Digest, String)> = Vec::new();
        let at_commit = tags
            .iter()
            .filter(|tagged| tagged.name != major.name && tagged.commit.as_ref() == Some(commit));
        for candidate in at_commit {
            let found = match stored::of_tag_in(handed.reach, &component, &candidate.name) {
                Ok(found) => found,
                Err(SeamError::Absent(_)) => continue,
                Err(not) => return Err(not),
            };
            let digest = found.index.clone();
            let held = found.store().read(&digest).map_err(|not| match not {
                not @ SeamError::Absent(_) if found.recorded() => {
                    GithubRelease::unread(handed, not.to_string())
                }
                not => not,
            })?;
            let Held::Manifest(Manifest::Index(meta)) = held else {
                continue;
            };
            let of_major = semver::Version::parse(meta.version().as_str())
                .is_ok_and(|version| version.major == number);
            if meta.revision() == Some(commit) && of_major {
                kept.push((digest, candidate.name.clone()));
            }
        }
        match kept.len() {
            1 => Ok(kept.remove(0)),
            0 => Err(GithubRelease::unread(
                handed,
                format!(
                    "{HOST}/{repository} holds the major version tag {} at {commit}, where no \
                     version {number} of {component} that the drive store records or the store \
                     holds is tagged: a tag made by hand, or another component's",
                    major.name
                ),
            )),
            _ => Err(GithubRelease::unread(
                handed,
                format!(
                    "{HOST}/{repository} holds the major version tag {} at {commit}, where \
                     several versions {number} of {component} are tagged, {}, so which one \
                     runs is not known",
                    major.name,
                    kept.iter()
                        .map(|(_, tag)| tag.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )),
        }
    }

    /// When GitHub says the release of `tag` was last updated, a draft or
    /// published, read from the list of the repository's releases, since
    /// GitHub finds no draft by its tag; unread naming the tag where it has
    /// no release, and where GitHub answers no time.
    fn updated(&self, handed: &Handed<'_>, tag: &str) -> SeamResult<String> {
        let at = GithubRelease::at(handed);
        let when = |said: String| {
            SeamError::unreadable(
                handed.source,
                format!("when {} converged", Named(handed.installation)),
                Some(said),
            )
        };
        let releases = self.backend.releases(&at)?;
        let Some(release) = releases.into_iter().find(|release| release.tag == tag) else {
            return Err(when(format!(
                "{HOST}/{} holds no release of the tag {tag}, whose version its highest major \
                 version tag names",
                at.repository
            )));
        };
        release.updated_at.ok_or_else(|| {
            when(format!(
                "GitHub answered the release of the tag {tag} with no updated_at, so when it was \
                 last written is not known"
            ))
        })
    }

    /// The release GitHub marks latest in the checkout's repository, and
    /// the index the record of the installation's component's version of
    /// its tag names, read in the store the record names, or the bound
    /// store's where no record names it ([`stored::of_tag_in`]); absent where
    /// GitHub lists the repository's releases and none is published; unread
    /// naming why where it marks none of those published latest, where the recorded store
    /// serves no such index, in its words, where its tag names no version
    /// of the component, and where GitHub
    /// holds the tag at no commit or at another than the index names,
    /// since the index is answered only once GitHub's tag is read and
    /// peeled (a-github-release-is-made-only-for-its-versions-tag).
    fn running(&self, handed: &Handed<'_>) -> SeamResult<(Digest, Latest)> {
        let at = GithubRelease::at(handed);
        let repository = at.repository;
        let unread = |said: String| GithubRelease::unread(handed, said);
        let Some(latest) = self.backend.latest(&at)? else {
            // GitHub's 404 is also its answer to a key that may not see the
            // repository, so only a list that it gives says that none is there.
            let releases = self.backend.releases(&at)?;
            if releases.iter().all(|release| release.draft) {
                return Err(nothing_live(handed.source, handed.installation));
            }
            return Err(unread(format!(
                "{HOST}/{repository} marks no release latest, and holds published ones"
            )));
        };
        let component = handed.installation.channel.component_name();
        let found = match stored::of_tag_in(handed.reach, &component, &latest.tag) {
            Ok(found) => found,
            Err(SeamError::Absent(_)) => {
                return Err(unread(format!(
                    "the release {HOST}/{repository} marks latest is of the tag {}, which names \
                     no version of {component} that the drive store records or the store \
                     holds: a release made by hand, or another component's",
                    latest.tag
                )))
            }
            Err(not) => return Err(not),
        };
        let digest = found.index.clone();
        let held = found.store().read(&digest).map_err(|not| match not {
            not @ SeamError::Absent(_) if found.recorded() => unread(not.to_string()),
            not => not,
        })?;
        let revision = match held {
            Held::Manifest(Manifest::Index(meta)) => meta.revision().cloned(),
            _ => None,
        };
        let Some(revision) = revision else {
            return Err(unread(format!(
                "the store resolves the tag {} of the release {HOST}/{repository} marks latest \
                 to {digest}, which is no index naming a revision, so the tag cannot be checked \
                 against it on GitHub",
                latest.tag
            )));
        };
        match self.backend.tag(&at, &latest.tag)? {
            Some(held) if held == revision => Ok((digest, latest)),
            Some(held) => Err(unread(format!(
                "{HOST}/{repository} holds the tag {} of its latest release at {held}, and the \
                 index the store resolves the tag to names the revision {revision}",
                latest.tag
            ))),
            None => Err(unread(format!(
                "{HOST}/{repository} holds no tag {}, which its latest release is of",
                latest.tag
            ))),
        }
    }

    /// The revision `index`, the index of `version`, names; refused where
    /// it names another publishing repository than the checkout's, or
    /// none, or no revision, since the release goes where the publish
    /// pushed the tag (an-artifacts-name-points-at-its-versions-index).
    fn revision(
        handed: &Handed<'_>,
        index: &IndexMeta,
        version: &Verified,
    ) -> SeamResult<Revision> {
        let repository: &RepositoryName = handed.repository;
        let (digest, number) = (version.index(), version.version());
        match index.repository() {
            Some(named) if named == repository => {}
            Some(named) => {
                return Err(GithubRelease::refused(
                    handed,
                    format!(
                        "the index {digest} of version {number} names the publishing repository \
                         {named}, and this checkout is of {repository}, whose releases the \
                         {PROFILE} adapter makes"
                    ),
                ))
            }
            None => {
                return Err(GithubRelease::refused(
                    handed,
                    format!(
                        "the index {digest} of version {number} names no publishing repository, \
                         and the release is made in this checkout's, {repository}"
                    ),
                ))
            }
        }
        index.revision().cloned().ok_or_else(|| {
            GithubRelease::refused(
                handed,
                format!(
                    "the index {digest} of version {number} names no revision, so the tag {} \
                     cannot be checked against it on GitHub",
                    version.tag()
                ),
            )
        })
    }

    /// The folder that an apply of `version` writes its checksum files and its
    /// proof into, removed when it is dropped; unreadable naming them where it
    /// cannot be made.
    fn written_folder(handed: &Handed<'_>, version: &Verified) -> SeamResult<TempDir> {
        tempfile::Builder::new()
            .prefix("timber-release-")
            .tempdir()
            .map_err(|e| {
                SeamError::unreadable(
                    handed.source,
                    format!(
                        "the checksum files and the proof of version {}",
                        version.version()
                    ),
                    Some(e.to_string()),
                )
            })
    }

    /// Each of `attachments` that `held`, the assets of `tag`'s release,
    /// lacks, uploaded in one run; nothing run where it holds every one, and
    /// no asset removed.
    fn attach(
        &self,
        at: &At<'_>,
        tag: &str,
        held: &[Asset],
        attachments: &[Attachment],
    ) -> SeamResult<()> {
        let lacking: Vec<&Path> = attachments
            .iter()
            .filter(|attachment| !attachment.held(held))
            .map(|attachment| attachment.file.as_path())
            .collect();
        if lacking.is_empty() {
            return Ok(());
        }
        self.backend.upload(at, tag, &lacking)
    }

    /// What an apply says where `release`, `tag`'s, takes no new file and lacks
    /// the bytes of `proof`: that its proof is an earlier one, or that it has
    /// none. None where it takes the file or holds it. GitHub's digest tells no
    /// older move from an older record, so the words name both.
    fn unproven(
        at: &At<'_>,
        tag: &str,
        release: &Release,
        proof: Option<&Attachment>,
    ) -> Option<String> {
        let proof = proof.filter(|proof| release.immutable && !proof.held(&release.assets))?;
        let named = format!("the release {tag} of {HOST}/{} is immutable", at.repository);
        let holds = |asset: &Asset| asset.name == proof.name && asset.state == UPLOADED;
        Some(match release.assets.iter().any(holds) {
            true => format!(
                "{named}, so it keeps the {PROOF} that it has: that proof ends before the \
                 channel's last move, or lacks a newer record"
            ),
            false => format!("{named} and has no {PROOF}, so it carries no proof of the version"),
        })
    }

    /// `v<major>`, the major version tag of `version`: `v` and its major
    /// number, whatever the component's prefix, as an Action's callers
    /// name it; refused where the version is no semantic version.
    fn major(handed: &Handed<'_>, version: &Verified) -> SeamResult<String> {
        let number = version.version();
        semver::Version::parse(number.as_str())
            .map(|parsed| format!("v{}", parsed.major))
            .map_err(|e| {
                GithubRelease::refused(
                    handed,
                    format!(
                        "version {number} is no semantic version, so the major version tag a \
                         {PROFILE} table with draft = true sets cannot be named: {e}"
                    ),
                )
            })
    }

    /// `major` set to `revision` where GitHub holds it at another object or
    /// none, in one call from the object read; nothing run where it names
    /// `revision` already (a-name-moves-only-from-the-digest-it-is-expected-at).
    fn set_major(&self, at: &At<'_>, major: &str, revision: &Revision) -> SeamResult<()> {
        let read = self.backend.reference(at, major)?;
        if read.oid.as_ref() == Some(revision) {
            return Ok(());
        }
        self.backend.set(at, &read, major, revision)
    }

    /// The version refused where GitHub holds its tag at no commit or at
    /// another than `revision`, the index's, naming the tag and each
    /// revision
    /// (the-version-is-derived-and-claimed-before-anything-is-packed,
    /// a-github-release-is-made-only-for-its-versions-tag).
    fn tagged(
        &self,
        handed: &Handed<'_>,
        version: &Verified,
        revision: &Revision,
    ) -> SeamResult<()> {
        let at = GithubRelease::at(handed);
        let (tag, repository) = (version.tag(), at.repository);
        match self.backend.tag(&at, tag)? {
            None => Err(GithubRelease::refused(
                handed,
                format!(
                    "{HOST}/{repository} holds no tag {tag}, which version {} was claimed under, \
                     and a release is made only on the tag GitHub holds at the version's revision",
                    version.version()
                ),
            )),
            Some(held) if held != *revision => Err(GithubRelease::refused(
                handed,
                format!(
                    "{HOST}/{repository} holds the tag {tag} at {held}, and the index of version \
                     {} names the revision {revision}",
                    version.version()
                ),
            )),
            Some(_) => Ok(()),
        }
    }
}

impl Code for GithubRelease {
    /// The index of the version the release GitHub marks latest is of; for
    /// a draft table, of the version its highest major version tag names.
    fn current(&self, handed: &Handed<'_>) -> SeamResult<Digest> {
        if GithubRelease::settings(handed)?.draft {
            return self.majored(handed).map(|(index, _)| index);
        }
        self.running(handed).map(|(index, _)| index)
    }

    /// The index of the version the release GitHub marks latest is of, and
    /// when GitHub says that release was last updated; for a draft table,
    /// of the version its highest major version tag names, and when GitHub
    /// says that version's release was last updated.
    fn report(&self, handed: &Handed<'_>) -> SeamResult<Running> {
        if GithubRelease::settings(handed)?.draft {
            let (digest, tag) = self.majored(handed)?;
            let converged_at = self.updated(handed, &tag)?;
            return Ok(Running {
                digest,
                converged_at,
                note: None,
            });
        }
        let (digest, latest) = self.running(handed)?;
        let converged_at = latest.updated_at.ok_or_else(|| {
            SeamError::unreadable(
                handed.source,
                format!("when {} converged", Named(handed.installation)),
                Some(format!(
                    "GitHub answered the latest release, of the tag {}, with no updated_at, so \
                     when it was last written is not known",
                    latest.tag
                )),
            )
        })?;
        Ok(Running {
            digest,
            converged_at,
            note: None,
        })
    }

    /// The version's release made or updated on its tag, a draft until its
    /// assets are attached, and published last, marked latest; for a draft
    /// table, left a draft with its title and text written, or as the person
    /// who published it left it, and `v<major>` set to the version's revision
    /// last. It says where an immutable release lacks the version's proof.
    fn apply(&self, handed: &Handed<'_>, applied: &Applied<'_>) -> SeamResult<Option<String>> {
        let version = applied.version;
        let settings = GithubRelease::settings(handed)?;
        let major = settings
            .draft
            .then(|| GithubRelease::major(handed, version))
            .transpose()?;
        let revision = GithubRelease::revision(handed, applied.index, version)?;
        // Not the folder of the version's files, where an output that the
        // table does not name may have a checksum file's name.
        let written = GithubRelease::written_folder(handed, version)?;
        let mut attachments = Vec::new();
        for output in &settings.files {
            // The adapter wrote each output's file under the output's name.
            let file = Attachment::read(handed.source, applied.files, output.as_str())?;
            let checksum = file.checksum(handed.source, written.path())?;
            attachments.extend([file, checksum]);
        }
        let proof = settings
            .proof
            .then(|| Attachment::proof(handed.source, written.path(), version))
            .transpose()?;
        let at = GithubRelease::at(handed);
        self.tagged(handed, version, &revision)?;
        let tag = version.tag();
        let release = match self.backend.release(&at, tag)? {
            Some(release) => release,
            None => {
                self.backend.create(&at, tag)?;
                Release {
                    draft: true,
                    immutable: false,
                    assets: Vec::new(),
                }
            }
        };
        let undone = GithubRelease::unproven(&at, tag, &release, proof.as_ref());
        // A person listed this Action's release, so it stays as they left it
        // (a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft).
        let listed = settings.draft && !release.draft;
        if listed {
            attachments.clear();
        }
        attachments.extend(proof.filter(|_| undone.is_none()));
        self.attach(&at, tag, &release.assets, &attachments)?;
        let Some(major) = major else {
            self.backend.publish(&at, tag)?;
            return Ok(undone);
        };
        if !listed {
            self.backend.write(&at, tag)?;
        }
        self.set_major(&at, &major, &revision)?;
        Ok(undone)
    }

    /// Where the table sets `proof = true`.
    fn keeps(&self, table: &Table) -> bool {
        table.settings.get("proof") == Some(&Typed::Boolean(true))
    }

    /// The version's proof uploaded to the release of its tag where it lacks
    /// these bytes, and nothing else of it written; it says where an immutable
    /// release lacks them. A tag with no release has none to keep it in, which
    /// report answers.
    fn keep(&self, handed: &Handed<'_>, applied: &Applied<'_>) -> SeamResult<Option<String>> {
        let version = applied.version;
        GithubRelease::settings(handed)?;
        let revision = GithubRelease::revision(handed, applied.index, version)?;
        let written = GithubRelease::written_folder(handed, version)?;
        let proof = Attachment::proof(handed.source, written.path(), version)?;
        let at = GithubRelease::at(handed);
        self.tagged(handed, version, &revision)?;
        let tag = version.tag();
        let Some(release) = self.backend.release(&at, tag)? else {
            return Ok(None);
        };
        let undone = GithubRelease::unproven(&at, tag, &release, Some(&proof));
        if undone.is_none() {
            self.attach(&at, tag, &release.assets, &[proof])?;
        }
        Ok(undone)
    }
}

/// The source the code's answers name where timber's own definition is
/// bound: the target seam and `github_release`.
pub fn source() -> Source {
    Source::new(timber_seams::Seam::Target, PROFILE)
}

/// The number a major version tag names: `v0`, or `v` and a number with
/// no leading zero, as an Action's callers write `@v1`; none for any other
/// name.
fn major_number(name: &str) -> Option<u64> {
    let digits = name.strip_prefix('v')?;
    let plain = !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'));
    plain.then(|| digits.parse().ok()).flatten()
}
