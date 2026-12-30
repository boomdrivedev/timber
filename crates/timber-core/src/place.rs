//! An installation's place: where its keys are, by the one name that
//! joins its component's and its own. The filled address, the place of the
//! installation on the CI service that runs it and the refusal of two
//! installations that would share one all take that name from here
//! (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42,
//! timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->

use timber_seams::{
    AppliedBy, ChannelId, CiWords, DeclaredInstallation, Installation, InstallationName, Place,
    Seam, SeamError, SeamResult, Seams, Secrets, Source, Target, Why, INSTALLATION_IN_STORE,
};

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
/// and one on the CI service, in the words of `ci`.
pub(crate) fn one_of_each_joined_name<'a>(
    installations: impl IntoIterator<Item = &'a DeclaredInstallation>,
    ci: &CiWords,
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
    let shares = ci.shares;
    Err(refused(format!(
        "the {each} join into one name, {shared}, whatever its case, and would share one place for their keys and {shares}: name them apart"
    )))
}

/// `installation` of `channel` as a refusal names it.
fn named(channel: &ChannelId, installation: &InstallationName) -> String {
    format!("{}/{installation}", channel.component_name())
}

fn refused(said: String) -> SeamError {
    SeamError::refused(&Source::new(Seam::Policy, BOUND), Why::Said, Some(said))
}

/// The refusal of `installation` of `channel`, which reads a key where the
/// policy names no store: what to write, and where to run the setup, by
/// `applied_by`, what runs the installation: `ci`'s words where that is its
/// service, and otherwise a host's. An apply of it and `timber check` say
/// these words alike
/// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42).
pub(crate) fn no_store(
    channel: &ChannelId,
    installation: &InstallationName,
    applied_by: Option<&AppliedBy>,
    ci: &CiWords,
) -> SeamError {
    let of = named(channel, installation);
    let on = if runs(ci, applied_by) {
        ci.setup_on
    } else {
        "the machine that applies it"
    };
    refused(format!(
        "{of} reads a key, and the policy holds no [secrets], which says where its keys are: write [secrets] with store, their address, and sign_in, the names of what opens it, land it, and run timber init on {on}"
    ))
}

/// Refused where `target` puts every channel that `follows`, a pattern, makes at
/// one place, naming the installation, that place and what gives each channel
/// its own: a bolt's version would overwrite another's there, or what is live
/// (each-bolt-moves-an-alpha-channel-of-its-own). `installation` is `declared`
/// as the target is handed it. Nothing is run and no key is read. An apply of it
/// and `timber check` say these words alike.
pub(crate) fn apart(
    target: &dyn Target,
    installation: &Installation,
    declared: &DeclaredInstallation,
    follows: &ChannelId,
) -> SeamResult<()> {
    let Some(one) = target.one_place(installation)? else {
        return Ok(());
    };
    let of = named(follows, &declared.name);
    let adapter = declared
        .target
        .as_ref()
        .map_or("its target", |table| table.profile.as_str());
    let mend = match one.setting {
        Some(setting) => format!("write {{{{channel}}}} in its {setting}"),
        None => format!(
            "{adapter} has no setting that gives each channel a place of its own, so have {of} \
             follow one channel, or name an adapter whose setting for the place holds {{{{channel}}}}"
        ),
    };
    Err(refused(format!(
        "{of} follows {}, and {adapter} puts every channel at one place, {}, where one bolt's \
         version would overwrite what runs: {mend}",
        follows.name, one.place
    )))
}

/// Whether the service that `ci` is of runs what `applied_by` runs. Its
/// words are said of nothing else: another service's job reads the address
/// kept on the machine that runs it, as a host's apply does.
pub(crate) fn runs(ci: &CiWords, applied_by: Option<&AppliedBy>) -> bool {
    matches!(applied_by, Some(AppliedBy::Ci(service)) if service == ci.service)
}

/// The place of `installation`, as `secrets`, the policy's at the landed
/// head, gives it, once its address is held to the one the setup kept
/// where this apply runs, asked before a key that its target names is
/// read. Refused where the policy names no store ([`no_store`]); and
/// where the kept address is another or none is kept, since a person was shown
/// the kept one and gave the sign-in for it alone, and what the policy
/// names now may be another server
/// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42).
/// The kept address is asked for only where the policy names a store;
/// `applied_by` is what runs the installation, by which a refusal says
/// where to run the setup.
pub(crate) fn checked(
    seams: &Seams,
    secrets: Option<&Secrets>,
    installation: &Installation,
    applied_by: Option<&AppliedBy>,
) -> SeamResult<Place> {
    let of = named(&installation.channel, &installation.name);
    let ci = &seams.ci;
    let (on, keeps_none) = if runs(ci, applied_by) {
        (ci.setup_on, ci.keeps_none)
    } else {
        ("this machine", "this machine keeps none for it")
    };
    let Some(secrets) = secrets else {
        return Err(no_store(
            &installation.channel,
            &installation.name,
            applied_by,
            ci,
        ));
    };
    let address = address_of(secrets, &installation.channel, &installation.name);
    let kept = seams.kept.address(installation)?;
    if kept.as_deref() == Some(address.as_str()) {
        return Ok(Place {
            address,
            sign_in: secrets.sign_in().to_vec(),
        });
    }
    let kept = match kept {
        Some(kept) => format!("the one kept where it runs is {kept}"),
        None => keeps_none.to_string(),
    };
    Err(refused(format!(
        "the policy says that the keys of {of} are at {address}, and {kept}: check that address, and run timber init on {on}, which keeps it"
    )))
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
