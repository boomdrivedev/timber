//! GitHub Actions, the CI service that runs an installation whose policy
//! says `runs = { ci = "github-actions" }`
//! (each-tool-takes-github-where-it-already-makes-a-choice).

use timber_seams::AppliedBy;

/// The CI service whose installations' applies the workflow runs, as the
/// policy names it: the cloud dispatches the workflow's job for them alone.
pub const GITHUB_ACTIONS: &str = "github-actions";

/// Whether a job of GitHub Actions runs what `applied_by` runs.
pub fn runs(applied_by: Option<&AppliedBy>) -> bool {
    matches!(applied_by, Some(AppliedBy::Ci(ci)) if ci == GITHUB_ACTIONS)
}
