//! A build in a team's AWS account that the policy names, and that this
//! timber starts none of: `timber publish` where `[publish]` names
//! `codebuild`, and `timber apply` of an installation that does. The build
//! signs with its own key, so a computer that did its work would make
//! versions and reports that the policy's signers were never meant to
//! (a-publish-names-what-runs-it-as-an-apply-does,
//! an-apply-runs-wherever-the-operator-binds-it).
//!
//! A command asks it at the landed head of the branch that it works on,
//! before anything is signed, recorded or asked of a store, a target or a
//! person. The core reads nothing of a binding
//! (the-core-starts-nothing-after-an-offer-or-a-landing). A policy that can't
//! be read here is left to the act itself, whose answer it is.

use timber_core::{History, Landed};
use timber_seams::{
    AppliedBy, Branch, ComponentName, DeclaredInstallation, InstallationName, ReleaseBinding,
    Revision, Seam, SeamError, SeamResult, Source, StartedBy, Why, BOUND,
};
use timber_verify::policy::{CODEBUILD, POLICY_FILE};

use crate::Binding;

/// A publish of `branch`, refused where the policy names a build in AWS for
/// it.
pub(super) fn publish(binding: &Binding, history: &History, branch: &Branch) -> SeamResult<()> {
    let Some((_, release)) = at_head(binding, history, branch) else {
        return Ok(());
    };
    match &release.publish {
        Some(StartedBy::Ci(service)) if service == CODEBUILD => {
            Err(refused("[publish]", "publishes", &release))
        }
        _ => Ok(()),
    }
}

/// An apply of the installation `name`, of `component` where one is named,
/// under the policy of `branch`, refused where the policy names a build in AWS
/// for it. A name that several components declare is the act's to refuse.
pub(super) fn apply(
    binding: &Binding,
    history: &History,
    branch: &Branch,
    component: Option<&ComponentName>,
    name: &InstallationName,
) -> SeamResult<()> {
    let Some((head, release)) = at_head(binding, history, branch) else {
        return Ok(());
    };
    let Ok(installations) = binding.seams.policy.installations(&head) else {
        return Ok(());
    };
    let is_asked = |declared: &&DeclaredInstallation| {
        declared.name == *name && component.is_none_or(|c| declared.channel.component_name() == *c)
    };
    let mut asked = installations.iter().filter(is_asked);
    let (Some(declared), None) = (asked.next(), asked.next()) else {
        return Ok(());
    };
    match &declared.applied_by {
        Some(AppliedBy::Ci(service)) if service == CODEBUILD => {
            let table = match &declared.channel.component {
                Some(component) => format!("[installations.{component}.{name}]"),
                None => format!("[installations.{name}]"),
            };
            Err(refused(&table, "applies", &release))
        }
        _ => Ok(()),
    }
}

/// The landed head of `branch` and what starts a publish there; none where
/// either can't be read.
fn at_head(
    binding: &Binding,
    history: &History,
    branch: &Branch,
) -> Option<(Revision, ReleaseBinding)> {
    let head = history.head(branch).ok()?;
    let landed = Landed::check(binding.seams.landing.as_ref(), branch, &head).ok()?;
    let release = binding.seams.policy.release(landed.revision()).ok()?;
    Some((head, release))
}

/// The one refusal of both: `table`, which names the build, its project, and
/// that nothing here `does` in its place.
fn refused(table: &str, does: &str, release: &ReleaseBinding) -> SeamError {
    let project = match &release.codebuild {
        Some(build) => format!(", the project {} in {}", build.project, build.region),
        None => String::new(),
    };
    SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Said,
        Some(format!(
            "{table} in {POLICY_FILE} names ci = \"{CODEBUILD}\"{project}: this timber starts no \
             build in AWS, and {does} nothing in its place"
        )),
    )
}
