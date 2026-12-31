//! The Jira target, bound as `jira_version`: a project of a Jira Cloud site
//! keeps one released version for each version that the installation's
//! channel takes, tied to the version's issues, and the newer ones are
//! unreleased again when the channel moves back
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
//!
//! An installation names it in its `target` table, which names the site, the
//! project and the credential's SecretSpec name, and nothing else
//! (timber-keeps-no-credential). An integration of the adapter `jira` writes
//! the table of each of its releases:
//!
//! ```toml
//! [installations.jira.cli]
//! channel = "stable"
//! target.jira_version = { site = "https://acme.atlassian.net", project = "SHOP", credential = "JIRA_VERSIONS" }
//! ```
//!
//! The credential is `<email>:<API token>`, which the core reads through
//! SecretSpec from the installation's own place
//! (timber-gets-each-credential-through-secretspec).
//!
//! An apply reads all that it needs before it writes, and stops at the first
//! step that fails, answering it:
//!
//! 1. The table, the credential, and the version's issues of the project;
//!    where the version's commits cannot be read, Jira is asked nothing.
//! 2. The project, its versions, the marker and each of those issues. A
//!    version of this name that is another installation's, or archived, is
//!    refused. An issue that Jira does not hold in the project is passed over.
//! 3. The marker written with the version being applied.
//! 4. Where Jira holds an issue of the version, the version made, or taken
//!    over where a person made it, added to each issue that lacks it, and
//!    then released with the day.
//! 5. Each newer version of the installation's own unreleased, the oldest
//!    first; a person's, another installation's and an archived one stay as
//!    they are (a-target-removes-only-what-its-own-marker-names).
//! 6. The marker written with the version applied in full, and what of it was
//!    not sent.
//!
//! Only what differs is written, so an apply of what Jira holds writes
//! nothing, and one that was cut off is finished by the next. Current and
//! report read the marker (see [`marks`]).

mod marks;
mod project;
mod table;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::collections::BTreeMap;

use serde_json::{json, Value};
use timber_seams::{
    utc, AppliedBy, CredentialName, Digest, Given, Head, Installation, IssueKey, OutputSetting,
    RepositoryName, Running, Seam, SeamError, SeamResult, Source, Target, TargetPlace, Verified,
    Why,
};

use super::adapter::runs::now;
use super::nothing_live;
use crate::credentials::file::secret;
use crate::profiles::jira::{Client, Credential};
use marks::{Applied, Applying, Line, Whose};
use project::{Held, Project};
use table::{Named, Table};

/// The profile name an installation's `target` table names this target by.
pub const PROFILE: &str = "jira_version";

/// The form of the credential, as an answer that refuses one says it.
const FORM: &str = "<email>:<API token>";

/// The Jira target of the checkout's repository.
pub struct JiraVersion {
    client: Client,
    repository: SeamResult<RepositoryName>,
    /// The time, in seconds since the Unix epoch.
    now: Box<dyn Fn() -> u64>,
    /// The id of the cloud that each credential was taken at in place of its
    /// site, so a later operation does not send it to the site again.
    clouds: RefCell<BTreeMap<(String, CredentialName), String>>,
    source: Source,
}

/// One write of an apply, but the marker's.
enum Write<'a> {
    /// The version made, where the project has none of its name.
    Make,
    /// The version's description changed to this.
    Describe(String),
    /// The version added to the issue.
    Fix(&'a IssueKey),
    /// The version released, with this day.
    Release(String),
    /// Another version, by its name and its id, unreleased.
    Unrelease(&'a str, &'a str),
}

impl JiraVersion {
    /// The target whose marks name `repository`, the checkout's.
    pub fn new(repository: SeamResult<RepositoryName>) -> JiraVersion {
        JiraVersion::with(Client::new(), repository, Box::new(now))
    }

    fn with(
        client: Client,
        repository: SeamResult<RepositoryName>,
        now: Box<dyn Fn() -> u64>,
    ) -> JiraVersion {
        JiraVersion {
            client,
            repository,
            now,
            clouds: RefCell::default(),
            source: Source::new(Seam::Target, PROFILE),
        }
    }

    /// The target over a test's stand-in, at the time that `now` answers.
    #[cfg(test)]
    pub(crate) fn over(
        client: Client,
        repository: RepositoryName,
        now: impl Fn() -> u64 + 'static,
    ) -> JiraVersion {
        JiraVersion::with(client, Ok(repository), Box::new(now))
    }

    /// What `ask` answers of the project that `table` names, asked with the
    /// table's credential among those `given`.
    fn asking<T>(
        &self,
        installation: &Installation,
        table: &Table,
        given: &Given,
        ask: impl FnOnce(&Project<'_>) -> SeamResult<T>,
    ) -> SeamResult<T> {
        let named = Named(installation);
        let text = secret(given, &table.credential, &named, &self.source)?;
        let credential = Credential::read(text, FORM).map_err(|said| {
            let what = format!("the credential {} of {named}", table.credential);
            SeamError::unreadable(&self.source, what, Some(said))
        })?;
        let at = (table.site.clone(), table.credential.clone());
        let project = Project {
            client: &self.client,
            table,
            key: credential.basic(&table.site),
            source: &self.source,
            cloud: RefCell::new(self.clouds.borrow().get(&at).cloned()),
        };
        let answered = ask(&project);
        if let Some(cloud) = project.cloud.take() {
            self.clouds.borrow_mut().insert(at, cloud);
        }
        answered
    }

    /// The marks of `installation`, or why the repository is unread.
    fn whose(&self, installation: &Installation) -> SeamResult<Whose> {
        Ok(Whose::of(
            self.repository.as_ref().map_err(Clone::clone)?,
            installation,
        ))
    }

    /// What `installation` runs, as the marker says; absent where the project,
    /// which the account sees, holds none; unread naming why where the marker
    /// does not say.
    fn running(
        &self,
        installation: &Installation,
        table: &Table,
        given: &Given,
    ) -> SeamResult<Applied> {
        let whose = self.whose(installation)?;
        self.asking(installation, table, given, |project| {
            let unread = |said: String| {
                let what = format!("what {} runs", Named(installation));
                SeamError::unreadable(&self.source, what, Some(said))
            };
            let Some(marker) = project.marker(&whose)? else {
                // Jira's 404 is also its answer to an account that may not see
                // the project, so the project is read before nothing is said.
                project.id()?;
                return Err(nothing_live(&self.source, installation));
            };
            if let Some(applying) = &marker.applying {
                return Err(unread(format!(
                    "the property {} of {} names an apply of version {} that did not finish",
                    whose.key(),
                    project.named(),
                    applying.version
                )));
            }
            marker.applied.ok_or_else(|| {
                unread(format!(
                    "the property {} of {} names no version applied in full",
                    whose.key(),
                    project.named()
                ))
            })
        })
    }

    /// The version of this name that `versions` holds, once it is found to
    /// be the installation's own or a person's to take over.
    fn own<'a>(
        &self,
        project: &Project<'_>,
        whose: &Whose,
        versions: &'a [Held],
        tag: &str,
    ) -> SeamResult<Option<&'a Held>> {
        let Some(held) = versions.iter().find(|version| version.name == tag) else {
            return Ok(None);
        };
        let refused = |said: &str| {
            let said = format!("{} {said}, so nothing is changed", project.version(tag));
            Err(SeamError::refused(&self.source, Why::Said, Some(said)))
        };
        match held.line().filter(|line| !whose.is_of(line)) {
            Some(Line {
                repository,
                installation,
                ..
            }) => refused(&format!(
                "is that of {}, as its description says",
                project
                    .key
                    .shown(&format!("{installation} in {repository}"))
            )),
            None if held.archived => refused("is archived"),
            None => Ok(Some(held)),
        }
    }

    /// Each version of the installation's own in `versions` that is released,
    /// not archived and newer than `version`, the oldest first.
    fn newer<'a>(
        &self,
        whose: &Whose,
        versions: &'a [Held],
        version: &Verified,
    ) -> SeamResult<Vec<&'a Held>> {
        let number = |text: &str| semver::Version::parse(text);
        let applied = number(version.version().as_str()).map_err(|e| {
            let what = format!("the version {}", version.version());
            SeamError::unreadable(&self.source, what, Some(e.to_string()))
        })?;
        let mut newer: Vec<(semver::Version, &Held)> = versions
            .iter()
            .filter(|held| held.released && !held.archived)
            .filter_map(|held| {
                let line = held.line().filter(|line| whose.is_of(line))?;
                let own = number(line.version.as_str()).ok()?;
                (own > applied).then_some((own, held))
            })
            .collect();
        newer.sort_by(|(one, _), (other, _)| one.cmp(other));
        Ok(newer.into_iter().map(|(_, held)| held).collect())
    }
}

impl Target for JiraVersion {
    /// The head the core handed, as a target that is pushed to answers it,
    /// once the table is read.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        Table::read(installation, &self.source)?;
        head()
    }

    /// The table's `credential`; none is opened.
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

    /// No setting names an output: Jira is sent no file of a version.
    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        Table::read(installation, &self.source)?;
        Ok(vec![])
    }

    /// The project, whose marker names one version for the installation, and in
    /// which each apply unreleases the versions newer than its own.
    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        let table = Table::read(installation, &self.source)?;
        Ok(Some(TargetPlace {
            place: format!("the project {} of https://{}", table.project, table.site),
            also: None,
            setting: Some("project".into()),
            holds_the_channel: false,
            not_taken: None,
        }))
    }

    /// The index that the marker names as applied in full.
    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest> {
        let table = Table::read(installation, &self.source)?;
        self.running(installation, &table, given)
            .map(|applied| applied.index)
    }

    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        let table = Table::read(installation, &self.source)?;
        let whose = self.whose(installation)?;
        let issues = version.issues()?;
        let issues = issues.iter().filter(|key| key.project() == table.project);
        self.asking(installation, &table, given, |project| {
            let tag = version.tag();
            let id = project.id()?;
            let versions = project.versions()?;
            let own = self.own(project, &whose, &versions, tag)?;
            let newer = self.newer(&whose, &versions, version)?;
            let before = project.marker(&whose)?;
            let (mut held, mut unknown) = (Vec::new(), Vec::new());
            for key in issues {
                match project.fixed_in(key)? {
                    Some(fixed) => held.push((key, fixed)),
                    None => unknown.push(key.clone()),
                }
            }

            let line = whose.line(version);
            let at = utc((self.now)());
            let mut writes = Vec::new();
            if !held.is_empty() {
                match own {
                    None => writes.push(Write::Make),
                    Some(own) => {
                        let description = line.in_description(&own.description);
                        if own.line().as_ref() != Some(&line) {
                            writes.push(Write::Describe(description));
                        }
                    }
                }
                let has = |fixed: &[String]| own.is_some_and(|own| fixed.contains(&own.id));
                let lacking = held.iter().filter(|(_, fixed)| !has(fixed));
                writes.extend(lacking.map(|(key, _)| Write::Fix(key)));
                if !own.is_some_and(|own| own.released) {
                    let day = at.split('T').next().unwrap_or(&at);
                    writes.push(Write::Release(day.into()));
                }
            }
            writes.extend(
                newer
                    .iter()
                    .map(|held| Write::Unrelease(&held.name, &held.id)),
            );

            let applied = Applied::of(version, at, !held.is_empty(), &unknown);
            let same = before.as_ref().is_some_and(|marker| {
                let last = marker.applied.as_ref();
                marker.applying.is_none() && last.is_some_and(|last| last.says(&applied))
            });
            if writes.is_empty() && same {
                return Ok(());
            }
            let last = before.and_then(|marker| marker.applied);
            let applying = whose.marker(last, Some(Applying::of(version)));
            project.put_marker(&whose, &applying)?;
            let mut own = own.map(|own| own.id.clone()).unwrap_or_default();
            for write in writes {
                match write {
                    Write::Make => own = project.make(id, tag, &line.to_string())?,
                    Write::Describe(description) => {
                        project.change(tag, &own, json!({ "description": description }))?;
                    }
                    Write::Fix(key) => project.fix(key, tag, &own)?,
                    Write::Release(day) => {
                        let release = json!({ "released": true, "releaseDate": day });
                        project.change(tag, &own, release)?;
                    }
                    Write::Unrelease(name, id) => {
                        project.change(name, id, json!({ "released": false }))?;
                    }
                }
            }
            project.put_marker(&whose, &whose.marker(Some(applied), None))
        })
    }

    /// The index and the time that the marker names, and what of the version
    /// Jira was not sent.
    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        let table = Table::read(installation, &self.source)?;
        let applied = self.running(installation, &table, given)?;
        Ok(Running {
            note: applied.note(&table.project),
            digest: applied.index,
            converged_at: applied.at,
        })
    }
}
