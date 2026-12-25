//! Jira told of each deploy by timber's own code: one deployment on the
//! version's issues for each move of the channel that is deployed, and its
//! states as the deploy goes
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
//!
//! It reads nothing back, since Jira gives this credential no read. A
//! deployment is named by its installation, its channel and the number of its
//! move, and each state of it is numbered above the one before, so a state
//! that is sent again changes nothing (a-forges-entry-of-a-deploy-decides-nothing).
//!
//! The key is the id and the secret of an OAuth credential of the site's,
//! sent to Atlassian's own host alone for a token that ends by itself
//! (timber-keeps-no-credential).

#[cfg(test)]
mod tests;

use std::time::{Duration, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};
use timber_seams::{
    utc, Deploy, DeployState, Given, IntegrationName, ToolTold, Untold, REPOSITORY_COMPONENT,
};
use timber_verify::policy::site_host;
use ureq::http::Method;

use super::{key_of, said, Bound, Told};
use crate::profiles::jira::{Answered, Ask, Credential, Key, API};

/// The adapter that this code tells, where the repository defines none of
/// its name.
pub(super) const NAME: &str = "jira";

/// The form of the key, as the line that refuses one says it.
const FORM: &str = "<client id>:<client secret>";

/// How many issues Jira takes on one deployment.
const ISSUES: usize = 500;

/// How many characters Jira takes in a name or a description.
const TEXT: usize = 255;

/// The kinds of place that Jira knows, by the name of the installation.
const KINDS: [&str; 4] = ["development", "testing", "staging", "production"];

/// A deploy that Jira is told of: the address that its deployment carries
/// where the apply has no run, and the version's issues.
pub(super) struct Shown {
    address: String,
    issues: Vec<String>,
}

/// What Jira is told of `deploy` with; or why it is told nothing, whatever
/// key there is.
pub(super) fn shown(deploy: &Deploy) -> Result<Shown, String> {
    let installation = &deploy.installation;
    let address = deploy.address.as_ref().ok_or_else(|| {
        format!("Jira shows no deploy of {installation}, since it names no `address`")
    })?;
    let version = deploy.version.version();
    let issues = deploy.version.issues();
    let issues = issues.map_err(|not| format!("its issues are not known: {}", said(&not)))?;
    if issues.is_empty() {
        return Err(format!("the commits of {version} name no issue"));
    }
    Ok(Shown {
        address: address.to_string(),
        issues: issues.iter().map(ToString::to_string).collect(),
    })
}

/// Jira, told of one deploy.
pub(super) struct Jira<'a> {
    bound: &'a Bound,
    integration: IntegrationName,
    deploy: Deploy,
    site: String,
    credential: Credential,
    issues: Vec<String>,
    /// The address of the run, or the installation's own.
    address: String,
    /// The id of the site's cloud, once it was read.
    cloud: Option<String>,
    /// What the credential was traded for, until Jira does not take it.
    token: Option<Key>,
    /// The state that is told, with its number and its time, the same for
    /// each try of it.
    state: Option<(DeployState, u64, String)>,
    /// Whether the deploy started.
    started: bool,
    /// Whether Jira is told no more of the deploy.
    over: bool,
}

impl<'a> Jira<'a> {
    /// Jira at the site that `tool` names, told of `deploy` as `shown` says
    /// with the credential in `given`; or why it is not told.
    pub fn of(
        bound: &'a Bound,
        tool: &ToolTold,
        deploy: &Deploy,
        shown: Shown,
        given: &Given,
    ) -> Result<Jira<'a>, String> {
        let site = tool.settings.get("site").and_then(|site| site_host(site));
        let site = site.ok_or("its integration names no `site` that timber can ask")?;
        let (name, secret) = key_of(given).ok_or("it was handed no key")?;
        let credential = Credential::read(secret, FORM);
        let credential = credential.map_err(|said| format!("its key {name}: {said}"))?;
        let Shown {
            address,
            mut issues,
        } = shown;
        let left_out = issues.len().saturating_sub(ISSUES);
        if left_out > 0 {
            issues.truncate(ISSUES);
            bound.say(&format!(
                "{} is told of {ISSUES} issues of {}, the most that Jira takes, and {left_out} \
                 were left out",
                tool.integration,
                deploy.version.version()
            ));
        }
        Ok(Jira {
            bound,
            integration: tool.integration.clone(),
            deploy: deploy.clone(),
            site: site.into(),
            credential,
            issues,
            address: bound.run.clone().unwrap_or(address),
            cloud: None,
            token: None,
            state: None,
            started: false,
            over: false,
        })
    }

    /// The number and the time of `state`: the time in milliseconds, or one
    /// above the last state's where the clock is not past it.
    fn numbered(&mut self, state: &DeployState) -> (u64, String) {
        if let Some((held, number, at)) = &self.state {
            if held == state {
                return (*number, at.clone());
            }
        }
        let now = crate::clock::now().duration_since(UNIX_EPOCH);
        let now = now.unwrap_or_default();
        let last = self.state.as_ref().map_or(0, |(_, number, _)| *number);
        let number = u64::try_from(now.as_millis()).unwrap_or(last);
        let (number, at) = (number.max(last + 1), utc(now.as_secs()));
        self.state = Some((state.clone(), number, at.clone()));
        (number, at)
    }

    /// The deployment of the deploy's move, in `state`; none for a state that
    /// Jira does not have.
    fn deployment(&mut self, state: &DeployState) -> Option<Value> {
        let (number, at) = self.numbered(state);
        let Deploy {
            installation,
            channel,
            version,
            ..
        } = &self.deploy;
        let component = installation.component.as_ref();
        let component = component.map_or(REPOSITORY_COMPONENT, |component| component.as_str());
        let name = installation.name.as_str();
        let version = version.version();
        let (state, description) = match state {
            DeployState::Started => ("in_progress", format!("{version} goes to {installation}")),
            DeployState::Succeeded => ("successful", format!("{installation} runs {version}")),
            DeployState::Failed { why } => ("failed", why.to_string()),
            DeployState::Inactive { .. } => return None,
        };
        let cut = |text: String| text.chars().take(TEXT).collect::<String>();
        let id = |of: &str| id(&[&self.bound.drive, component, of]);
        Some(json!({
            "schemaVersion": "1.0",
            "deploymentSequenceNumber": self.deploy.number,
            "updateSequenceNumber": number,
            "displayName": cut(format!("{component} {version}")),
            "label": cut(version.to_string()),
            "url": self.address,
            "description": cut(description),
            "lastUpdated": at,
            "state": state,
            "pipeline": {
                "id": id(channel.as_str()),
                "displayName": cut(format!("{component} {channel}")),
                "url": self.address,
            },
            "environment": { // boom: allow environment
                "id": id(name),
                "displayName": cut(installation.to_string()),
                "type": KINDS.iter().find(|kind| **kind == name).unwrap_or(&"unmapped"),
            },
            "associations": [{ "associationType": "issueIdOrKeys", "values": self.issues }],
        }))
    }

    /// `body` sent with the token that there is, or with a new one where Jira
    /// takes that no more.
    fn sent(&mut self, body: &Value, left: &dyn Fn() -> Duration) -> Result<Answered, String> {
        let client = &self.bound.jira;
        if self.cloud.is_none() {
            self.cloud = Some(client.cloud_id(&self.site, left())?);
        }
        let cloud = self.cloud.as_deref().unwrap_or_default();
        let path = format!("/jira/deployments/0.1/cloud/{cloud}/bulk");
        let ask = |key: &Key| {
            client.ask(&Ask {
                method: Method::POST,
                host: API,
                path: &path,
                key: Some(key),
                body: Some(body.clone()),
                within: left(),
            })
        };
        if let Some(key) = &self.token {
            let answered = ask(key)?;
            if answered.status() != 401 {
                return Ok(answered);
            }
        }
        let key = client.token(&self.credential, self.token.as_ref(), left())?;
        let answered = ask(&key);
        self.token = Some(key);
        answered
    }

    /// Jira is told no more of the deploy, which the run says with `why`.
    fn ends(&mut self, why: String) {
        self.over = true;
        self.bound.say_untold(&Untold {
            integration: self.integration.clone(),
            installation: self.deploy.installation.clone(),
            version: self.deploy.version.version().clone(),
            state: None,
            why,
        });
    }
}

/// The name that timber gives a thing of Jira's: `timber-` and the first 32
/// hexadecimal characters of the SHA-256 of `parts`.
fn id(parts: &[&str]) -> String {
    let hash = Sha256::digest(parts.join("/").as_bytes());
    let hash: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("timber-{}", &hash[..32])
}

/// What Jira answers to one deployment that it read.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Read {
    accepted_deployments: Vec<Value>,
    rejected_deployments: Vec<Rejected>,
    unknown_issue_keys: Vec<String>,
    unknown_associations: Vec<Unknown>,
}

#[derive(Deserialize)]
struct Rejected {
    #[serde(default)]
    errors: Vec<Message>,
}

#[derive(Deserialize)]
struct Message {
    message: String,
}

#[derive(Deserialize)]
struct Unknown {
    #[serde(default)]
    values: Vec<String>,
}

impl Read {
    /// Whether Jira knows none of `issues`.
    fn knows_none(&self, issues: &[String]) -> bool {
        let of = self.unknown_associations.iter().flat_map(|of| &of.values);
        let unknown: Vec<&String> = self.unknown_issue_keys.iter().chain(of).collect();
        issues.iter().all(|issue| unknown.contains(&issue))
    }

    /// Jira's own words for a deployment that it did not take.
    fn words(&self) -> String {
        let errors = self.rejected_deployments.iter().flat_map(|r| &r.errors);
        let words: Vec<&str> = errors.map(|error| error.message.as_str()).collect();
        words.join("; ")
    }
}

impl Told for Jira<'_> {
    fn told(&mut self, state: &DeployState, left: &dyn Fn() -> Duration) -> Result<(), String> {
        const NAMED: &str = "the deployment";
        if self.over {
            return Ok(());
        }
        match state {
            DeployState::Started => self.started = true,
            // Which deployment Jira holds is not known, and the version of
            // this move may run already.
            DeployState::Failed { .. } if !self.started => {
                self.ends("the deploy did not start".into());
                return Ok(());
            }
            _ => {}
        }
        let Some(deployment) = self.deployment(state) else {
            return Ok(());
        };
        let body = json!({
            "deployments": [deployment],
            "providerMetadata": { "product": "timber" },
        });
        let answered = self.sent(&body, left)?;
        if !answered.is_taken() {
            return Err(format!("{NAMED}: {}", answered.said()));
        }
        let read: Read = answered.read().map_err(|e| format!("{NAMED}: {e}"))?;
        if !read.accepted_deployments.is_empty() {
            return Ok(());
        }
        if read.knows_none(&self.issues) {
            self.ends(format!("Jira knows none of {}", self.issues.join(", ")));
            return Ok(());
        }
        let words = self.token.as_ref().map(|key| key.shown(&read.words()));
        let words = words.filter(|words| !words.is_empty());
        let words = words.unwrap_or_else(|| "it gave no reason".into());
        Err(format!("{NAMED}: Jira did not take it: {words}"))
    }
}
