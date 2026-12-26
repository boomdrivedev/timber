//! One project of a Jira site, as the target asks for it: each request by a
//! name of its own, in which its refusal is told. The site is asked first,
//! and where it answers 401, as it does to a token with scopes, the same
//! credential is asked at Atlassian's own address for the site's cloud.

use std::cell::RefCell;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};
use timber_seams::{IssueKey, SeamError, SeamResult, Source, Why};
use ureq::http::Method;

use super::marks::{Line, Marker, Whose};
use super::table::Table;
use crate::profiles::jira::{Answered, Ask, Client, Key, API};

/// When each request is over.
const WITHIN: Duration = Duration::from_secs(30);

/// How many versions are asked for at a time, the most that Jira gives.
const PAGE: usize = 50;

/// One version of the project.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct Held {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub released: bool,
    #[serde(default)]
    pub archived: bool,
}

impl Held {
    /// Timber's line in its description, where it has one.
    pub fn line(&self) -> Option<Line> {
        Line::read(&self.description)
    }
}

/// The project that a table names, asked with the installation's key.
pub(super) struct Project<'a> {
    pub client: &'a Client,
    pub table: &'a Table,
    pub key: Key,
    pub source: &'a Source,
    /// The id of the site's cloud, once the site did not take the key.
    pub cloud: RefCell<Option<String>>,
}

impl Project<'_> {
    /// The address that the site is named by.
    fn site(&self) -> String {
        format!("https://{}", self.table.site)
    }

    /// The project as an answer names it.
    pub fn named(&self) -> String {
        format!("the project {} of {}", self.table.project, self.site())
    }

    fn unreadable(&self, what: &str, said: String) -> SeamError {
        SeamError::unreadable(self.source, what, Some(said))
    }

    /// `method` of `path`, below the REST API's own, answered whatever its
    /// status, but for one that neither address takes the key for.
    fn ask(
        &self,
        what: &str,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> SeamResult<Answered> {
        let once = |host: &str, below: &str| {
            let ask = Ask {
                method: method.clone(),
                host,
                path: &format!("{below}/rest/api/3{path}"),
                key: Some(&self.key),
                body: body.clone(),
                within: WITHIN,
            };
            let asked = self.client.ask(&ask);
            asked.map_err(|said| self.unreadable(what, said))
        };
        let known = self.cloud.borrow().clone();
        let cloud = match known {
            Some(cloud) => cloud,
            None => {
                let answered = once(&self.table.site, "")?;
                if answered.status() != 401 {
                    return Ok(answered);
                }
                let cloud = self.client.cloud_id(&self.table.site, WITHIN);
                cloud.map_err(|said| self.unreadable(what, said))?
            }
        };
        let answered = once(API, &format!("/ex/jira/{cloud}"))?;
        if answered.status() == 401 {
            return Err(self.unreadable(
                &format!(
                    "the credential {} for {}",
                    self.table.credential,
                    self.named()
                ),
                format!(
                    "{} and https://{API} each answered 401 to it; an API token expires after a \
                     year at most, so make a new one where it did",
                    self.site()
                ),
            ));
        }
        *self.cloud.borrow_mut() = Some(cloud);
        Ok(answered)
    }

    /// `path` read, or none where Jira answers 404.
    fn read(&self, what: &str, path: &str) -> SeamResult<Option<Answered>> {
        let answered = self.ask(what, Method::GET, path, None)?;
        match answered.status() {
            404 => Ok(None),
            _ if answered.is_taken() => Ok(Some(answered)),
            _ => Err(self.unreadable(what, answered.said())),
        }
    }

    /// `body` written to `path`: refused where Jira says that it does not
    /// take it, and unreadable where it did not get so far.
    fn write(&self, what: &str, method: Method, path: &str, body: Value) -> SeamResult<Answered> {
        let answered = self.ask(what, method, path, Some(body))?;
        match answered.status() {
            _ if answered.is_taken() => Ok(answered),
            400 | 403 | 404 | 409 | 413 | 422 => Err(SeamError::refused(
                self.source,
                Why::Said,
                Some(format!("{what}: {}", answered.said())),
            )),
            _ => Err(self.unreadable(what, answered.said())),
        }
    }

    /// The project's id, by which a version is made in it.
    pub fn id(&self) -> SeamResult<u64> {
        #[derive(Deserialize)]
        struct Read {
            id: String,
        }
        let what = self.named();
        let path = format!("/project/{}", self.table.project);
        let answered = self.read(&what, &path)?.ok_or_else(|| {
            let said = "Jira answered 404: it holds no such project, or the account of the \
                        credential may not see it";
            self.unreadable(&what, said.into())
        })?;
        let read: Read = answered.read().map_err(|e| self.unreadable(&what, e))?;
        let id = read.id.parse();
        id.map_err(|_| self.unreadable(&what, "its id is no number".into()))
    }

    /// Every version of the project.
    pub fn versions(&self) -> SeamResult<Vec<Held>> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Page {
            values: Vec<Held>,
            is_last: bool,
        }
        let what = format!("the versions of {}", self.named());
        let mut versions = Vec::new();
        loop {
            let (project, from) = (&self.table.project, versions.len());
            let path = format!("/project/{project}/version?startAt={from}&maxResults={PAGE}");
            let answered = self.read(&what, &path)?;
            let answered =
                answered.ok_or_else(|| self.unreadable(&what, "Jira answered 404".into()))?;
            let page: Page = answered.read().map_err(|e| self.unreadable(&what, e))?;
            let over = page.is_last || page.values.is_empty();
            versions.extend(page.values);
            if over {
                return Ok(versions);
            }
        }
    }

    fn property(&self, whose: &Whose) -> String {
        format!("/project/{}/properties/{}", self.table.project, whose.key())
    }

    /// The marker of `whose`, none where the project has none.
    pub fn marker(&self, whose: &Whose) -> SeamResult<Option<Marker>> {
        #[derive(Deserialize)]
        struct Property {
            value: Marker,
        }
        let what = format!("the property {} of {}", whose.key(), self.named());
        let Some(answered) = self.read(&what, &self.property(whose))? else {
            return Ok(None);
        };
        let property: Property = answered.read().map_err(|e| self.unreadable(&what, e))?;
        let held = whose.held(property.value);
        held.map(Some).map_err(|said| self.unreadable(&what, said))
    }

    pub fn put_marker(&self, whose: &Whose, marker: &Marker) -> SeamResult<()> {
        let what = format!("the property {} of {}", whose.key(), self.named());
        let marker = json!(marker);
        self.write(&what, Method::PUT, &self.property(whose), marker)?;
        Ok(())
    }

    /// The ids of the fix versions of the issue `key`; none where Jira does
    /// not know it, or answers it as one of another project.
    pub fn fixed_in(&self, key: &IssueKey) -> SeamResult<Option<Vec<String>>> {
        #[derive(Deserialize)]
        struct Issue {
            key: IssueKey,
            fields: Fields,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Fields {
            #[serde(default)]
            fix_versions: Vec<Fixed>,
        }
        #[derive(Deserialize)]
        struct Fixed {
            id: String,
        }
        let what = format!("the issue {key} at {}", self.site());
        let Some(answered) = self.read(&what, &format!("/issue/{key}?fields=fixVersions"))? else {
            return Ok(None);
        };
        let issue: Issue = answered.read().map_err(|e| self.unreadable(&what, e))?;
        let ours = issue.key.project() == self.table.project;
        let fixed = issue.fields.fix_versions.into_iter().map(|fixed| fixed.id);
        Ok(ours.then(|| fixed.collect()))
    }

    /// The version `name` made in the project of the id `project`, and its
    /// own id.
    pub fn make(&self, project: u64, name: &str, description: &str) -> SeamResult<String> {
        #[derive(Deserialize)]
        struct Made {
            id: String,
        }
        let what = self.version(name);
        let body = json!({ "name": name, "projectId": project, "description": description });
        let answered = self.write(&what, Method::POST, "/version", body)?;
        let made: Made = answered.read().map_err(|e| self.unreadable(&what, e))?;
        Ok(made.id)
    }

    /// The version `name`, of the id `id`, changed as `change` says.
    pub fn change(&self, name: &str, id: &str, change: Value) -> SeamResult<()> {
        let path = format!("/version/{id}");
        self.write(&self.version(name), Method::PUT, &path, change)?;
        Ok(())
    }

    /// The version `name`, of the id `id`, among the fix versions of the
    /// issue `key`, beside those that it has; and no one is written to of it.
    pub fn fix(&self, key: &IssueKey, name: &str, id: &str) -> SeamResult<()> {
        let what = format!(
            "the fix version {name} of the issue {key} at {}",
            self.site()
        );
        let path = format!("/issue/{key}?notifyUsers=false");
        let body = json!({ "update": { "fixVersions": [{ "add": { "id": id } }] } });
        self.write(&what, Method::PUT, &path, body)?;
        Ok(())
    }

    /// The version `name` as an answer names it.
    pub fn version(&self, name: &str) -> String {
        format!("the version {name} of {}", self.named())
    }
}
