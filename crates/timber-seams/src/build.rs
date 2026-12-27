//! The build: the repository's own commands over one revision, which
//! timber asks for outputs and never runs itself, what a checkout's own
//! run of them left
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks), and an output
//! restored from a cache entry rendered on the host, with no build tool
//! (a-publish-with-verdicts-asks-the-build-seam-for-nothing).

use serde::{Deserialize, Serialize};

use crate::{BuildId, CacheEntry, Outcome, OutputTask, Revision, SeamResult};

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

    /// The build identity of `entry`, a pass, and where `output`'s files are
    /// at `revision`, each written again from the bytes of `entry` that a
    /// projection rendered on the host, `output` handed with the build task
    /// that makes it; absent naming the output where no entry of the build on
    /// the host holds its files, and refused naming both digests, with
    /// nothing written, where the host holds the build's entry at other bytes
    /// than `entry`'s. It runs no build tool and makes nothing
    /// (a-publish-with-verdicts-asks-the-build-seam-for-nothing).
    fn restore(
        &self,
        revision: &Revision,
        output: &OutputTask,
        entry: &CacheEntry,
    ) -> SeamResult<Report>;
}
