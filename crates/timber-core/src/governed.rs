//! Which branch's policy speaks for an installation
//! (the-policy-is-read-from-a-landed-revision): the default branch's, and a
//! branch's own only for an installation that follows that branch's own channel
//! (each-bolt-moves-an-alpha-channel-of-its-own). Which channel is a branch's
//! own, the default branch's policy says, by the patterns that it declares.

use timber_seams::{
    Branch, ChannelName, ChannelPattern, ComponentName, InstallationName, Seam, SeamError,
    SeamResult, Seams, Source, Why, BOUND,
};

use crate::release::newest_elsewhere;
use crate::shown::Yes;

/// Whether the policy of `branch`, which has `installation` of `component`
/// follow `channel`, a channel or a pattern such as `alpha/*`, speaks for it:
/// refused, naming the branch whose policy does, where it does not. The default
/// branch's policy is read as `yes` reads any
/// ([`Yes::newest`]).
pub(crate) fn speaks(
    seams: &Seams,
    yes: Yes,
    branch: &Branch,
    component: &ComponentName,
    installation: &InstallationName,
    channel: &ChannelName,
) -> SeamResult<()> {
    let default = seams.landing.default_branch()?;
    if *branch == default {
        return Ok(());
    }
    let landed = newest_elsewhere(seams.landing.as_ref(), &default, yes)?;
    let policy = seams.policy.as_ref();
    let patterns = policy.channels(landed.revision())?.patterns;
    let mut own = patterns
        .iter()
        .filter(|pattern| pattern.component.as_ref().is_none_or(|c| c == component));
    if let Some(own) = own.find(|pattern| is_own(pattern, branch, channel)) {
        // One that the default branch has on another channel is not the branch's.
        let installations = policy.installations(landed.revision())?;
        let elsewhere = installations.iter().any(|declared| {
            declared.name == *installation
                && declared.channel.component_name() == *component
                && declared.channel.name.as_str() != own.name
        });
        if !elsewhere {
            return Ok(());
        }
    }
    let on = match default.as_str() {
        "main" => String::new(),
        _ => format!(" --branch {default}"),
    };
    Err(SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Said,
        Some(format!(
            "the policy of {branch} speaks only for the installations that follow {branch}'s own \
             channel, and {installation} of {component} on {channel} is not one of them by the \
             policy of {default}. `timber apply {installation} --component {component}{on}` \
             applies it by that policy"
        )),
    ))
}

/// Whether `channel` is the own channel of `branch` by `pattern`: the pattern
/// itself, or the channel that it makes for the branch, `alpha/x` for `bolt/x`.
fn is_own(pattern: &ChannelPattern, branch: &Branch, channel: &ChannelName) -> bool {
    let Some(name) = under(pattern.branches.prefix(), branch.as_str()) else {
        return false;
    };
    let before = pattern.name.strip_suffix("/*");
    channel.as_str() == pattern.name
        || before.and_then(|before| under(before, channel.as_str())) == Some(name)
}

/// What `named` holds after `prefix` and a `/`, where it holds more.
fn under<'a>(prefix: &str, named: &'a str) -> Option<&'a str> {
    let rest = named.strip_prefix(prefix)?.strip_prefix('/')?;
    (!rest.is_empty()).then_some(rest)
}
