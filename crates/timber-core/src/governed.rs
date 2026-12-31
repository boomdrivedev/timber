//! Which branch's policy governs a channel or an installation
//! (the-policy-is-read-from-a-landed-revision): the default branch's, and a
//! branch's own only for that branch's own channel and preview
//! (each-bolt-moves-an-alpha-channel-of-its-own). Every act that reads a policy
//! by a branch's name asks [`Governed`] what of it the branch may reach, so one
//! place decides it.
//!
//! The default branch's policy says which channel is a branch's own, by the
//! patterns that it declares: with `alpha/*` moved by `bolt/*`, the own channel
//! of `bolt/x` is `alpha/x`. The branch's preview is the installation that the
//! default branch's policy has follow that pattern, on the branch's own channel.
//! Its target, its address, its keys and the tools told of its deploys are the
//! default branch's to say
//! (a-bolts-preview-is-deployed-by-timber-or-run-by-sluice-as-its-installation-says);
//! what its version carries, and what its channel requires of it, the branch's.

use timber_seams::{
    Audience, Branch, ChannelId, ChannelName, ChannelPattern, ComponentName, DeclaredChannel,
    DeclaredInstallation, InstallationName, Policy, PolicyChannels, PolicyDigests, Seam, SeamError,
    SeamResult, Seams, Source, Version, Why, BOUND,
};

use crate::check::of_a_bolt;
use crate::reading::followed;
use crate::release::{newest_elsewhere, Stops, APPLY, MOVE};
use crate::{Landed, Reports, Stated, VersionsOf};

/// What an act that goes by a branch may reach.
#[derive(Clone, Debug)]
pub struct Governed {
    branch: Branch,
    /// What the default branch's policy says, where the branch is another.
    by_default: Option<ByDefault>,
}

/// The default branch's policy at its newest landing.
#[derive(Clone, Debug)]
struct ByDefault {
    landed: Landed,
    patterns: Vec<ChannelPattern>,
    /// Each pattern that the branch moves, as the channel that an installation
    /// which follows it names, and the branch's own channel by it.
    own: Vec<(ChannelId, ChannelId)>,
    installations: Vec<DeclaredInstallation>,
}

impl Governed {
    /// What an act that puts nothing live may reach by `branch`: where the
    /// landing's remote does not answer, by the default branch's policy as last
    /// read, as the act reads the branch's own. Refused, as every act by the
    /// branch then is, where the branch's name gives no channel
    /// ([`ChannelPattern::own_of`]).
    pub fn of(seams: &Seams, branch: &Branch) -> SeamResult<Governed> {
        Governed::by(seams, branch, &MOVE, true)
    }

    /// What an apply may reach by `branch`: by the default branch's newest
    /// landing alone, unreadable where the landing's remote does not answer.
    pub fn of_an_apply(seams: &Seams, branch: &Branch) -> SeamResult<Governed> {
        Governed::by(seams, branch, &APPLY, false)
    }

    fn by(seams: &Seams, branch: &Branch, stops: &Stops, as_read: bool) -> SeamResult<Governed> {
        let default = seams.landing.default_branch()?;
        let by_default = if *branch == default {
            None
        } else {
            let landed = newest_elsewhere(seams.landing.as_ref(), &default, stops, as_read)?;
            let patterns = seams.policy.channels(landed.revision())?.patterns;
            Some(ByDefault {
                own: own(&patterns, branch)?,
                patterns,
                installations: seams.policy.installations(landed.revision())?,
                landed,
            })
        };
        Ok(Governed {
            branch: branch.clone(),
            by_default,
        })
    }

    /// Whether the branch is the repository's default one.
    pub fn is_the_default(&self) -> bool {
        self.by_default.is_none()
    }

    /// Whether an installation that follows `channel`, by the policy that the act
    /// goes by, is a preview, whose programs a bolt wrote: each one that another
    /// branch than the default one reaches, and by the default one each that
    /// follows a pattern or a channel that a pattern makes.
    pub(crate) fn is_a_preview(
        &self,
        policy: &dyn Policy,
        at_head: &Landed,
        channel: &ChannelId,
    ) -> SeamResult<bool> {
        if !self.is_the_default() || ChannelPattern::names(channel) {
            return Ok(true);
        }
        // Every channel that a pattern makes holds one.
        if !channel.name.as_str().contains('/') {
            return Ok(false);
        }
        let patterns = policy.channels(at_head.revision())?.patterns;
        Ok(patterns.iter().any(|pattern| pattern.makes(channel)))
    }

    /// Whether the branch's policy governs `channel`: every one of the default
    /// branch's, and of another branch its own alone.
    pub fn governs(&self, channel: &ChannelId) -> bool {
        self.by_default
            .as_ref()
            .is_none_or(|by| by.own.iter().any(|(_, own)| own == channel))
    }

    /// Of `channels`, those that the branch's policy lists, the ones that the
    /// policy's move moves by the branch: those that it governs, and of the default
    /// branch's none that a pattern makes, though its file writes one by hand too,
    /// since such a channel takes its own branch's versions alone
    /// (each-bolt-moves-an-alpha-channel-of-its-own).
    pub(crate) fn moved_by_the_policy(&self, channels: PolicyChannels) -> Vec<DeclaredChannel> {
        let PolicyChannels {
            in_force, patterns, ..
        } = channels;
        let is_a_branchs = |c: &ChannelId| patterns.iter().any(|pattern| pattern.makes(c));
        in_force
            .into_iter()
            .filter(|c| self.governs(&c.channel))
            .filter(|c| !self.is_the_default() || !is_a_branchs(&c.channel))
            .collect()
    }

    /// Refused, naming whose `channel` is, where the branch's policy does not
    /// govern it.
    pub(crate) fn channel(&self, channel: &ChannelId) -> SeamResult<()> {
        match &self.by_default {
            Some(by) if !self.governs(channel) => {
                let default = by.landed.branch();
                Err(self.refused(format!("{} is {default}'s channel", channel.name)))
            }
            _ => Ok(()),
        }
    }

    /// Refused where a person would move `channel`, a bolt's own by a pattern, to
    /// a version that is none of that bolt's, whichever branch they go by and
    /// though a policy writes the channel by hand
    /// (each-bolt-moves-an-alpha-channel-of-its-own). `at_head` is the branch's
    /// landed head.
    pub(crate) fn takes(
        &self,
        policy: &dyn Policy,
        at_head: &Landed,
        channel: &ChannelId,
        version: &Version,
    ) -> SeamResult<()> {
        // Every channel that a pattern makes holds one.
        if !channel.name.as_str().contains('/') {
            return Ok(());
        }
        let patterns = match &self.by_default {
            Some(by) => by.patterns.clone(),
            None => policy.channels(at_head.revision())?.patterns,
        };
        let branch = patterns.iter().find_map(|p| p.branch_of(channel));
        let Some(bolt) = branch.filter(|branch| branch.bolt().is_some()) else {
            return Ok(());
        };
        if VersionsOf::bolt(&bolt).names(version) {
            return Ok(());
        }
        let said = format!(
            "{} is {bolt}'s own channel, and takes the versions of {bolt} alone: {version} is \
             none of them",
            channel.name
        );
        Err(SeamError::refused(&self::policy(), Why::Said, Some(said)))
    }

    /// Refused, in the words of the default branch's policy, where that policy
    /// cannot say what `channel`, the branch's own, asks of a move: its pattern
    /// holds a gate, which nothing would hold, and the branch's own file can lack
    /// it (each-bolt-moves-an-alpha-channel-of-its-own).
    pub(crate) fn gate(&self, policy: &dyn Policy, channel: &ChannelId) -> SeamResult<()> {
        let Some(by) = &self.by_default else {
            return Ok(());
        };
        let asked = Audience::Channel(channel.clone());
        match policy.policy_for(by.landed.revision(), &asked) {
            Err(not @ SeamError::Unreadable(_)) => Err(not),
            _ => Ok(()),
        }
    }

    /// Refused where the branch is not the default one: an act over every
    /// installation of a policy goes by the default branch's.
    pub(crate) fn every_installation(&self) -> SeamResult<()> {
        match &self.by_default {
            Some(by) => {
                let default = by.landed.branch();
                Err(self.refused(format!("{default}'s policy names each installation")))
            }
            None => Ok(()),
        }
    }

    /// Whether the act may reach the installation `name` of `component`, or of
    /// any where none is named, asked before anything of it is read. For another
    /// branch than the default one: refused, naming the channel that it follows,
    /// where it is no preview of the default branch's policy, and absent where
    /// that policy declares none of the name.
    pub(crate) fn installation(
        &self,
        component: Option<&ComponentName>,
        name: &InstallationName,
    ) -> SeamResult<()> {
        let Some(by) = &self.by_default else {
            return Ok(());
        };
        let is_asked = |declared: &&DeclaredInstallation| {
            declared.name == *name
                && component.is_none_or(|c| declared.channel.component_name() == *c)
        };
        if by.previews().iter().any(|it| is_asked(&it)) {
            return Ok(());
        }
        let default = by.landed.branch();
        // A preview is placed by the default branch's policy, so one that the
        // branch's own file alone declares is none yet.
        match by.installations.iter().find(is_asked) {
            Some(other) => {
                let follows = &other.channel.name;
                Err(self.refused(format!("{name} follows {default}'s {follows}")))
            }
            None => {
                let of = component.map_or_else(String::new, |c| format!(" of {c}"));
                Err(SeamError::absent(
                    &policy(),
                    format!(
                        "installation {name}{of} at {}, the policy of {default}, where a \
                         preview has to land before a branch can put it out",
                        by.landed.revision()
                    ),
                ))
            }
        }
    }

    /// The installations and the channel patterns that the default branch's policy
    /// declares, for another branch than the default one, whose previews it
    /// places; none for the default branch, whose own the act reads.
    pub(crate) fn placed_among(&self) -> Option<(&[DeclaredInstallation], &[ChannelPattern])> {
        let by = self.by_default.as_ref()?;
        Some((&by.installations, &by.patterns))
    }

    /// The installations that the act may reach: every one that the policy at
    /// `at_head`, the branch's landed head, declares where the branch is the
    /// default one, and otherwise its previews.
    pub fn installations(
        &self,
        policy: &dyn Policy,
        at_head: &Landed,
    ) -> SeamResult<Vec<DeclaredInstallation>> {
        match &self.by_default {
            Some(by) => Ok(by.previews()),
            None => policy.installations(at_head.revision()),
        }
    }

    /// The landing whose policy says where an installation is, `at_head` being
    /// the branch's own: its target, its address and its keys.
    pub fn placed_at<'a>(&'a self, at_head: &'a Landed) -> &'a Landed {
        self.by_default.as_ref().map_or(at_head, |by| &by.landed)
    }

    /// What `policy` states for an apply that goes by the branch, at `at_head`:
    /// for another branch than the default one, its previews, where their keys
    /// are and the tools told of their deploys as the default branch's says.
    pub(crate) fn stated(&self, policy: &dyn Policy, at_head: &Landed) -> Stated {
        let mut stated = Stated::at(policy, at_head.revision());
        if let Some(by) = &self.by_default {
            let default = by.landed.revision();
            stated.installations = Ok(by.previews());
            stated.channels = followed(&stated.installations)
                .into_iter()
                .map(|own| policy.policy_for(at_head.revision(), &Audience::Channel(own)))
                .collect();
            stated.secrets = policy.secrets(default);
            stated.tools = policy.tools_told(default);
        }
        stated
    }

    /// The tables of `installation` and of `channel`, which it follows, as a
    /// person is shown them: an installation's where it is placed.
    pub(crate) fn written_for(
        &self,
        policy: &dyn Policy,
        at_head: &Landed,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        let declared = self.by_default.as_ref().and_then(|by| {
            let named = |it: &&DeclaredInstallation| {
                it.name == *installation && it.channel.component == channel.component
            };
            by.installations.iter().find(named)
        });
        let follows = declared.map_or(channel, |declared| &declared.channel);
        policy.written_for(self.placed_at(at_head).revision(), follows, installation)
    }

    /// Of `reports`, an installation's, those that say what runs where the act
    /// puts it: for a preview, which has a place for each branch, those of
    /// `channel`, the branch's own
    /// (each-bolt-moves-an-alpha-channel-of-its-own); every one of another
    /// installation's.
    pub(crate) fn of_its_place(&self, reports: &mut Reports, channel: &ChannelName) {
        if !self.is_the_default() {
            let attached = &mut reports.attached;
            attached.retain(|kept| kept.report.channel == *channel);
        }
    }

    /// The digests of the default branch's policy, by which an installation of
    /// another branch is placed; none for the default branch, whose own the act
    /// reads.
    pub(crate) fn placed_by(&self, policy: &dyn Policy) -> SeamResult<Option<PolicyDigests>> {
        let landed = self.by_default.as_ref().map(|by| by.landed.revision());
        landed
            .map(|revision| Ok(policy.signed_over(revision)?.digests()))
            .transpose()
    }

    /// Whether the default branch, or its newest landing, is another than when
    /// this was read.
    pub(crate) fn moved(&self, seams: &Seams) -> SeamResult<bool> {
        let now = Governed::of_an_apply(seams, &self.branch)?;
        let placed = |governed: &Governed| {
            let by = governed.by_default.as_ref();
            by.map(|by| (by.landed.branch().clone(), by.landed.revision().clone()))
        };
        Ok(placed(&now) != placed(self))
    }

    /// What a person is told where the default branch's policy gives the branch a
    /// channel of its own that is not among `listed`, the channels by the
    /// branch's own policy: a branch cut before the pattern landed moves nothing
    /// until it takes the default branch in. None where each is there.
    pub(crate) fn lacks(&self, listed: &[DeclaredChannel]) -> Option<String> {
        let by = self.by_default.as_ref()?;
        let is_lacking =
            |(_, own): &&(ChannelId, ChannelId)| !listed.iter().any(|c| c.channel == *own);
        let (pattern, own) = by.own.iter().find(is_lacking)?;
        let (default, branch) = (by.landed.branch(), &self.branch);
        Some(format!(
            "{default}'s policy gives {branch} the channel {} by {}, and the policy of {branch} \
             has no such pattern, so no version moves it. Merge {default} into {branch}.",
            own.name, pattern.name
        ))
    }

    /// Which branch decides what is released, and how the one that the act goes
    /// by would, for a branch that no pattern gives a channel of its own: a team
    /// can release from another branch than the remote's default one, and nothing
    /// that it publishes there moves a channel. None for a bolt, which nobody
    /// releases from.
    pub(crate) fn advice(&self) -> Option<String> {
        let by = self.by_default.as_ref()?;
        let branch = &self.branch;
        if branch.bolt().is_some() || !by.own.is_empty() {
            return None;
        }
        Some(default_decides(by.landed.branch(), branch))
    }

    fn refused(&self, whose: String) -> SeamError {
        let mut said = format!("{whose}. {} may only put out its own preview.", self.branch);
        if let Some(advice) = self.advice() {
            said = format!("{said} {advice}");
        }
        SeamError::refused(&policy(), Why::Said, Some(said))
    }
}

/// That `default`, the remote's default branch, decides what is released, and
/// how `branch` would.
pub fn default_decides(default: &Branch, branch: &Branch) -> String {
    format!(
        "{default} is the remote's default branch, so its policy decides. To release from \
         {branch}, make {branch} the remote's default branch."
    )
}

/// What a person is told before they sign a move of `channel` to `version` by the
/// policy at `at_head`: that it takes a bolt's version to a channel of the
/// default branch's. None for any other version, for a channel that a pattern of
/// the policy gives a bolt, and for a move by another branch's policy, which
/// reaches that branch's own channel alone ([`Governed`]). None too where the
/// policy cannot be read, which the move's own answer says.
pub fn takes_a_bolts_version(
    seams: &Seams,
    at_head: &Landed,
    channel: &ChannelId,
    version: &Version,
) -> Option<String> {
    let parsed = semver::Version::parse(version.as_str()).ok()?;
    let (bolt, _) = of_a_bolt(&parsed)?;
    let branch = at_head.branch();
    if seams.landing.default_branch().ok()? != *branch {
        return None;
    }
    let patterns = seams.policy.channels(at_head.revision()).ok()?.patterns;
    let a_bolts = patterns.iter().any(|pattern| pattern.makes(channel));
    let name = &channel.name;
    (!a_bolts).then(|| {
        format!(
            "{version} is a version of the bolt {bolt}, and {name} is {branch}'s channel: this \
             move gives each installation that follows {name} what that bolt built"
        )
    })
}

impl ByDefault {
    /// The previews of the branch: each installation that follows a pattern which
    /// the branch moves, or the branch's own channel, on that channel.
    fn previews(&self) -> Vec<DeclaredInstallation> {
        self.installations
            .iter()
            .filter_map(|declared| {
                let follows = |(pattern, own): &&(ChannelId, ChannelId)| {
                    declared.channel == *pattern || declared.channel == *own
                };
                let (_, channel) = self.own.iter().find(follows)?;
                Some(DeclaredInstallation {
                    channel: channel.clone(),
                    ..declared.clone()
                })
            })
            .collect()
    }
}

/// Each of `patterns` that `branch` moves, as the channel that an installation
/// which follows it names, and `branch`'s own channel by it.
fn own(patterns: &[ChannelPattern], branch: &Branch) -> SeamResult<Vec<(ChannelId, ChannelId)>> {
    let mut own = Vec::new();
    for pattern in patterns {
        if let Some(channel) = pattern.own_of(branch)? {
            own.push((pattern.followed(), channel));
        }
    }
    Ok(own)
}

fn policy() -> Source {
    Source::new(Seam::Policy, BOUND)
}
