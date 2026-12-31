//! The tools that a repository turned on, which an apply tells of each
//! deploy
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys):
//! what the policy answers of each, the deploy and its states as a tool is
//! told them, and the binding's way to tell one. No tool decides anything
//! (a-forges-entry-of-a-deploy-decides-nothing).

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{
    AppliedBy, ChannelId, ChannelName, ComponentName, CredentialName, Digest, Ended, Given,
    InstallationAddress, InstallationName, IssueKey, SeamError, SeamResult, TargetProfile,
    Verified, Version, REPOSITORY_COMPONENT,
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
/// definition of the tell as written, none where timber's own tells it;
/// `settings`, those of the integration's table that timber's own code tells
/// it with, by their keys; `pass_env`, the host's variables that the table names
/// for a program that tells it; and the installations that it is told of, in
/// their order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolTold {
    pub integration: IntegrationName,
    pub adapter: TargetProfile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<CredentialName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pass_env: Vec<String>,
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

    /// Whether a program of the repository's own tells it, and no code of
    /// timber's. Such a tool alone is told [`DeployState::Inactive`]: GitHub's
    /// telling marks the older deployments by itself, and Jira has no such
    /// state.
    pub fn told_by_a_program(&self) -> bool {
        self.definition.is_some()
    }
}

/// The deploy that a tool is told of: its installation, the channel that
/// the installation follows, the number of the move that it deploys in the
/// channel's chain, the first being 1, its address where it has one, and the
/// version, which the core verified before it names it to any tool. An apply
/// of one move again has the same number, and a later move a greater one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Deploy {
    pub installation: InstallationId,
    pub channel: ChannelName,
    pub number: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<InstallationAddress>,
    pub version: Verified,
}

/// A step of a deploy after its version is judged, up to the target's own
/// apply, by the name that timber gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The store that the version's record names, opened again.
    Store,
    /// The settings of the target that name outputs.
    Settings,
    /// The version that the target says the installation should run.
    Desired,
    /// The keys that the target is handed.
    Keys,
    /// The version's file of each output that the settings name.
    Files,
    /// The target's apply.
    Apply,
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Step::Store => "the read of the version's store",
            Step::Settings => "the read of the target's settings",
            Step::Desired => "the check of the channel's version",
            Step::Keys => "the read of the deploy's keys",
            Step::Files => "the check of the version's files",
            Step::Apply => "the target's apply",
        })
    }
}

/// How a step ended that failed: what a [`SeamError`] says of it without
/// one of its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Code(i32),
    Limit(Duration),
    Refused,
    Absent,
    /// It ended in no way that has a number: its program did not start or
    /// was ended by a signal, or what it answered could not be read.
    Unread,
}

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            End::Code(code) => write!(f, "ended with exit code {code}"),
            End::Limit(limit) => {
                write!(f, "was ended at its limit of {} seconds", limit.as_secs())
            }
            End::Refused => f.write_str("was refused"),
            End::Absent => f.write_str("found something missing"),
            End::Unread => f.write_str("did not finish"),
        }
    }
}

/// Why a deploy failed, as each tool is told it: one of a closed list of
/// lines in timber's own words, with the installation. It is made from no
/// text, so no command, path, address or word of a program that a target
/// runs can be in it, and with them no key
/// (no-tool-repeats-a-secret-or-a-private-name). The apply's own answer
/// holds those words, in the output of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    installation: InstallationId,
    /// The step that failed and how it ended; none where the target's apply
    /// ended well and no report of it was recorded.
    ended: Option<(Step, End)>,
}

impl Failure {
    /// The deploy to `installation` ended at `step`, which answered `not`.
    pub fn at(installation: &InstallationId, step: Step, not: &SeamError) -> Failure {
        let end = match not {
            SeamError::Absent(_) => End::Absent,
            SeamError::Refused(_) => End::Refused,
            SeamError::Unreadable(u) => match u.ended {
                Some(Ended::Code(code)) => End::Code(code),
                Some(Ended::Limit(limit)) => End::Limit(limit),
                None => End::Unread,
            },
        };
        Failure {
            installation: installation.clone(),
            ended: Some((step, end)),
        }
    }

    /// The target's apply to `installation` ended well, and the deploy has no
    /// recorded report.
    pub fn unreported(installation: &InstallationId) -> Failure {
        Failure {
            installation: installation.clone(),
            ended: None,
        }
    }
}

/// The one line of it, which holds no control character: one in the
/// installation's name is left out.
impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.ended {
            Some((step, end)) => write!(f, "{step} {end}")?,
            None => f.write_str("the deploy ended with no recorded report")?,
        }
        let installation = self.installation.to_string();
        write!(f, " ({})", installation.replace(char::is_control, ""))
    }
}

impl Serialize for Failure {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// The version that a deploy replaced on its installation, as the
/// installation's newest report before the deploy names it, with its tag and
/// the issues that its commits name, or the answer given in their place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Before {
    pub version: Version,
    pub index: Digest,
    pub tag: String,
    pub issues: SeamResult<Vec<IssueKey>>,
}

/// How far a deploy is, as a tool is told it; and, once it succeeded, that
/// the version before it is inactive.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum DeployState {
    Started,
    Succeeded,
    Failed { why: Failure },
    Inactive { before: Box<Before> },
}

impl DeployState {
    /// `started`, `succeeded`, `failed` or `inactive`.
    pub fn as_str(&self) -> &'static str {
        match self {
            DeployState::Started => "started",
            DeployState::Succeeded => "succeeded",
            DeployState::Failed { .. } => "failed",
            DeployState::Inactive { .. } => "inactive",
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
    /// The name of the credential that `runs`, what runs a deploy, gives to
    /// tell `tool` of it, whatever `credential` its table names; none where
    /// it gives none, and where nothing runs the deploy, so `tool`'s key is
    /// the one that its table names. A tool whose adapter nothing defines is
    /// unreadable, as the policy that names it is, and never none. It is
    /// answered from the binding's code alone: it opens no credential and
    /// tells nobody anything.
    fn run_gives_credential(
        &self,
        tool: &ToolTold,
        runs: Option<&AppliedBy>,
    ) -> SeamResult<Option<CredentialName>>;

    /// The telling of `deploy` to `tool`; or why this tool is told nothing
    /// of this deploy. `key` reads the tool's own key, none of the deploy's,
    /// or answers what lacks. It is asked only for a tool that is told of
    /// this deploy, so no key is read for one that is not.
    fn open(
        &self,
        tool: &ToolTold,
        deploy: &Deploy,
        key: &dyn Fn() -> Result<Given, String>,
    ) -> Result<Box<dyn Telling + '_>, String>;

    /// Shows in the run's output what a tool was not told.
    fn untold(&self, untold: &Untold);

    /// Shows in the run's output that a tool was not told which version the
    /// deploy replaced, since that could not be read; `untold` names no
    /// state.
    fn before_unread(&self, untold: &Untold);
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
    use crate::{arbitrary, round_trip, ChannelName, Seam, Source, Why};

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
            settings: Default::default(),
            pass_env: Vec::new(),
            installations: vec![InstallationId {
                component: Some(ComponentName::new("site")),
                name: InstallationName::new("production"),
            }],
        }
    }

    /// Each step and each end gives its line, whatever the answer held: its
    /// program's words, a path, an address and control characters.
    #[test]
    fn failure_is_a_line_of_a_closed_list_and_no_word_of_the_answer() {
        const WORDS: &str = "/srv/key at https://host.example: key-4f5a6b\r\u{1b}[31m\nmore";
        let source = Source::new(Seam::Target, WORDS);
        let unread = |ended| SeamError::unreadable(&source, WORDS, Some(WORDS.into())).ended(ended);
        let steps = [
            (Step::Store, "the read of the version's store"),
            (Step::Settings, "the read of the target's settings"),
            (Step::Desired, "the check of the channel's version"),
            (Step::Keys, "the read of the deploy's keys"),
            (Step::Files, "the check of the version's files"),
            (Step::Apply, "the target's apply"),
        ];
        let limit = Ended::Limit(Duration::from_secs(90));
        let ends = [
            (unread(Some(Ended::Code(3))), "ended with exit code 3"),
            (unread(Some(limit)), "was ended at its limit of 90 seconds"),
            (
                SeamError::refused(&source, Why::Said, Some(WORDS.into())),
                "was refused",
            ),
            (SeamError::absent(&source, WORDS), "found something missing"),
            (unread(None), "did not finish"),
        ];
        let installation = &tracker().installations[0];
        for (step, named) in steps {
            for (not, end) in &ends {
                let failure = Failure::at(installation, step, not);
                assert_eq!(
                    failure.to_string(),
                    format!("{named} {end} (site/production)")
                );
                let state = DeployState::Failed {
                    why: failure.clone(),
                };
                let why = failure.to_string();
                assert_eq!(json!(state), json!({ "state": "failed", "why": why }));
            }
        }
        let odd = InstallationId {
            component: None,
            name: InstallationName::new("a\r\u{1b}b"),
        };
        assert_eq!(
            Failure::unreported(&odd).to_string(),
            "the deploy ended with no recorded report (repository/ab)"
        );
    }

    #[test]
    fn inactive_is_written_with_the_version_before() {
        let index = Digest::of(b"index");
        let before = Before {
            version: Version::new("1.1.0"),
            index: index.clone(),
            tag: "site-v1.1.0".into(),
            issues: Ok(vec!["SHOP-9".parse().unwrap()]),
        };
        let state = DeployState::Inactive {
            before: Box::new(before),
        };
        assert_eq!(state.as_str(), "inactive");
        assert_eq!(
            json!(state),
            json!({
                "state": "inactive",
                "before": {
                    "version": "1.1.0",
                    "index": index,
                    "tag": "site-v1.1.0",
                    "issues": { "Ok": ["SHOP-9"] },
                },
            })
        );
    }

    #[test]
    fn inactive_is_told_where_the_repository_defines_the_tell() {
        assert!(!tracker().told_by_a_program());
        let told = ToolTold {
            definition: Some(json!({ "program": ["tracker"] })),
            ..tracker()
        };
        assert!(told.told_by_a_program());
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
    fn tools_told_with_settings_are_written_with_them() {
        let site = ("site".to_string(), "https://acme.atlassian.net".to_string());
        let told = ToolTold {
            settings: BTreeMap::from([site]),
            ..tracker()
        };
        assert_eq!(
            serde_json::to_value(told).unwrap()["settings"],
            json!({ "site": "https://acme.atlassian.net" })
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
