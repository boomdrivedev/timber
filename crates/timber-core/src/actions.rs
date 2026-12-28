//! The installations of a policy whose applies a CI service runs, each with
//! what runs it and the credentials that its target and the tools told of
//! its deploys name, from which the profile of that service writes its
//! workflow (the-core-names-no-outside-system). It parts each
//! installation's credentials into the keys that the installation's own
//! place holds (timber-gets-each-credential-through-secretspec) and those
//! that what runs it gives, as the target and each such tool say for
//! themselves: asked of the target, which reads its own settings and no
//! credential (timber-keeps-no-credential), and of the binding's tools. An
//! apply, the reading of a policy and the setup part them by the same rule.
//! It asks the targets and the tools alone, holds no text of a workflow and
//! names no service, and it writes nothing.

use serde::{Deserialize, Serialize};
use timber_seams::{
    AppliedBy, CiWords, ComponentName, CredentialName, DeclaredInstallation, Installation,
    InstallationId, InstallationName, SeamResult, Target, ToolTold, Tools,
};

use crate::place::one_of_each_joined_name;
use crate::Targets;

/// One installation that a CI service runs, of its component where it is
/// one's; what runs it; and the credentials that its target and the tools
/// told of its deploys name, each once in order by name: in `credentials`,
/// each key that its place holds; in `job_token`, each that what runs it
/// gives to its target, as the target says; and in `tools_token`, each that
/// it gives to those tools, as they say.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallationRun {
    pub component: Option<ComponentName>,
    pub name: InstallationName,
    pub applied_by: AppliedBy,
    pub credentials: Vec<CredentialName>,
    pub job_token: Vec<CredentialName>,
    pub tools_token: Vec<CredentialName>,
}

/// Each of `declared` that a CI service runs, by component and then name,
/// with what runs it and the credentials that its target answers, the
/// target found among `targets` as an apply finds it, and those that each
/// of `told` told of its deploys names, or that `tools` says its run gives.
/// A refused, unreadable or absent answer of a target is the answer, and no
/// target after it is asked. Two of them whose component and name join into
/// one name, whatever its case, are refused naming each and the name,
/// before any target is asked, in `ci`'s words of what they would share:
/// each has a place of its own by the joined name. An installation that no
/// CI service runs is not among them, and its target is asked nothing.
pub fn installations_in_ci(
    declared: Vec<DeclaredInstallation>,
    told: &[ToolTold],
    targets: Targets<'_>,
    tools: &dyn Tools,
    ci: &CiWords,
) -> SeamResult<Vec<InstallationRun>> {
    let mut run: Vec<_> = declared
        .into_iter()
        .filter(|declared| in_ci(declared.applied_by.as_ref()))
        .collect();
    run.sort_by(|a, b| (&a.channel.component, &a.name).cmp(&(&b.channel.component, &b.name)));
    one_of_each_joined_name(&run, ci)?;

    let mut installations = Vec::with_capacity(run.len());
    for declared in run {
        let Some(applied_by) = declared.applied_by.clone() else {
            continue;
        };
        let component = declared.channel.component.clone();
        let name = declared.name.clone();
        let named = credentials_of(targets, tools, told, declared)?;
        installations.push(InstallationRun {
            component,
            name,
            applied_by,
            credentials: named.keys,
            job_token: named.of_target,
            tools_token: named.of_tools,
        });
    }
    Ok(installations)
}

/// The credentials that an installation's target and the tools told of its
/// deploys name, each once in order by name, parted into its keys and the
/// job's own token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Credentials {
    pub keys: Vec<CredentialName>,
    pub job_token: Vec<CredentialName>,
}

/// The same, those that the run gives to the target apart from those that it
/// gives to the tools.
#[derive(Default)]
pub(crate) struct Named {
    keys: Vec<CredentialName>,
    of_target: Vec<CredentialName>,
    of_tools: Vec<CredentialName>,
}

impl From<Named> for Credentials {
    fn from(named: Named) -> Credentials {
        Credentials {
            keys: named.keys,
            job_token: once_in_order([named.of_target, named.of_tools].concat()),
        }
    }
}

/// `names`, each once, in order.
fn once_in_order(mut names: Vec<CredentialName>) -> Vec<CredentialName> {
    names.sort();
    names.dedup();
    names
}

/// Whether a CI service runs what `applied_by` runs.
pub(crate) fn in_ci(applied_by: Option<&AppliedBy>) -> bool {
    matches!(applied_by, Some(AppliedBy::Ci(_)))
}

/// Whether `names`, the credentials that `target` answers for an
/// installation, are given by what runs it, `applied_by`, and so are the
/// job's own token and no key. The target says it, asked only where it
/// names a credential and something runs the installation.
pub(crate) fn given_by_its_run(
    target: &dyn Target,
    names: &[CredentialName],
    applied_by: Option<&AppliedBy>,
) -> SeamResult<bool> {
    match applied_by {
        Some(runs) if !names.is_empty() => target.run_gives_credentials(runs),
        _ => Ok(false),
    }
}

/// The credentials that `declared`'s target answers for it, the target
/// found as an apply finds it and handed the settings that it gives itself,
/// each given by its run or a key as [`given_by_its_run`] says; and beside
/// them, of each of `told` that is told of its deploys, the credential that
/// its run gives, as `tools` says, or else the key that its table names. A
/// tool that takes no key has none, and one whose table names none is named by
/// the apply that it is not told of.
pub(crate) fn credentials_of(
    targets: Targets<'_>,
    tools: &dyn Tools,
    told: &[ToolTold],
    declared: DeclaredInstallation,
) -> SeamResult<Named> {
    let applied_by = declared.applied_by.as_ref();
    let mut named = Named::default();
    let id = InstallationId::of(&declared.channel, &declared.name);
    for tool in told.iter().filter(|t| t.told_of(&id) && t.takes_a_key()) {
        match tools.run_gives_credential(tool, applied_by)? {
            Some(given) => named.of_tools.push(given),
            None => named.keys.extend(tool.credential.clone()),
        }
    }
    if let Some(table) = declared.target {
        let found = targets.of(&table)?;
        let target = found.target();
        let credentials = target.credentials(&Installation {
            name: declared.name,
            channel: declared.channel,
            waits: declared.waits,
            settings: target.settings_handed(&table.settings, applied_by)?,
        })?;
        match given_by_its_run(target, &credentials, applied_by)? {
            true => named.of_target = credentials,
            false => named.keys.extend(credentials),
        }
    }
    Ok(Named {
        keys: once_in_order(named.keys),
        of_target: once_in_order(named.of_target),
        of_tools: once_in_order(named.of_tools),
    })
}

/// `component`'s installation `name` as an answer names it.
pub(crate) fn installation_named(
    component: &Option<ComponentName>,
    name: &InstallationName,
) -> String {
    match component {
        None => format!("installation {name}"),
        Some(component) => format!("installation {name} of {component}"),
    }
}
