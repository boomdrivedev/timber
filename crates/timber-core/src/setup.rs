//! What `timber init` sets up: each installation that the policy at the
//! branch's landed head declares, by component and then name, with what
//! runs its deploy and the credentials its target names, parted into its
//! keys and the job's own token as the workflow parts them
//! (timbers-setup-makes-each-installations-github-environment, <!-- boom: allow environment -->
//! the-policy-is-read-from-a-landed-revision). It asks the landing, the
//! policy and the targets, reads no credential's value and writes nothing:
//! the command makes each vault, account and place from this one answer
//! (every-surface-renders-the-one-cores-answer).

use timber_seams::{
    AppliedBy, Branch, ComponentName, DeclaredInstallation, InstallationName, Revision, Seam,
    SeamError, SeamResult, Seams, Source, Why,
};

use crate::actions::{credentials_of, installation_named, Credentials, GITHUB_ACTIONS};
use crate::{declared, History, Landed, BOUND};

/// What the setup is asked: the branch whose landed head holds the policy
/// it reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupAsk {
    pub branch: Branch,
}

/// One installation the policy declares: its component where it is one's,
/// its name, what runs its deploy, none where the policy names nothing,
/// and the credentials its target names, or why its target did not answer
/// them, which is this installation's answer alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupInstallation {
    pub component: Option<ComponentName>,
    pub name: InstallationName,
    pub applied_by: Option<AppliedBy>,
    pub credentials: SeamResult<Credentials>,
}

impl SetupInstallation {
    /// Whether a job of `github-actions` runs its deploy.
    pub fn in_github_actions(&self) -> bool {
        in_github_actions(self.applied_by.as_ref())
    }
}

/// Every installation of the policy at `revision`, the branch's landed
/// head, by component and then name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupInstallations {
    pub branch: Branch,
    pub revision: Revision,
    pub installations: Vec<SetupInstallation>,
}

fn in_github_actions(applied_by: Option<&AppliedBy>) -> bool {
    matches!(applied_by, Some(AppliedBy::Ci(ci)) if ci == GITHUB_ACTIONS)
}

/// Every installation of the policy at `ask.branch`'s head, asked in the
/// order the workflow is: the head, once the landing says the branch
/// landed it, refused naming the branch and the revision before the policy
/// is asked where it has not; the installations; the components declared;
/// and the credentials each installation's target answers. A refused,
/// unreadable or absent answer of the landing or the policy is the answer,
/// and nothing after it is asked; one of a target is its installation's
/// own. Two installations that `github-actions` runs whose names are one
/// name to GitHub, which compares them without case, are refused naming
/// each, before any target is asked.
pub fn setup(seams: &Seams, history: &History, ask: &SetupAsk) -> SeamResult<SetupInstallations> {
    let head = history.head(&ask.branch)?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let mut installations = seams.policy.installations(landed.revision())?;
    declared(seams, &landed)?;
    installations
        .sort_by(|a, b| (&a.channel.component, &a.name).cmp(&(&b.channel.component, &b.name)));
    one_of_each_name_on_github(&installations)?;

    let installations = installations
        .into_iter()
        .map(|declared| SetupInstallation {
            component: declared.channel.component.clone(),
            name: declared.name.clone(),
            applied_by: declared.applied_by.clone(),
            credentials: credentials_of(seams, declared),
        })
        .collect();
    Ok(SetupInstallations {
        branch: ask.branch.clone(),
        revision: head,
        installations,
    })
}

/// Refused where the names of two of `installations` that `github-actions`
/// runs are equal in lowercase, naming each with its component.
fn one_of_each_name_on_github(installations: &[DeclaredInstallation]) -> SeamResult<()> {
    let folded = |i: &DeclaredInstallation| i.name.as_str().to_lowercase();
    let on_github: Vec<&DeclaredInstallation> = installations
        .iter()
        .filter(|i| in_github_actions(i.applied_by.as_ref()))
        .collect();
    let Some(shared) = on_github
        .iter()
        .map(|i| folded(i))
        .find(|name| on_github.iter().filter(|i| &folded(i) == name).count() > 1)
    else {
        return Ok(());
    };
    let each = on_github
        .iter()
        .filter(|i| folded(i) == shared)
        .map(|i| installation_named(&i.channel.component, &i.name))
        .collect::<Vec<_>>()
        .join(" and ");
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Said,
        Some(format!(
            "the {each} each run in {GITHUB_ACTIONS}, and GitHub keeps one place of a name in a repository, whatever its case: name them apart"
        )),
    ))
}
