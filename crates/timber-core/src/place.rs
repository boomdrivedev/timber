//! An installation's place: where its keys are, by the one name that
//! joins its component's and its own. The filled address, the place of the
//! installation on the CI service that runs it and the refusal of two
//! installations that would share one all take that name from here
//! (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42,
//! timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->

use timber_seams::{
    AppliedBy, Branch, ChannelId, ChannelName, ChannelPattern, CiWords, DeclaredInstallation,
    Installation, InstallationName, Place, Seam, SeamError, SeamResult, Seams, Secrets, Source,
    Target, TargetPlace, Why, CHANNEL_SLUG, INSTALLATION_IN_STORE,
};

use crate::{ReadInstallation, BOUND};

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

/// An installation with its target, as the policy that places it declares it and
/// as that target is handed it.
#[derive(Clone, Copy)]
pub(crate) struct Placed<'a> {
    pub declared: &'a DeclaredInstallation,
    pub target: &'a dyn Target,
    pub handed: &'a Installation,
}

impl<'a> Placed<'a> {
    /// `read`, where it names a target that this host has.
    pub fn of(read: &'a ReadInstallation<'_>) -> Option<Placed<'a>> {
        Some(Placed {
            declared: &read.declared,
            target: read.target.as_ref()?.target(),
            handed: read.handed.as_ref()?,
        })
    }

    /// Where its target puts it for `channel`.
    fn at(&self, channel: &ChannelId) -> SeamResult<Option<TargetPlace>> {
        self.target.place(&Installation {
            channel: channel.clone(),
            ..self.handed.clone()
        })
    }

    /// The channel that it is of where a preview is of `channel`: the one that it
    /// follows, and for a pattern, that of the same branch.
    fn beside(&self, channel: &ChannelId) -> ChannelId {
        let follows = &self.declared.channel;
        let same = ChannelId::new(follows.component.clone(), channel.name.clone());
        match made_by(follows, "x") {
            None => follows.clone(),
            Some(_) if makes(follows, &same) => same,
            Some(any) => any,
        }
    }

    fn named(&self) -> String {
        named(&self.declared.channel, &self.declared.name)
    }

    fn adapter(&self) -> &str {
        let table = self.declared.target.as_ref();
        table.map_or("its target", |table| table.profile.as_str())
    }
}

/// The channel of the last part `name` that the pattern `follows` makes; none
/// where `follows` is one channel.
fn made_by(follows: &ChannelId, name: &str) -> Option<ChannelId> {
    let stem = follows.name.as_str().strip_suffix('*')?;
    let made = ChannelName::new(format!("{stem}{name}"));
    ChannelPattern::names(follows).then(|| ChannelId::new(follows.component.clone(), made))
}

/// Whether the pattern `follows` makes `channel`.
fn makes(follows: &ChannelId, channel: &ChannelId) -> bool {
    let stem = follows.name.as_str().strip_suffix('*');
    let under = stem.and_then(|stem| channel.name.as_str().strip_prefix(stem));
    ChannelPattern::names(follows)
        && follows.component == channel.component
        && under.is_some_and(|name| !name.is_empty() && name != "*")
}

/// Refused where `preview`, an installation that follows a channel pattern or a
/// channel that one of `patterns` makes, would go out over what is live
/// (each-bolt-moves-an-alpha-channel-of-its-own): where its target's system
/// takes no such place, where two channels of its pattern meet at one place, and
/// where one of `others` is at its place, whatever channel that follows. The
/// places are compared as the settings fill to them, and never the way that a
/// setting or a channel is written.
///
/// `own` is the branch's channel that an apply is of. With none, a check's,
/// channels that the pattern would make stand for each, and each channel of the
/// pattern that one of `others` follows. An installation that is no preview, and
/// one whose place its target cannot tell, is passed. Nothing is run and no key
/// is read. An apply and `timber check` say these words alike.
pub(crate) fn apart(
    preview: &Placed<'_>,
    own: Option<&ChannelId>,
    others: &[Placed<'_>],
    patterns: &[ChannelPattern],
) -> SeamResult<()> {
    let follows = &preview.declared.channel;
    let by_pattern = ChannelPattern::names(follows);
    if !by_pattern && !patterns.iter().any(|pattern| pattern.makes(follows)) {
        return Ok(());
    }
    let any = |name: &str| made_by(follows, name).unwrap_or_else(|| follows.clone());
    let own_or_any = own.cloned().unwrap_or_else(|| any("x"));
    let Some(here) = preview.at(&own_or_any)? else {
        return Ok(());
    };
    let (of, adapter) = (preview.named(), preview.adapter());
    let holds = here.setting.as_ref().filter(|_| here.holds_the_channel);
    let slug = format!("{{{{{CHANNEL_SLUG}}}}}");
    let another_adapter = format!("name an adapter whose setting for the place holds {slug}");
    if let Some(not) = &here.not_taken {
        let mend = match holds {
            Some(setting) => format!("write {slug} in its {setting}"),
            None => another_adapter.clone(),
        };
        return Err(refused(format!(
            "{of} follows {}, and {not}: {mend}",
            follows.name
        )));
    }

    if by_pattern {
        let mut names = ["x", "y"].into_iter().map(any);
        let next = names.find(|channel| *channel != own_or_any);
        let there = next.map(|channel| preview.at(&channel)).transpose()?;
        let there = there.flatten();
        if let Some(met) = there.as_ref().and_then(|there| here.met_by(there)) {
            let mend = match holds {
                Some(setting) => format!("write {slug} in its {setting}"),
                None => format!(
                    "{adapter} has no setting that gives each channel a place of its own, so \
                     {another_adapter}"
                ),
            };
            return Err(refused(format!(
                "{of} follows {}, and {adapter} puts every channel at one place, {}, where one \
                 bolt's version would overwrite what runs: {mend}",
                follows.name, met
            )));
        }
    }

    for other in others.iter().filter(|other| other.named() != of) {
        let its = &other.declared.channel;
        let mut channels = vec![own_or_any.clone()];
        if own.is_none() && makes(follows, its) {
            channels.push(its.clone());
        }
        for channel in channels {
            let (Some(here), Some(there)) =
                (preview.at(&channel)?, other.at(&other.beside(&channel))?)
            else {
                continue;
            };
            let Some(met) = here.met_by(&there) else {
                continue;
            };
            let mend = match &here.setting {
                Some(setting) if here.holds_the_channel => format!(
                    "give {of} a {setting} that no other installation has, with \
                     {slug} in it"
                ),
                Some(setting) => format!("give {of} a {setting} that no other installation has"),
                None => another_adapter.clone(),
            };
            return Err(refused(format!(
                "{of} follows {}, and {adapter} puts it at {}, where {} is, which follows {}: a \
                 preview never goes out over another installation, so {mend}",
                follows.name,
                met,
                other.named(),
                its.name
            )));
        }
    }
    Ok(())
}

/// Refused where another of `branches`, the ones that stand, has by `pattern` a
/// channel with the slug of `own`, the one of the branch that a preview is of:
/// a slug that lost something ends in a hash of 32 bits, so whoever names
/// branches can make two that meet, and each would go out over the other at a
/// place that the slug names.
pub(crate) fn of_one_slug<'a>(
    pattern: &ChannelPattern,
    own: &ChannelId,
    branches: impl IntoIterator<Item = &'a Branch>,
) -> SeamResult<()> {
    let slug = own.name.slug();
    for branch in branches {
        // One whose name gives no channel has no preview.
        let Ok(Some(other)) = pattern.own_of(branch) else {
            continue;
        };
        if other != *own && other.name.slug() == slug {
            return Err(refused(format!(
                "{} and {}, the channel of {branch}, have one {CHANNEL_SLUG}, {slug}, so one \
                 preview would go out over the other: rename one of the two branches",
                own.name, other.name
            )));
        }
    }
    Ok(())
}

/// Refused where `installation` of `channel`, a preview, is applied in a CI job,
/// as the variable `shown` says: the job holds what is the default branch's, and
/// each program in it can reach that, whatever variables it is given. `branch` is
/// the one that the apply goes by, where it is not the default one. A job applies
/// under a start alone, which this refusal ends, so the command asks for one more.
pub(crate) fn in_a_job(
    channel: &ChannelId,
    installation: &InstallationName,
    branch: Option<&Branch>,
    shown: &str,
) -> SeamError {
    let of = named(channel, installation);
    let by = branch.map_or_else(String::new, |branch| format!(" --branch {branch}"));
    refused(format!(
        "{of} is a preview, whose deploy runs what a bolt wrote, and this is a CI job, as {shown} \
         says, where that program could reach everything that the job holds: run `timber apply \
         {installation}{by} --again` from a computer"
    ))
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
