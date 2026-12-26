//! The fake target: a target that is pushed to, answering desired with
//! the head the core hands it; per installation, what it runs or that it
//! cannot be read; whether it holds a marker of what it applied; and the
//! settings keys it reads, which of them name outputs, and the credentials
//! it answers an installation names, as a test scripts it, and the names of the credentials it is
//! handed, never a value (timber-keeps-no-credential). Beside it, the fake
//! maker of targets from definitions, answering each adapter's name with
//! the fake target or the words a test sets (timber-meets-each-system-through-an-adapter).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};
use timber_seams::{
    Adapters, CredentialName, Digest, Given, Head, Installation, InstallationName, OutputName,
    OutputSetting, Running, Seam, SeamError, SeamResult, Secret, Source, Target, TargetProfile,
    Verified,
};

use crate::Fake;

/// The fake target's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetOp {
    Desired,
    Current,
    Apply,
    Report,
    Credentials,
    Outputs,
}

/// What the fake target says of current and report once it holds no
/// marker.
pub const NO_MARKER: &str = "the fake target holds no marker of what it applied";

/// What each installation runs, whether it can be read, whether the
/// target holds a marker, the settings keys it reads, those that name
/// outputs and whether each is required, the credentials each installation
/// names, the note of each one's report, and the time an apply stamps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetState {
    running: BTreeMap<InstallationName, Running>,
    unreadable: BTreeMap<InstallationName, String>,
    marker: bool,
    reads: Option<BTreeSet<String>>,
    outputs: BTreeMap<String, bool>,
    credentials: BTreeMap<InstallationName, BTreeSet<CredentialName>>,
    credential_in: Option<String>,
    notes: BTreeMap<InstallationName, String>,
    now: String,
    handed: BTreeMap<CredentialName, Secret>,
}

/// A target in memory.
pub type FakeTarget = Fake<TargetState, TargetOp>;

impl Default for FakeTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeTarget {
    /// A target whose installations run nothing, which holds a marker of
    /// what it applies and reads every settings key.
    pub fn new() -> Self {
        Fake::with(
            Seam::Target,
            TargetState {
                running: BTreeMap::new(),
                unreadable: BTreeMap::new(),
                marker: true,
                reads: None,
                outputs: BTreeMap::new(),
                credentials: BTreeMap::new(),
                credential_in: None,
                notes: BTreeMap::new(),
                now: "2026-01-01T00:00:00Z".into(),
                handed: BTreeMap::new(),
            },
        )
    }

    /// `installation` runs what `running` says.
    pub fn runs(&self, installation: &InstallationName, running: Running) {
        self.state().running.insert(installation.clone(), running);
    }

    /// `installation`'s state cannot be read, for the reason `words` give.
    pub fn unreadable(&self, installation: &InstallationName, words: impl Into<String>) {
        self.state()
            .unreadable
            .insert(installation.clone(), words.into());
    }

    /// From now the target holds no marker of what it applied: current
    /// and report answer unreadable with [`NO_MARKER`], whatever was
    /// applied.
    pub fn holds_no_marker(&self) {
        self.state().marker = false;
    }

    /// From now the target reads `keys` of an installation's settings and
    /// no other: desired, current and apply answer unreadable naming the
    /// first other key, and nothing is applied
    /// (timber-keeps-no-credential).
    pub fn reads<K: Into<String>>(&self, keys: impl IntoIterator<Item = K>) {
        self.state().reads = Some(keys.into_iter().map(Into::into).collect());
    }

    /// From now the setting `key` names outputs, one as a string or a list
    /// of them, `required` where an installation must give it. The target
    /// answers what the settings it is handed name.
    pub fn names_outputs(&self, key: impl Into<String>, required: bool) {
        self.state().outputs.insert(key.into(), required);
    }

    /// From now each installation's one credential is the one that its
    /// setting `key` names, and an installation that names none is
    /// unreadable naming `key`, whatever [`FakeTarget::credentials`] set.
    pub fn names_credential_in(&self, key: impl Into<String>) {
        self.state().credential_in = Some(key.into());
    }

    /// Each report of `installation` holds the note `note` from now.
    pub fn note(&self, installation: &InstallationName, note: impl Into<String>) {
        self.state().notes.insert(installation.clone(), note.into());
    }

    /// An apply from now converges at `when`, an RFC 3339 time.
    pub fn at(&self, when: impl Into<String>) {
        self.state().now = when.into();
    }

    /// The value of each credential that an operation of the target was
    /// handed, by its name, which its record of calls never holds
    /// (timber-keeps-no-credential).
    pub fn handed(&self) -> BTreeMap<CredentialName, Secret> {
        self.state().handed.clone()
    }

    /// `installation`'s settings name the credentials `names`,
    /// which the target answers each once, in order by name; an
    /// installation a test sets none for names none.
    pub fn credentials<N: Into<String>>(
        &self,
        installation: &InstallationName,
        names: impl IntoIterator<Item = N>,
    ) {
        self.state().credentials.insert(
            installation.clone(),
            names
                .into_iter()
                .map(|n| CredentialName::of(n).expect("a test names a credential's name"))
                .collect(),
        );
    }
}

fn runs(installation: &Installation) -> String {
    format!("what {} runs", installation.name)
}

impl TargetState {
    /// Each credential of `given` kept, as the target's tool is handed it.
    fn hand(&mut self, given: &Given) {
        for name in given.names() {
            if let Some(secret) = given.secret(name) {
                self.handed.insert(name.clone(), secret.clone());
            }
        }
    }

    /// Unreadable naming the first key of `installation`'s settings the
    /// target does not read, where it reads only some
    /// (timber-keeps-no-credential).
    fn settings(&self, installation: &Installation, source: &Source) -> SeamResult<()> {
        let (Some(reads), Some(settings)) = (&self.reads, installation.settings.as_object()) else {
            return Ok(());
        };
        match settings.keys().find(|key| !reads.contains(*key)) {
            None => Ok(()),
            Some(key) => Err(SeamError::unreadable(
                source,
                format!("setting {key} of {}", installation.name),
                Some(format!("the fake target reads no setting {key}")),
            )),
        }
    }

    /// Each setting a test said names outputs, with those
    /// `installation`'s settings give it, in order by key: a required one
    /// left out unreadable naming it, as one of another form is, and
    /// another left out not among them.
    fn outputs(
        &self,
        installation: &Installation,
        source: &Source,
    ) -> SeamResult<Vec<OutputSetting>> {
        let mut answered = Vec::new();
        for (key, required) in &self.outputs {
            let unreadable = |said: String| {
                SeamError::unreadable(
                    source,
                    format!("setting {key} of {}", installation.name),
                    Some(said),
                )
            };
            let names = match installation.settings.get(key) {
                None if *required => {
                    return Err(unreadable(format!("the fake target requires {key}")))
                }
                None => continue,
                Some(Value::String(one)) => Some(vec![OutputName::new(one)]),
                Some(Value::Array(items)) => items
                    .iter()
                    .map(|item| item.as_str().map(OutputName::new))
                    .collect(),
                Some(_) => None,
            };
            answered.push(OutputSetting {
                key: key.clone(),
                required: *required,
                names: names.ok_or_else(|| {
                    unreadable(format!("{key} is no output's name and no list of them"))
                })?,
            });
        }
        Ok(answered)
    }

    fn running(&self, installation: &Installation, source: &Source) -> SeamResult<&Running> {
        if !self.marker {
            return Err(SeamError::unreadable(
                source,
                runs(installation),
                Some(NO_MARKER.into()),
            ));
        }
        if let Some(words) = self.unreadable.get(&installation.name) {
            return Err(SeamError::unreadable(
                source,
                runs(installation),
                Some(words.clone()),
            ));
        }
        self.running
            .get(&installation.name)
            .ok_or_else(|| SeamError::absent(source, runs(installation)))
    }
}

/// `given`, naming under `credentials` each credential handed with it,
/// where one is, and never its value (timber-keeps-no-credential).
fn handed(mut given: Value, credentials: &Given) -> Value {
    let names: Vec<_> = credentials.names().collect();
    if !names.is_empty() {
        given["credentials"] = json!(names);
    }
    given
}

impl Target for FakeTarget {
    /// The head the core handed, as a target that is pushed to answers
    /// it: its digest, or its absent where the channel is empty.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        let given = json!({ "installation": installation });
        let what = format!("the head of channel {}", installation.channel);
        self.ask(TargetOp::Desired, given, what, |s, source| {
            s.settings(installation, source)?;
            head()
        })
    }

    fn current(&self, installation: &Installation, credentials: &Given) -> SeamResult<Digest> {
        let given = handed(json!({ "installation": installation }), credentials);
        self.ask(TargetOp::Current, given, runs(installation), |s, source| {
            s.settings(installation, source)?;
            s.hand(credentials);
            s.running(installation, source).map(|r| r.digest.clone())
        })
    }

    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        credentials: &Given,
    ) -> SeamResult<()> {
        let given = handed(
            json!({ "installation": installation, "version": version }),
            credentials,
        );
        self.ask(TargetOp::Apply, given, runs(installation), |s, source| {
            s.settings(installation, source)?;
            s.hand(credentials);
            let running = Running {
                digest: version.index().clone(),
                converged_at: s.now.clone(),
                note: None,
            };
            s.running.insert(installation.name.clone(), running);
            Ok(())
        })
    }

    fn report(&self, installation: &Installation, credentials: &Given) -> SeamResult<Running> {
        let given = handed(json!({ "installation": installation }), credentials);
        self.ask(TargetOp::Report, given, runs(installation), |s, source| {
            s.hand(credentials);
            let running = s.running(installation, source)?.clone();
            let note = s.notes.get(&installation.name).cloned();
            Ok(Running {
                note: note.or(running.note),
                ..running
            })
        })
    }

    /// The name in the setting a test said holds one, or the names the test
    /// set for the installation, each once, in order by name, after the settings check the other operations make; none
    /// where it set none.
    fn credentials(&self, installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        let given = json!({ "installation": installation });
        let what = format!("the credentials of {}", installation.name);
        self.ask(TargetOp::Credentials, given, what, |s, source| {
            s.settings(installation, source)?;
            if let Some(key) = &s.credential_in {
                let named = installation.settings.get(key).and_then(Value::as_str);
                return named
                    .and_then(|name| CredentialName::of(name).ok())
                    .map(|name| vec![name])
                    .ok_or_else(|| {
                        SeamError::unreadable(
                            source,
                            format!("setting {key} of {}", installation.name),
                            Some(format!("the fake target requires {key}")),
                        )
                    });
            }
            Ok(s.credentials
                .get(&installation.name)
                .map(|names| names.iter().cloned().collect())
                .unwrap_or_default())
        })
    }

    /// The settings a test said name outputs, as the settings handed give
    /// them, after the settings check the other operations make; none
    /// where it said of none.
    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        let given = json!({ "installation": installation });
        let what = format!("the outputs the settings of {} name", installation.name);
        self.ask(TargetOp::Outputs, given, what, |s, source| {
            s.settings(installation, source)?;
            s.outputs(installation, source)
        })
    }
}

/// The fake maker's one operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdaptersOp {
    Defined,
}

/// What the fake maker answers each adapter's name with: the fake target
/// a test sets for it, or the words a test gives to answer it unreadable
/// with.
#[derive(Clone, Default)]
pub struct AdaptersState {
    made: BTreeMap<TargetProfile, Result<FakeTarget, String>>,
}

/// A maker of targets from definitions in memory, recording each name and
/// definition it is handed, in order.
pub type FakeAdapters = Fake<AdaptersState, AdaptersOp>;

impl Default for FakeAdapters {
    fn default() -> Self {
        Self::new()
    }
}

/// The table a definition of `name` is written under, which the maker's
/// unreadable answer names.
fn table(name: &TargetProfile) -> String {
    format!("[adapters.{name}]")
}

impl FakeAdapters {
    /// A maker that makes no adapter: every name answers unreadable
    /// naming it.
    pub fn new() -> Self {
        Fake::with(Seam::Target, AdaptersState::default())
    }

    /// `name` answered with `target`, whose clone the core is handed, so
    /// the test's handle sees every asking.
    pub fn makes(&self, name: &TargetProfile, target: &FakeTarget) {
        self.state().made.insert(name.clone(), Ok(target.clone()));
    }

    /// `name` answered unreadable with `words`, the maker's own.
    pub fn refuses(&self, name: &TargetProfile, words: impl Into<String>) {
        self.state().made.insert(name.clone(), Err(words.into()));
    }

    /// Each adapter's name and definition the maker was handed, in order.
    pub fn handed(&self) -> Vec<(TargetProfile, Value)> {
        self.calls()
            .into_iter()
            .map(|call| {
                let name = call.given["name"].as_str().unwrap_or_default();
                (TargetProfile::new(name), call.given["definition"].clone())
            })
            .collect()
    }
}

impl Adapters for FakeAdapters {
    fn defined(&self, name: &TargetProfile, definition: &Value) -> SeamResult<Box<dyn Target>> {
        let given = json!({ "name": name, "definition": definition });
        let mut made = None;
        self.ask(
            AdaptersOp::Defined,
            given,
            table(name),
            |s, source| match s.made.get(name) {
                Some(Ok(target)) => {
                    made = Some(target.clone());
                    Ok(name.clone())
                }
                Some(Err(words)) => Err(SeamError::unreadable(
                    source,
                    table(name),
                    Some(words.clone()),
                )),
                None => Err(SeamError::unreadable(
                    source,
                    table(name),
                    Some(format!("the fake maker makes no adapter {name}")),
                )),
            },
        )?;
        Ok(Box::new(
            made.expect("a name the maker answered is one a test set"),
        ))
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{ChannelId, ChannelName};

    use super::*;

    fn docs(settings: Value) -> Installation {
        Installation {
            name: InstallationName::new("docs"),
            channel: ChannelId::new(None, ChannelName::new("stable")),
            waits: false,
            settings,
        }
    }

    fn setting(key: &str, required: bool, names: &[&str]) -> OutputSetting {
        OutputSetting {
            key: key.into(),
            required,
            names: names.iter().map(|n| OutputName::new(*n)).collect(),
        }
    }

    #[test]
    fn the_output_settings_a_test_sets_are_answered_in_order() {
        let target = FakeTarget::new();
        target.names_outputs("files", true);
        target.names_outputs("archive", false);
        target.names_outputs("lists", false);
        let docs = docs(json!({ "files": ["a", "b"], "archive": "c", "folder": "site" }));
        assert_eq!(
            target.outputs(&docs),
            Ok(vec![
                setting("archive", false, &["c"]),
                setting("files", true, &["a", "b"]),
            ])
        );
        let ops: Vec<TargetOp> = target.calls().into_iter().map(|c| c.op).collect();
        assert_eq!(ops, [TargetOp::Outputs]);
    }

    #[test]
    fn a_required_output_setting_left_out_is_unreadable() {
        let target = FakeTarget::new();
        target.names_outputs("files", true);
        match target.outputs(&docs(json!({}))) {
            Err(SeamError::Unreadable(u)) => assert_eq!(u.what, "setting files of docs"),
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    #[test]
    fn the_fake_targets_note_is_in_the_reports_of_its_installation_alone() {
        let target = FakeTarget::new();
        let named = |name: &str| Installation {
            name: InstallationName::new(name),
            ..docs(json!({}))
        };
        let version = Verified::new(
            Digest::of(b"index"),
            timber_seams::Version::new("1.2.0"),
            "v1.2.0",
            Source::new(Seam::Store, "fake"),
        );
        target.note(&InstallationName::new("jira"), "not sent");
        for (name, note) in [("jira", Some("not sent")), ("production", None)] {
            let installation = named(name);
            target
                .apply(&installation, &version, &Given::none())
                .unwrap();
            for _ in 0..2 {
                let report = target.report(&installation, &Given::none()).unwrap();
                assert_eq!(report.note.as_deref(), note);
            }
        }
    }

    #[test]
    fn no_output_setting_is_answered_where_none_is_set() {
        let target = FakeTarget::new();
        assert_eq!(target.outputs(&docs(json!({ "files": ["a"] }))), Ok(vec![]));
    }
}
