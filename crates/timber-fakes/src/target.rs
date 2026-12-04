//! The fake target: a target that is pushed to, answering desired with
//! the head the core hands it; per environment, what it runs or that it
//! cannot be read; whether it holds a marker of what it applied; and the
//! settings keys it reads (timber-keeps-no-credential), as a test
//! scripts it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;
use timber_seams::{
    Digest, Environment, EnvironmentName, Head, Running, Seam, SeamError, SeamResult, Source,
    Target, Verified,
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
