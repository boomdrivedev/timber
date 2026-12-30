//! `timber qualify`: a version compared with the checks that a channel
//! requires of it, and the landing asked for the missing ones
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//!
//! The version is the one named, or the newest that the channel can take,
//! the one whose checks `timber status` shows for it. How each check stands
//! is judged by the code that judges a move ([`crate::checks`]), over the
//! results the landing holds at the revision that the version's record
//! names. A check that failed there is never asked for, since no later pass
//! at that revision counts, and results that the landing answers as last
//! fetched ask for nothing, since a copy behind may lack a pass
//! (absent-refused-and-unreadable-are-three-answers).
//!
//! What the landing answers to the ask is what it says of a run, and never
//! a result: it changes no standing. Nothing is signed, recorded or stored
//! here, and no other command asks the landing for a check: timber holds no
//! clock, so whoever runs it with what is due says when
//! (an-apply-runs-wherever-the-operator-binds-it).

use serde::Serialize;
use timber_seams::{
    AskState, Branch, ChannelName, Check, CheckStanding, ComponentName, Publish, Revision, Seam,
    SeamError, SeamResult, Seams, Source, Standing, UnknownKey, Version,
};

use crate::promotion::found;
use crate::status::{listing, newest_for, standings, Judged};
use crate::{History, Landed, BOUND};

/// What `timber qualify` is asked: the branch whose landed head holds the
/// policy, the component, needed only where several are declared, the
/// channel, and which of its versions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualifyAsk {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub channel: ChannelName,
    pub which: Which,
}

/// The version named, or the one that is due: the newest that the channel
/// can take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Which {
    Version(Version),
    Due,
}

/// How a version stands against the checks that a channel requires: the
/// version, the revision its record names, and each required check in the
/// policy's order, none where the channel requires none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Qualified {
    pub component: ComponentName,
    pub channel: ChannelName,
    pub version: Version,
    pub revision: Revision,
    pub checks: Vec<QualifiedCheck>,
    /// Each key that a policy below the head, one that the channel's move
    /// was counted under, was read without.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_keys: Vec<UnknownKey>,
}

/// One required check: how it stands, and what the landing answered where
/// it was asked for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct QualifiedCheck {
    #[serde(flatten)]
    pub standing: CheckStanding,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<LandingSays>,
}

/// What the landing `by` said of a check asked for: the state of its run,
/// which is no result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LandingSays {
    pub by: Source,
    #[serde(flatten)]
    pub state: AskState,
}

/// `ask`'s version compared with the checks that its channel requires, in
/// this order: the branch's head landed, the component, the channel as the
/// policy lists it there and the version's record, each absent or refused
/// naming what was asked; each check as it stands, unreadable where the
/// landing answered from its copy; and one ask of the landing for every
/// check missing. A version that is due asks for none where a check failed,
/// since no pass could then bring it to the channel; one that was named
/// does.
pub fn qualify(seams: &Seams, history: &History, ask: &QualifyAsk) -> SeamResult<Qualified> {
    let head = history.head(&ask.branch)?;
    let at_head = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let channel = found(seams, at_head, ask.component.as_ref(), &ask.channel)?;
    let component = channel.component.name;
    let heads = listing(seams, history, channel.at_head, Some(&component))?;
    let publish = match &ask.which {
        Which::Due => newest_for(seams.drive_store.as_ref(), &heads, &channel.listed)?,
        Which::Version(version) => recorded(seams, &component, version)?,
    };
    let mut unknown_keys = Vec::new();
    let of = Judged {
        listed: heads
            .of(&channel.listed.channel)
            .ok_or_else(|| unlisted(&component, &ask.channel))?,
        required: channel.required.claims(),
        publish: &publish,
    };
    let stand = standings(seams, history, &heads, &of, &mut unknown_keys)?;
    let standings = match stand {
        None => Vec::new(),
        Some(stand) => stand.checks.acted_on(&publish.revision, &stand.counted)?,
    };
    let asked = asked_for(seams, ask, &publish.revision, &standings)?;
    let checks = standings
        .into_iter()
        .map(|standing| {
            let missing = matches!(standing.standing, Standing::Missing { .. });
            let asked = asked
                .iter()
                .find(|(check, _)| missing && *check == standing.check)
                .map(|(_, says)| says.clone());
            QualifiedCheck { standing, asked }
        })
        .collect();
    Ok(Qualified {
        component,
        channel: ask.channel.clone(),
        version: publish.version,
        revision: publish.revision,
        checks,
        unknown_keys,
    })
}

/// The checks of `standings` that `ask` asks for, asked of the landing at
/// `revision` in one ask, each with what it answered; the landing asked
/// nothing where there is none. Unreadable naming a check that its answer
/// leaves out.
fn asked_for(
    seams: &Seams,
    ask: &QualifyAsk,
    revision: &Revision,
    standings: &[CheckStanding],
) -> SeamResult<Vec<(Check, LandingSays)>> {
    let failed = standings
        .iter()
        .any(|check| matches!(check.standing, Standing::Failed { .. }));
    if failed && ask.which == Which::Due {
        return Ok(Vec::new());
    }
    let mut missing: Vec<Check> = Vec::new();
    for check in standings {
        if matches!(check.standing, Standing::Missing { .. }) && !missing.contains(&check.check) {
            missing.push(check.check.clone());
        }
    }
    if missing.is_empty() {
        return Ok(Vec::new());
    }
    let answered = seams.landing.ask_checks(&ask.branch, revision, &missing)?;
    missing
        .into_iter()
        .map(|check| match answered.checks.iter().find(|a| a.check == check) {
            Some(answer) => Ok((
                check,
                LandingSays {
                    by: answered.by.clone(),
                    state: answer.state.clone(),
                },
            )),
            None => Err(SeamError::unreadable(
                &answered.by,
                format!("the landing's answer to an ask for {check} at {revision}, which leaves it out"),
                None,
            )),
        })
        .collect()
}

/// The publish of `version` that the drive store records of `component`;
/// absent naming both where it records none.
fn recorded(seams: &Seams, component: &ComponentName, version: &Version) -> SeamResult<Publish> {
    seams
        .drive_store
        .published(Some(component))?
        .into_iter()
        .rfind(|publish| publish.version == *version)
        .ok_or_else(|| {
            SeamError::absent(
                &Source::new(Seam::DriveStore, BOUND),
                format!("publish of {component} {version}"),
            )
        })
}

/// The channel `name` of `component` listed no longer.
fn unlisted(component: &ComponentName, name: &ChannelName) -> SeamError {
    SeamError::absent(
        &Source::new(Seam::Policy, BOUND),
        format!("channel {name} of {component}"),
    )
}
