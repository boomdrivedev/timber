//! The Dash0 target, bound as `dash0`: one dataset of Dash0 converged on
//! the dashboards its installation's version holds, each by its fixed
//! identifier, from the host that holds the dataset's write token.
//!
//! An installation names it in its `target` table, which names the API's
//! address, the dataset, the credential's SecretSpec name and the component's outputs
//! whose files are dashboard files, and nothing else
//! (timber-keeps-no-credential):
//!
//! ```toml
//! [installations.dashboards.deneb]
//! channel = "stable"
//! target.dash0 = { api = "https://api.us-east-1.aws.dash0.com", dataset = "deneb", credential = "DASH0_DASHBOARDS", dashboards = ["dashboards"] }
//! ```
//!
//! The token is the installation's, which the core reads through SecretSpec
//! from the installation's own store
//! (timber-gets-each-credential-through-secretspec): each operation holds
//! it in a file in memory of its own, gone when the operation ends, and
//! hands that file's path to Dash0's CLI as `--auth-token-file`
//! (timber-keeps-no-credential).
//! Every run of the CLI is given each setting as a flag, in a
//! configuration folder of its own, with no `DASH0_*` variable (see
//! [`cli`]).
//!
//! Apply runs these steps, and stops at the first that fails, answering
//! it:
//!
//! 1. The table and the credential; the verified version's index, read
//!    through the profile's own store by digest, refused where it names
//!    another publishing repository than the checkout's, or none; and the
//!    file of each output `dashboards` names, read by digest through
//!    [`file_artifact`] (a-reconciler-verifies-before-every-apply,
//!    every-act-resolves-a-name-to-a-digest-first).
//! 2. One dry run of the CLI over the files, with no token, which reads
//!    every document's kind and identifier; the version is refused where a
//!    document is no `Dashboard` or `PersesDashboard`, a dashboard has no
//!    identifier, two give one identifier, one gives the marker's, or an
//!    output's file holds no dashboard. Nothing has reached Dash0.
//! 3. The marker read (see [`marker`]): what it names is every dashboard
//!    timber may have applied to the dataset for the installation.
//! 4. The marker written naming those and every identifier of the version,
//!    and the version being applied, before any dashboard is.
//! 5. Every file applied with one `dash0 apply`.
//! 6. Each dashboard the marker named that the version does not hold
//!    deleted, and no other: a dashboard made by hand is never named, so
//!    never removed (a-target-removes-only-what-its-own-marker-names).
//! 7. The marker written naming the version and its identifiers alone.
//!
//! current and report read the marker and answer the version it names as
//! applied in full, and report when Dash0 says it was last written; they
//! answer unread where there is no marker, where it is deleted, where it
//! names an apply that did not finish, or where it is not timber's record
//! of the installation, and never guess. desired answers the head the core
//! hands it.

mod cli;
mod marker;
#[cfg(test)]
mod scripted;
mod table;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;
use timber_seams::{
    AppliedBy, CredentialName, Digest, Given, Head, Installation, OutputSetting, RepositoryName,
    Running, Seam, SeamError, SeamResult, Source, Stores, Target, TargetPlace, Verified, Why,
};

use super::adapter::held_back::HeldBack;
use super::file_artifact::{self, Words};
use crate::credentials::file::{self, File};
use cli::{At, Backend, Cli, Document};
use marker::{Applying, Held, Marker, Record};
use table::{Named, Table};

/// The profile name an installation's `target` table names this target by.
pub const PROFILE: &str = "dash0";

/// A dashboard file, as the family module names one in an answer.
const WORDS: Words = Words {
    file: "dashboard file",
    carries: "dashboard",
};

/// The kinds of dashboard Dash0's CLI applies, as its dry run names them.
const KINDS: [&str; 2] = ["Dashboard", "PersesDashboard"];

/// The Dash0 target, reading each version in the store its record names,
/// opened through the binding's opener and never made, and running Dash0's
/// CLI (a-published-version-stays-where-it-was-published).
pub struct Dash0 {
    stores: Box<dyn Stores>,
    repository: SeamResult<RepositoryName>,
    backend: Box<dyn Backend>,
    source: Source,
}

impl Dash0 {
    /// The target reading each version through `stores`, its markers named for
    /// `repository`, the checkout's, and running `dash0` as found on
    /// `PATH`.
    pub fn new(stores: Box<dyn Stores>, repository: SeamResult<RepositoryName>) -> Dash0 {
        Dash0::with_program(stores, repository, "dash0")
    }

    /// The target as [`Dash0::new`] makes it, running Dash0's CLI as
    /// `program`.
    pub fn with_program(
        stores: Box<dyn Stores>,
        repository: SeamResult<RepositoryName>,
        program: impl Into<PathBuf>,
    ) -> Dash0 {
        Dash0::with_backend(
            stores,
            repository,
            Box::new(Cli::new(program, &Dash0::source())),
        )
    }

    fn with_backend(
        stores: Box<dyn Stores>,
        repository: SeamResult<RepositoryName>,
        backend: Box<dyn Backend>,
    ) -> Dash0 {
        Dash0 {
            stores,
            repository,
            backend,
            source: Dash0::source(),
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

    /// The table's credential, of those `given`, in a file in memory of
    /// the operation's own, whose path the CLI is handed; unreadable naming
    /// the credential where the host cannot hold it, so nothing runs.
    fn token(&self, installation: &Installation, table: &Table, given: &Given) -> SeamResult<File> {
        file::holding(given, &table.credential, &Named(installation), &self.source)
    }

    /// The marker of `installation`, named for the checkout's repository,
    /// or why the repository is unread.
    fn marker(&self, installation: &Installation) -> SeamResult<(RepositoryName, Marker)> {
        let repository = self.repository.clone()?;
        let marker = Marker::of(&repository, installation);
        Ok((repository, marker))
    }

    /// What `installation` runs, as its marker says: the index the marker
    /// names as applied in full, and the marker as Dash0 holds it; unread
    /// naming why where the marker does not say.
    fn running(&self, installation: &Installation, given: &Given) -> SeamResult<(Digest, Held)> {
        let table = Table::read(installation, &self.source)?;
        let token = self.token(installation, &table, given)?;
        let (_, marker) = self.marker(installation)?;
        let at = At {
            api: &table.api,
            dataset: &table.dataset,
            credential: &table.credential,
            token: token.path(),
            pass_env: &table.pass_env,
        };
        let id = marker.id();
        let dataset = &table.dataset;
        let unread = |said: String| {
            SeamError::unreadable(
                &self.source,
                format!("what {} runs", Named(installation)),
                Some(said),
            )
        };
        let Some(held) = self.backend.marker(&at, &id)? else {
            return Err(unread(format!(
                "the dataset {dataset} at {} holds no marker {id} of timber's: it holds nothing \
                 timber applied for the installation, or what it holds was applied otherwise",
                table.api
            )));
        };
        if let Some(deleted) = &held.deleted_at {
            return Err(unread(format!(
                "the marker {id} in the dataset {dataset} was deleted at {deleted}, as Dash0 \
                 says, and the next apply writes it back"
            )));
        }
        let record = marker.read(&held).map_err(|holds| {
            unread(format!("the marker {id} in the dataset {dataset}: {holds}"))
        })?;
        let applied = record.applied();
        if let Some(applying) = &record.applying {
            let over = match &applied {
                Some(applied) => format!("version {} at {}", applied.version, applied.index),
                None => "none".into(),
            };
            return Err(unread(format!(
                "the marker {id} in the dataset {dataset} names an apply of version {} at {} \
                 over {over} that did not finish",
                applying.version, applying.index
            )));
        }
        let Some(applied) = applied else {
            return Err(unread(format!(
                "the marker {id} in the dataset {dataset} names no version applied in full"
            )));
        };
        Ok((applied.index, held))
    }

    /// The index of `version` read by digest, refused where it names
    /// another publishing repository than the checkout's, `repository`, or
    /// none, since its marker would be one current never reads; and the
    /// file of each output the table names, read by digest
    /// (a-reconciler-verifies-before-every-apply,
    /// every-act-resolves-a-name-to-a-digest-first).
    fn files(
        &self,
        installation: &Installation,
        table: &Table,
        repository: &RepositoryName,
        version: &Verified,
    ) -> SeamResult<Vec<Vec<u8>>> {
        let store = self.stores.open(version.store())?;
        let index = file_artifact::index(store.as_ref(), version, &self.source)?;
        let (digest, number) = (version.index(), version.version());
        match index.repository() {
            Some(named) if named == repository => {}
            Some(named) => {
                return Err(self.refused(format!(
                    "the index {digest} of version {number} names the publishing repository \
                     {named}, and this checkout is of {repository}, under which the marker of {} \
                     is kept",
                    Named(installation)
                )))
            }
            None => {
                return Err(self.refused(format!(
                    "the index {digest} of version {number} names no publishing repository, and \
                     the marker of {} is kept under this checkout's, {repository}",
                    Named(installation)
                )))
            }
        }
        let mut files = Vec::new();
        for output in &table.dashboards {
            let artifact = file_artifact::artifact_of(&index, output, WORDS, &self.source)?;
            files.push(file_artifact::bytes(
                store.as_ref(),
                artifact,
                WORDS,
                &self.source,
            )?);
        }
        Ok(files)
    }

    /// The identifiers of the version, read from `documents`, what the dry
    /// run read of the table's outputs' files, in their order; refused
    /// naming the output and the document where a document is no
    /// dashboard, has no identifier, gives the marker's or one another
    /// gives, or where an output's file holds no dashboard.
    fn identifiers(
        &self,
        installation: &Installation,
        table: &Table,
        marker: &str,
        version: &Verified,
        documents: &[Document],
    ) -> SeamResult<Vec<String>> {
        let mut first: BTreeMap<&str, usize> = BTreeMap::new();
        let mut holds = vec![false; table.dashboards.len()];
        let mut identifiers = Vec::new();
        for document in documents {
            let Some(output) = table.dashboards.get(document.file) else {
                return Err(SeamError::unreadable(
                    &self.source,
                    "what the dry run of Dash0's CLI read",
                    Some(format!(
                        "it named file {} of {} handed it",
                        document.file,
                        table.dashboards.len()
                    )),
                ));
            };
            let (kind, name, id) = (&document.kind, &document.name, &document.id);
            if !KINDS.contains(&kind.as_str()) {
                return Err(self.refused(format!(
                    "the output {output} holds a document of the kind {kind}, {name:?}, and the \
                     {PROFILE} target applies dashboards alone, each a Dashboard or a \
                     PersesDashboard"
                )));
            }
            if id.is_empty() {
                return Err(self.refused(format!(
                    "the output {output} holds the {kind} {name:?} with no identifier, which \
                     Dash0 would create anew at every apply: a Dashboard names its identifier \
                     in metadata.dash0Extensions.id, and a PersesDashboard in its label \
                     dash0.com/id"
                )));
            }
            if id == marker {
                return Err(self.refused(format!(
                    "the output {output} holds the {kind} {name:?}, whose identifier {id} is the \
                     marker timber keeps for {}",
                    Named(installation)
                )));
            }
            if let Some(place) = first.insert(id.as_str(), document.file) {
                let other = &table.dashboards[place];
                return Err(self.refused(if place == document.file {
                    format!("the output {output} gives the identifier {id} to two documents")
                } else {
                    format!("the outputs {other} and {output} each give the identifier {id}")
                }));
            }
            holds[document.file] = true;
            identifiers.push(id.clone());
        }
        if let Some(empty) = holds.iter().position(|held| !held) {
            return Err(self.refused(format!(
                "the {} of the output {} in version {} holds no dashboard",
                WORDS.file,
                table.dashboards[empty],
                version.version()
            )));
        }
        Ok(identifiers)
    }

    /// The marker's record before this apply, where Dash0 holds one, deleted
    /// or not; unreadable where it is not timber's record of the
    /// installation, since what timber applied there is then not known.
    fn before(&self, at: &At<'_>, marker: &Marker) -> SeamResult<Option<Record>> {
        let id = marker.id();
        let Some(held) = self.backend.marker(at, &id)? else {
            return Ok(None);
        };
        marker.read(&held).map(Some).map_err(|holds| {
            SeamError::unreadable(
                &self.source,
                format!("the marker {id} in the dataset {}", at.dataset),
                Some(format!(
                    "{holds}, so what timber applied there is not known, and nothing is applied"
                )),
            )
        })
    }

    /// The version's dashboards applied by their identifiers, every one
    /// named in the marker before any is applied, and each the marker
    /// named that the version does not hold removed after.
    fn put(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        let table = Table::read(installation, &self.source)?;
        let token = self.token(installation, &table, given)?;
        let (repository, marker) = self.marker(installation)?;
        let files = self.files(installation, &table, &repository, version)?;
        let documents = self
            .backend
            .validate(&table.credential, &table.pass_env, &files)?;
        let identifiers =
            self.identifiers(installation, &table, &marker.id(), version, &documents)?;
        let at = At {
            api: &table.api,
            dataset: &table.dataset,
            credential: &table.credential,
            token: token.path(),
            pass_env: &table.pass_env,
        };
        let before = self.before(&at, &marker)?;
        let applied = before.as_ref().and_then(Record::applied);
        let named = before.map(|record| record.dashboards).unwrap_or_default();
        let this = Applying {
            index: version.index().clone(),
            version: version.version().clone(),
        };
        let applying = marker.record(
            applied.as_ref(),
            named.iter().chain(&identifiers).cloned(),
            Some(this.clone()),
        );
        self.backend.put_marker(&at, &marker, &applying)?;
        self.backend.apply(&at, &files)?;
        for gone in named.iter().filter(|id| !identifiers.contains(*id)) {
            self.backend.delete(&at, gone)?;
        }
        let converged = marker.record(Some(&this), identifiers, None);
        self.backend.put_marker(&at, &marker, &converged)
    }
}

impl Target for Dash0 {
    /// The head the core handed, as a target that is pushed to answers it,
    /// once the table is read.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        Table::read(installation, &self.source)?;
        head()
    }

    /// The table's `credential`, read as every other operation reads the
    /// table; no credential is opened.
    fn credentials(&self, installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        let table = Table::read(installation, &self.source)?;
        Ok(vec![table.credential])
    }

    /// As written: the target fills in nothing.
    fn settings_handed(&self, written: &Value, _runs: Option<&AppliedBy>) -> SeamResult<Value> {
        Ok(written.clone())
    }

    /// No: nothing that runs an installation gives its credentials.
    fn run_gives_credentials(&self, _runs: &AppliedBy) -> SeamResult<bool> {
        Ok(false)
    }

    /// The table's `dashboards`, which every table gives.
    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        let table = Table::read(installation, &self.source)?;
        Ok(vec![OutputSetting {
            key: "dashboards".into(),
            required: true,
            names: table.dashboards,
        }])
    }

    /// The dataset, whose marker names one version for the installation, and
    /// from which each apply takes the dashboards that its own version lacks.
    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        let table = Table::read(installation, &self.source)?;
        Ok(Some(TargetPlace {
            place: format!(
                "the dataset {} of {}",
                table.dataset,
                table.api.trim_end_matches('/')
            ),
            also: None,
            setting: Some("dataset".into()),
            holds_the_channel: false,
            not_taken: None,
        }))
    }

    /// The index the marker names as applied in full.
    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest> {
        self.running(installation, given).map(|(index, _)| index)
    }

    /// The version's dashboards applied ([`Dash0::put`]), timber's words beside
    /// the CLI's where a run of it fails.
    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        let put = self.put(installation, version, given);
        put.map_err(|not| HeldBack::none(installation, PROFILE).beside(not))
    }

    /// The index the marker names as applied in full, and when Dash0
    /// says the marker was last written.
    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        let (digest, held) = self.running(installation, given)?;
        let converged_at = held.updated_at.ok_or_else(|| {
            SeamError::unreadable(
                &self.source,
                format!("when {} converged", Named(installation)),
                Some(
                    "Dash0 answered its marker with no updatedAt, so when it was last written \
                     is not known"
                        .into(),
                ),
            )
        })?;
        Ok(Running {
            digest,
            converged_at,
            note: None,
        })
    }
}
