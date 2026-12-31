//! The fake tools: what each tool that a repository turned on is told of a
//! deploy, recorded in order among the calls of the other fakes
//! ([`Fake::in_order`]), with the names of the keys it was handed and each
//! line of what it was not told. A test makes a tool take nothing, or has it
//! told of no deploy, with words of its own.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;
use timber_seams::{
    AppliedBy, CredentialName, Deploy, DeployState, Given, IntegrationName, Seam, SeamError,
    SeamResult, Secret, Source, Telling, ToolTold, Tools, Untold,
};

use crate::Fake;

/// The fake tools' operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolsOp {
    Open,
    Tell,
    Untold,
    BeforeUnread,
}

/// The words of each tool that takes nothing and of each that is told of no
/// deploy, each key handed, what was not told, and each deploy whose version
/// before could not be read.
#[derive(Clone, Debug, Default)]
pub struct ToolsState {
    takes_nothing: BTreeMap<IntegrationName, String>,
    left_out: BTreeMap<IntegrationName, String>,
    handed: BTreeMap<IntegrationName, BTreeMap<CredentialName, Secret>>,
    withheld: BTreeMap<IntegrationName, BTreeSet<CredentialName>>,
    untold: Vec<Untold>,
    before_unread: Vec<Untold>,
    gives: Vec<(IntegrationName, AppliedBy, CredentialName)>,
    unknown: BTreeMap<IntegrationName, String>,
}

/// The tools in memory.
pub type FakeTools = Fake<ToolsState, ToolsOp>;

impl Default for FakeTools {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeTools {
    /// Tools that take each state.
    pub fn new() -> Self {
        Fake::with(Seam::Host, ToolsState::default())
    }

    /// From now `integration`'s tool takes no state, answering `words`.
    pub fn takes_nothing(&self, integration: &str, words: &str) {
        self.state()
            .takes_nothing
            .insert(IntegrationName::new(integration), words.into());
    }

    /// From now `runs`, where it runs a deploy, gives the credential `name` to
    /// tell `integration`'s tool; nothing does where a test names none.
    pub fn credential_given_by(&self, integration: &str, runs: AppliedBy, name: &str) {
        let name = CredentialName::of(name).expect("a test names a credential's name");
        self.state()
            .gives
            .push((IntegrationName::new(integration), runs, name));
    }

    /// From now nothing defines `integration`'s adapter, in the words `why`.
    pub fn knows_no(&self, integration: &str, why: &str) {
        self.state()
            .unknown
            .insert(IntegrationName::new(integration), why.into());
    }

    /// From now `integration`'s tool is told of no deploy, for `why`.
    pub fn leaves_out(&self, integration: &str, why: &str) {
        self.state()
            .left_out
            .insert(IntegrationName::new(integration), why.into());
    }

    /// Each state that a tool was told, taken or not, in order: its
    /// integration and the state's word.
    pub fn told(&self) -> Vec<(String, String)> {
        let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_string();
        self.calls()
            .iter()
            .filter(|call| call.op == ToolsOp::Tell)
            .map(|call| {
                (
                    text(&call.given["integration"]),
                    text(&call.given["state"]["state"]),
                )
            })
            .collect()
    }

    /// What was not told, in order.
    pub fn untold_lines(&self) -> Vec<Untold> {
        self.state().untold.clone()
    }

    /// Each tool that was not told which version a deploy replaced, in order.
    pub fn befores_unread(&self) -> Vec<Untold> {
        self.state().before_unread.clone()
    }

    /// The keys that `integration`'s tool was handed, which the record of
    /// calls never holds (timber-keeps-no-credential).
    pub fn handed(&self, integration: &str) -> BTreeMap<CredentialName, Secret> {
        let handed = self
            .state()
            .handed
            .get(&IntegrationName::new(integration))
            .cloned();
        handed.unwrap_or_default()
    }

    /// The names that `integration`'s tool was told to keep from its program
    /// ([`Given::withheld`]).
    pub fn withheld(&self, integration: &str) -> Option<BTreeSet<CredentialName>> {
        let integration = IntegrationName::new(integration);
        self.state().withheld.get(&integration).cloned()
    }
}

/// The words that `not` was scripted with.
fn words(not: SeamError) -> String {
    match not {
        SeamError::Unreadable(not) => not.said.unwrap_or(not.what),
        SeamError::Refused(not) => not.said.unwrap_or_default(),
        SeamError::Absent(not) => not.what,
    }
}

impl Tools for FakeTools {
    /// The credential that a test said `runs` gives, unreadable where it said
    /// that nothing defines the tool. It is no call of [`Fake::calls`], since
    /// it tells nobody anything.
    fn run_gives_credential(
        &self,
        tool: &ToolTold,
        runs: Option<&AppliedBy>,
    ) -> SeamResult<Option<CredentialName>> {
        let state = self.state();
        if let Some(why) = state.unknown.get(&tool.integration) {
            let source = Source::new(Seam::Host, "fake");
            return Err(SeamError::unreadable(
                &source,
                "the policy",
                Some(why.clone()),
            ));
        }
        let of = |(integration, by, _): &&(IntegrationName, AppliedBy, CredentialName)| {
            *integration == tool.integration && Some(by) == runs
        };
        Ok(state.gives.iter().find(of).map(|(_, _, name)| name.clone()))
    }

    fn open(
        &self,
        tool: &ToolTold,
        deploy: &Deploy,
        key: &dyn Fn() -> Result<Given, String>,
    ) -> Result<Box<dyn Telling + '_>, String> {
        // A tool left out has no key asked for.
        let left_out = self.state().left_out.contains_key(&tool.integration);
        let key = if left_out { Given::none() } else { key()? };
        let keys: Vec<&CredentialName> = key.names().collect();
        let given = json!({ "tool": tool, "deploy": deploy, "keys": keys });
        let integration = tool.integration.clone();
        self.ask(
            ToolsOp::Open,
            given,
            format!("the telling of {integration}"),
            |state, source| {
                let handed = state.handed.entry(integration.clone()).or_default();
                for name in key.names() {
                    if let Some(secret) = key.secret(name) {
                        handed.insert(name.clone(), secret.clone());
                    }
                }
                if let Some(names) = key.withheld() {
                    state.withheld.insert(integration.clone(), names.clone());
                }
                match state.left_out.get(&integration) {
                    Some(why) => Err(SeamError::unreadable(
                        source,
                        "the deploy",
                        Some(why.clone()),
                    )),
                    None => Ok(()),
                }
            },
        )
        .map_err(words)?;
        Ok(Box::new(FakeTelling {
            tools: self.clone(),
            integration,
            deploy: deploy.clone(),
        }))
    }

    fn untold(&self, untold: &Untold) {
        // A record alone, whose answer nothing reads.
        let _ = self.ask(ToolsOp::Untold, json!(untold), "nothing", |state, _| {
            state.untold.push(untold.clone());
            Ok(())
        });
    }

    fn before_unread(&self, untold: &Untold) {
        let given = json!(untold);
        let _ = self.ask(ToolsOp::BeforeUnread, given, "nothing", |state, _| {
            state.before_unread.push(untold.clone());
            Ok(())
        });
    }
}

/// One tool's telling, recorded in [`FakeTools`].
struct FakeTelling {
    tools: FakeTools,
    integration: IntegrationName,
    deploy: Deploy,
}

impl Telling for FakeTelling {
    fn tell(&mut self, state: &DeployState) -> Result<(), String> {
        let integration = &self.integration;
        let given = json!({ "integration": integration, "deploy": self.deploy, "state": state });
        self.tools
            .ask(
                ToolsOp::Tell,
                given,
                format!("what {integration} took"),
                |state, source| match state.takes_nothing.get(integration) {
                    Some(words) => Err(SeamError::unreadable(
                        source,
                        "a state",
                        Some(words.clone()),
                    )),
                    None => Ok(()),
                },
            )
            .map_err(words)
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{
        ChannelName, Digest, Fingerprint, InstallationId, InstallationName, TargetProfile,
        Verified, Version,
    };

    use super::*;

    fn tracker() -> ToolTold {
        ToolTold {
            integration: IntegrationName::new("tracker"),
            adapter: TargetProfile::new("tracker"),
            credential: None,
            definition: None,
            settings: Default::default(),
            pass_env: Vec::new(),
            installations: vec![live()],
        }
    }

    fn live() -> InstallationId {
        InstallationId {
            component: None,
            name: InstallationName::new("live"),
        }
    }

    fn deploy() -> Deploy {
        Deploy {
            installation: live(),
            channel: ChannelName::new("stable"),
            number: 1,
            address: None,
            version: Verified::new(
                Digest::of(b"index"),
                Version::new("1.2.0"),
                "v1.2.0",
                Source::new(Seam::Store, "fake"),
            ),
        }
    }

    /// The states and the keys' names are recorded, and no key's value.
    #[test]
    fn the_fake_tools_record_each_state_and_the_names_of_the_keys() {
        let tools = FakeTools::new();
        let name = CredentialName::of("TRACKER").unwrap();
        let secret = Secret::new(b"tracker-token-9a8b7c".to_vec());
        let key = Given::none().with(name.clone(), secret.clone(), Fingerprint::new("f"));
        let mut telling = tools
            .open(&tracker(), &deploy(), &|| Ok(key.clone()))
            .unwrap();
        for state in [DeployState::Started, DeployState::Succeeded] {
            telling.tell(&state).unwrap();
        }
        let told = |state: &str| ("tracker".to_string(), state.to_string());
        assert_eq!(tools.told(), [told("started"), told("succeeded")]);
        let calls = tools.calls();
        assert_eq!(calls[0].given["keys"], json!(["TRACKER"]));
        assert_eq!(calls[1].given["deploy"], json!(deploy()));
        assert_eq!(tools.handed("tracker"), [(name, secret)].into());
        assert!(!format!("{calls:?}").contains("9a8b7c"));
    }

    #[test]
    fn the_fake_tools_take_nothing_where_a_test_says_so() {
        let tools = FakeTools::new();
        tools.takes_nothing("tracker", "503");
        let mut telling = tools
            .open(&tracker(), &deploy(), &|| Ok(Given::none()))
            .unwrap();
        assert_eq!(telling.tell(&DeployState::Started), Err("503".into()));
        assert_eq!(tools.told().len(), 1);
        tools.leaves_out("tracker", "it has no address");
        let unasked = || panic!("a key was asked for a tool left out");
        let not = tools.open(&tracker(), &deploy(), &unasked).err();
        assert_eq!(not.as_deref(), Some("it has no address"));
    }

    #[test]
    fn the_fake_tools_record_what_was_not_told() {
        let tools = FakeTools::new();
        let untold = Untold {
            integration: IntegrationName::new("tracker"),
            installation: live(),
            version: Version::new("1.2.0"),
            state: Some(DeployState::Failed {
                why: timber_seams::Failure::unreported(&live()),
            }),
            why: "503".into(),
        };
        tools.untold(&untold);
        assert_eq!(tools.untold_lines(), [untold]);
        assert_eq!(tools.calls()[0].op, ToolsOp::Untold);
    }

    #[test]
    fn the_fake_tools_record_the_version_before_told_and_unread() {
        let tools = FakeTools::new();
        let none = || Ok(Given::none());
        let mut telling = tools.open(&tracker(), &deploy(), &none).unwrap();
        let before = timber_seams::Before {
            version: Version::new("1.1.0"),
            index: Digest::of(b"before"),
            tag: "v1.1.0".into(),
            issues: Ok(vec![]),
        };
        let before = Box::new(before);
        telling.tell(&DeployState::Inactive { before }).unwrap();
        assert_eq!(tools.told()[0].1, "inactive");
        let told = tools.calls().pop().unwrap().given;
        assert_eq!(told["state"]["before"]["version"], "1.1.0");
        let unread = Untold {
            integration: IntegrationName::new("tracker"),
            installation: live(),
            version: Version::new("1.2.0"),
            state: None,
            why: "the drive store is away".into(),
        };
        tools.before_unread(&unread);
        assert_eq!(tools.befores_unread(), [unread]);
        assert!(tools.untold_lines().is_empty());
    }

    #[test]
    fn the_fake_tools_give_the_credential_that_a_test_sets_and_no_other() {
        let tools = FakeTools::new();
        let builds = AppliedBy::Ci("builds".into());
        let host = AppliedBy::Kind("builds".into());
        tools.credential_given_by("tracker", builds.clone(), "BUILDS_TOKEN");
        let gives = |runs| tools.run_gives_credential(&tracker(), runs);
        assert_eq!(
            gives(Some(&builds)),
            Ok(CredentialName::of("BUILDS_TOKEN").ok())
        );
        assert_eq!(gives(Some(&host)), Ok(None));
        assert_eq!(gives(None), Ok(None));
        tools.knows_no("tracker", "nothing defines tracker");
        let not = gives(Some(&builds)).unwrap_err();
        assert!(not.to_string().contains("nothing defines tracker"));
        assert!(tools.calls().is_empty());
    }

    /// The calls of two fakes sort into the order in which they were asked.
    #[test]
    fn the_fake_tools_are_told_in_order_among_the_other_fakes() {
        let (tools, kept) = (FakeTools::new(), crate::FakeKept::new());
        let mut telling = tools
            .open(&tracker(), &deploy(), &|| Ok(Given::none()))
            .unwrap();
        let installation = timber_seams::Installation {
            name: InstallationName::new("live"),
            channel: timber_seams::ChannelId::new(None, ChannelName::new("stable")),
            waits: false,
            settings: json!({}),
        };
        telling.tell(&DeployState::Started).unwrap();
        timber_seams::KeptAddresses::address(&kept, &installation).unwrap();
        telling.tell(&DeployState::Succeeded).unwrap();
        let [_, started, succeeded] = <[_; 3]>::try_from(tools.in_order()).unwrap();
        let between = kept.in_order().remove(0).0;
        assert!(started.0 < between && between < succeeded.0);
    }
}
