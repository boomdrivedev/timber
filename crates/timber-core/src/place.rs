//! An installation's place: where its keys are, by the one name that
//! joins its component's and its own. The filled address, the place of the
//! installation on GitHub and the refusal of two installations that would
//! share one all take that name from here
//! (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42,
//! timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->

use timber_seams::{
    AppliedBy, ChannelId, DeclaredInstallation, Installation, InstallationName, Revision, Seam,
    SeamError, SeamResult, Seams, Secrets, Source, Target, Why, INSTALLATION_IN_STORE,
};

use crate::actions::in_github_actions;
use crate::BOUND;

/// `<component>-<installation>`, the component the one `channel` is of,
/// `repository` where the repository declares none.
pub fn joined_name(channel: &ChannelId, installation: &InstallationName) -> String {
    format!("{}-{installation}", channel.component_name())
}

/// The address of the place of `channel`'s `installation`: the store with
/// each `{installation}` its joined name, and the store itself where it
/// holds none.
pub fn address_of(
    secrets: &Secrets,
    channel: &ChannelId,
    installation: &InstallationName,
) -> String {
    secrets
        .store()
        .replace(INSTALLATION_IN_STORE, &joined_name(channel, installation))
}

/// Refused where the joined names of two of `installations` are equal
/// ignoring case, naming each and the name: they would share one place,
/// and GitHub keeps one of a name in a repository.
pub(crate) fn one_of_each_joined_name<'a>(
    installations: impl IntoIterator<Item = &'a DeclaredInstallation>,
) -> SeamResult<()> {
    let joined: Vec<(String, &DeclaredInstallation)> = installations
        .into_iter()
        .map(|i| (joined_name(&i.channel, &i.name).to_lowercase(), i))
        .collect();
    let Some((shared, _)) = joined
        .iter()
        .find(|(name, _)| joined.iter().filter(|(other, _)| other == name).count() > 1)
    else {
        return Ok(());
    };
    let each = joined
        .iter()
        .filter(|(name, _)| name == shared)
        .map(|(_, i)| crate::actions::installation_named(&i.channel.component, &i.name))
        .collect::<Vec<_>>()
        .join(" and ");
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Said,
        Some(format!(
            "the {each} join into one name, {shared}, whatever its case, and would share one place for their keys and one on GitHub: name them apart"
        )),
    ))
}

/// Whether the address of `installation`'s place, as the policy at
/// `revision` gives it, is the one the setup kept where this apply runs,
/// asked before a credential is read: refused where it is another or none
/// is kept, since a person was shown the kept one and gave the sign-in for
/// it alone, and what the policy names now may be another server
/// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42).
/// The policy is asked only where `target` names a credential, and the
/// kept address only where the policy names a store; `applied_by` is what
/// runs the installation, by which the refusal says where to run the
/// setup.
pub(crate) fn checked(
    seams: &Seams,
    revision: &Revision,
    installation: &Installation,
    target: &dyn Target,
    applied_by: Option<&AppliedBy>,
) -> SeamResult<()> {
    if target.credentials(installation)?.is_empty() {
        return Ok(());
    }
    let Some(secrets) = seams.policy.secrets(revision)? else {
        return Ok(());
    };
    let address = address_of(&secrets, &installation.channel, &installation.name);
    let kept = seams.kept.address(installation)?;
    if kept.as_deref() == Some(address.as_str()) {
        return Ok(());
    }
    let of = format!(
        "{}/{}",
        installation.channel.component_name(),
        installation.name
    );
    let in_a_job = in_github_actions(applied_by);
    let kept = match (kept, in_a_job) {
        (Some(kept), _) => format!("the one kept where it runs is {kept}"),
        (None, true) => "GitHub keeps none for it".to_string(),
        (None, false) => "this machine keeps none for it".to_string(),
    };
    let run = if in_a_job {
        "run timber init on a machine that is signed in to GitHub"
    } else {
        "run timber init on this machine"
    };
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Said,
        Some(format!(
            "the policy says that the keys of {of} are at {address}, and {kept}: check that address, and {run}, which keeps it"
        )),
    ))
}

#[cfg(test)]
mod address {
    use timber_seams::{ChannelName, ComponentName};

    use super::*;

    fn at(store: &str, component: Option<&str>, installation: &str) -> String {
        address_of(
            &Secrets::new(store, vec![]).unwrap(),
            &ChannelId::new(component.map(ComponentName::new), ChannelName::new("beta")),
            &InstallationName::new(installation),
        )
    }

    #[test]
    fn a_components_place_has_its_name_and_the_installations() {
        assert_eq!(
            at(
                "onepassword+token://acme-{installation}",
                Some("site"),
                "production"
            ),
            "onepassword+token://acme-site-production"
        );
        assert_eq!(
            at("vault://kv/{installation}/{installation}", Some("a"), "b"),
            "vault://kv/a-b/a-b"
        );
    }

    #[test]
    fn a_place_of_no_component_is_the_repositorys() {
        assert_eq!(
            at("onepassword+token://acme-{installation}", None, "live"),
            "onepassword+token://acme-repository-live"
        );
    }

    #[test]
    fn a_store_with_no_installation_in_it_is_every_ones_place() {
        for installation in ["live", "preview"] {
            assert_eq!(
                at("awssm://eu-west-1", Some("site"), installation),
                "awssm://eu-west-1"
            );
        }
    }
}
