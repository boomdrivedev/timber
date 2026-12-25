//! The tools that a repository turned on, which an apply tells of each
//! deploy
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys):
//! what the policy answers of each, the deploy and its states as a tool is
//! told them, and the binding's way to tell one. No tool decides anything
//! (a-forges-entry-of-a-deploy-decides-nothing).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    ChannelId, ChannelName, ComponentName, CredentialName, Given, InstallationAddress,
    InstallationName, TargetProfile, Verified, Version, REPOSITORY_COMPONENT,
};

text! {
    /// An integration, by the name of its table, `[integrations.<name>]`.
    IntegrationName
}

/// An installation with its component, none where the repository declares
/// none: two components' installations of one name are two. Written
/// `<component>/<name>`, the component [`REPOSITORY_COMPONENT`] where there
/// is none. Ordered by component, then name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct InstallationId {
    pub component: Option<ComponentName>,
    pub name: InstallationName,
}

impl InstallationId {
    /// The installation `name`, of the component whose `channel` it follows.
    pub fn of(channel: &ChannelId, name: &InstallationName) -> InstallationId {
        InstallationId {
            component: channel.component.clone(),
            name: name.clone(),
        }
    }
}

impl fmt::Display for InstallationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let component = self.component.as_ref().map(ComponentName::as_str);
        write!(
            f,
            "{}/{}",
            component.unwrap_or(REPOSITORY_COMPONENT),
            self.name
        )
    }
}

/// An integration that is on and is told of deploys, as the policy answers
/// it: its name; its adapter; `credential`, the key that timber tells it
/// with, where its table names one; `definition`, the repository's own
/// definition of the tell as written, none where timber's own tells it; and
/// the installations that it is told of, in their order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolTold {
    pub integration: IntegrationName,
    pub adapter: TargetProfile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<CredentialName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<serde_json::Value>,
    pub installations: Vec<InstallationId>,
}

impl ToolTold {
    /// Whether it is told of the deploys of `installation`.
    pub fn told_of(&self, installation: &InstallationId) -> bool {
        self.installations.contains(installation)
    }

    /// Whether telling it takes a key: where its definition names the
    /// variable that holds one, and always where timber's own code tells it.
    pub fn takes_a_key(&self) -> bool {
        self.definition
            .as_ref()
            .is_none_or(|tell| tell.get("credential").is_some())
    }
}

/// `text` on one line, each run of whitespace and control characters one
/// space, so a program's words neither break a line nor move a terminal.
pub fn one_line(text: &str) -> String {
    let words = text.split(|c: char| c.is_whitespace() || c.is_control());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ")
}

/// The deploy that a tool is told of: its installation, the channel that
/// the installation follows, its address where it has one, and the version,
/// which the core verified before it names it to any tool.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Deploy {
    pub installation: InstallationId,
    pub channel: ChannelName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<InstallationAddress>,
    pub version: Verified,
}

/// How far a deploy is, as a tool is told it; `why` is the first line of
/// the answer that ended it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum DeployState {
    Started,
    Succeeded,
    Failed { why: String },
}

impl DeployState {
    /// `started`, `succeeded` or `failed`.
    pub fn as_str(&self) -> &'static str {
        match self {
            DeployState::Started => "started",
            DeployState::Succeeded => "succeeded",
            DeployState::Failed { .. } => "failed",
        }
    }
}

/// What a tool was not told of the deploy of `version` to `installation`:
/// the `state` that it never took, `why` the tool's last words; or, with
/// no state, that it is told nothing of the deploy, and why. No key's value
/// is in it (timber-keeps-no-credential).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Untold {
    pub integration: IntegrationName,
    pub installation: InstallationId,
    pub version: Version,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<DeployState>,
    pub why: String,
}

/// The binding's one way to tell a tool of a deploy
/// (each-seam-is-reached-through-one-interface). It is no seam: the core
/// reads nothing back from it but whether a tool took what it was told.
pub trait Tools {
    /// The telling of `deploy` to `tool`, with `key`, the tool's own and
    /// none of the deploy's; or why this tool is told nothing of this
    /// deploy.
    fn open(
        &self,
        tool: &ToolTold,
        deploy: &Deploy,
        key: Given,
    ) -> Result<Box<dyn Telling + '_>, String>;

    /// Shows in the run's output what a tool was not told.
    fn untold(&self, untold: &Untold);
}

/// One tool told of one deploy, one state at a time.
pub trait Telling {
    /// Tells it `state`, trying for as long as the binding tries; answers
    /// once the tool took it, or with the tool's last words.
    fn tell(&mut self, state: &DeployState) -> Result<(), String>;
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::{arbitrary, round_trip, ChannelName};

    proptest! {
        #[test]
        fn tools_told_read_back_from_their_json(tool in arbitrary::tool_told()) {
            for installation in &tool.installations {
                prop_assert!(tool.told_of(installation));
            }
            round_trip(tool);
        }
    }

    fn tracker() -> ToolTold {
        ToolTold {
            integration: IntegrationName::new("tracker"),
            adapter: TargetProfile::new("tracker"),
            credential: None,
            definition: None,
            installations: vec![InstallationId {
                component: Some(ComponentName::new("site")),
                name: InstallationName::new("production"),
            }],
        }
    }

    #[test]
    fn tools_told_are_written_without_what_they_lack() {
        assert_eq!(
            serde_json::to_value(tracker()).unwrap(),
            json!({
                "integration": "tracker",
                "adapter": "tracker",
                "installations": [{ "component": "site", "name": "production" }],
            })
        );
    }

    #[test]
    fn tools_told_of_an_installation_know_it_by_its_component_too() {
        let of = |component: Option<&str>| {
            let channel = ChannelId::new(component.map(ComponentName::new), ChannelName::new("a"));
            InstallationId::of(&channel, &InstallationName::new("production"))
        };
        assert!(tracker().told_of(&of(Some("site"))));
        assert!(!tracker().told_of(&of(Some("api"))));
        assert!(!tracker().told_of(&of(None)));
        assert_eq!(of(Some("site")).to_string(), "site/production");
        assert_eq!(of(None).to_string(), "repository/production");
    }

    #[test]
    fn tools_told_by_timbers_own_code_take_a_key_and_by_a_program_as_it_says() {
        let by = |definition: Option<serde_json::Value>| ToolTold {
            definition,
            ..tracker()
        };
        assert!(by(None).takes_a_key());
        assert!(!by(Some(json!({ "program": ["tracker"] }))).takes_a_key());
        assert!(by(Some(json!({
            "program": ["tracker"],
            "credentials": "value",
            "credential": "TRACKER_TOKEN",
        })))
        .takes_a_key());
    }
}
