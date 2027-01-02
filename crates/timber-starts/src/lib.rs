//! timber's rule of when an installation's apply starts. Whether a deploy
//! starts is decided here and nowhere else: timber's binary, the cloud and
//! the page each run this crate
//! (timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run).
//!
//! It is pure. [`judge`] takes the events of timber's store in the store's
//! order, one installation and one of its channels, and the time, and
//! answers a start or nothing, with why. It says which starts, begins,
//! ends, lapses and asks count, by the events before each alone, so every
//! reader of one order agrees
//! (a-start-counts-only-where-timbers-rule-makes-it).
//!
//! It reads no clock. A start is judged at its own `at`. The time at which
//! the store took a run's begin comes from the caller, since the event's
//! `at` is the run's own clock, and it decides only when the start lapses,
//! never what counts (one-apply-of-an-installation-runs-at-a-time).
//!
//! [`Event::read`] refuses an event that the crate does not know, by its
//! name. A caller of [`judge`] asks with no such event
//! (each-event-is-critical-unless-its-schema-marks-it-skippable): before it
//! asks, it leaves out an unknown event whose schema says
//! `x-skippable: true`, with one warning, and at any other it stops just
//! before the event, writes no start, begin or lapse, and names the version
//! of timber that knows it. [`module::judge`], which the cloud and the page
//! call as WebAssembly, does that for its caller, and names each event that it
//! left out or stopped at.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::Deserialize;

pub mod event;
pub mod module;
mod replay;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use event::{Answered, Event, Unread};

/// One installation on one channel, which the rule is asked of.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    pub repository: String,
    /// The branch whose policy governs the channel: the default branch, or
    /// for a bolt's own channel the bolt's. A policy of another branch is
    /// no fact (the-policy-is-read-from-a-landed-revision).
    pub branch: String,
    pub component: String,
    pub installation: String,
    /// The channel, never a pattern. An installation that follows a pattern
    /// such as `alpha/*` has a start, a try and a run for each channel of it
    /// (each-bolt-moves-an-alpha-channel-of-its-own).
    pub channel: String,
}

/// What the rule says of a subject at a time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgement {
    pub answer: Answer,
    /// The newest start that counts, and how it stands.
    pub newest: Option<Newest>,
    /// For each event given, whether it is a start, a begin, an end, a lapse
    /// or an ask that counts for the subject.
    pub counts: Vec<bool>,
}

/// The rule's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Nothing starts now.
    Nothing(Why),
    /// This start is to be made now.
    Start(Start),
}

/// Why nothing starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The newest policy does not declare the installation.
    NotDeclared,
    /// The installation follows this channel, and not the subject's.
    FollowsAnother { channel: String },
    /// The channel never moved.
    NoVersion,
    /// The channel closed.
    ChannelClosed,
    /// The installation runs its channel's version.
    RunsItsVersion,
    /// The newest start is out, and no run of it began.
    RunNotBegun,
    /// The newest start's run goes on.
    RunGoesOn,
    /// The newest start's run ended refused or absent: it waits for a new
    /// fact or an ask.
    RefusedOrAbsent,
    /// The newest start's run ended unreadable, or the start lapsed: the
    /// next try starts then.
    Waits { until: Timestamp },
}

/// A start that the rule makes: the fields of `v1.ApplyStarted` that the
/// rule decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    /// The digest of the channel's version.
    pub index: String,
    pub try_: u64,
    pub wait_until: Timestamp,
    /// The start whose place it takes: one that is out and whose run has not
    /// begun, or the one that it tries again.
    pub replaces: Option<String>,
    /// The ask that it carries.
    pub asked: Option<String>,
}

/// The newest start that counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Newest {
    pub id: String,
    /// The channel that it was made for, which the installation may have
    /// left since.
    pub channel: String,
    pub index: String,
    pub try_: u64,
    pub wait_until: Timestamp,
    pub state: State,
}

/// How a start stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It is out, with its run where one began.
    Out { run: Option<Run> },
    /// It lapsed.
    Lapsed,
    /// Its run ended.
    Ended(Answered),
}

/// The run that holds a start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub id: String,
    /// When the store took its begin, where the caller gave it.
    pub taken: Option<Timestamp>,
}

impl Newest {
    /// When the start lapses, where it is out: at its wait's end with no
    /// run, and one hour after its run's begin was taken with one. None
    /// where it is not out, or where the caller gave no time for the begin.
    pub fn lapses(&self) -> Option<Timestamp> {
        match &self.state {
            State::Out { run: None } => Some(self.wait_until),
            State::Out { run: Some(run) } => run.taken.map(|taken| replay::after(taken, 60)),
            State::Lapsed | State::Ended(_) => None,
        }
    }
}

/// Judges `subject` at `now` by `events`, in the store's order. They may be
/// all of the store's: the rule passes over those of another subject.
/// `taken` gives, by the run's id, when the store took each begin. A host
/// that does not know it gives none, and then no lapse of a run is named.
pub fn judge(
    subject: &Subject,
    events: &[Event],
    taken: &BTreeMap<String, Timestamp>,
    now: Timestamp,
) -> Judgement {
    let mut replay = replay::Replay::new(subject, taken);
    let counts = events.iter().map(|event| replay.take(event)).collect();
    Judgement {
        answer: replay.answer(&subject.channel, now),
        newest: replay.newest,
        counts,
    }
}
