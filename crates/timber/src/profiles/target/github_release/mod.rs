//! The GitHub release target, bound as `github_release`: the GitHub
//! release of a version's tag made or updated in the checkout's repository
//! on github.com, the version's notes as its text and the outputs its
//! table names as its assets, from the host that holds a token that may
//! write the repository's releases.
//!
//! An installation names it in its `target` table, which names the host's
//! credential, the component's outputs the release carries and, for a
//! GitHub Action's release, `draft = true`, and nothing else
//! (timber-keeps-no-credential):
//!
//! ```toml
//! [installations.flume.github]
//! channel = "stable"
//! target.github_release = { credential = "flume-releases", assets = ["flume-x86_64-linux.tar.gz"] }
//! ```
//!
//! The token is the host's: the bindings file's `[credentials]` names the
//! path of the file holding it. `gh` takes a token only in a variable, so
//! the target reads the file when current, apply or report runs, holds
//! the token for that operation alone, and hands it to that operation's
//! runs of `gh` in `GH_TOKEN`, writing it nowhere
//! (timber-keeps-no-credential,
//! a-targets-credential-is-a-file-the-host-names). Every run is given
//! nothing of the host's own `gh` (see [`gh`]).
//!
//! Apply runs these steps, and stops at the first that fails, answering
//! it:
//!
//! 1. The table, and for a draft table the version's major version tag,
//!    `v` and its major number, the version refused where it is no
//!    semantic version; the verified version's index, read through the
//!    profile's own store by digest, refused where it names another
//!    publishing repository than the checkout's, or none, or no revision
//!    (an-artifacts-name-points-at-its-versions-index).
//! 2. The version's notes and the file of each output `assets` names, read
//!    by digest through [`file_artifact`]
//!    (a-reconciler-verifies-before-every-apply,
//!    a-versions-notes-are-rendered-by-the-version-rules-tool,
//!    every-act-resolves-a-name-to-a-digest-first); the notes refused
//!    where they are not UTF-8.
//! 3. The token. Nothing has reached GitHub yet.
//! 4. The tag the version was claimed under, read on GitHub and peeled
//!    to its commit; the version refused where GitHub holds no such tag,
//!    or holds it at another revision than the index's
//!    (the-version-is-derived-and-claimed-before-anything-is-packed,
//!    a-github-release-is-made-only-for-its-versions-tag).
//! 5. The tag's release, a draft or published.
//! 6. Where there is none, a draft made of the tag, titled by it, its
//!    text the notes.
//! 7. Each named asset the release holds in no uploaded asset of its
//!    name with its bytes' digest uploaded, in one run; none where every
//!    one is held, and none removed.
//! 8. For a table without `draft`, the release published last, not a
//!    prerelease, marked latest, titled by its tag and its text the notes.
//!    For a table that sets `draft = true`, the release titled by its tag
//!    and its text the notes, and nothing more of it written: it stays a
//!    draft for a maintainer to publish, or stays as the maintainer who
//!    published it left it
//!    (a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft).
//! 9. For a table that sets `draft = true`, `v<major>` read on GitHub and,
//!    where it names another object than the index's revision or none,
//!    set to the revision in one call from the object read, so GitHub
//!    refuses it where the tag moved since; that refusal is the answer,
//!    and no second move runs
//!    (a-name-moves-only-from-the-digest-it-is-expected-at). It is set
//!    last, so an apply that stops before leaves it where it was, and
//!    current reads no version whose release is unfinished.
//!
//! No step makes, moves or deletes a version's tag. A draft table's apply
//! makes or moves `v<major>` alone, and no other major's
//! (a-github-release-is-made-only-for-its-versions-tag).
//!
//! For a table without `draft`, current and report read the release GitHub
//! marks latest, and answer the index the store resolves the installation's
//! component's version of its tag to, and report when GitHub says it was
//! last updated; they answer unread where GitHub marks none latest, or
//! where its tag names no version of the component, and never guess.
//!
//! For a table that sets `draft = true`, current reads the repository's
//! tags and takes the highest major version tag, `v0` or `v` and a number
//! with no leading zero, and answers the index of the one version of the
//! component tagged at its commit whose index names that commit and that
//! major. It answers unread where GitHub holds no major version tag, where
//! no such version is tagged there, a tag made by hand, and where several
//! are, naming each, and never guesses: what GitHub holds is the marker,
//! and timber keeps none of its own
//! (a-github-release-target-runs-gh-with-a-token-read-at-use). report
//! answers the same index, and when GitHub says that version's release,
//! a draft or published, was last updated, read from the list of the
//! repository's releases, since GitHub finds no draft by its tag; it is
//! unread where the tag has no release, or GitHub answers no time.
//!
//! desired answers the head the core hands it.

mod gh;
#[cfg(test)]
mod scripted;
mod table;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use timber_seams::{
    version_name, CredentialName, Digest, Head, Held, IndexMeta, Installation, Manifest,
    RepositoryName, Revision, Running, Seam, SeamError, SeamResult, Source, Store, Target,
    Verified, Why,
};

use super::adapter::code::{Applied, Code, Declared, Handed, Role};
use super::adapter::definition::Kind;
use super::file_artifact::{self, Words};
use super::token::{self, Credential, Token};
use crate::bindings::Credentials;
use gh::{At, Backend, Gh, Latest, Upload, HOST};
use table::{Named, Table};

/// The profile name an installation's `target` table names this target by.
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
        role("release", &[], &[], true),
        role("create", &[], &[], true),
        role("publish", &[], &[], true),
        role("write", &[], &[], true),
        role("upload", &["lacking"], &["lacking"], true),
        role("reference", &["major"], &[], true),
        role(
            "set",
            &["major", "repository_id", "before", "after"],
            &[],
            true,
        ),
    ],
    settings: &[("assets", Kind::Outputs), ("draft", Kind::Boolean)],
    make: code,
};

/// The `github_release` code, as timber holds it.
fn code() -> Box<dyn Code> {
    Box::new(Unbuilt)
}

/// The `github_release` code before its reconcile reaches GitHub through
/// its definition's runs: every operation is unread, saying so.
struct Unbuilt;

impl Unbuilt {
    fn unread<T>(handed: &Handed<'_>) -> SeamResult<T> {
        Err(SeamError::unreadable(
            handed.source,
            format!("what {} runs", Named(handed.installation)),
            Some("timber's github_release code runs no definition's runs yet".into()),
        ))
    }
}

impl Code for Unbuilt {
    fn current(&self, handed: &Handed<'_>) -> SeamResult<Digest> {
        Unbuilt::unread(handed)
    }

    fn report(&self, handed: &Handed<'_>) -> SeamResult<Running> {
        Unbuilt::unread(handed)
    }

    fn apply(&self, handed: &Handed<'_>, _applied: &Applied<'_>) -> SeamResult<()> {
        Unbuilt::unread(handed)
    }
}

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
    }
}

/// An asset's file, as the family module names one in an answer.
const ASSET: Words = Words {
    file: "asset file",
    carries: "asset",
};

/// A version's notes, as the family module names them in an answer.
const NOTES: Words = Words {
    file: "notes",
    carries: "notes",
};

/// The state GitHub answers an asset in once its bytes are all there.
const UPLOADED: &str = "uploaded";

/// The GitHub release target, reading through a store binding of its
/// own, opened and never made, and running `gh`.
pub struct GithubRelease {
    store: Box<dyn Store>,
    repository: SeamResult<RepositoryName>,
    credentials: Credentials,
    backend: Box<dyn Backend>,
    source: Source,
}

/// One named output's file, read by digest, as an asset of the release.
struct Read {
    output: timber_seams::OutputName,
    bytes: Vec<u8>,
    digest: Digest,
}

impl GithubRelease {
    /// The target reading through `store`, its releases made in
    /// `repository`, the checkout's, with the token of each installation
    /// the file of `credentials` names, and running `gh` as found on
    /// `PATH`.
    pub fn new(
        store: Box<dyn Store>,
        repository: SeamResult<RepositoryName>,
        credentials: &Credentials,
    ) -> GithubRelease {
        GithubRelease::with_program(store, repository, credentials, "gh")
    }

    /// The target as [`GithubRelease::new`] makes it, running `gh` as
    /// `program`.
    pub fn with_program(
        store: Box<dyn Store>,
        repository: SeamResult<RepositoryName>,
        credentials: &Credentials,
        program: impl Into<PathBuf>,
    ) -> GithubRelease {
        GithubRelease::with_backend(
            store,
            repository,
            credentials,
            Box::new(Gh::new(program, &GithubRelease::source())),
        )
    }

    fn with_backend(
        store: Box<dyn Store>,
        repository: SeamResult<RepositoryName>,
        credentials: &Credentials,
        backend: Box<dyn Backend>,
    ) -> GithubRelease {
        GithubRelease {
            store,
            repository,
            credentials: credentials.clone(),
            backend,
            source: GithubRelease::source(),
        }
    }

    /// The target seam and this profile, as every answer names them.
    pub fn source() -> Source {
        Source::new(Seam::Target, PROFILE)
    }

    /// Refused, by this target, for `said`.
    fn refused(&self, said: String) -> SeamError {
        SeamError::refused(&self.source, Why::Said, Some(said))
    }

    /// The token the table's credential names, read through the family's
    /// [`token`] from the file the host's `[credentials]` gives the path
    /// of, at the moment of use, its trailing whitespace trimmed
    /// (timber-keeps-no-credential): unreadable naming the credential and
    /// the bindings file where it names none, the credential and the path
    /// with the operating system's words where the file cannot be read,
    /// and the credential where it holds nothing but whitespace, so
    /// nothing runs.
    fn token(&self, installation: &Installation, table: &Table) -> SeamResult<Token> {
        let hands = format!("the {PROFILE} target hands gh");
        let credential = Credential {
            name: &table.credential,
            of: &Named(installation),
            hands: &hands,
        };
        let path = token::path(&self.credentials, &credential, &self.source)?;
        token::read(path, &credential, &self.source)
    }

    /// The table, the checkout's repository and the token, which current
    /// and report read before anything reaches GitHub.
    fn opened(&self, installation: &Installation) -> SeamResult<(Table, RepositoryName, Token)> {
        let table = Table::read(installation, &self.source)?;
        let repository = self.repository.clone()?;
        let token = self.token(installation, &table)?;
        Ok((table, repository, token))
    }

    /// Unread naming what `installation` runs, for `said`.
    fn unread(&self, installation: &Installation, said: String) -> SeamError {
        SeamError::unreadable(
            &self.source,
            format!("what {} runs", Named(installation)),
            Some(said),
        )
    }

    /// For a draft table, the highest major version tag GitHub holds in
    /// the checkout's repository, and the index of the one version of the
    /// installation's component tagged at its commit whose index names
    /// that commit and that major, with that version's tag; unread naming
    /// why where GitHub holds no major version tag, where no such version
    /// is tagged there, and where several are, naming each
    /// (a-github-release-target-runs-gh-with-a-token-read-at-use).
    fn majored(&self, installation: &Installation, at: &At<'_>) -> SeamResult<(Digest, String)> {
        let repository = at.repository;
        let tags = self.backend.tags(at)?;
        let highest = tags
            .iter()
            .filter_map(|tagged| major_number(&tagged.name).map(|number| (number, tagged)))
            .max_by_key(|(number, _)| *number);
        let Some((number, major)) = highest else {
            return Err(self.unread(
                installation,
                format!(
                    "{HOST}/{repository} holds no major version tag, v and a number, so no \
                     version of an Action's release is named there"
                ),
            ));
        };
        let Some(commit) = &major.commit else {
            return Err(self.unread(
                installation,
                format!(
                    "{HOST}/{repository} holds the major version tag {} at no commit",
                    major.name
                ),
            ));
        };
        let component = installation.channel.component_name();
        let mut kept: Vec<(Digest, String)> = Vec::new();
        let at_commit = tags
            .iter()
            .filter(|tagged| tagged.name != major.name && tagged.commit.as_ref() == Some(commit));
        for candidate in at_commit {
            let digest = match self
                .store
                .resolve(&version_name(&component, &candidate.name))
            {
                Ok(digest) => digest,
                Err(SeamError::Absent(_)) => continue,
                Err(not) => return Err(not),
            };
            let Held::Manifest(Manifest::Index(meta)) = self.store.read(&digest)? else {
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
            0 => Err(self.unread(
                installation,
                format!(
                    "{HOST}/{repository} holds the major version tag {} at {commit}, where no \
                     version {number} of {component} the store holds is tagged: a tag made by \
                     hand, or another component's",
                    major.name
                ),
            )),
            _ => Err(self.unread(
                installation,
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
    fn updated(&self, installation: &Installation, at: &At<'_>, tag: &str) -> SeamResult<String> {
        let when = |said: String| {
            SeamError::unreadable(
                &self.source,
                format!("when {} converged", Named(installation)),
                Some(said),
            )
        };
        let releases = self.backend.releases(at)?;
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
    /// the index the store resolves the installation's component's version
    /// of its tag to; unread naming why where GitHub marks none latest,
    /// where its tag names no version of the component, and where GitHub
    /// holds the tag at no commit or at another than the index names,
    /// since the index is answered only once GitHub's tag is read and
    /// peeled (a-github-release-is-made-only-for-its-versions-tag).
    fn running(&self, installation: &Installation, at: &At<'_>) -> SeamResult<(Digest, Latest)> {
        let repository = at.repository;
        let unread = |said: String| self.unread(installation, said);
        let Some(latest) = self.backend.latest(at)? else {
            return Err(unread(format!(
                "{HOST}/{repository} marks no release latest, so no version is released there"
            )));
        };
        let component = installation.channel.component_name();
        let name = version_name(&component, &latest.tag);
        let digest = match self.store.resolve(&name) {
            Ok(digest) => digest,
            Err(SeamError::Absent(_)) => {
                return Err(unread(format!(
                    "the release {HOST}/{repository} marks latest is of the tag {}, which names \
                     no version of {component} in the store: a release made by hand, or another \
                     component's",
                    latest.tag
                )))
            }
            Err(not) => return Err(not),
        };
        let revision = match self.store.read(&digest)? {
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
        match self.backend.tag(at, &latest.tag)? {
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

    /// The index of `version` read by digest, and the revision it names;
    /// refused where it names another publishing repository than the
    /// checkout's, `repository`, or none, or no revision, since the
    /// release goes where the publish pushed the tag
    /// (an-artifacts-name-points-at-its-versions-index).
    fn index(
        &self,
        repository: &RepositoryName,
        version: &Verified,
    ) -> SeamResult<(IndexMeta, Revision)> {
        let index = file_artifact::index(self.store.as_ref(), version, &self.source)?;
        let (digest, number) = (version.index(), version.version());
        match index.repository() {
            Some(named) if named == repository => {}
            Some(named) => {
                return Err(self.refused(format!(
                    "the index {digest} of version {number} names the publishing repository \
                     {named}, and this checkout is of {repository}, whose releases the \
                     {PROFILE} target makes"
                )))
            }
            None => {
                return Err(self.refused(format!(
                    "the index {digest} of version {number} names no publishing repository, and \
                     the release is made in this checkout's, {repository}"
                )))
            }
        }
        let Some(revision) = index.revision().cloned() else {
            return Err(self.refused(format!(
                "the index {digest} of version {number} names no revision, so the tag {} \
                 cannot be checked against it on GitHub",
                version.tag()
            )));
        };
        Ok((index, revision))
    }

    /// The version's notes, read by digest through the family module and
    /// refused where the index names none or they are not UTF-8
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool).
    fn notes(&self, index: &IndexMeta, version: &Verified) -> SeamResult<String> {
        let artifact = file_artifact::notes_of(index, NOTES, &self.source)?;
        let bytes = file_artifact::bytes(self.store.as_ref(), artifact, NOTES, &self.source)?;
        String::from_utf8(bytes).map_err(|e| {
            self.refused(format!(
                "the notes of version {} are not UTF-8, and a release's text is: {e}",
                version.version()
            ))
        })
    }

    /// The file of each output the table names, read by digest through
    /// the family module (a-reconciler-verifies-before-every-apply,
    /// every-act-resolves-a-name-to-a-digest-first).
    fn assets(&self, index: &IndexMeta, table: &Table) -> SeamResult<Vec<Read>> {
        let mut read = Vec::new();
        for output in &table.assets {
            let artifact = file_artifact::artifact_of(index, output, ASSET, &self.source)?;
            let bytes = file_artifact::bytes(self.store.as_ref(), artifact, ASSET, &self.source)?;
            read.push(Read {
                output: output.clone(),
                digest: Digest::of(&bytes),
                bytes,
            });
        }
        Ok(read)
    }

    /// `v<major>`, the major version tag of `version`: `v` and its major
    /// number, whatever the component's prefix, as an Action's callers
    /// name it; refused where the version is no semantic version.
    fn major(&self, version: &Verified) -> SeamResult<String> {
        let number = version.version();
        semver::Version::parse(number.as_str())
            .map(|parsed| format!("v{}", parsed.major))
            .map_err(|e| {
                self.refused(format!(
                    "version {number} is no semantic version, so the major version tag a \
                     {PROFILE} table with draft = true sets cannot be named: {e}"
                ))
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
    fn tagged(&self, at: &At<'_>, version: &Verified, revision: &Revision) -> SeamResult<()> {
        let (tag, repository) = (version.tag(), at.repository);
        match self.backend.tag(at, tag)? {
            None => Err(self.refused(format!(
                "{HOST}/{repository} holds no tag {tag}, which version {} was claimed under, and \
                 a release is made only on the tag GitHub holds at the version's revision",
                version.version()
            ))),
            Some(held) if held != *revision => Err(self.refused(format!(
                "{HOST}/{repository} holds the tag {tag} at {held}, and the index of version {} \
                 names the revision {revision}",
                version.version()
            ))),
            Some(_) => Ok(()),
        }
    }
}

impl Target for GithubRelease {
    /// The head the core handed, as a target that is pushed to answers it,
    /// once the table is read; no credential is read.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        Table::read(installation, &self.source)?;
        head()
    }

    /// The table's `credential`, read as every other operation reads the
    /// table; no credential is opened.
    fn credentials(&self, installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        let table = Table::read(installation, &self.source)?;
        Ok(vec![CredentialName::new(table.credential)])
    }

    /// The index of the version the release GitHub marks latest is of; for
    /// a draft table, of the version its highest major version tag names.
    fn current(&self, installation: &Installation) -> SeamResult<Digest> {
        let (table, repository, token) = self.opened(installation)?;
        let at = At {
            repository: &repository,
            token: &token,
        };
        if table.draft {
            return self.majored(installation, &at).map(|(index, _)| index);
        }
        self.running(installation, &at).map(|(index, _)| index)
    }

    /// The version's release made or updated on its tag, a draft until its
    /// assets are attached, and published last, marked latest; for a draft
    /// table, left a draft with its title and text written, and
    /// `v<major>` set to the version's revision last.
    fn apply(&self, installation: &Installation, version: &Verified) -> SeamResult<()> {
        let table = Table::read(installation, &self.source)?;
        let major = table.draft.then(|| self.major(version)).transpose()?;
        let repository = self.repository.clone()?;
        let (index, revision) = self.index(&repository, version)?;
        let notes = self.notes(&index, version)?;
        let assets = self.assets(&index, &table)?;
        let token = self.token(installation, &table)?;
        let at = At {
            repository: &repository,
            token: &token,
        };
        self.tagged(&at, version, &revision)?;
        let tag = version.tag();
        let held = match self.backend.release(&at, tag)? {
            Some(release) => release.assets,
            None => {
                self.backend.create(&at, tag, notes.as_bytes())?;
                Vec::new()
            }
        };
        let lacking: Vec<Upload<'_>> = assets
            .iter()
            .filter(|asset| {
                !held.iter().any(|h| {
                    h.name == asset.output.as_str()
                        && h.state == UPLOADED
                        && h.digest.as_ref() == Some(&asset.digest)
                })
            })
            .map(|asset| Upload {
                output: &asset.output,
                bytes: &asset.bytes,
            })
            .collect();
        if !lacking.is_empty() {
            self.backend.upload(&at, tag, &lacking)?;
        }
        let Some(major) = major else {
            return self.backend.publish(&at, tag, notes.as_bytes());
        };
        self.backend.write(&at, tag, notes.as_bytes())?;
        self.set_major(&at, &major, &revision)
    }

    /// The index of the version the release GitHub marks latest is of, and
    /// when GitHub says that release was last updated; for a draft table,
    /// of the version its highest major version tag names, and when GitHub
    /// says that version's release was last updated.
    fn report(&self, installation: &Installation) -> SeamResult<Running> {
        let (table, repository, token) = self.opened(installation)?;
        let at = At {
            repository: &repository,
            token: &token,
        };
        if table.draft {
            let (digest, tag) = self.majored(installation, &at)?;
            let converged_at = self.updated(installation, &at, &tag)?;
            return Ok(Running {
                digest,
                converged_at,
            });
        }
        let (digest, latest) = self.running(installation, &at)?;
        let converged_at = latest.updated_at.ok_or_else(|| {
            SeamError::unreadable(
                &self.source,
                format!("when {} converged", Named(installation)),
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
        })
    }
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
