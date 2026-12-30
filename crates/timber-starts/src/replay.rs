//! The replay of a subject's events in the store's order, and the rule's
//! answer at any point of it.

use std::collections::{BTreeMap, BTreeSet};

use jiff::{SignedDuration, Timestamp};

use crate::event::{
    Answered, ApplyFinished, ApplyJobStarted, ApplyRetryRequested, ApplyStarted, ApplyTimedOut,
    ChannelEntry, Declared, Event, InstallationEntry, Promoted, Reported,
};
use crate::{Answer, Newest, Run, Start, State, Subject, Why};

/// `minutes` after `at`.
pub(crate) fn after(at: Timestamp, minutes: i64) -> Timestamp {
    at.checked_add(SignedDuration::from_mins(minutes))
        .unwrap_or(Timestamp::MAX)
}

/// The minutes that a try waits: 15, twice as long for each try after, and
/// never more than 4 hours
/// (an-apply-that-could-not-read-is-tried-again-on-a-longer-wait).
fn wait(try_: u64) -> i64 {
    match try_ {
        0 | 1 => 15,
        2 => 30,
        3 => 60,
        4 => 120,
        _ => 240,
    }
}

/// Whether `followed`, a channel or a pattern such as `alpha/*`, takes in
/// `channel`.
fn follows(followed: &str, channel: &str) -> bool {
    match followed.strip_suffix('*') {
        Some(before) if before.ends_with('/') => channel
            .strip_prefix(before)
            .is_some_and(|name| !name.is_empty() && name != "*"),
        _ => followed == channel,
    }
}

/// Where a channel stands.
enum Head {
    At(String),
    Closed,
}

/// What the events so far say of the subject.
pub(crate) struct Replay<'a> {
    subject: &'a Subject,
    taken: &'a BTreeMap<String, Timestamp>,
    /// The installation's entry in the newest policy.
    entry: Option<InstallationEntry>,
    channels: Vec<ChannelEntry>,
    /// Whether the installation follows a pattern, by the last policy that
    /// declared it. One that does has a start for each channel. One that
    /// does not has one start at a time, whichever channel it followed when
    /// the start was made.
    pattern: bool,
    heads: BTreeMap<String, Head>,
    /// The index that the installation runs. An ask clears it, since a
    /// person who asks says that what was reported stands no more.
    ran: Option<String>,
    pub(crate) newest: Option<Newest>,
    /// The ids of the starts that count.
    ids: BTreeSet<String>,
    /// Whether a new fact came after the newest start was made or, where its
    /// run began, after that begin: what came before it, the run itself saw.
    new_fact: bool,
    /// The ask that the next start carries.
    asked: Option<String>,
}

impl<'a> Replay<'a> {
    pub(crate) fn new(subject: &'a Subject, taken: &'a BTreeMap<String, Timestamp>) -> Self {
        Replay {
            subject,
            taken,
            entry: None,
            channels: Vec::new(),
            pattern: false,
            heads: BTreeMap::new(),
            ran: None,
            newest: None,
            ids: BTreeSet::new(),
            new_fact: false,
            asked: None,
        }
    }

    /// Takes the next event, and says whether it is a start, a begin, an
    /// end, a lapse or an ask that counts.
    pub(crate) fn take(&mut self, event: &Event) -> bool {
        match event {
            Event::Declared(declared) => self.declared(declared),
            Event::Promoted(promoted) => self.promoted(promoted),
            Event::ChannelClosed(closed) => {
                if self.is_of(&closed.repository, &closed.component) {
                    self.heads.insert(closed.channel.clone(), Head::Closed);
                    // What was deployed for a channel of a pattern goes with
                    // the channel.
                    if self.pattern && closed.channel == self.subject.channel {
                        self.ran = None;
                    }
                }
            }
            Event::Reported(reported) => self.reported(reported),
            Event::ApplyStarted(start) => return self.started(start),
            Event::ApplyJobStarted(begin) => return self.begun(begin),
            Event::ApplyFinished(end) => return self.ended(end),
            Event::ApplyTimedOut(lapse) => return self.lapsed(lapse),
            Event::ApplyRetryRequested(ask) => return self.asked(ask),
            Event::Other => {}
        }
        false
    }

    /// The rule's answer for the installation on `channel` at `now`.
    pub(crate) fn answer(&self, channel: &str, now: Timestamp) -> Answer {
        let Some(entry) = &self.entry else {
            return Answer::Nothing(Why::NotDeclared);
        };
        if !follows(&entry.channel, channel) {
            return Answer::Nothing(Why::FollowsAnother {
                channel: entry.channel.clone(),
            });
        }
        let head = match self.heads.get(channel) {
            None => return Answer::Nothing(Why::NoVersion),
            Some(Head::Closed) => return Answer::Nothing(Why::ChannelClosed),
            Some(Head::At(index)) => index,
        };
        if self.asked.is_none() && self.ran.as_ref() == Some(head) {
            return Answer::Nothing(Why::RunsItsVersion);
        }
        let start = |try_: u64, replaces: Option<&Newest>| {
            Answer::Start(Start {
                index: head.clone(),
                try_,
                wait_until: after(now, wait(try_)),
                replaces: replaces.map(|start| start.id.clone()),
                asked: self.asked.clone(),
            })
        };
        let Some(newest) = &self.newest else {
            return start(1, None);
        };
        // A start, its end and its refusal hold back only a start for their
        // own channel, but for a run that goes on.
        let new = self.new_fact
            || self.asked.is_some()
            || newest.index != *head
            || newest.channel != channel;
        match &newest.state {
            State::Out { run: Some(_) } => Answer::Nothing(Why::RunGoesOn),
            State::Out { run: None } if newest.index == *head && newest.channel == channel => {
                Answer::Nothing(Why::RunNotBegun)
            }
            State::Out { run: None } => start(1, Some(newest)),
            _ if new => start(1, None),
            State::Ended(Answered::Refused { .. } | Answered::Absent { .. }) => {
                Answer::Nothing(Why::RefusedOrAbsent)
            }
            State::Ended(Answered::Unreadable { .. }) | State::Lapsed => {
                if now < newest.wait_until {
                    Answer::Nothing(Why::Waits {
                        until: newest.wait_until,
                    })
                } else {
                    start(newest.try_.saturating_add(1), Some(newest))
                }
            }
            // It converged, and a later report names another version.
            State::Ended(Answered::Converged { .. }) => start(1, None),
        }
    }

    fn is_of(&self, repository: &str, component: &str) -> bool {
        self.subject.repository == repository && self.subject.component == component
    }

    fn is_mine(&self, repository: &str, component: &str, installation: &str) -> bool {
        self.is_of(repository, component) && self.subject.installation == installation
    }

    /// Whether what happened to the installation on `channel` is the
    /// subject's.
    fn shares(&self, channel: &str) -> bool {
        !self.pattern || channel == self.subject.channel
    }

    /// The channel that the subject's starts are made for now.
    fn channel(&self) -> &str {
        match &self.entry {
            Some(entry) if !self.pattern => &entry.channel,
            _ => &self.subject.channel,
        }
    }

    /// The entry of the subject's channel in the newest policy: the
    /// channel's own, or else its pattern's.
    fn channel_entry(&self) -> Option<&ChannelEntry> {
        let channel = self.channel();
        let mut entries = self
            .channels
            .iter()
            .filter(|entry| entry.component == self.subject.component);
        entries
            .clone()
            .find(|entry| entry.channel == channel)
            .or_else(|| entries.find(|entry| follows(&entry.channel, channel)))
    }

    fn declared(&mut self, declared: &Declared) {
        if declared.repository != self.subject.repository || declared.branch != self.subject.branch
        {
            return;
        }
        let entry = declared.installations.iter().find(|entry| {
            entry.component == self.subject.component
                && entry.installation == self.subject.installation
        });
        let channel_before = self.channel_entry().cloned();
        let entry_changed = self.entry.as_ref() != entry;
        self.entry = entry.cloned();
        self.channels.clone_from(&declared.channels);
        if let Some(entry) = entry {
            self.pattern = entry.channel.ends_with("/*");
        }
        if entry_changed || self.channel_entry() != channel_before.as_ref() {
            self.new_fact = true;
        }
    }

    fn promoted(&mut self, promoted: &Promoted) {
        if !self.is_of(&promoted.repository, &promoted.component) {
            return;
        }
        self.heads
            .insert(promoted.channel.clone(), Head::At(promoted.index.clone()));
        if promoted.channel == self.channel() {
            self.new_fact = true;
        }
    }

    fn reported(&mut self, reported: &Reported) {
        if self.is_mine(
            &reported.repository,
            &reported.component,
            &reported.installation,
        ) && self.shares(&reported.channel)
        {
            self.ran = Some(reported.index.clone());
        }
    }

    /// A start counts where the rule, at the start's own time, makes it.
    fn started(&mut self, start: &ApplyStarted) -> bool {
        if !self.is_mine(&start.repository, &start.component, &start.installation)
            || !self.shares(&start.channel)
            || self.ids.contains(&start.id)
        {
            return false;
        }
        let Answer::Start(made) = self.answer(&start.channel, start.at) else {
            return false;
        };
        // The store's writers give a time to the millisecond.
        if made.index != start.index
            || made.try_ != start.try_
            || made.wait_until.as_millisecond() != start.wait_until.as_millisecond()
            || made.replaces != start.replaces
            || made.asked != start.asked
        {
            return false;
        }
        self.ids.insert(start.id.clone());
        self.newest = Some(Newest {
            id: start.id.clone(),
            channel: start.channel.clone(),
            index: start.index.clone(),
            try_: start.try_,
            wait_until: start.wait_until,
            state: State::Out { run: None },
        });
        self.new_fact = false;
        self.asked = None;
        true
    }

    /// The newest start that counts, where it is `id`. An older one was
    /// replaced or is over, so nothing that names it counts.
    fn newest(&mut self, id: &str) -> Option<&mut Newest> {
        self.newest.as_mut().filter(|newest| newest.id == id)
    }

    /// The first begin of a start that is out counts, and holds the start.
    fn begun(&mut self, begin: &ApplyJobStarted) -> bool {
        if !self.is_mine(&begin.repository, &begin.component, &begin.installation) {
            return false;
        }
        let taken = self.taken.get(&begin.run).copied();
        let Some(newest) = self.newest(&begin.start) else {
            return false;
        };
        if newest.state != (State::Out { run: None }) {
            return false;
        }
        newest.state = State::Out {
            run: Some(Run {
                id: begin.run.clone(),
                taken,
            }),
        };
        self.new_fact = false;
        true
    }

    /// An end counts for the run that holds the start alone.
    fn ended(&mut self, end: &ApplyFinished) -> bool {
        if !self.is_mine(&end.repository, &end.component, &end.installation) {
            return false;
        }
        let Some(newest) = self.newest(&end.start) else {
            return false;
        };
        if !matches!(&newest.state, State::Out { run: Some(run) } if run.id == end.run) {
            return false;
        }
        newest.state = State::Ended(end.answer.clone());
        if let Answered::Converged { index } = &end.answer {
            self.ran = Some(index.clone());
        }
        true
    }

    /// A lapse counts while its start is out, and only where it names the
    /// run that holds the start, or none where none does: one that is wrong
    /// about the run would let a second run begin beside it.
    fn lapsed(&mut self, lapse: &ApplyTimedOut) -> bool {
        if !self.is_mine(&lapse.repository, &lapse.component, &lapse.installation) {
            return false;
        }
        let Some(newest) = self.newest(&lapse.start) else {
            return false;
        };
        let State::Out { run } = &newest.state else {
            return false;
        };
        if run.as_ref().map(|run| &run.id) != lapse.run.as_ref() {
            return false;
        }
        newest.state = State::Lapsed;
        true
    }

    /// An ask counts for the newest start once that one lapsed or ended,
    /// whatever its answer. Where no start that counts is held, as where every
    /// deploy came before timber recorded its starts, an ask has none to name
    /// and names itself; not so under a pattern, where a start alone says which
    /// channel is meant. The first ask stands.
    fn asked(&mut self, ask: &ApplyRetryRequested) -> bool {
        if !self.is_mine(&ask.repository, &ask.component, &ask.installation) || self.asked.is_some()
        {
            return false;
        }
        let counts = match &self.newest {
            Some(newest) => newest.id == ask.start && !matches!(newest.state, State::Out { .. }),
            None => self.entry.is_some() && !self.pattern && ask.start == ask.id,
        };
        if !counts {
            return false;
        }
        self.asked = Some(ask.id.clone());
        self.ran = None;
        true
    }
}
