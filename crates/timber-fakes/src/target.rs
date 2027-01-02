//! The fake target: a target that is pushed to, answering desired with
//! the head the core hands it; per installation, what it runs or that it
//! cannot be read; whether it holds a marker of what it applied; whether it
//! keeps its version's moves; and the
//! settings keys it reads, which of them name outputs, the credentials it
//! answers an installation names and what runs an installation gives them,
//! as a test scripts it, and the names of the credentials it is handed, never a value (timber-keeps-no-credential). Beside it, the fake
//! maker of targets from definitions, answering each adapter's name with
//! the fake target or the words a test sets (timber-meets-each-system-through-an-adapter).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};
use timber_seams::{
    Adapters, AppliedBy, CredentialName, Digest, Given, Head, Installation, InstallationName,
    OutputName, OutputSetting, Running, Seam, SeamError, SeamResult, Secret, Source, Target,
    TargetPlace, TargetProfile, Verified, CHANNEL_SLUG,
};

use crate::Fake;

/// The fake target's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetOp {
    Desired,
    Current,
    Apply,
    KeepMoves,
    Report,
    Credentials,
    SettingsHanded,
    RunGivesCredentials,
    Outputs,
}

/// What the fake target says of current and report once it holds no
/// marker.
pub const NO_MARKER: &str = "the fake target holds no marker of what it applied";

/// What each installation runs, whether it can be read, whether the
/// target holds a marker, the settings keys it reads, those that name
/// outputs and whether each is required, the credentials each installation
/// names, what gives them where it runs one, the note of each one's report,
/// whether the target keeps its version's moves,
/// and the time an apply stamps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetState {
    running: BTreeMap<InstallationName, Running>,
    unreadable: BTreeMap<InstallationName, String>,
    marker: bool,
    reads: Option<BTreeSet<String>>,
    outputs: BTreeMap<String, bool>,
    credentials: BTreeMap<InstallationName, BTreeSet<CredentialName>>,
    credential_in: Option<String>,
    fills: Vec<(AppliedBy, String, Value)>,
    notes: BTreeMap<InstallationName, String>,
    taken: BTreeMap<InstallationName, Digest>,
    keeps_moves: bool,
    place: Option<TargetPlace>,
    place_in: Option<String>,
    given_by: Vec<AppliedBy>,
    now: String,
    handed: BTreeMap<CredentialName, Secret>,
    withheld: Option<BTreeSet<CredentialName>>,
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
                fills: Vec::new(),
                notes: BTreeMap::new(),
                taken: BTreeMap::new(),
                keeps_moves: false,
                place: None,
                place_in: None,
                given_by: Vec::new(),
                now: "2026-01-01T00:00:00Z".into(),
                handed: BTreeMap::new(),
                withheld: None,
            },
        )
    }

    /// `installation` runs what `running` says.
    pub fn runs(&self, installation: &InstallationName, running: Running) {
        self.state().running.insert(installation.clone(), running);
    }

    /// `installation` runs nothing from now, as before its first apply.
    pub fn runs_nothing(&self, installation: &InstallationName) {
        self.state().running.remove(installation);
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

    /// From now the target gives a table that names no `key`, of an
    /// installation that `runs` runs, `value` for it. Every other table it
    /// gives back as written.
    pub fn fills(&self, runs: AppliedBy, key: impl Into<String>, value: impl Into<Value>) {
        self.state().fills.push((runs, key.into(), value.into()));
    }

    /// Each report of `installation` holds the note `note` from now.
    pub fn note(&self, installation: &InstallationName, note: impl Into<String>) {
        self.state().notes.insert(installation.clone(), note.into());
    }

    /// The deploy tool of `installation` last took the move whose signed
    /// payload has the digest `taken`.
    pub fn took(&self, installation: &InstallationName, taken: Digest) {
        self.state().taken.insert(installation.clone(), taken);
    }

    /// From now the target keeps its version's moves beside what it runs.
    pub fn keeps_moves(&self) {
        self.state().keeps_moves = true;
    }

    /// From now the target puts every channel's version at `place`, and
    /// `setting` would give each channel a place of its own, where one is.
    pub fn puts_every_channel_at(&self, place: impl Into<String>, setting: Option<&str>) {
        self.state().place = Some(TargetPlace {
            place: place.into(),
            also: None,
            setting: setting.map(str::to_string),
            holds_the_channel: setting.is_some(),
            not_taken: None,
        });
    }

    /// From now the target puts an installation at the place that its setting
    /// `key` fills to, `{{channel}}` and `{{channel_slug}}` its channel, as an
    /// adapter fills them.
    pub fn puts_each_at_its(&self, key: impl Into<String>) {
        self.state().place_in = Some(key.into());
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

    /// What the last operation that was handed credentials was told to withhold
    /// from its programs ([`Given::withheld`]).
    pub fn withheld(&self) -> Option<BTreeSet<CredentialName>> {
        self.state().withheld.clone()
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

    /// From now `runs`, where it runs an installation, gives the
    /// credentials that the target answers for it; nothing does where a test
    /// names none.
    pub fn credentials_given_by(&self, runs: AppliedBy) {
        self.state().given_by.push(runs);
    }
}

fn runs(installation: &Installation) -> String {
    format!("what {} runs", installation.name)
}

impl TargetState {
    /// Each credential of `given` kept, as the target's tool is handed it.
    fn hand(&mut self, given: &Given) {
        self.withheld = given.withheld().cloned();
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

    fn last_taken(&self, installation: &Installation, _: &Given) -> SeamResult<Option<Digest>> {
        Ok(self.state().taken.get(&installation.name).cloned())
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

    fn keeps_moves(&self, _: &Installation) -> SeamResult<bool> {
        Ok(self.state().keeps_moves)
    }

    fn keep_moves(
        &self,
        installation: &Installation,
        version: &Verified,
        credentials: &Given,
    ) -> SeamResult<()> {
        let given = handed(
            json!({ "installation": installation, "version": version }),
            credentials,
        );
        let what = format!("the moves of what {} runs", installation.name);
        self.ask(TargetOp::KeepMoves, given, what, |s, source| {
            s.settings(installation, source)?;
            s.hand(credentials);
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

    /// `written`, with each key that a test said the target fills in where
    /// `runs` runs the installation and the table names none.
    fn settings_handed(&self, written: &Value, runs: Option<&AppliedBy>) -> SeamResult<Value> {
        let given = json!({ "written": written, "runs": runs });
        let what = "the settings that the target is handed";
        self.ask(TargetOp::SettingsHanded, given, what, |s, _| {
            let mut settings = written.clone();
            if let Some(table) = settings.as_object_mut() {
                let filled = s.fills.iter().filter(|(by, ..)| Some(by) == runs);
                for (_, key, value) in filled {
                    table.entry(key.clone()).or_insert_with(|| value.clone());
                }
            }
            Ok(settings)
        })
    }

    /// Whether a test named `runs` among what gives the credentials.
    fn run_gives_credentials(&self, runs: &AppliedBy) -> SeamResult<bool> {
        let given = json!({ "runs": runs });
        let what = "whether what runs an installation gives its credentials";
        self.ask(TargetOp::RunGivesCredentials, given, what, |s, _| {
            Ok(s.given_by.contains(runs))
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

    /// The place that a test said it puts every channel at, or that the setting
    /// which a test named fills to.
    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        let state = self.state();
        let Some(key) = &state.place_in else {
            return Ok(state.place.clone());
        };
        let channel = &installation.channel.name;
        let written = installation.settings.get(key).and_then(Value::as_str);
        Ok(written.map(|written| TargetPlace {
            place: written
                .replace("{{channel}}", channel.as_str())
                .replace(&format!("{{{{{CHANNEL_SLUG}}}}}"), &channel.slug()),
            also: None,
            setting: Some(key.clone()),
            holds_the_channel: true,
            not_taken: None,
        }))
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
    fn the_run_gives_credentials_for_the_one_ci_service_set() {
        let target = FakeTarget::new();
        target.credentials_given_by(AppliedBy::Ci("builds".into()));
        let asked = [
            AppliedBy::Ci("builds".into()),
            AppliedBy::Ci("other".into()),
            AppliedBy::Kind("builds".into()),
        ];
        let answered = asked.each_ref().map(|r| target.run_gives_credentials(r));
        assert_eq!(answered, [Ok(true), Ok(false), Ok(false)]);
        let calls = target.calls();
        assert!(calls.iter().all(|c| c.op == TargetOp::RunGivesCredentials));
        let given: Vec<Value> = calls.into_iter().map(|c| c.given).collect();
        assert_eq!(given, asked.map(|runs| json!({ "runs": runs })));
    }

    #[test]
    fn the_settings_are_as_written_but_for_what_a_test_fills_in() {
        let target = FakeTarget::new();
        let builds = AppliedBy::Ci("builds".into());
        target.fills(builds.clone(), "credential", "TOKEN");
        let filled = json!({ "at": "a", "credential": "TOKEN" });
        let named = json!({ "credential": "OWN" });
        let handed = |written: &Value, runs| target.settings_handed(written, runs).unwrap();
        assert_eq!(handed(&json!({ "at": "a" }), Some(&builds)), filled);
        assert_eq!(handed(&named, Some(&builds)), named);
        assert_eq!(handed(&json!({}), None), json!({}));
        let calls = target.calls();
        assert_eq!(calls.len(), 3);
        assert!(calls.iter().all(|c| c.op == TargetOp::SettingsHanded));
        assert_eq!(calls[1].given, json!({ "written": named, "runs": builds }));
        assert_eq!(calls[1].answer, Ok(named));
    }

    #[test]
    fn the_run_gives_credentials_for_nothing_where_none_is_set() {
        let target = FakeTarget::new();
        let builds = AppliedBy::Ci("builds".into());
        assert_eq!(target.run_gives_credentials(&builds), Ok(false));
    }

    #[test]
    fn no_output_setting_is_answered_where_none_is_set() {
        let target = FakeTarget::new();
        assert_eq!(target.outputs(&docs(json!({ "files": ["a"] }))), Ok(vec![]));
    }
}
