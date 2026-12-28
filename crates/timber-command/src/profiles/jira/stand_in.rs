//! A stand-in for Jira Cloud's service over the [loopback](Loopback): one
//! site and `api.atlassian.com`, each asked at `/<host>/<path>`, so a test
//! sees which host was sent what. Each answer begins as the example that
//! Jira's documentation gives, a file of `examples/` that names its page,
//! and holds what the stand-in was sent. A field, a query or an address that
//! the documentation does not name is refused, so the target and the telling
//! are held to it.
//!
//! The documentation describes the members of three answers and shows none
//! whole: that of a deployment, of the site's cloud and of a token. Those
//! files are put together from the members. An issue's example shows no fix
//! version, so its file takes the example of a version for one.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use base64::Engine as _;
use serde_json::{json, Map, Value};

use super::{Client, API};
use crate::profiles::loopback::{Asked, Loopback, Reply};

/// The site's host, the id of its cloud, and its one account and client.
pub(crate) const SITE: &str = "acme.atlassian.net";
pub(crate) const CLOUD: &str = "11223344-a1b2-3b33-c444-def123456789";
pub(crate) const ACCOUNT: &str = "bot@acme.example:account-token";
pub(crate) const CLIENT: &str = "client-id:client-secret";

/// The project that the site holds.
pub(crate) const PROJECT: &str = "SHOP";
const PROJECT_ID: u64 = 10_400;

/// How many versions one page holds at the most, few, so that a test of a
/// few versions reads several.
const PAGE: usize = 2;

const PROJECT_ANSWER: &str = include_str!("examples/project.json");
const VERSIONS: &str = include_str!("examples/versions.json");
const VERSION: &str = include_str!("examples/version.json");
const ISSUE: &str = include_str!("examples/issue.json");
const PROPERTY: &str = include_str!("examples/property.json");
const ERROR: &str = include_str!("examples/error.json");
const TENANT: &str = include_str!("examples/tenant_info.json");
const TOKEN: &str = include_str!("examples/token.json");
const DEPLOYMENTS: &str = include_str!("examples/deployments.json");

/// The answer that the example `file` holds.
fn example(file: &str) -> Value {
    let mut file: Value = serde_json::from_str(file).expect("an example is JSON");
    file["answer"].take()
}

/// One version of the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Version {
    pub id: String,
    pub name: String,
    pub description: String,
    pub released: bool,
    pub archived: bool,
    pub day: Option<String>,
}

/// One issue: the key that it has now, and the ids of its fix versions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Issue {
    pub key: String,
    pub fix_versions: Vec<String>,
}

/// What a test makes of a request in place of its answer.
struct Fault {
    /// Whether it is one of those that the fault is for.
    of: Box<dyn Fn(&Asked) -> bool + Send>,
    /// How many of those come before it.
    after: usize,
    /// Whether it befalls each one from there on.
    lasts: bool,
    what: Kind,
}

enum Kind {
    /// The request changes nothing and is answered so.
    Refused(u16, String),
    /// The request does what it does, and its answer never arrives.
    Lost,
    /// It is sent on to another address.
    SentOn(String),
}

/// What Jira holds.
#[derive(Default)]
pub(crate) struct Holds {
    pub versions: Vec<Version>,
    /// Each issue by the key that it is asked by.
    pub issues: BTreeMap<String, Issue>,
    /// The project's properties by their keys.
    pub properties: BTreeMap<String, Value>,
    /// Each deployment by its pipeline, its place and its number, the last
    /// that was taken.
    pub deployments: BTreeMap<(String, String, u64), Value>,
    /// The tokens given to the client.
    tokens: Vec<String>,
    /// Whether the account's token has scopes, so the site takes none of it.
    scoped: bool,
    faults: Vec<Fault>,
}

/// Jira, held by a test until it is dropped.
pub(crate) struct Jira {
    served: Loopback,
    holds: Arc<Mutex<Holds>>,
}

fn locked(holds: &Mutex<Holds>) -> MutexGuard<'_, Holds> {
    holds.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether `asked` changes what Jira holds.
fn writes(asked: &Asked) -> bool {
    asked.method != "GET" && !asked.path.ends_with("/oauth/token")
}

impl Jira {
    /// A site that holds the project and each of `issues` in it.
    pub fn with(issues: &[&str]) -> Jira {
        let holds: Arc<Mutex<Holds>> = Arc::default();
        for key in issues {
            let issue = Issue {
                key: key.to_string(),
                fix_versions: vec![],
            };
            locked(&holds).issues.insert(key.to_string(), issue);
        }
        let held = Arc::clone(&holds);
        let served = Loopback::start(move |asked: &Asked| locked(&held).reply(asked));
        Jira { served, holds }
    }

    /// A client that asks this one.
    pub fn client(&self) -> Client {
        Client::over(self.served.address())
    }

    /// What Jira holds, to read or to set.
    pub fn holds(&self) -> MutexGuard<'_, Holds> {
        locked(&self.holds)
    }

    /// The version named `name`, where the project holds one, and one alone.
    pub fn version(&self, name: &str) -> Option<Version> {
        let holds = self.holds();
        let mut named = holds.versions.iter().filter(|version| version.name == name);
        let first = named.next().cloned();
        assert_eq!(named.next(), None, "two versions are named {name}");
        first
    }

    /// The names of the fix versions of the issue asked by `key`.
    pub fn fixed_in(&self, key: &str) -> Vec<String> {
        let holds = self.holds();
        let names = holds.issues[key].fix_versions.iter().map(|id| {
            let version = holds.versions.iter().find(|version| version.id == *id);
            version
                .expect("a version that the project holds")
                .name
                .clone()
        });
        names.collect()
    }

    /// A version that a person made, by its name.
    pub fn made_by_hand(&self, name: &str, description: &str, released: bool) {
        let mut holds = self.holds();
        let id = holds.next_id();
        holds.versions.push(Version {
            id,
            name: name.into(),
            description: description.into(),
            released,
            archived: false,
            day: None,
        });
    }

    /// The account's token has scopes, so [`API`] alone takes it.
    pub fn scoped(self) -> Jira {
        self.holds().scoped = true;
        self
    }

    /// Each request sent so far, in order.
    pub fn asked(&self) -> Vec<Asked> {
        self.served.asked()
    }

    /// Each request so far that changes what Jira holds, or would.
    pub fn writes(&self) -> Vec<Asked> {
        self.asked().into_iter().filter(writes).collect()
    }

    /// The `nth` request from now, the first being 1, is answered `status`
    /// and `body` and changes nothing.
    pub fn fails(&self, nth: usize, status: u16, body: &str) {
        self.befalls(|_| true, nth, false, Kind::Refused(status, body.into()));
    }

    /// The `nth` write from now is answered `status`, as [`Jira::fails`].
    pub fn fails_write(&self, nth: usize, status: u16, body: &str) {
        self.befalls(writes, nth, false, Kind::Refused(status, body.into()));
    }

    /// Each request from now whose path holds `path` is answered `status`
    /// and `body` and changes nothing.
    pub fn fails_each(&self, path: &'static str, status: u16, body: &str) {
        let of = move |asked: &Asked| asked.path.contains(path);
        self.befalls(of, 1, true, Kind::Refused(status, body.into()));
    }

    /// The `nth` write from now is taken, and its answer never arrives.
    pub fn loses_answer_to_write(&self, nth: usize) {
        self.befalls(writes, nth, false, Kind::Lost);
    }

    /// The `nth` request from now is sent on to `address`.
    pub fn sends_on(&self, nth: usize, address: String) {
        self.befalls(|_| true, nth, false, Kind::SentOn(address));
    }

    /// Nothing befalls a request from now.
    pub fn mends(&self) {
        self.holds().faults.clear();
    }

    fn befalls(
        &self,
        of: impl Fn(&Asked) -> bool + Send + 'static,
        nth: usize,
        lasts: bool,
        what: Kind,
    ) {
        self.holds().faults.push(Fault {
            of: Box::new(of),
            after: nth - 1,
            lasts,
            what,
        });
    }
}

/// An answer of `status` with `body`.
type Answer = (u16, Value);

/// A refusal in the form of Jira's REST API.
fn refused(status: u16, message: impl Into<String>) -> Answer {
    let mut error = example(ERROR);
    error["errorMessages"] = json!([message.into()]);
    error["errors"] = json!({});
    error["status"] = json!(status);
    (status, error)
}

/// A refusal in the form of the deployments interface.
fn malformed(message: impl Into<String>) -> Answer {
    (400, json!([{ "message": message.into() }]))
}

/// The first key of `object` that is not among `known`.
fn unknown<'a>(object: &'a Map<String, Value>, known: &[&str]) -> Option<&'a str> {
    let mut keys = object.keys().map(String::as_str);
    keys.find(|key| !known.contains(key))
}

/// The object that `asked` carries.
fn body(asked: &Asked) -> Result<Map<String, Value>, Answer> {
    match serde_json::from_slice(&asked.body) {
        Ok(Value::Object(body)) => Ok(body),
        _ => Err(refused(400, "the request body is missing or no object")),
    }
}

fn encoded(credential: &str) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(credential);
    format!("Basic {encoded}")
}

impl Holds {
    fn next_id(&self) -> String {
        (10_000 + self.versions.len()).to_string()
    }

    /// The answer to `asked`, or what befalls it.
    fn reply(&mut self, asked: &Asked) -> Reply {
        let mut befalls = None;
        for (at, fault) in self.faults.iter_mut().enumerate() {
            if !(fault.of)(asked) {
                continue;
            }
            match fault.after {
                0 if befalls.is_none() => befalls = Some(at),
                0 => {}
                _ => fault.after -= 1,
            }
        }
        let what = befalls.map(|at| match self.faults[at].lasts {
            true => match &self.faults[at].what {
                Kind::Refused(status, body) => Kind::Refused(*status, body.clone()),
                Kind::Lost => Kind::Lost,
                Kind::SentOn(address) => Kind::SentOn(address.clone()),
            },
            false => self.faults.remove(at).what,
        });
        match what {
            Some(Kind::Refused(status, body)) => (status, body).into(),
            Some(Kind::SentOn(address)) => Reply {
                status: 302,
                headers: vec![("Location", address)],
                ..Reply::default()
            },
            what => {
                let (status, body) = self.answer(asked);
                let body = match body {
                    Value::Null => String::new(),
                    body => body.to_string(),
                };
                Reply {
                    lost: what.is_some(),
                    ..(status, body).into()
                }
            }
        }
    }

    fn answer(&mut self, asked: &Asked) -> Answer {
        let path = asked.path.trim_start_matches('/');
        let (host, path) = path.split_once('/').unwrap_or((path, ""));
        let parts: Vec<&str> = path.split('/').collect();
        let method = asked.method.as_str();
        let basic = asked.header("authorization") == Some(&encoded(ACCOUNT));
        match (host, method, parts.as_slice()) {
            (SITE, "GET", ["_edge", "tenant_info"]) => {
                let mut tenant = example(TENANT);
                tenant["cloudId"] = json!(CLOUD);
                (200, tenant)
            }
            (SITE, _, ["rest", "api", "3", rest @ ..]) => match basic && !self.scoped {
                true => self.rest(asked, rest),
                false => refused(401, "Client must be authenticated to access this resource."),
            },
            (API, _, ["ex", "jira", CLOUD, "rest", "api", "3", rest @ ..]) => {
                match basic && self.scoped {
                    true => self.rest(asked, rest),
                    false => (401, json!({ "code": 401, "message": "Unauthorized" })),
                }
            }
            (API, "POST", ["oauth", "token"]) => self.token(asked),
            (API, _, ["jira", "deployments", "0.1", "cloud", CLOUD, rest @ ..]) => {
                let bearer = asked.header("authorization").unwrap_or_default();
                let token = bearer.strip_prefix("Bearer ").unwrap_or_default();
                // The credential may write and has no read.
                match self.tokens.iter().any(|given| given == token) {
                    true if method == "POST" && rest == ["bulk"] => self.deployment(asked),
                    _ => (401, Value::Null),
                }
            }
            _ => refused(404, format!("the documentation names no {method} {path}")),
        }
    }

    /// The platform's REST API, version 3, at `parts` below it.
    fn rest(&mut self, asked: &Asked, parts: &[&str]) -> Answer {
        let method = asked.method.as_str();
        let queries: &[&str] = match (method, parts) {
            ("GET", ["project", _, "version"]) => &["startAt", "maxResults"],
            ("GET", ["issue", _]) => &["fields"],
            ("PUT", ["issue", _]) => &["notifyUsers"],
            _ => &[],
        };
        if let Some((key, _)) = asked
            .query
            .iter()
            .find(|(k, _)| !queries.contains(&k.as_str()))
        {
            return refused(
                400,
                format!("the query {key} is not one that this stand-in reads"),
            );
        }
        if let ["project", key, ..] = parts {
            if *key != PROJECT {
                return refused(404, format!("No project could be found with key '{key}'."));
            }
        }
        let answered = match (method, parts) {
            ("GET", ["project", _]) => {
                let mut project = example(PROJECT_ANSWER);
                project["id"] = json!(PROJECT_ID.to_string());
                project["key"] = json!(PROJECT);
                Ok((200, project))
            }
            ("GET", ["project", _, "version"]) => Ok(self.page(asked)),
            ("GET", ["project", _, "properties", key]) => Ok(self.property(key)),
            ("PUT", ["project", _, "properties", key]) => self.set_property(asked, key),
            ("POST", ["version"]) => self.make(asked),
            ("PUT", ["version", id]) => self.change(asked, id),
            ("GET", ["issue", key]) => Ok(self.issue(key)),
            ("PUT", ["issue", key]) => self.edit(asked, key),
            _ => Ok(refused(404, "the documentation names no such address")),
        };
        answered.unwrap_or_else(|refusal| refusal)
    }

    /// `version` as Jira answers it, over the example's own.
    fn shown(version: &Version, example: &Value) -> Value {
        let mut shown = example.clone();
        shown["id"] = json!(version.id);
        shown["self"] = json!(format!("https://{SITE}/rest/api/3/version/{}", version.id));
        shown["name"] = json!(version.name);
        shown["description"] = json!(version.description);
        shown["released"] = json!(version.released);
        shown["archived"] = json!(version.archived);
        let object = shown.as_object_mut().expect("a version is an object");
        for key in ["releaseDate", "userReleaseDate"] {
            object.remove(key);
        }
        if let Some(day) = &version.day {
            object.insert("releaseDate".into(), json!(day));
        }
        if version.description.is_empty() {
            object.remove("description");
        }
        shown
    }

    fn page(&self, asked: &Asked) -> Answer {
        let number = |name: &str, given: usize| {
            asked
                .query(name)
                .map_or(Some(given), |text| text.parse().ok())
        };
        let (Some(from), Some(most)) = (number("startAt", 0), number("maxResults", 50)) else {
            return refused(400, "startAt and maxResults are numbers");
        };
        let mut page = example(VERSIONS);
        let mut each = page["values"][0].take();
        each["projectId"] = json!(PROJECT_ID);
        let size = most.min(PAGE);
        let rest = self.versions.iter().skip(from).take(size);
        let values: Vec<Value> = rest.map(|version| Holds::shown(version, &each)).collect();
        let last = from + values.len() >= self.versions.len();
        page["isLast"] = json!(last);
        page["startAt"] = json!(from);
        page["maxResults"] = json!(size);
        page["total"] = json!(self.versions.len());
        page["values"] = json!(values);
        if last {
            page.as_object_mut().expect("a page").remove("nextPage");
        }
        (200, page)
    }

    fn property(&self, key: &str) -> Answer {
        let Some(value) = self.properties.get(key) else {
            return refused(404, "The property does not exist.");
        };
        let mut property = example(PROPERTY);
        property["key"] = json!(key);
        property["value"] = value.clone();
        (200, property)
    }

    fn set_property(&mut self, asked: &Asked, key: &str) -> Result<Answer, Answer> {
        let value: Value = serde_json::from_slice(&asked.body)
            .map_err(|_| refused(400, "the value of a property is JSON"))?;
        if key.len() > 255 || asked.body.len() > 32_768 {
            return Err(refused(400, "a property's key or value is too long"));
        }
        let made = self.properties.insert(key.into(), value).is_none();
        Ok((if made { 201 } else { 200 }, Value::Null))
    }

    /// What the members of `body` make of `version`.
    fn taken(version: &mut Version, body: &Map<String, Value>) -> Result<(), Answer> {
        let wrong = |key: &str| refused(400, format!("the member {key} is of another form"));
        for (key, value) in body {
            let text = value.as_str().map(str::to_string).ok_or_else(|| wrong(key));
            let truth = value.as_bool().ok_or_else(|| wrong(key));
            match key.as_str() {
                "name" => version.name = text?,
                "description" => version.description = text?,
                "releaseDate" => {
                    let day = text?;
                    let seconds = timber_seams::utc_seconds(&format!("{day}T00:00:00Z"));
                    seconds.ok_or_else(|| wrong(key))?;
                    version.day = Some(day);
                }
                "released" => version.released = truth?,
                "archived" => version.archived = truth?,
                _ => {}
            }
        }
        if version.name.is_empty() || version.name.chars().count() > 255 {
            return Err(refused(400, "a version's name has 1 to 255 characters"));
        }
        if version.description.len() > 16_384 {
            return Err(refused(
                400,
                "a version's description has 16,384 bytes at most",
            ));
        }
        Ok(())
    }

    fn make(&mut self, asked: &Asked) -> Result<Answer, Answer> {
        let body = body(asked)?;
        // The documentation calls `released` not applicable here.
        const KNOWN: &[&str] = &[
            "archived",
            "description",
            "name",
            "projectId",
            "releaseDate",
        ];
        if let Some(key) = unknown(&body, KNOWN) {
            return Err(refused(400, format!("a new version takes no {key}")));
        }
        if body.get("projectId") != Some(&json!(PROJECT_ID)) {
            return Err(refused(404, "The project was not found."));
        }
        let mut version = Version {
            id: self.next_id(),
            name: String::new(),
            description: String::new(),
            released: false,
            archived: false,
            day: None,
        };
        Holds::taken(&mut version, &body)?;
        if self.versions.iter().any(|held| held.name == version.name) {
            let said = "A version with this name already exists in this project.";
            return Err(refused(400, said));
        }
        let mut shown = Holds::shown(&version, &example(VERSION));
        shown["project"] = json!(PROJECT);
        shown["projectId"] = json!(PROJECT_ID);
        self.versions.push(version);
        Ok((201, shown))
    }

    fn change(&mut self, asked: &Asked, id: &str) -> Result<Answer, Answer> {
        let body = body(asked)?;
        const KNOWN: &[&str] = &["archived", "description", "name", "released", "releaseDate"];
        if let Some(key) = unknown(&body, KNOWN) {
            return Err(refused(400, format!("a version's change takes no {key}")));
        }
        let version = self.versions.iter_mut().find(|version| version.id == id);
        let version = version.ok_or_else(|| refused(404, "Could not find version."))?;
        let mut changed = version.clone();
        Holds::taken(&mut changed, &body)?;
        *version = changed;
        Ok((200, Holds::shown(version, &example(VERSION))))
    }

    fn issue(&self, key: &str) -> Answer {
        let Some(issue) = self.issues.get(key) else {
            return refused(
                404,
                "Issue does not exist or you do not have permission to see it.",
            );
        };
        let mut shown = example(ISSUE);
        shown["key"] = json!(issue.key);
        let each = shown["fields"]["fixVersions"][0].take();
        let fixed = issue.fix_versions.iter().filter_map(|id| {
            let version = self.versions.iter().find(|version| version.id == *id);
            version.map(|version| Holds::shown(version, &each))
        });
        shown["fields"] = json!({ "fixVersions": fixed.collect::<Vec<Value>>() });
        (200, shown)
    }

    fn edit(&mut self, asked: &Asked, key: &str) -> Result<Answer, Answer> {
        let body = body(asked)?;
        let wrong = || refused(400, "Operation value must be a list of { add: { id } }");
        if let Some(key) = unknown(&body, &["update"]) {
            return Err(refused(
                400,
                format!("this stand-in reads no {key} of an edit"),
            ));
        }
        let update = body
            .get("update")
            .and_then(Value::as_object)
            .ok_or_else(wrong)?;
        if let Some(key) = unknown(update, &["fixVersions"]) {
            return Err(refused(400, format!("Field '{key}' cannot be set.")));
        }
        let edits = update.get("fixVersions").and_then(Value::as_array);
        let mut added = Vec::new();
        for edit in edits.ok_or_else(wrong)? {
            let object = edit.as_object().filter(|edit| edit.len() == 1);
            let id = object
                .and_then(|edit| edit["add"]["id"].as_str())
                .ok_or_else(wrong)?;
            if !self.versions.iter().any(|version| version.id == id) {
                return Err(refused(
                    400,
                    format!("Version with id '{id}' does not exist"),
                ));
            }
            added.push(id.to_string());
        }
        let missing = || {
            refused(
                404,
                "Issue does not exist or you do not have permission to see it.",
            )
        };
        let issue = self.issues.get_mut(key).ok_or_else(missing)?;
        for id in added {
            if !issue.fix_versions.contains(&id) {
                issue.fix_versions.push(id);
            }
        }
        Ok((204, Value::Null))
    }

    fn token(&mut self, asked: &Asked) -> Answer {
        let (id, secret) = CLIENT.split_once(':').expect("a client's two sides");
        let wanted = json!({
            "audience": API,
            "grant_type": "client_credentials",
            "client_id": id,
            "client_secret": secret,
        });
        if serde_json::from_slice::<Value>(&asked.body).ok() != Some(wanted) {
            let said = "access_denied";
            return (
                401,
                json!({ "error": said, "error_description": "Unauthorized" }),
            );
        }
        let token = format!("client-token-{}", self.tokens.len() + 1);
        self.tokens.push(token.clone());
        let mut answer = example(TOKEN);
        answer["access_token"] = json!(token);
        (200, answer)
    }

    /// Each token given so far is over.
    pub fn end_tokens(&mut self) {
        let ended = self.tokens.iter_mut();
        ended.for_each(|token| *token = format!("ended {token}"));
    }

    fn deployment(&mut self, asked: &Asked) -> Answer {
        let Ok(body) = body(asked) else {
            return malformed("the payload is no object");
        };
        if let Some(key) = unknown(&body, &["properties", "deployments", "providerMetadata"]) {
            return malformed(format!("the payload takes no {key}"));
        }
        let sent = body.get("deployments").and_then(Value::as_array);
        let Some([sent]) = sent.map(Vec::as_slice) else {
            return malformed("this stand-in takes one deployment at a time");
        };
        let (key, issues) = match deployment_of(sent) {
            Ok(read) => read,
            Err(said) => return malformed(said),
        };
        let named = json!({
            "pipelineId": key.0,
            "environmentId": key.1, // boom: allow environment
            "deploymentSequenceNumber": key.2,
        });
        let (known, unknown): (Vec<String>, Vec<String>) = issues
            .into_iter()
            .partition(|issue| self.issues.contains_key(issue));
        let mut answer = example(DEPLOYMENTS);
        answer["unknownIssueKeys"] = json!(unknown);
        answer["unknownAssociations"][0]["values"] = json!(unknown);
        if unknown.is_empty() {
            answer["unknownAssociations"] = json!([]);
        }
        if known.is_empty() {
            answer["acceptedDeployments"] = json!([]);
            answer["rejectedDeployments"][0]["key"] = named;
            let said = "The deployment is associated with unknown issue keys alone.";
            answer["rejectedDeployments"][0]["errors"] = json!([{ "message": said }]);
            return (202, answer);
        }
        answer["acceptedDeployments"] = json!([named]);
        answer["rejectedDeployments"] = json!([]);
        // One of a number that is not above the last is no failure, and
        // changes nothing.
        let number = |deployment: &Value| deployment["updateSequenceNumber"].as_u64();
        let held = self.deployments.get(&key).and_then(number);
        if held < number(sent) {
            self.deployments.insert(key, sent.clone());
        }
        (202, answer)
    }
}

/// The names that `sent`, one deployment, has and the issues that it is on;
/// or what the documentation says that it may not be.
fn deployment_of(sent: &Value) -> Result<((String, String, u64), Vec<String>), String> {
    /// The object `value`, with each of `needed` and nothing beside `others`.
    fn held<'a>(
        value: &'a Value,
        needed: &[&str],
        others: &[&str],
    ) -> Result<&'a Map<String, Value>, String> {
        let object = value.as_object().ok_or("a member is no object")?;
        if let Some(key) = needed.iter().find(|key| !object.contains_key(**key)) {
            return Err(format!("{key} is required"));
        }
        let known: Vec<&str> = needed.iter().chain(others).copied().collect();
        match unknown(object, &known) {
            Some(key) => Err(format!("{key} is not a member that is known")),
            None => Ok(object),
        }
    }
    fn text(value: &Value, key: &str, most: usize) -> Result<String, String> {
        let text = value[key]
            .as_str()
            .ok_or_else(|| format!("{key} is a string"))?;
        match (1..=most).contains(&text.chars().count()) {
            true => Ok(text.into()),
            false => Err(format!("{key} has 1 to {most} characters")),
        }
    }
    fn number(value: &Value, key: &str) -> Result<u64, String> {
        value[key]
            .as_u64()
            .ok_or_else(|| format!("{key} is a number"))
    }
    fn address(value: &Value) -> Result<(), String> {
        let url = text(value, "url", 2_000)?;
        let url = url::Url::parse(&url).map_err(|e| format!("url: {e}"))?;
        url.has_host()
            .then_some(())
            .ok_or("url names a host".into())
    }
    fn one_of(value: &Value, key: &str, known: &[&str]) -> Result<(), String> {
        let text = text(value, key, 255)?;
        let known = known.contains(&text.as_str());
        known.then_some(()).ok_or(format!("{key} is not {text}"))
    }
    held(
        sent,
        &[
            "deploymentSequenceNumber",
            "updateSequenceNumber",
            "displayName",
            "url",
            "description",
            "lastUpdated",
            "state",
            "pipeline",
            "environment", // boom: allow environment
            "associations",
        ],
        &["label", "duration", "schemaVersion"],
    )?;
    text(sent, "displayName", 255)?;
    text(sent, "description", 255)?;
    if !sent["label"].is_null() {
        text(sent, "label", 255)?;
    }
    address(sent)?;
    let at = text(sent, "lastUpdated", 32)?;
    timber_seams::utc_seconds(&at).ok_or("lastUpdated is a time")?;
    const STATES: &[&str] = &[
        "unknown",
        "pending",
        "in_progress",
        "cancelled",
        "failed",
        "rolled_back",
        "successful",
    ];
    one_of(sent, "state", STATES)?;
    number(sent, "updateSequenceNumber")?;
    let pipeline = &sent["pipeline"];
    held(pipeline, &["id", "displayName", "url"], &[])?;
    text(pipeline, "displayName", 255)?;
    address(pipeline)?;
    let place = &sent["environment"]; // boom: allow environment
    held(place, &["id", "displayName", "type"], &[])?;
    text(place, "displayName", 255)?;
    const TYPES: &[&str] = &[
        "unmapped",
        "development",
        "testing",
        "staging",
        "production",
    ];
    one_of(place, "type", TYPES)?;
    let associations = sent["associations"]
        .as_array()
        .ok_or("associations is a list")?;
    let mut issues = Vec::new();
    for association in associations {
        held(association, &["associationType", "values"], &[])?;
        one_of(
            association,
            "associationType",
            &["issueKeys", "issueIdOrKeys"],
        )?;
        let values = association["values"].as_array().ok_or("values is a list")?;
        for value in values {
            issues.push(value.as_str().ok_or("a value is a string")?.to_string());
        }
    }
    if associations.len() > 3 || !(1..=500).contains(&issues.len()) {
        return Err("a deployment has 1 to 500 associations".into());
    }
    let key = (
        text(pipeline, "id", 255)?,
        text(place, "id", 255)?,
        number(sent, "deploymentSequenceNumber")?,
    );
    Ok((key, issues))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use timber_seams::Secret;
    use ureq::http::Method;

    use super::super::{Answered, Ask, Credential, Key};
    use super::*;

    const WITHIN: Duration = Duration::from_secs(5);

    fn ask(jira: &Jira, key: &Key, method: Method, path: &str, body: Option<Value>) -> Answered {
        let host = match path.starts_with("/jira/") {
            true => API,
            false => SITE,
        };
        let ask = Ask {
            method,
            host,
            path,
            key: Some(key),
            body,
            within: WITHIN,
        };
        jira.client().ask(&ask).unwrap()
    }

    fn account() -> Key {
        let account = Secret::new(ACCOUNT.as_bytes().to_vec());
        Credential::read(&account, "").ok().unwrap().basic(SITE)
    }

    fn client(jira: &Jira) -> Key {
        let client = Secret::new(CLIENT.as_bytes().to_vec());
        let client = Credential::read(&client, "").ok().unwrap();
        jira.client().token(&client, None, WITHIN).ok().unwrap()
    }

    fn bulk() -> String {
        format!("/jira/deployments/0.1/cloud/{CLOUD}/bulk")
    }

    fn deployment(number: u64, state: &str, issue: &str) -> Value {
        json!({ "deployments": [{
            "deploymentSequenceNumber": 4,
            "updateSequenceNumber": number,
            "displayName": "site 1.2.0",
            "url": "https://acme.example/runs/1",
            "description": "a line",
            "lastUpdated": "2026-12-25T10:00:00Z",
            "state": state,
            "pipeline": { "id": "p", "displayName": "site stable", "url": "https://acme.example" },
            "environment": { "id": "e", "displayName": "site/production", "type": "production" }, // boom: allow environment
            "associations": [{ "associationType": "issueIdOrKeys", "values": [issue] }],
        }] })
    }

    /// Each file names the page of Jira's documentation that it is from.
    #[test]
    fn each_example_names_its_page() {
        for file in [
            PROJECT_ANSWER,
            VERSIONS,
            VERSION,
            ISSUE,
            PROPERTY,
            ERROR,
            TENANT,
            TOKEN,
            DEPLOYMENTS,
        ] {
            let read: Value = serde_json::from_str(file).unwrap();
            let page = read["page"].as_str().unwrap();
            assert!(page.starts_with("https://developer.atlassian.com/cloud/jira/"));
            assert!(read["answer"].is_object(), "{page}");
        }
    }

    #[test]
    fn a_version_is_made_changed_and_answered_as_the_documentation_shows() {
        let jira = Jira::with(&["SHOP-9"]);
        let key = account();
        let project: Value = ask(&jira, &key, Method::GET, "/rest/api/3/project/SHOP", None)
            .read()
            .unwrap();
        assert_eq!(
            (&project["id"], &project["key"]),
            (&json!("10400"), &json!("SHOP"))
        );
        assert_eq!(project["assigneeType"], "PROJECT_LEAD", "the example's own");

        let path = "/rest/api/3/version";
        let version = json!({ "name": "v1", "projectId": PROJECT_ID, "description": "one" });
        let made = ask(&jira, &key, Method::POST, path, Some(version.clone()));
        assert_eq!(made.status(), 201);
        let made: Value = made.read().unwrap();
        assert_eq!(
            (&made["name"], &made["released"]),
            (&json!("v1"), &json!(false))
        );
        let again = ask(&jira, &key, Method::POST, path, Some(version));
        assert_eq!(
            again.said(),
            "400 Bad Request: A version with this name already exists in this project."
        );

        let id = made["id"].as_str().unwrap();
        let change = json!({ "released": true, "releaseDate": "2026-12-25" });
        let path = format!("/rest/api/3/version/{id}");
        assert_eq!(
            ask(&jira, &key, Method::PUT, &path, Some(change)).status(),
            200
        );
        let held = jira.version("v1").unwrap();
        assert_eq!(
            (held.released, held.day.as_deref()),
            (true, Some("2026-12-25"))
        );

        let edit = json!({ "update": { "fixVersions": [{ "add": { "id": id } }] } });
        let path = "/rest/api/3/issue/SHOP-9?notifyUsers=false";
        assert_eq!(
            ask(&jira, &key, Method::PUT, path, Some(edit)).status(),
            204
        );
        assert_eq!(jira.fixed_in("SHOP-9"), ["v1"]);
        let path = "/rest/api/3/issue/SHOP-9?fields=fixVersions";
        let issue: Value = ask(&jira, &key, Method::GET, path, None).read().unwrap();
        assert_eq!(issue["fields"]["fixVersions"][0]["name"], "v1");
        assert_eq!(jira.writes().len(), 4);
    }

    #[test]
    fn versions_are_answered_page_by_page() {
        let jira = Jira::with(&[]);
        for name in ["a", "b", "c"] {
            jira.made_by_hand(name, "", false);
        }
        let page = |from: usize| -> Value {
            let path = format!("/rest/api/3/project/SHOP/version?startAt={from}&maxResults=50");
            ask(&jira, &account(), Method::GET, &path, None)
                .read()
                .unwrap()
        };
        let (first, last) = (page(0), page(2));
        assert_eq!(
            (&first["isLast"], &last["isLast"]),
            (&json!(false), &json!(true))
        );
        assert_eq!(first["values"].as_array().unwrap().len(), PAGE);
        assert_eq!(last["values"][0]["name"], "c");
    }

    #[test]
    fn a_property_is_kept_as_it_was_sent() {
        let jira = Jira::with(&[]);
        let (key, path) = (account(), "/rest/api/3/project/SHOP/properties/timber-1");
        assert_eq!(ask(&jira, &key, Method::GET, path, None).status(), 404);
        let put = |value: Value| ask(&jira, &key, Method::PUT, path, Some(value)).status();
        assert_eq!((put(json!({ "a": 1 })), put(json!({ "a": 2 }))), (201, 200));
        let held: Value = ask(&jira, &key, Method::GET, path, None).read().unwrap();
        assert_eq!(held, json!({ "key": "timber-1", "value": { "a": 2 } }));
    }

    #[test]
    fn what_the_documentation_does_not_name_is_refused() {
        let jira = Jira::with(&["SHOP-9"]);
        let key = account();
        let refused = [
            (
                Method::POST,
                "/rest/api/3/version",
                json!({ "name": "v1", "projectId": PROJECT_ID, "colour": 1 }),
            ),
            (
                Method::POST,
                "/rest/api/3/version",
                json!({ "name": "v1", "projectId": PROJECT_ID, "released": true }),
            ),
            (
                Method::PUT,
                "/rest/api/3/issue/SHOP-9",
                json!({ "update": { "colour": [] } }),
            ),
            (
                Method::PUT,
                "/rest/api/3/issue/SHOP-9?quiet=1",
                json!({ "update": {} }),
            ),
            (Method::GET, "/rest/api/3/versions", Value::Null),
            (Method::GET, "/rest/api/3/project/OTHER", Value::Null),
        ];
        for (method, path, body) in refused {
            let status = ask(&jira, &key, method, path, Some(body)).status();
            assert!([400, 404].contains(&status), "{path} answered {status}");
        }
        assert!(jira.holds().versions.is_empty());

        let key = client(&jira);
        for (member, value) in [
            ("colour", json!("red")),
            ("state", json!("done")),
            ("url", json!("run 1")),
            ("description", json!("x".repeat(256))),
            ("associations", json!([])),
        ] {
            let mut sent = deployment(1, "in_progress", "SHOP-9");
            sent["deployments"][0][member] = value;
            let answered = ask(&jira, &key, Method::POST, &bulk(), Some(sent));
            assert_eq!(answered.status(), 400, "{member}");
        }
        assert!(jira.holds().deployments.is_empty());
    }

    /// A deployment is replaced by one of a greater number alone, one on no
    /// issue that Jira knows is not taken, and none is read.
    #[test]
    fn a_deployment_is_ordered_by_its_number_and_never_read() {
        let jira = Jira::with(&["SHOP-9"]);
        let key = client(&jira);
        let state = || {
            let holds = jira.holds();
            let held: Vec<&Value> = holds.deployments.values().map(|d| &d["state"]).collect();
            json!(held)
        };
        for (number, sent, held) in [
            (2, "in_progress", "in_progress"),
            (3, "successful", "successful"),
            (3, "failed", "successful"),
            (1, "failed", "successful"),
        ] {
            let sent = deployment(number, sent, "SHOP-9");
            let answered = ask(&jira, &key, Method::POST, &bulk(), Some(sent));
            assert_eq!(answered.status(), 202);
            assert_eq!(state(), json!([held]));
        }
        let sent = deployment(9, "failed", "UTF-8");
        let answered = ask(&jira, &key, Method::POST, &bulk(), Some(sent));
        let answered: Value = answered.read().unwrap();
        assert_eq!(answered["unknownIssueKeys"], json!(["UTF-8"]));
        assert_eq!(answered["acceptedDeployments"], json!([]));
        assert_eq!(state(), json!(["successful"]));

        let one = format!(
            "/jira/deployments/0.1/cloud/{CLOUD}/pipelines/p/environments/e/deployments/4" // boom: allow environment
        );
        assert_eq!(ask(&jira, &key, Method::GET, &one, None).status(), 401);
        jira.holds().end_tokens();
        let sent = deployment(10, "failed", "SHOP-9");
        assert_eq!(
            ask(&jira, &key, Method::POST, &bulk(), Some(sent)).status(),
            401
        );
    }

    #[test]
    fn the_nth_request_fails_and_an_answer_is_lost_after_its_write() {
        let jira = Jira::with(&[]);
        let key = account();
        let path = "/rest/api/3/project/SHOP/properties/timber-1";
        jira.fails(2, 503, "");
        let read = || ask(&jira, &key, Method::GET, path, None).status();
        assert_eq!((read(), read(), read()), (404, 503, 404));

        jira.fails_write(1, 500, "");
        assert_eq!(read(), 404);
        let put = Some(json!({}));
        assert_eq!(
            ask(&jira, &key, Method::PUT, path, put.clone()).status(),
            500
        );
        assert_eq!(read(), 404);

        jira.loses_answer_to_write(1);
        let lost = jira.client().ask(&Ask {
            method: Method::PUT,
            host: SITE,
            path,
            key: Some(&key),
            body: put,
            within: WITHIN,
        });
        assert!(lost.is_err());
        assert_eq!(read(), 200);

        jira.fails_each("/properties/", 429, "");
        assert_eq!((read(), read()), (429, 429));
        jira.mends();
        assert_eq!(read(), 200);
    }
}
