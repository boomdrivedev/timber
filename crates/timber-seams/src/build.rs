//! The build: the repository's own commands over one revision, which
//! timber asks for outputs and never runs itself, and what a checkout's
//! own run of them left
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks).

use serde::{Deserialize, Serialize};

use crate::{BuildId, Outcome, OutputTask, Revision, SeamResult};

/// Where an output came from: the build identity, the build's outcome,
/// and where the output's files are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub build: BuildId,
    pub outcome: Outcome,
    pub files: Vec<String>,
}

/// One build identity a checkout's run left: the tasks that came from
/// it, its outcome, and where their files are
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Left {
    pub build: BuildId,
    pub tasks: Vec<String>,
    pub outcome: Outcome,
    pub files: Vec<String>,
}

/// The same revision and the same inputs give the same build identity
/// on every host.
pub trait Build {
    /// Every output in `outputs`, all the authors declare and asked in
    /// one asking, present for `revision`, each made by the build task it
    /// is handed with, which the policy's declarations at `revision`
    /// name, so the build reads no policy
    /// (`the-policy-seam-answers-the-repositorys-declarations`); refused
    /// [`Why::Unmade`](crate::Why::Unmade) naming each output the build
    /// could not make, one handed no task among them, which refuses the
    /// version whole
    /// (every-outputs-outcome-is-read-before-anything-is-offered).
    fn ensure(&self, revision: &Revision, outputs: &[OutputTask]) -> SeamResult<()>;

    /// The build identity `output` came from at `revision`, by the
    /// build task it is handed with
    /// (`the-policy-seam-answers-the-repositorys-declarations`), the
    /// build's outcome, and where its files are; absent when the build
    /// left no such output or it is handed no task.
    fn report(&self, revision: &Revision, output: &OutputTask) -> SeamResult<Report>;

    /// The build identities whose outputs the checkout at `at` holds,
    /// each with its tasks, its outcome and where its files are, read
    /// from the build's own records and nothing of timber's; an empty
    /// list where the checkout ran nothing
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
    fn left(&self, at: &str) -> SeamResult<Vec<Left>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::round_trip;

    #[test]
    fn a_report_round_trips_through_json() {
        round_trip(Report {
            build: BuildId::new("b7e1"),
            outcome: Outcome::Fail,
            files: vec!["dist/site.tar".into()],
        });
    }

    #[test]
    fn what_a_checkout_left_round_trips_through_json() {
        round_trip(vec![
            Left {
                build: BuildId::new("b7e1"),
                tasks: vec!["web:build".into(), "web:check".into()],
                outcome: Outcome::Pass,
                files: vec!["/work/web/dist/site.tar".into()],
            },
            Left {
                build: BuildId::new("c001"),
                tasks: vec!["app:test".into()],
                outcome: Outcome::Fail,
                files: vec![],
            },
        ]);
    }
}
