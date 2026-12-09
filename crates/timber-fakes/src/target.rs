//! The fake target: a target that is pushed to, answering desired with
//! the head the core hands it; per environment, what it runs or that it
//! cannot be read; whether it holds a marker of what it applied; and the
//! settings keys it reads (timber-keeps-no-credential), as a test
//! scripts it. Beside it, the fake maker of targets from definitions,
//! answering each adapter's name with the fake target or the words a test
//! sets (timber-meets-each-system-through-an-adapter).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};
use timber_seams::{
    Adapters, Digest, Environment, EnvironmentName, Head, Running, Seam, SeamError, SeamResult,
    Source, Target, TargetProfile, Verified,
};

use crate::Fake;

/// The fake target's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetOp {
    Desired,
    Current,
    Apply,
    Report,
}

/// What the fake target says of current and report once it holds no
/// marker.
pub const NO_MARKER: &str = "the fake target holds no marker of what it applied";

/// What each environment runs, whether it can be read, whether the
/// target holds a marker, the settings keys it reads, and the time an
/// apply stamps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetState {
    running: BTreeMap<EnvironmentName, Running>,
    unreadable: BTreeMap<EnvironmentName, String>,
    marker: bool,
    reads: Option<BTreeSet<String>>,
    now: String,
}

/// A target in memory.
pub type FakeTarget = Fake<TargetState, TargetOp>;

impl Default for FakeTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeTarget {
    /// A target whose environments run nothing, which holds a marker of
    /// what it applies and reads every settings key.
    pub fn new() -> Self {
        Fake::with(
            Seam::Target,
            TargetState {
                running: BTreeMap::new(),
                unreadable: BTreeMap::new(),
                marker: true,
                reads: None,
                now: "2026-01-01T00:00:00Z".into(),
            },
        )
    }

    /// `environment` runs what `running` says.
    pub fn runs(&self, environment: &EnvironmentName, running: Running) {
        self.state().running.insert(environment.clone(), running);
    }

    /// `environment`'s state cannot be read, for the reason `words` give.
    pub fn unreadable(&self, environment: &EnvironmentName, words: impl Into<String>) {
        self.state()
            .unreadable
            .insert(environment.clone(), words.into());
    }

    /// From now the target holds no marker of what it applied: current
    /// and report answer unreadable with [`NO_MARKER`], whatever was
    /// applied.
    pub fn holds_no_marker(&self) {
        self.state().marker = false;
    }

    /// From now the target reads `keys` of an environment's settings and
    /// no other: desired, current and apply answer unreadable naming the
    /// first other key, and nothing is applied
    /// (timber-keeps-no-credential).
    pub fn reads<K: Into<String>>(&self, keys: impl IntoIterator<Item = K>) {
        self.state().reads = Some(keys.into_iter().map(Into::into).collect());
    }

    /// An apply from now converges at `when`, an RFC 3339 time.
    pub fn at(&self, when: impl Into<String>) {
        self.state().now = when.into();
    }
}

fn runs(environment: &Environment) -> String {
    format!("what {} runs", environment.name)
}

impl TargetState {
    /// Unreadable naming the first key of `environment`'s settings the
    /// target does not read, where it reads only some
    /// (timber-keeps-no-credential).
    fn settings(&self, environment: &Environment, source: &Source) -> SeamResult<()> {
        let (Some(reads), Some(settings)) = (&self.reads, environment.settings.as_object()) else {
            return Ok(());
        };
        match settings.keys().find(|key| !reads.contains(*key)) {
            None => Ok(()),
            Some(key) => Err(SeamError::unreadable(
                source,
                format!("setting {key} of {}", environment.name),
                Some(format!("the fake target reads no setting {key}")),
            )),
        }
    }

    fn running(&self, environment: &Environment, source: &Source) -> SeamResult<&Running> {
        if !self.marker {
            return Err(SeamError::unreadable(
                source,
                runs(environment),
                Some(NO_MARKER.into()),
            ));
        }
        if let Some(words) = self.unreadable.get(&environment.name) {
            return Err(SeamError::unreadable(
                source,
                runs(environment),
                Some(words.clone()),
            ));
        }
        self.running
            .get(&environment.name)
            .ok_or_else(|| SeamError::absent(source, runs(environment)))
    }
}

impl Target for FakeTarget {
    /// The head the core handed, as a target that is pushed to answers
    /// it: its digest, or its absent where the channel is empty.
    fn desired(&self, environment: &Environment, head: Head<'_>) -> SeamResult<Digest> {
        let given = json!({ "environment": environment });
        let what = format!("the head of channel {}", environment.channel);
        self.ask(TargetOp::Desired, given, what, |s, source| {
            s.settings(environment, source)?;
            head()
        })
    }

    fn current(&self, environment: &Environment) -> SeamResult<Digest> {
        let given = json!({ "environment": environment });
        self.ask(TargetOp::Current, given, runs(environment), |s, source| {
            s.settings(environment, source)?;
            s.running(environment, source).map(|r| r.digest.clone())
        })
    }

    fn apply(&self, environment: &Environment, version: &Verified) -> SeamResult<()> {
        let given = json!({ "environment": environment, "version": version });
        self.ask(TargetOp::Apply, given, runs(environment), |s, source| {
            s.settings(environment, source)?;
            let running = Running {
                digest: version.index().clone(),
                converged_at: s.now.clone(),
            };
            s.running.insert(environment.name.clone(), running);
            Ok(())
        })
    }

    fn report(&self, environment: &Environment) -> SeamResult<Running> {
        let given = json!({ "environment": environment });
        self.ask(TargetOp::Report, given, runs(environment), |s, source| {
            s.running(environment, source).cloned()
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
