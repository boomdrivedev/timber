//! The installations of a policy whose applies a CI service runs, each with
//! what runs it and the credentials its target names, from which the
//! profile of that service writes its workflow
//! (the-core-names-no-outside-system). It parts each installation's
//! credentials into the keys that the installation's own place holds
//! (timber-gets-each-credential-through-secretspec) and those that what
//! runs it gives, as the target says: asked of the target, which reads its
//! own settings and no credential (timber-keeps-no-credential). An apply,
//! the reading of a policy and the setup part them by the same rule. It
//! asks the targets alone, holds no text of a workflow and names no
//! service, and it writes nothing.

use serde::{Deserialize, Serialize};
use timber_seams::{
    AppliedBy, CiWords, ComponentName, CredentialName, DeclaredInstallation, Installation,
    InstallationName, SeamResult, Target,
};

use crate::place::one_of_each_joined_name;
use crate::Targets;

/// One installation that a CI service runs, of its component where it is
/// one's; what runs it; and the credentials its target names, each once in
/// order by name: in `credentials`, each key that its place holds; in
/// `job_token`, each that what runs it gives, as the target says; none
/// where it names no target.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallationRun {
    pub component: Option<ComponentName>,
    pub name: InstallationName,
    pub applied_by: AppliedBy,
    pub credentials: Vec<CredentialName>,
    pub job_token: Vec<CredentialName>,
}

/// Each of `declared` that a CI service runs, by component and then name,
/// with what runs it and the credentials its target answers, the target
/// found among `targets` as an apply finds it. A refused, unreadable or
/// absent answer of a target is the answer, and no target after it is
/// asked. Two of them whose component and name join into one name, whatever
/// its case, are refused naming each and the name, before any target is
/// asked, in `ci`'s words of what they would share: each has a place of its
/// own by the joined name. An installation
/// that no CI service runs is not among them, and its target is asked
/// nothing.
pub fn installations_in_ci(
    declared: Vec<DeclaredInstallation>,
    targets: Targets<'_>,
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
        let Credentials { keys, job_token } = credentials_of(targets, declared)?;
        installations.push(InstallationRun {
            component,
            name,
            applied_by,
            credentials: keys,
            job_token,
        });
    }
    Ok(installations)
}

/// The credentials an installation's target names, each once in order by
/// name, parted into its keys and the job's own token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Credentials {
    pub keys: Vec<CredentialName>,
    pub job_token: Vec<CredentialName>,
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
/// found as an apply finds it, each the job's own token or a key as
/// [`given_by_its_run`] says. None where it names no target.
pub(crate) fn credentials_of(
    targets: Targets<'_>,
    declared: DeclaredInstallation,
) -> SeamResult<Credentials> {
    let Some(table) = declared.target else {
        return Ok(Credentials::default());
    };
    let found = targets.of(&table)?;
    let installation = Installation {
        name: declared.name,
        channel: declared.channel,
        waits: declared.waits,
        settings: table.settings,
    };
    let mut credentials = found.target().credentials(&installation)?;
    credentials.sort();
    credentials.dedup();
    let given = given_by_its_run(found.target(), &credentials, declared.applied_by.as_ref())?;
    Ok(if given {
        Credentials {
            keys: Vec::new(),
            job_token: credentials,
        }
    } else {
        Credentials {
            keys: credentials,
            job_token: Vec::new(),
        }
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
