//! A build in a team's AWS account that the policy names, and that this
//! timber starts none of: `timber publish` where `[publish]` names
//! `codebuild`, and `timber apply` of an installation that does. The build
//! signs with its own key, so a computer that did its work would make
//! versions and reports that the policy's signers were never meant to
//! (a-publish-names-what-runs-it-as-an-apply-does,
//! an-apply-runs-wherever-the-operator-binds-it).
//!
//! A command asks it before anything is signed, recorded or asked of a store,
//! a target or a person. Each is judged at the branch's newest landing, since the
//! checkout's own branch can be behind it: an apply as the core's apply reads
//! it, whose policy it applies ([`Yes::newest`]): where the remote does not
//! answer, by the policy as last read before a person, who is told so, and
//! unreadable where nobody is there. And a publish as the landing answers it, also where
//! the checkout's branch is ahead of it or not there ([`at_newest`]). The core
//! reads nothing of a binding
//! (the-core-starts-nothing-after-an-offer-or-a-landing). A policy that can't
//! be read here is left to the act itself, whose answer it is.

use timber_core::release::AsOf;
use timber_core::{Governed, History, Landed, Yes};
use timber_seams::{
    AppliedBy, Branch, ComponentName, DeclaredInstallation, InstallationName, ReleaseBinding,
    Revision, Seam, SeamError, SeamResult, Source, StartedBy, Why, BOUND,
};
use timber_verify::policy::{CODEBUILD, POLICY_FILE};

use crate::Binding;

/// A publish of `branch`, of the revision `named` or of none, refused where
/// the policy names a build in AWS for it.
pub(super) fn publish(
    binding: &Binding,
    history: &History,
    branch: &Branch,
    named: Option<&str>,
) -> SeamResult<()> {
    let Some(release) = at_newest(binding, history, branch, named) else {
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
/// under the policy that governs it for `branch` ([`Governed`]), refused where
/// that policy names a build in AWS for it. A name that several components declare is the act's to refuse.
/// `yes` is how the apply's is given, and `as_of` is then as of when the policy
/// of a refusal is known, where the landing's remote does not answer. Where
/// that needs a person and none is there, the landing's answer is this one's
/// (an-apply-runs-wherever-the-operator-binds-it).
pub(super) fn apply(
    binding: &Binding,
    history: &History,
    branch: &Branch,
    component: Option<&ComponentName>,
    name: &InstallationName,
    (yes, as_of): (Yes, &mut Option<AsOf>),
) -> SeamResult<()> {
    let known = match yes.newest(&binding.seams, history, branch) {
        Ok(known) => known,
        Err(not @ SeamError::Unreadable(_)) => return Err(not),
        Err(_) => return Ok(()),
    };
    // What the branch may not reach is the act's to refuse.
    let Ok(governed) = Governed::of_an_apply(&binding.seams, branch) else {
        return Ok(());
    };
    let policy = binding.seams.policy.as_ref();
    let Ok(release) = policy.release(governed.placed_at(&known.landed).revision()) else {
        return Ok(());
    };
    let Ok(installations) = governed.installations(policy, &known.landed) else {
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
            *as_of = known.as_of;
            Err(refused(&table, "applies", &release))
        }
        _ => Ok(()),
    }
}

/// What starts a publish at the newest landing of `branch`, also where the
/// landing answers it as last fetched. Where that can't be read, it is what the
/// checkout's own head of the branch says, and then what `named` says, each
/// only where the branch landed it; none where none can be read. Each is read
/// without the keys that timber does not know, as the core reads a revision
/// that is not the checkout's head, so such a key hides no build.
fn at_newest(
    binding: &Binding,
    history: &History,
    branch: &Branch,
    named: Option<&str>,
) -> Option<ReleaseBinding> {
    let landing = binding.seams.landing.as_ref();
    let newest = landing.newest().ok().and_then(|newest| {
        let mut landings = newest.landings.into_iter();
        landings.find(|landing| landing.branch == *branch)
    });
    let mut revisions: Vec<Revision> = Vec::new();
    for revision in [
        newest.map(|landing| landing.revision),
        history.head(branch).ok(),
        named.and_then(|named| history.resolve(named).ok()),
    ] {
        revisions.extend(revision.filter(|revision| !revisions.contains(revision)));
    }
    let policy = binding.seams.policy.older();
    revisions.iter().find_map(|revision| {
        // The check brings a landing that the checkout does not hold yet.
        let landed = Landed::check(landing, branch, revision).ok()?;
        policy.release(landed.revision()).ok()
    })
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
