//! A verdict that the policy asks for and that no landing can give, refused
//! by a publish and by a move of a channel before either writes anything
//! (timber-carries-sluices-signed-results-into-its-store): a check that makes
//! no file has no signed result that a landing names, so each release would
//! stop at its very end. `timber check` refuses the same line in the same
//! words, before a merge ([`super::check::release::not_given`]).
//!
//! It holds only where the revision's tree has sluice's policy, and only once
//! the branch's landings name signed results: a landing before them recorded
//! the verdict of each check. What the landing names is known to make files,
//! whatever the runner's files say. Any part that cannot be read here is left
//! to the act itself, which refuses it in its own words. An apply is asked
//! nothing of it, since no rule of a release stops a deploy.

use std::collections::BTreeSet;

use timber_core::release::{newest_known, MOVE};
use timber_core::{recorded, AskedPolicy, At, Governed, History, Landed, Refusing};
use timber_seams::{
    Act, Audience, Branch, ChannelId, ChannelName, Check, ClaimKind, ComponentName, LandedResults,
    Policy, RequiredClaim, Revision, Seam, SeamError, SeamResult, Source, Version, Why, BOUND,
};

use super::check::gates::{self, SLUICE_FILE};
use super::check::release::{not_given, NotGiven, Requires};
use super::check::tasks::{makes, AtLanded, Makes};
use super::now;
use crate::profiles::policy::file::POLICY_FILE;
use crate::{render, Binding};

/// A publish of `revision`, or of its one `component`: refused where the
/// policy that judges its version requires such a verdict of each version or
/// of a layout, or where the landed policy's channel does. A check of each
/// version that timber cannot read is refused too, as that, since the landing
/// names no result of it.
pub(super) fn publish(
    binding: &Binding,
    history: &History,
    branch: &Branch,
    revision: &Revision,
    component: Option<&ComponentName>,
) -> SeamResult<()> {
    let seams = &binding.seams;
    let Ok(landed) = Landed::check(seams.landing.as_ref(), branch, revision) else {
        return Ok(());
    };
    let judging = landed.judging();
    let judged = AskedPolicy::of(seams, history, &judging);
    let of_version = |audience| claims(judged.policy(), judging.revision(), &audience);
    let (acceptance, layout) = (
        of_version(Audience::Acceptance),
        of_version(Audience::Layout),
    );
    let own = AskedPolicy::of(seams, history, &landed);
    let Ok(governed) = Governed::of(seams, branch) else {
        return Ok(());
    };
    let of_channels = channels(own.policy(), &landed, &governed, |channel| {
        component.is_none_or(|component| channel.component_name() == *component)
    });
    let asked = acceptance.iter().chain(&layout);
    let asked = asked.chain(of_channels.iter().flat_map(|(_, claims)| claims));
    let Some(named) = named(binding, &landed, asked) else {
        return Ok(());
    };
    let requires = Requires {
        acceptance: &acceptance,
        layout: &layout,
        channels: &[],
    };
    let mut found = refused(
        judged.policy(),
        judging.revision(),
        history,
        &landed,
        &named,
        requires,
    );
    let requires = Requires {
        channels: &of_channels,
        ..Requires::default()
    };
    let of_channels = refused(own.policy(), revision, history, &landed, &named, requires);
    found.extend(
        of_channels
            .into_iter()
            .filter(|(_, one)| one.unread.is_none()),
    );
    let refusing = Refusing {
        branch: Some(branch.clone()),
        revision: Some(revision.clone()),
        component: component.cloned(),
        ..Refusing::of(Act::Publish, now())
    };
    answer(binding, &found, refusing)
}

/// The newest landing of `branch` that is known, whose policy a move is judged
/// by, and the lines that say so to `said` where the landing's remote does not
/// answer. The move goes on then, since each apply judges it again by the
/// newest policy.
pub(super) fn newest(
    binding: &Binding,
    history: &History,
    branch: &Branch,
    said: &mut Vec<String>,
) -> SeamResult<Landed> {
    let known = newest_known(&binding.seams, history, branch, &MOVE)?;
    if let Some(as_of) = &known.as_of {
        said.extend(as_of.lines(render::utc));
    }
    Ok(known.landed)
}

/// The channels that a move is asked of: each of `component`, or of every one
/// where none is named, or the one named `channel` there; to `version`, where
/// the ask names it; under the policy at `policy_at`, or at the checkout's head
/// of the branch where none is given.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Moves<'a> {
    pub component: Option<&'a ComponentName>,
    pub channel: Option<&'a ChannelName>,
    pub version: Option<&'a Version>,
    pub policy_at: Option<&'a Revision>,
}

/// A move on `branch`, refused where one of the channels that it is asked of
/// requires such a verdict under the policy that the ask is judged by. A
/// check that timber cannot read is left to the check of the move.
pub(super) fn moves(
    binding: &Binding,
    history: &History,
    branch: &Branch,
    moves: Moves<'_>,
) -> SeamResult<()> {
    let seams = &binding.seams;
    let head = moves
        .policy_at
        .map_or_else(|| history.head(branch), |at| Ok(at.clone()))
        .and_then(|head| Landed::check(seams.landing.as_ref(), branch, &head));
    let Ok(landed) = head else {
        return Ok(());
    };
    let Ok(governed) = Governed::of(seams, branch) else {
        return Ok(());
    };
    let policy = seams.policy.as_ref();
    let of_channels = channels(policy, &landed, &governed, |id| {
        moves.component.is_none_or(|c| id.component_name() == *c)
            && moves.channel.is_none_or(|c| id.name == *c)
    });
    let asked = of_channels.iter().flat_map(|(_, claims)| claims);
    let Some(named) = named(binding, &landed, asked) else {
        return Ok(());
    };
    let requires = Requires {
        channels: &of_channels,
        ..Requires::default()
    };
    let mut found = refused(
        policy,
        landed.revision(),
        history,
        &landed,
        &named,
        requires,
    );
    found.retain(|(_, one)| one.unread.is_none());
    let refusing = Refusing {
        branch: Some(branch.clone()),
        revision: Some(landed.revision().clone()),
        component: moves.component.cloned(),
        channel: moves.channel.cloned(),
        version: moves.version.cloned(),
        ..Refusing::of(Act::Promote, now())
    };
    answer(binding, &found, refusing)
}

/// The claims that `policy` requires for `audience` at `revision`; none where
/// it writes none or cannot be read.
fn claims(policy: &dyn Policy, revision: &Revision, audience: &Audience) -> Vec<RequiredClaim> {
    let required = policy.policy_for(revision, audience);
    required.map_or_else(|_| Vec::new(), |required| required.claims().to_vec())
}

/// Each channel in force at `landed` that its branch's policy governs and that
/// `is_asked` holds of, with the claims that it requires.
fn channels(
    policy: &dyn Policy,
    landed: &Landed,
    governed: &Governed,
    is_asked: impl Fn(&ChannelId) -> bool,
) -> Vec<(ChannelId, Vec<RequiredClaim>)> {
    let Ok(channels) = policy.channels(landed.revision()) else {
        return Vec::new();
    };
    let in_force = channels.in_force.into_iter().map(|c| c.channel);
    in_force
        .filter(|channel| governed.governs(channel) && is_asked(channel))
        .map(|channel| {
            let audience = Audience::Channel(channel.clone());
            let claims = claims(policy, landed.revision(), &audience);
            (channel, claims)
        })
        .collect()
}

/// The checks of `asked`'s verdicts whose signed results the landing names;
/// none at all where no verdict is asked for, where the branch's landings name
/// no results yet, or where the landing's word cannot be read or is another
/// landing's to give, which is the act's to refuse.
fn named<'a>(
    binding: &Binding,
    landed: &Landed,
    asked: impl Iterator<Item = &'a RequiredClaim>,
) -> Option<BTreeSet<Check>> {
    let verdicts = asked.filter(|claim| claim.kind == ClaimKind::Verdict);
    let checks: BTreeSet<Check> = verdicts.filter_map(|claim| claim.check.clone()).collect();
    if checks.is_empty() {
        return None;
    }
    let landing = binding.seams.landing.as_ref();
    match landing.results_of(landed.revision(), Some(&checks)) {
        Ok(LandedResults::Named(named)) => Some(named.into_iter().map(|n| n.check).collect()),
        Ok(LandedResults::OfOthers) => Some(BTreeSet::new()),
        Ok(
            LandedResults::Before
            | LandedResults::Silent { .. }
            | LandedResults::LaterEntry { .. }
            | LandedResults::Unread { .. },
        )
        | Err(_) => None,
    }
}

/// Each verdict of `requires`, read from `policy` at `revision`, that no
/// landing gives, with that revision; empty where the landed tree has no
/// policy of sluice's.
fn refused(
    policy: &dyn Policy,
    revision: &Revision,
    history: &History,
    landed: &Landed,
    named: &BTreeSet<Check>,
    requires: Requires<'_>,
) -> Vec<(Revision, NotGiven)> {
    let Ok(declarations) = policy.declarations(revision) else {
        return Vec::new();
    };
    let gates = match history.blob(landed, SLUICE_FILE) {
        Err(SeamError::Absent(_)) => return Vec::new(),
        Err(not) => Err(not),
        Ok(bytes) => gates::read(&String::from_utf8_lossy(&bytes)),
    };
    let makes = |check: &str| {
        if named.contains(&Check::new(check)) {
            return Makes::Files;
        }
        match &gates {
            Ok(gates) => makes(&AtLanded(history, landed), gates.runner.as_deref(), check),
            Err(not) => Makes::Unread(not.to_string()),
        }
    };
    let found = not_given(&declarations, requires, &makes);
    found
        .into_iter()
        .map(|one| (revision.clone(), one))
        .collect()
}

/// The refusal of each line of `found`, recorded as `refusing` names it.
fn answer(binding: &Binding, found: &[(Revision, NotGiven)], refusing: Refusing) -> SeamResult<()> {
    if found.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = found
        .iter()
        .map(|(revision, one)| {
            let mut broken = one.broken();
            broken.file = format!("{POLICY_FILE} at {revision}");
            broken.to_string()
        })
        .collect();
    let not = SeamError::refused(
        &Source::new(Seam::Policy, BOUND),
        Why::Said,
        Some(lines.join("\n")),
    );
    recorded(&binding.seams, Err(not), refusing)
}
