//! GitHub told of each deploy by timber's own code: one deployment of the
//! version's tag, its states as the deploy goes, and the earlier ones of the
//! same installation and channel inactive once it succeeded
//! (timbers-action-records-each-deploy-on-github,
//! timbers-forge-entry-names-the-version-it-applied). It reads what GitHub
//! holds to find timber's own entries, never to decide a deploy
//! (a-forges-entry-of-a-deploy-decides-nothing).

mod address;
mod gh;
#[cfg(test)]
mod scripted;
#[cfg(test)]
mod tests;

use std::time::Duration;

use timber_seams::{
    AppliedBy, CredentialName, Deploy, DeployState, Given, InstallationAddress,
    REPOSITORY_COMPONENT,
};

use super::{key_of, said, Bound, Told};
use crate::credentials::sign_in::trimmed;
use crate::profiles::workflow::{self, github::JOB_TOKEN};
use address::anyone_can_open;
use gh::{Backend, Gh, Left, New, Payload, Record, Status};

pub use gh::DEFINITION;

/// The adapter that this code tells, where the repository defines none of
/// its name.
pub(super) const NAME: &str = "github";

/// The job's own token, where GitHub Actions runs the deploy; none elsewhere,
/// where a token is a key as any other.
pub(super) fn run_gives(runs: Option<&AppliedBy>) -> Option<CredentialName> {
    let token = || CredentialName::of(JOB_TOKEN).expect("the token's name is a credential's");
    workflow::github::runs(runs).then(token)
}

/// How many characters GitHub takes in a status's description.
const DESCRIPTION: usize = 140;

/// GitHub, told of one deploy.
pub(super) struct Github<'a> {
    backend: Box<dyn Backend + 'a>,
    /// The name that GitHub groups the installation's deployments under.
    of: String,
    tag: String,
    payload: Payload,
    address: String,
    run: Option<String>,
    /// The deployment that this apply made or took.
    own: Option<u64>,
    /// Whether one was asked for, so its answer may have been lost.
    asked: bool,
    /// Whether [`own`](Github::own) is shown as active.
    active: bool,
}

/// The address that GitHub shows `deploy` at, one that anyone can open; or
/// why it shows no deploy of the installation, whatever key there is
/// (a-forge-shows-a-deploy-only-where-anyone-can-open-it).
pub(super) fn shown(deploy: &Deploy) -> Result<&InstallationAddress, String> {
    let installation = &deploy.installation;
    let Some(address) = &deploy.address else {
        return Err(format!(
            "GitHub shows no deploy of {installation}, since it names no `address`"
        ));
    };
    if !anyone_can_open(address.as_str()) {
        return Err(format!(
            "GitHub shows no deploy of {installation}, since its address {address} is not \
             one that anyone can open"
        ));
    }
    Ok(address)
}

impl<'a> Github<'a> {
    /// GitHub through `gh`, told of `deploy`, which it shows at `address`,
    /// with the token in `given`; or why it is not told.
    pub fn of(
        bound: &'a Bound,
        deploy: &Deploy,
        address: &InstallationAddress,
        given: &Given,
    ) -> Result<Github<'a>, String> {
        let repository = bound.repository.clone().map_err(|not| said(&not))?;
        let (name, token) = key_of(given).ok_or("it was handed no token")?;
        let token = trimmed(token.as_bytes());
        let named = name.to_string();
        let gh = Gh::new(&bound.github, &bound.checkout, repository, token, named)?;
        Ok(Github::over(bound, deploy, address, Box::new(gh)))
    }

    /// GitHub as `backend` reaches it.
    fn over(
        bound: &Bound,
        deploy: &Deploy,
        address: &InstallationAddress,
        backend: Box<dyn Backend + 'a>,
    ) -> Github<'a> {
        let installation = &deploy.installation;
        let component = installation.component.as_ref();
        let component = component.map_or(REPOSITORY_COMPONENT, |component| component.as_str());
        Github {
            backend,
            of: format!("{component}-{}", installation.name),
            tag: deploy.version.tag().to_string(),
            payload: Payload {
                drive: bound.drive.clone(),
                component: component.to_string(),
                installation: installation.name.to_string(),
                channel: deploy.channel.to_string(),
                version: deploy.version.version().to_string(),
            },
            address: address.to_string(),
            run: bound.run.clone(),
            own: None,
            asked: false,
            active: false,
        }
    }

    /// Whether `record` is timber's entry of the same drive, installation
    /// and channel, of any version.
    fn of_this(&self, record: &Record) -> bool {
        record.payload.as_ref().is_some_and(|theirs| {
            let version = self.payload.version.clone();
            let theirs = Payload {
                version,
                ..theirs.clone()
            };
            theirs == self.payload
        })
    }

    /// Whether `record` is timber's entry of the same deploy's version, its
    /// tag among it where GitHub still holds that.
    fn of_version(&self, record: &Record) -> bool {
        record.payload.as_ref() == Some(&self.payload)
            && record.tag.as_ref().is_none_or(|tag| *tag == self.tag)
    }

    fn records(&self, left: Left<'_>) -> Result<Vec<Record>, String> {
        self.backend.records(&self.of, left)
    }

    /// This apply's deployment: the one it has, the one it asked for whose
    /// answer was lost, which has no status yet, or one made now.
    fn made(&mut self, left: Left<'_>) -> Result<u64, String> {
        if let Some(own) = self.own {
            return Ok(own);
        }
        if self.asked {
            let records = self.records(left)?;
            let lost = |record: &&Record| self.of_version(record) && record.state == "PENDING";
            if let Some(number) = records.iter().find(lost).map(|record| record.number) {
                self.own = Some(number);
                return Ok(number);
            }
        }
        self.asked = true;
        let new = New {
            tag: self.tag.clone(),
            of: self.of.clone(),
            payload: self.payload.clone(),
            auto_merge: false,
            required_contexts: [],
        };
        let number = self.backend.create(&new, left)?;
        self.own = Some(number);
        Ok(number)
    }

    /// `state` set on the deployment `number`, with the run's address.
    fn set(&self, number: u64, status: Status, left: Left<'_>) -> Result<(), String> {
        let log_url = self.run.clone();
        let status = Status { log_url, ..status };
        self.backend.status(number, &status, left)
    }

    /// This version shown as active, on the deployment that this apply made
    /// or on the version's newest, and each other entry of the installation
    /// and channel made inactive.
    fn succeeded(&mut self, left: Left<'_>) -> Result<(), String> {
        if self.own.is_none() {
            let records = self.records(left)?;
            if let Some(newest) = records.iter().find(|record| self.of_version(record)) {
                self.active = is_active(newest);
                self.own = Some(newest.number);
            }
        }
        let own = self.made(left)?;
        if !self.active {
            let status = Status {
                state: "success",
                address: Some(self.address.clone()),
                ..Status::default()
            };
            self.set(own, status, left)?;
            self.active = true;
        }
        for other in self.records(left)? {
            if other.number != own && self.of_this(&other) && !is_over(&other) {
                let status = Status {
                    state: "inactive",
                    ..Status::default()
                };
                self.backend.status(other.number, &status, left)?;
            }
        }
        Ok(())
    }
}

/// Whether GitHub shows `record` as what runs.
fn is_active(record: &Record) -> bool {
    matches!(record.state.as_str(), "ACTIVE" | "SUCCESS")
}

/// Whether `record` is inactive or failed already.
fn is_over(record: &Record) -> bool {
    let over = ["INACTIVE", "FAILURE", "ERROR", "DESTROYED"];
    over.contains(&record.state.as_str())
}

impl Told for Github<'_> {
    fn told(&mut self, state: &DeployState, left: &dyn Fn() -> Duration) -> Result<(), String> {
        let status = match state {
            DeployState::Started => Status {
                state: "in_progress",
                ..Status::default()
            },
            DeployState::Failed { why } => Status {
                state: "failure",
                description: Some(why.to_string().chars().take(DESCRIPTION).collect()),
                ..Status::default()
            },
            DeployState::Succeeded => return self.succeeded(left),
            // The earlier deployments were made inactive at `succeeded`.
            DeployState::Inactive { .. } => return Ok(()),
        };
        let number = self.made(left)?;
        self.set(number, status, left)
    }

    fn shows_the_end(&self) -> bool {
        self.active
    }
}
