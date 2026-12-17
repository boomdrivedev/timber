//! The GitHub release target, bound as `github_release`: the GitHub
//! release of a version's tag made or updated in the checkout's repository
//! on github.com, the version's notes as its text and the outputs its
//! table names as its assets, from the host that holds a token that may
//! write the repository's releases.
//!
//! An installation names it in its `target` table, which names the host's
//! credential and the component's outputs the release carries, and nothing
//! else (timber-keeps-no-credential):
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
//! 1. The table; the verified version's index, read through the profile's
//!    own store by digest, refused where it names another publishing
//!    repository than the checkout's, or none, or no revision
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
//! 8. The release published last, not a prerelease, marked latest, titled
//!    by its tag and its text the notes.
//!
//! No step makes, moves or deletes a tag
//! (a-github-release-is-made-only-for-its-versions-tag).
//!
//! current and report read the release GitHub marks latest, and answer the
//! index the record of the installation's component's version of its tag
//! names, read in the store the record names, or, where no record names
//! it, the index the bound store resolves the tag to
//! (a-published-version-stays-where-it-was-published), and report when
//! GitHub says it was last updated; they answer unread where GitHub marks
//! none latest, or where its tag names no version of the component, and
//! never guess. desired answers the head the
//! core hands it.

mod gh;
#[cfg(test)]
mod scripted;
mod table;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use timber_core::stored::{self, Reach};
use timber_seams::{
    Digest, DriveStore, Head, Held, IndexMeta, Installation, Manifest, RepositoryName, Revision,
    Running, Seam, SeamError, SeamResult, Source, Store, Stores, Target, Verified, Why,
};

use super::file_artifact::{self, Words};
use super::token::{self, Credential, Token};
use crate::bindings::Credentials;
use gh::{At, Backend, Gh, Latest, Upload, HOST};
use table::{Named, Table};

/// The profile name an installation's `target` table names this target by.
pub const PROFILE: &str = "github_release";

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

/// The GitHub release target, reading each version in the store its
/// record names, opened through the binding's opener and never made, the
/// latest release's version found by its record in the drive store, or in
/// the bound store where no record names it, and running `gh`
/// (a-published-version-stays-where-it-was-published).
pub struct GithubRelease {
    stores: Box<dyn Stores>,
    drive_store: Box<dyn DriveStore>,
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
    /// The target reading through `stores`, finding the latest release's
    /// version through `drive_store` and `store`, the bound one, its
    /// releases made in
    /// `repository`, the checkout's, with the token of each installation
    /// the file of `credentials` names, and running `gh` as found on
    /// `PATH`.
    pub fn new(
        stores: Box<dyn Stores>,
        drive_store: Box<dyn DriveStore>,
        store: Box<dyn Store>,
        repository: SeamResult<RepositoryName>,
        credentials: &Credentials,
    ) -> GithubRelease {
        GithubRelease::with_program(stores, drive_store, store, repository, credentials, "gh")
    }

    /// The target as [`GithubRelease::new`] makes it, running `gh` as
    /// `program`.
    pub fn with_program(
        stores: Box<dyn Stores>,
        drive_store: Box<dyn DriveStore>,
        store: Box<dyn Store>,
        repository: SeamResult<RepositoryName>,
        credentials: &Credentials,
        program: impl Into<PathBuf>,
    ) -> GithubRelease {
        GithubRelease::with_backend(
            stores,
            drive_store,
            store,
            repository,
            credentials,
            Box::new(Gh::new(program, &GithubRelease::source())),
        )
    }

    fn with_backend(
        stores: Box<dyn Stores>,
        drive_store: Box<dyn DriveStore>,
        store: Box<dyn Store>,
        repository: SeamResult<RepositoryName>,
        credentials: &Credentials,
        backend: Box<dyn Backend>,
    ) -> GithubRelease {
        GithubRelease {
            stores,
            drive_store,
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

    /// The release GitHub marks latest in the checkout's repository, and
    /// the index the record of the installation's component's version of
    /// its tag names, read in the store the record names, or the bound
    /// store's where no record names it ([`stored::of_tag_in`]); unread
    /// naming why where GitHub marks none latest, where the recorded store
    /// serves no such index, in its words,
    /// where its tag names no version of the component, and where GitHub
    /// holds the tag at no commit or at another than the index names,
    /// since the index is answered only once GitHub's tag is read and
    /// peeled (a-github-release-is-made-only-for-its-versions-tag).
    fn running(&self, installation: &Installation) -> SeamResult<(Digest, Latest)> {
        let table = Table::read(installation, &self.source)?;
        let repository = self.repository.clone()?;
        let token = self.token(installation, &table)?;
        let at = At {
            repository: &repository,
            token: &token,
        };
        let unread = |said: String| {
            SeamError::unreadable(
                &self.source,
                format!("what {} runs", Named(installation)),
                Some(said),
            )
        };
        let Some(latest) = self.backend.latest(&at)? else {
            return Err(unread(format!(
                "{HOST}/{repository} marks no release latest, so no version is released there"
            )));
        };
        let component = installation.channel.component_name();
        let reach = Reach {
            drive_store: self.drive_store.as_ref(),
            stores: self.stores.as_ref(),
            store: self.store.as_ref(),
        };
        let found = match stored::of_tag_in(reach, &component, &latest.tag) {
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

    /// The index of `version` read by digest, and the revision it names;
    /// refused where it names another publishing repository than the
    /// checkout's, `repository`, or none, or no revision, since the
    /// release goes where the publish pushed the tag
    /// (an-artifacts-name-points-at-its-versions-index).
    fn index(
        &self,
        store: &dyn Store,
        repository: &RepositoryName,
        version: &Verified,
    ) -> SeamResult<(IndexMeta, Revision)> {
        let index = file_artifact::index(store, version, &self.source)?;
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
    fn notes(
        &self,
        store: &dyn Store,
        index: &IndexMeta,
        version: &Verified,
    ) -> SeamResult<String> {
        let artifact = file_artifact::notes_of(index, NOTES, &self.source)?;
        let bytes = file_artifact::bytes(store, artifact, NOTES, &self.source)?;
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
    fn assets(&self, store: &dyn Store, index: &IndexMeta, table: &Table) -> SeamResult<Vec<Read>> {
        let mut read = Vec::new();
        for output in &table.assets {
            let artifact = file_artifact::artifact_of(index, output, ASSET, &self.source)?;
            let bytes = file_artifact::bytes(store, artifact, ASSET, &self.source)?;
            read.push(Read {
                output: output.clone(),
                digest: Digest::of(&bytes),
                bytes,
            });
        }
        Ok(read)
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

    /// The index of the version the release GitHub marks latest is of.
    fn current(&self, installation: &Installation) -> SeamResult<Digest> {
        self.running(installation).map(|(index, _)| index)
    }

    /// The version's release made or updated on its tag, a draft until its
    /// assets are attached, and published last, marked latest.
    fn apply(&self, installation: &Installation, version: &Verified) -> SeamResult<()> {
        let table = Table::read(installation, &self.source)?;
        let repository = self.repository.clone()?;
        let store = self.stores.open(version.store())?;
        let (index, revision) = self.index(store.as_ref(), &repository, version)?;
        let notes = self.notes(store.as_ref(), &index, version)?;
        let assets = self.assets(store.as_ref(), &index, &table)?;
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
        self.backend.publish(&at, tag, notes.as_bytes())
    }

    /// The index of the version the release GitHub marks latest is of, and
    /// when GitHub says that release was last updated.
    fn report(&self, installation: &Installation) -> SeamResult<Running> {
        let (digest, latest) = self.running(installation)?;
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
