//! What `timber init` sets up: each installation that the policy at the
//! branch's landed head declares, by component and then name, with what
//! runs its deploy and the credentials that its target and the tools told of
//! its deploys name, parted into its keys and the job's own token as the
//! workflow parts them, and the address of its place, beside what the policy
//! says of where the keys are
//! (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42,
//! timbers-setup-makes-each-installations-github-environment, <!-- boom: allow environment -->
//! the-policy-is-read-from-a-landed-revision). It asks the landing, the
//! policy and the targets, reads no credential's value and writes nothing:
//! the command sets each installation up from this one answer
//! (every-surface-renders-the-one-cores-answer).

use timber_seams::{
    AppliedBy, Branch, ComponentName, InstallationName, Revision, SeamResult, Seams, Secrets,
};

use crate::actions::{credentials_of, Credentials};
use crate::place::{address_of, joined_name, one_of_each_joined_name};
use crate::{declared, Governed, History, Landed, Targets};

/// What the setup is asked: the branch whose landed head holds the policy
/// it reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupAsk {
    pub branch: Branch,
}

/// One installation the policy declares: its component, `repository` where
/// the repository declares none; its name; the two joined, by which what
/// runs it and its place name it; what runs its deploy, none where the policy
/// names nothing; the address of its place, none where the policy names no store;
/// and the credentials that its target and the tools told of its deploys
/// name, or why its target did not answer
/// them, which is this installation's answer alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupInstallation {
    pub component: ComponentName,
    pub name: InstallationName,
    pub joined: String,
    pub applied_by: Option<AppliedBy>,
    pub address: Option<String>,
    pub credentials: SeamResult<Credentials>,
}

/// Every installation of the policy at `revision`, the branch's landed
/// head, by component and then name, and where the policy says their keys
/// are, none where it says nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupInstallations {
    pub branch: Branch,
    pub revision: Revision,
    pub secrets: Option<Secrets>,
    pub installations: Vec<SetupInstallation>,
}

/// Every installation of the policy at `ask.branch`'s head, asked in the
/// order the workflow is: the head, once the landing says the branch landed
/// it, refused naming the branch and the revision before the policy is
/// asked where it has not; that the branch is the default one, whose policy
/// alone names each installation, refused for another ([`Governed`]); the
/// installations; the components declared;
/// where the keys are; the tools told of each deploy; and the credentials
/// each installation's target answers. A refused, unreadable or absent
/// answer of the landing or the policy is the answer, and nothing after it
/// is asked; one of a target is its installation's own. Two installations
/// whose component and name join into one name, whatever its case, are
/// refused naming each, before any target is asked.
pub fn setup(seams: &Seams, history: &History, ask: &SetupAsk) -> SeamResult<SetupInstallations> {
    let head = history.head(&ask.branch)?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    Governed::of(seams, &ask.branch)?.every_installation()?;
    let mut installations = seams.policy.installations(landed.revision())?;
    declared(seams.policy.as_ref(), &landed)?;
    installations
        .sort_by(|a, b| (&a.channel.component, &a.name).cmp(&(&b.channel.component, &b.name)));
    one_of_each_joined_name(&installations, &seams.ci)?;
    let secrets = seams.policy.secrets(landed.revision())?;
    let tools = seams.policy.tools_told(landed.revision())?;

    let installations = installations
        .into_iter()
        .map(|declared| SetupInstallation {
            component: declared.channel.component_name(),
            name: declared.name.clone(),
            joined: joined_name(&declared.channel, &declared.name),
            applied_by: declared.applied_by.clone(),
            address: secrets
                .as_ref()
                .map(|secrets| address_of(secrets, &declared.channel, &declared.name)),
            credentials: credentials_of(
                Targets::bound_in(seams),
                seams.tools.as_ref(),
                &tools,
                declared,
            )
            .map(Credentials::from),
        })
        .collect();
    Ok(SetupInstallations {
        branch: ask.branch.clone(),
        revision: head,
        secrets,
        installations,
    })
}
