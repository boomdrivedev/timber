//! The runs of `timber apply`: under which start each one works, and what it
//! records of its begin and its end
//! (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).
//!
//! No apply hands a target a version but under a start that counts by
//! timber's rule of when, the crate `timber-starts`, and nothing here holds a
//! case of that rule (a-start-counts-only-where-timbers-rule-makes-it). A CI
//! job and a kind's launch are given their start ([`Goes::Under`]). A host
//! asks the rule and writes the start that it makes ([`Goes::ByTheRule`]),
//! and, where a person asks for a deploy once more, their ask before it
//! ([`Goes::Again`], a-refused-apply-starts-again-only-on-a-new-fact).
//!
//! [`run`] is the one place that records a run's end, so no way out of an
//! apply can miss it: the apply's steps ([`crate::apply`]) answer, and
//! [`Under::ended`] turns each answer into one end. A converged run's report
//! and a refused run's refusal are held with it, all or none.
//!
//! A store with the cloud is ordered by the cloud, so what a host wrote counts
//! once the cloud took it, and a host waits up to 30 seconds for that. A store
//! with no backend is its own order, and its computer alone writes a lapse
//! (one-apply-of-an-installation-runs-at-a-time). A CI job's copy goes with the
//! job, so a job hands its run's end over for most of the run's hour
//! (a-ci-jobs-command-answers-after-its-writes-reach-the-cloud).
//!
//! An event that the rule does not know stops the apply just before it, unless
//! its schema lets a reader pass over it
//! (each-event-is-critical-unless-its-schema-marks-it-skippable).
//!
//! The core reads no clock and makes no id: a [`Host`] does.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use timber_seams::{
    utc, Act, ActId, ActRefused, AppliedBy, AppliedTo, ApplyAgain, ApplyAnswer, ApplyBegin,
    ApplyEnd, ApplyLapse, ApplyRecord, ApplyStart, ChannelId, ChannelName, ComponentName, Digest,
    Ended, EndsWith, InstallationName, InstallationReport, Revision, Seam, SeamError, SeamResult,
    Seams, Source, Stood, StoreEvent, StoreSync, Version, Why, BOUND,
};
use timber_starts::event::ApplyStarted;
use timber_starts::{Answer, Event, Judgement, Newest, State, Subject, Why as NoStart};

use crate::apply::{rounds, Asking, Came, How, Round};
use crate::previews::{of_the_channel, pattern_followed};
use crate::release::AsOf;
use crate::{
    heads, recorded, Answered, ApplyAsk, Governed, History, PreviewOf, Question, Refusing, Yes,
};

/// What a run needs of the computer that it runs on.
pub trait Host {
    /// A new id: a UUID version 7.
    fn id(&self) -> SeamResult<ActId>;
    /// The present moment, in seconds since the Unix epoch.
    fn now(&self) -> u64;
    /// Waits a moment for the cloud, `waited` times before this one, and says
    /// whether to look again: false once the 30 seconds of a wait are over.
    fn waits(&self, waited: u32) -> bool;
    /// Waits before the write of the run's end is tried again, after it was
    /// tried `tried` times and answered `not`, and says so to a person, with
    /// what the run `reached`: false once the run's hour is over, since no end of
    /// it counts then.
    fn tries_again(&self, tried: u32, reached: &Reached, not: &SeamError) -> bool;
    /// Whether this is a CI job, whose copy of the store goes with it: what the
    /// cloud did not take is then lost.
    fn loses_its_copy(&self) -> bool;
    /// Waits, on a computer that loses its copy, before the next look at whether
    /// the cloud took the run's end, `waited` times before this one, and says to
    /// a person what the run `reached` and, in the sync's words `said`, what it
    /// waits for: false once it has to end, which is some time before the run's hour
    /// is over, so that it can still say why.
    fn waits_for_its_end(&self, waited: u32, reached: &Reached, said: &str) -> bool;
    /// The run begins now: its hour counts from here.
    fn begins(&self);
    /// The target's programs run from here on in the folder in which the version
    /// stands, made now where this computer makes one for the apply, as for a
    /// bolt's preview that the default branch puts out. It is asked once the
    /// run's begin counts and the version is judged, before a program starts, and
    /// again by a later round. What stops it is the run's end.
    fn stands(&self) -> SeamResult<()>;
    /// Whether the hour since the begin is over, by a clock that counts the
    /// time that the computer sleeps.
    fn is_over(&self) -> bool;
    /// How long ago the run began, by a clock that counts the time that the
    /// computer sleeps.
    fn since_begin(&self) -> Duration;
    /// The version of this timber, where its installer wrote one, which an
    /// answer names where a later one knows an event that it does not.
    fn version(&self) -> Option<String>;
}

/// How far a run came with its target, which a person is told where the run's end
/// is not recorded. Each version is named with its installation, such as
/// `0.4.0 on live of site`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Reached {
    /// The target was handed no version.
    #[default]
    Nothing,
    /// The target was handed this version, and did not answer that it took it.
    Handed(String),
    /// The target took this version, and timber could not read from it that it runs
    /// there.
    Taken(String),
    /// The target runs this version, by its own report, whether or not timber could
    /// sign that.
    Live(String),
}

/// What an apply goes by.
#[derive(Clone, Copy, Debug)]
pub enum Goes<'a> {
    /// The start that the rule makes now, which this computer writes.
    ByTheRule,
    /// The same after a person's ask, which this computer writes too.
    Again,
    /// The start of this id, which something else wrote.
    Under(&'a ActId),
}

/// The start that an apply was given or wrote, whether or not it counts, and
/// its run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RanUnder {
    pub start: ActId,
    /// None where no begin was written.
    pub run: Option<ActId>,
    /// The start's version: its name where a publish recorded it, and its
    /// index otherwise.
    pub version: String,
    #[serde(rename = "try")]
    pub try_: u64,
}

/// What an apply came to.
#[derive(Clone, Debug)]
pub struct Went {
    /// The start and the run, where the apply had a start.
    pub under: Option<RanUnder>,
    /// Why no run began, where nothing was to start.
    pub nothing: Option<String>,
    /// The apply's own answer: none beside [`Went::nothing`] alone. An
    /// installation that runs its version has both.
    pub answer: SeamResult<Option<Answered>>,
    /// Why the run's end is not recorded, where the store did not take it.
    pub unrecorded: Option<SeamError>,
    /// The sync's words where the run's end is on this computer's copy alone and
    /// waits for the cloud.
    pub waiting: Option<String>,
    /// How far the run came with its target, where its end is not recorded or
    /// waits.
    pub reached: Reached,
    /// How long the run tried to have its end recorded, where it is not.
    pub tried: Duration,
    /// The command that asks for the start's deploy once more, where the apply had a
    /// start, and empty otherwise.
    pub again: String,
    /// Each event that the rule passed over since its schema lets it, once.
    pub warnings: Vec<String>,
}

impl Went {
    fn of(answer: SeamResult<Option<Answered>>) -> Went {
        Went {
            under: None,
            nothing: None,
            answer,
            unrecorded: None,
            waiting: None,
            reached: Reached::Nothing,
            tried: Duration::ZERO,
            again: String::new(),
            warnings: Vec::new(),
        }
    }

    fn nothing(why: String) -> Went {
        Went {
            nothing: Some(why),
            ..Went::of(Ok(None))
        }
    }
}

/// A person at a terminal: how they give their yes, as of when the policy that
/// they see is known, and the question.
pub type Person<'p, 'q> = (Yes, &'p mut Option<AsOf>, &'p mut Question<'q>);

/// `ask` applied under the start that it `goes` by, on `host`, `person` asked
/// before a start is written where one is there.
pub fn run(
    seams: &Seams,
    history: &History,
    ask: &ApplyAsk,
    goes: Goes<'_>,
    person: Option<Person<'_, '_>>,
    host: &dyn Host,
) -> Went {
    let apply = Apply::of(seams, history, ask, host);
    let mut asking = person.map(|(yes, as_of, question)| Asking::new(yes, as_of, question));
    let went = match goes {
        Goes::Under(start) => apply.given(start, asking.as_mut()),
        Goes::ByTheRule => apply.made(false, asking.as_mut()),
        Goes::Again => apply.made(true, asking.as_mut()),
    };
    apply.over(went.unwrap_or_else(|not| Went::of(Err(not))))
}

/// The apply of `ask` under the start `start`, which something else wrote, that is
/// refused for `not` before [`run`] is asked: the refusal is the start's end, as one
/// that the run meets is. A start that is not of `ask`'s installation, or that is
/// not found, is left as it is.
pub fn refused_under(
    seams: &Seams,
    history: &History,
    ask: &ApplyAsk,
    start: &ActId,
    not: SeamError,
    host: &dyn Host,
) -> Went {
    let apply = Apply::of(seams, history, ask, host);
    let ended = match apply.handed(start, Yes::Given) {
        Ok((facts, started)) if apply.is_asked(&of_the_start(&started)) => {
            apply.has(&started, start);
            apply.refuses(&facts, &started, &not)
        }
        _ => None,
    };
    apply.over(ended.unwrap_or_else(|| Went::of(Err(not))))
}

/// The installation that `started` is of.
fn of_the_start(started: &ApplyStarted) -> AppliedTo {
    AppliedTo {
        component: ComponentName::new(&started.component),
        installation: InstallationName::new(&started.installation),
    }
}

/// The one preview that the start `start` is of, where `ask` goes by the default
/// branch and its installation follows a pattern that makes the start's channel:
/// what carries a start, such as a kind's launch, names no branch, and the start
/// says which preview is meant. None for any other apply, whose own answer stands.
pub fn preview_started(
    seams: &Seams,
    history: &History,
    ask: &ApplyAsk,
    start: &ActId,
    host: &dyn Host,
) -> SeamResult<Option<PreviewOf>> {
    let (component, installation) = (ask.component.as_ref(), &ask.installation);
    let Some(followed) = pattern_followed(seams, &ask.branch, component, installation) else {
        return Ok(None);
    };
    let apply = Apply::of(seams, history, ask, host);
    let (_, started) = apply.handed(start, Yes::Given)?;
    let pattern = followed.pattern;
    let channel = pattern.followed();
    if started.component != channel.component_name().as_str()
        || started.installation != installation.as_str()
    {
        return Ok(None);
    }
    let channel = ChannelId::new(channel.component, ChannelName::new(&started.channel));
    Ok(pattern
        .branch_of(&channel)
        .map(|branch| of_the_channel(seams, branch, channel)))
}

fn drive_store() -> Source {
    Source::new(Seam::DriveStore, BOUND)
}

/// The moment `at` as the rule reads it.
fn moment(at: u64) -> Timestamp {
    i64::try_from(at)
        .ok()
        .and_then(|at| Timestamp::from_second(at).ok())
        .unwrap_or(Timestamp::MAX)
}

fn seconds(at: Timestamp) -> u64 {
    u64::try_from(at.as_second()).unwrap_or_default()
}

/// `id`, which the store or the rule answered, as an id.
fn id_of(id: &str) -> SeamResult<ActId> {
    ActId::parse(id).map_err(|why| {
        SeamError::unreadable(
            &drive_store(),
            format!("the id {id:?} of an event"),
            Some(why),
        )
    })
}

/// The events that the rule reads, in the store's order.
struct Facts {
    repository: String,
    held: Vec<StoreEvent>,
    events: Vec<Event>,
}

impl Facts {
    /// The events of `of`, or of each installation, as `seams`' drive store
    /// holds them, and the sync's words where they are as last read. Each event
    /// that may be passed over is named in `warned`. Unreadable at the first
    /// other one that the rule does not read, since no event after it can be
    /// judged.
    fn read(
        seams: &Seams,
        of: Option<&AppliedTo>,
        version: Option<&str>,
        warned: &RefCell<BTreeSet<String>>,
    ) -> SeamResult<(Facts, Option<String>)> {
        let this = version.map_or_else(|| "this timber".into(), |v| format!("timber {v}"));
        let answered = seams.drive_store.apply_events(of)?;
        let mut facts = Facts {
            repository: answered.repository,
            held: Vec::new(),
            events: Vec::new(),
        };
        for mut held in answered.events {
            // The rule knows a repository by one name.
            if let Some(named) = held.args.get_mut("repository") {
                if named
                    .as_str()
                    .is_some_and(|n| answered.before.iter().any(|b| b == n))
                {
                    *named = facts.repository.as_str().into();
                }
            }
            match Event::read(&held.name, &held.args) {
                Ok(event) => {
                    facts.held.push(held);
                    facts.events.push(event);
                }
                Err(_) if held.skippable => {
                    warned.borrow_mut().insert(format!(
                        "{this} does not know the event {} of its store and passes over \
                         it, as its schema lets it",
                        held.name
                    ));
                }
                Err(unread) => {
                    let known = timber_verify::events::NAMES.contains(&held.name.as_str());
                    let why = if known {
                        unread.words
                    } else {
                        format!(
                            "{this} does not know this event, and a later timber does: \
                             update timber on this computer"
                        )
                    };
                    return Err(SeamError::unreadable(
                        &drive_store(),
                        format!("the event {} of timber's store", held.name),
                        Some(why),
                    ));
                }
            }
        }
        let said = answered.read.away().map(|(_, said)| said.to_string());
        Ok((facts, said))
    }

    /// The rule's word on `of`, on `channel`, at `now`. With no cloud
    /// (`alone`) the time at which the store took a begin is the begin's own,
    /// since this computer is the store's one writer; the cloud's time is
    /// known to the cloud alone.
    fn judge(
        &self,
        branch: &str,
        of: &AppliedTo,
        channel: &str,
        alone: bool,
        now: u64,
    ) -> Judgement {
        let subject = Subject {
            repository: self.repository.clone(),
            branch: branch.to_string(),
            component: of.component.to_string(),
            installation: of.installation.to_string(),
            channel: channel.to_string(),
        };
        let taken = if alone {
            self.begins()
        } else {
            BTreeMap::new()
        };
        timber_starts::judge(&subject, &self.events, &taken, moment(now))
    }

    /// The start `start`, whether or not it counts.
    fn start(&self, start: &ActId) -> Option<&ApplyStarted> {
        self.events.iter().find_map(|event| match event {
            Event::ApplyStarted(started) if started.id == start.as_str() => Some(started),
            _ => None,
        })
    }

    /// Whether `start` has no run, no end and no lapse, and no start replaced it.
    fn waits_for_its_run(&self, start: &str) -> bool {
        !self.events.iter().any(|event| match event {
            Event::ApplyStarted(later) => later.replaces.as_deref() == Some(start),
            Event::ApplyJobStarted(begin) => begin.start == start,
            Event::ApplyFinished(end) => end.start == start,
            Event::ApplyTimedOut(lapse) => lapse.start == start,
            _ => false,
        })
    }

    /// When each run began, by its id.
    fn begins(&self) -> BTreeMap<String, Timestamp> {
        let begins = self.held.iter().zip(&self.events);
        begins
            .filter_map(|(held, event)| match event {
                Event::ApplyJobStarted(begin) => Some((begin.run.clone(), at_of(held)?)),
                _ => None,
            })
            .collect()
    }

    /// Each channel that the rule is asked of for `of`, which follows
    /// `followed`: that one, or, where it is a pattern, each that a start of
    /// the installation names, since the rule takes a channel and no pattern.
    fn channels(&self, of: &AppliedTo, followed: &ChannelName) -> BTreeSet<String> {
        if !is_pattern(followed) {
            return BTreeSet::from([followed.to_string()]);
        }
        let starts = self.events.iter().filter_map(|event| match event {
            Event::ApplyStarted(start) => Some(start),
            _ => None,
        });
        starts
            .filter(|start| {
                start.repository == self.repository
                    && start.component == of.component.as_str()
                    && start.installation == of.installation.as_str()
            })
            .map(|start| start.channel.clone())
            .collect()
    }

    /// Whether the newest policy of `branch` has `of` follow a pattern, so each
    /// channel of it is an installation of its own.
    fn follows_a_pattern(&self, branch: &str, of: &AppliedTo) -> bool {
        let entry = self.events.iter().rev().find_map(|event| match event {
            Event::Declared(d) if d.repository == self.repository && d.branch == branch => {
                Some(d.installations.iter().find(|entry| {
                    entry.component == of.component.as_str()
                        && entry.installation == of.installation.as_str()
                }))
            }
            _ => None,
        });
        entry
            .flatten()
            .is_some_and(|entry| entry.channel.ends_with("/*"))
    }

    /// The branches whose policies the store holds, and `branch`.
    fn branches<'a>(&'a self, branch: &'a str) -> BTreeSet<&'a str> {
        let declared = self.events.iter().filter_map(|event| match event {
            Event::Declared(d) if d.repository == self.repository => Some(d.branch.as_str()),
            _ => None,
        });
        declared.chain([branch]).collect()
    }

    /// Whether any run of these events has no end and no lapse.
    fn has_an_open_run(&self) -> bool {
        let over: BTreeSet<&str> = self
            .events
            .iter()
            .filter_map(|event| match event {
                Event::ApplyFinished(end) => Some(end.run.as_str()),
                Event::ApplyTimedOut(lapse) => lapse.run.as_deref(),
                _ => None,
            })
            .collect();
        self.events.iter().any(
            |event| matches!(event, Event::ApplyJobStarted(b) if !over.contains(b.run.as_str())),
        )
    }

    /// The start that a run of the installation holds at `now`, by the policy of
    /// any branch and not of `branch` alone: the rule judges by one branch's, and
    /// one installation has one run (one-apply-of-an-installation-runs-at-a-time).
    /// Another branch's run is held to an hour from its begin's own time, since
    /// the cloud lapses the starts of a channel's own branch alone.
    fn run_that_goes_on(&self, branch: &str, asked: &Asked, now: u64) -> Option<Newest> {
        if !self.has_an_open_run() {
            return None;
        }
        let one_channel = self.follows_a_pattern(branch, &asked.of);
        let mut channels = BTreeSet::from([asked.channel.to_string()]);
        if !one_channel {
            channels.extend(self.events.iter().filter_map(|event| match event {
                Event::ApplyStarted(start) => Some(start.channel.clone()),
                _ => None,
            }));
        }
        let branches = self.branches(branch);
        let judged = branches.iter().flat_map(|of_branch| {
            channels.iter().filter_map(|channel| {
                let alone = asked.alone || *of_branch != branch;
                self.judge(of_branch, &asked.of, channel, alone, now).newest
            })
        });
        judged
            .filter(|newest| !one_channel || newest.channel == asked.channel.as_str())
            .find(|newest| {
                matches!(newest.state, State::Out { run: Some(_) })
                    && newest.lapses().is_none_or(|lapses| lapses > moment(now))
            })
    }

    /// The events before the begin of the run `run`.
    fn before(&self, run: &ActId) -> Facts {
        let is_its =
            |event: &Event| matches!(event, Event::ApplyJobStarted(b) if b.run == run.as_str());
        let at = self.events.iter().position(is_its);
        let at = at.unwrap_or(self.events.len());
        Facts {
            repository: self.repository.clone(),
            held: self.held[..at].to_vec(),
            events: self.events[..at].to_vec(),
        }
    }

    /// The place in the store's order of the start `start` that `counts`.
    fn place(&self, start: &str, counts: &[bool]) -> Option<usize> {
        self.events.iter().zip(counts).position(|(event, counts)| {
            *counts && matches!(event, Event::ApplyStarted(made) if made.id == start)
        })
    }

    /// When the run of the start `start` ended, by the end that `counts`.
    fn ended(&self, start: &str, counts: &[bool]) -> Option<Timestamp> {
        let ends = self.held.iter().zip(&self.events).zip(counts);
        let mut ends = ends.filter(|(_, counts)| **counts);
        ends.find_map(|((held, event), _)| match event {
            Event::ApplyFinished(end) if end.start == start => at_of(held),
            _ => None,
        })
    }
}

/// Whether `channel`, which an installation follows, is a pattern such as
/// `alpha/*`.
#[must_use]
pub fn is_pattern(channel: &ChannelName) -> bool {
    channel.as_str().ends_with("/*")
}

/// The moment that `event` names as its own.
fn at_of(event: &StoreEvent) -> Option<Timestamp> {
    event.args.get("at")?.as_str()?.parse().ok()
}

/// The name of the version whose index is `index`, where the drive store holds
/// its publish, and the index otherwise.
fn version_name(seams: &Seams, component: &ComponentName, index: &str) -> String {
    version_at(seams, component, index).map_or_else(|| index.to_string(), |v| v.to_string())
}

fn version_at(seams: &Seams, component: &ComponentName, index: &str) -> Option<Version> {
    let published = seams.drive_store.published(Some(component)).ok()?;
    let mut published = published.into_iter();
    published
        .find(|publish| publish.index.as_str() == index)
        .map(|publish| publish.version)
}

/// The end of a run in its own words.
fn answered(answer: &timber_starts::Answered) -> (&'static str, Option<&str>) {
    use timber_starts::Answered::{Absent, Converged, Refused, Unreadable};
    match answer {
        Converged { .. } => ("converged", None),
        Refused { words } => ("refused", Some(words)),
        Unreadable { words } => ("unreadable", Some(words)),
        Absent { words } => ("absent", Some(words)),
    }
}

/// One apply, as its command asks for it.
struct Apply<'a> {
    seams: &'a Seams,
    history: &'a History,
    ask: &'a ApplyAsk,
    host: &'a dyn Host,
    warned: RefCell<BTreeSet<String>>,
    /// The start that this apply was given or wrote, so each answer after it
    /// names it, an error among them.
    had: RefCell<Option<Had>>,
}

/// The start of an apply, and its run once the begin is written.
struct Had {
    of: AppliedTo,
    start: ActId,
    run: Option<ActId>,
    index: String,
    try_: u64,
}

/// What an apply asks the rule of: one installation on one channel.
struct Asked {
    of: AppliedTo,
    channel: ChannelName,
    /// Whether the store has no cloud.
    alone: bool,
}

impl<'a> Apply<'a> {
    fn of(
        seams: &'a Seams,
        history: &'a History,
        ask: &'a ApplyAsk,
        host: &'a dyn Host,
    ) -> Apply<'a> {
        Apply {
            seams,
            history,
            ask,
            host,
            warned: RefCell::new(BTreeSet::new()),
            had: RefCell::new(None),
        }
    }

    /// `went` with the start that this apply had and what it was warned of.
    fn over(&self, went: Went) -> Went {
        let had = self.had.take();
        Went {
            warnings: self.warned.take().into_iter().collect(),
            again: had
                .as_ref()
                .map_or_else(String::new, |had| again(self.ask, &had.of)),
            under: had.map(|had| RanUnder {
                version: version_name(self.seams, &had.of.component, &had.index),
                start: had.start,
                run: had.run,
                try_: had.try_,
            }),
            ..went
        }
    }

    /// This apply has the start `start`, which is `started`.
    fn has(&self, started: &ApplyStarted, start: &ActId) {
        self.had.replace(Some(Had {
            of: of_the_start(started),
            start: start.clone(),
            run: None,
            index: started.index.clone(),
            try_: started.try_,
        }));
    }

    /// Whether the apply is asked for `of`.
    fn is_asked(&self, of: &AppliedTo) -> bool {
        let component = self.ask.component.as_ref();
        self.ask.installation == of.installation && component.is_none_or(|c| *c == of.component)
    }

    /// Whether the store has the cloud.
    fn syncs(&self) -> SeamResult<bool> {
        Ok(matches!(
            self.seams.drive_store.sync()?,
            StoreSync::Cloud(_)
        ))
    }

    /// The events of `of` once the store is read from its source with nothing
    /// waiting, so each that this computer wrote stands in the one order.
    /// Unreadable with the sync's words where that is not so after 30 seconds.
    fn settled(&self, of: Option<&AppliedTo>, what: &str) -> SeamResult<Facts> {
        let version = self.host.version();
        let mut waited = 0;
        loop {
            let away = match Facts::read(self.seams, of, version.as_deref(), &self.warned) {
                Ok((facts, None)) => return Ok(facts),
                Ok((_, Some(said))) => {
                    SeamError::unreadable(&drive_store(), what.to_string(), Some(said))
                }
                // A copy that was never read from its source can still be.
                Err(not @ SeamError::Unreadable(_)) if self.syncs()? => not,
                Err(not) => return Err(not),
            };
            if !self.host.waits(waited) {
                return Err(away);
            }
            waited += 1;
        }
    }

    /// `record` written, and the events of its installation once it stands in
    /// the one order.
    fn written(&self, record: &ApplyRecord) -> SeamResult<Facts> {
        self.seams.drive_store.record_apply(record)?;
        if let ApplyRecord::Start(start) = record {
            self.had.replace(Some(Had {
                of: start.of.clone(),
                start: start.id.clone(),
                run: None,
                index: start.index.to_string(),
                try_: start.try_,
            }));
        }
        let what = format!("whether the cloud took {}", record.what());
        self.settled(Some(record.of()), &what)
    }

    /// The begin of `under` written, whether or not the cloud took it yet. An
    /// error only where the store holds none of it: the answer of a write can be
    /// lost, and a begin with no end holds its installation for an hour.
    fn begins(&self, under: &Under<'_>) -> SeamResult<()> {
        let store = &self.seams.drive_store;
        if let Err(not) = store.record_apply(&under.begin()) {
            if !matches!(under.holds(self.seams, "v1.ApplyJobStarted"), Ok(Some(_))) {
                return Err(not);
            }
        }
        if let Some(had) = self.had.borrow_mut().as_mut() {
            had.run = Some(under.run.clone());
        }
        Ok(())
    }

    /// Why no run begins now, where another run of the installation goes on,
    /// whichever branch's policy it runs by.
    fn at_work(&self, facts: &Facts, asked: &Asked) -> Option<String> {
        let branch = self.ask.branch.as_str();
        let newest = facts.run_that_goes_on(branch, asked, self.host.now())?;
        Some(self.standing(facts, asked, &newest))
    }

    /// The repository's names before are handed to the drive store, so the
    /// events under each are read. What stops this stops the run too, which
    /// records it.
    fn hands_names(&self, yes: Yes) {
        let landed = yes.newest(self.seams, self.history, &self.ask.branch);
        let _ = landed.and_then(|known| {
            crate::carry::hand_known_roots(self.seams, self.history, &known.landed)
        });
    }

    /// An apply that applies nothing, for `said`, by the rule's `answer`: no
    /// error where the version is there, or another run or start is at work on
    /// it, or there is none to put there. Otherwise the installation lacks its
    /// channel's version and this apply does not put it there, so the answer
    /// says so: refused where only an ask or a new fact starts it, unreadable
    /// while a start other than this apply's is still to come, and absent where the policy that
    /// the store holds does not declare it.
    fn idle(&self, said: String, answer: &Answer, of: &AppliedTo) -> Went {
        let source = drive_store();
        Went::of(Err(match answer {
            Answer::Nothing(NoStart::RefusedOrAbsent) => {
                SeamError::refused(&source, Why::Said, Some(said))
            }
            Answer::Start(_) | Answer::Nothing(NoStart::Waits { .. }) => {
                SeamError::unreadable(&source, format!("the last deploy of {of}"), Some(said))
            }
            Answer::Nothing(NoStart::NotDeclared | NoStart::FollowsAnother { .. }) => {
                SeamError::absent(&source, said)
            }
            _ => return Went::nothing(said),
        }))
    }

    /// What `answer` leaves a person to do about `of`, after the words of how its
    /// `newest` start stands.
    fn next(&self, answer: &Answer, of: &AppliedTo, newest: Option<&Newest>) -> String {
        let again = again(self.ask, of);
        match answer {
            Answer::Nothing(NoStart::RunNotBegun) => {
                newest.map_or_else(String::new, |out| runs_now(self.ask, of, out))
            }
            Answer::Nothing(NoStart::RefusedOrAbsent) => {
                format!(". `{again}` asks for it once more")
            }
            Answer::Nothing(NoStart::Waits { until }) => format!(
                ". Its next try starts at {}, and `{again}` asks for it sooner",
                utc(seconds(*until))
            ),
            Answer::Start(_) => ". Its next start is due now".into(),
            _ => String::new(),
        }
    }

    fn judged(&self, facts: &Facts, asked: &Asked, now: u64) -> Judgement {
        let branch = self.ask.branch.as_str();
        facts.judge(branch, &asked.of, asked.channel.as_str(), asked.alone, now)
    }

    /// The start `start`, which something else wrote, and the events that it is
    /// among; absent where the store holds none of the id.
    fn handed(&self, start: &ActId, yes: Yes) -> SeamResult<(Facts, ApplyStarted)> {
        self.hands_names(yes);
        let what = format!("the start {start}");
        let mut facts = self.settled(None, &what)?;
        // The cloud can launch a run before this computer's copy has its start.
        let mut waited = 0;
        while facts.start(start).is_none() && self.syncs()? && self.host.waits(waited) {
            waited += 1;
            facts = self.settled(None, &what)?;
        }
        match facts.start(start).cloned() {
            Some(started) => Ok((facts, started)),
            None => Err(SeamError::absent(&drive_store(), what)),
        }
    }

    /// The apply under the start `start`, which something else wrote. A person
    /// is asked before its run begins, so a no leaves the start as it is.
    fn given(&self, start: &ActId, mut asking: Option<&mut Asking<'_, '_>>) -> SeamResult<Went> {
        let yes = asking.as_ref().map_or(Yes::Given, |asking| asking.yes());
        let (mut facts, started) = self.handed(start, yes)?;
        let of = of_the_start(&started);
        if !self.is_asked(&of) {
            return Err(self.of_another(start, &of));
        }
        self.has(&started, start);
        if let Some(why) = self.left_to_a_computer(&facts, &started, yes) {
            return Ok(Went::nothing(why));
        }
        let channel = ChannelName::new(&started.channel);
        let governed = Governed::of_an_apply(self.seams, &self.ask.branch);
        let of_branch =
            governed.and_then(|it| it.installation(Some(&of.component), &of.installation));
        // The run meets any other answer again, and records it.
        if let Err(not @ SeamError::Refused(_)) = of_branch {
            return match self.refuses(&facts, &started, &not) {
                Some(went) => Ok(went),
                None => Err(self.refused(not)),
            };
        }
        let asked = Asked {
            of,
            channel,
            alone: !self.syncs()?,
        };
        let idle = |facts: &Facts, idle: Went| match &idle.answer {
            Err(not) => self.refuses(facts, &started, not).unwrap_or(idle),
            Ok(_) => idle,
        };
        if let Some(asking) = &mut asking {
            if let Err(none) = self.out(&facts, &asked, start) {
                return Ok(idle(&facts, *none));
            }
            match self.asks(&asked, asking) {
                Some(Came::Answered(declined)) => return Ok(Went::of(Ok(Some(declined)))),
                Some(_) => {
                    facts = self.settled(Some(&asked.of), &format!("the start {start}"))?;
                }
                None => {}
            }
        }
        match self.out(&facts, &asked, start) {
            Ok(own) => self.begun(&asked, &own, asking),
            Err(none) => Ok(idle(&facts, *none)),
        }
    }

    /// Why a CI job leaves the start `started` as it is: the newest policy has a
    /// computer apply its installation (an-apply-runs-wherever-the-operator-binds-it).
    /// Such an apply would be refused in the job, which keeps no address of the
    /// installation's keys, and the refusal would end the start that the computer is
    /// to take (a-refused-apply-starts-again-only-on-a-new-fact). None where the
    /// policy can't be read, which the run meets again, and for a start that waits
    /// for no run.
    fn left_to_a_computer(
        &self,
        facts: &Facts,
        started: &ApplyStarted,
        yes: Yes,
    ) -> Option<String> {
        if !self.host.loses_its_copy() || !facts.waits_for_its_run(&started.id) {
            return None;
        }
        let (seams, branch) = (self.seams, &self.ask.branch);
        let landed = yes.newest(seams, self.history, branch).ok()?.landed;
        let governed = Governed::of_an_apply(seams, branch).ok()?;
        let declared = governed.installations(seams.policy.as_ref(), &landed);
        let of = of_the_start(started);
        let declared = declared
            .ok()?
            .into_iter()
            .find(|it| it.name == of.installation && it.channel.component_name() == of.component)?;
        let runs = match declared.applied_by? {
            AppliedBy::Ci(_) => return None,
            AppliedBy::Kind(kind) => format!("the kind {kind}"),
            AppliedBy::Schedule(scheduler) => format!("the scheduler {scheduler}"),
            AppliedBy::Preview(program) => program,
        };
        let command = command(self.ask, &of, &format!("--start {}", started.id));
        Some(format!(
            "by the policy {runs} deploys {of} on a computer, so this CI job leaves the start {} \
             to it and changes nothing. There `{command}` runs it now",
            started.id
        ))
    }

    /// The apply that begins no run under the start `started`, which something
    /// else wrote, since it is refused or absent for `not`: its begin and at once
    /// its end, since an end counts only for the run that holds the start. With no
    /// end the start would lapse and be tried again for the same answer
    /// (a-refused-apply-starts-again-only-on-a-new-fact). None where another try
    /// can answer otherwise, or where the start waits for no run.
    fn refuses(&self, facts: &Facts, started: &ApplyStarted, not: &SeamError) -> Option<Went> {
        let again = matches!(not, SeamError::Unreadable(_));
        if again || !facts.waits_for_its_run(&started.id) {
            return None;
        }
        let of = of_the_start(started);
        let channel = ChannelName::new(&started.channel);
        let (start, run) = (id_of(&started.id).ok()?, self.host.id().ok()?);
        self.host.begins();
        let under = Under::of(&of, &channel, &start, &run, self.host);
        if let Err(unwritten) = self.begins(&under) {
            return Some(Went {
                unrecorded: Some(unwritten),
                ..Went::of(Err(not.clone()))
            });
        }
        let refusing = Refusing {
            channel: Some(channel.clone()),
            component: Some(of.component.clone()),
            ..self.refusing()
        };
        under.stopped(self.seams, not, refusing);
        Some(under.went(self.seams, Went::of(Err(not.clone()))))
    }

    /// What the person said to the version that `asked`'s channel names: agreed
    /// or declined, and none where a check failed first, which the run meets
    /// again and records.
    fn asks(&self, asked: &Asked, asking: &mut Asking<'_, '_>) -> Option<Came> {
        let ask = ApplyAsk {
            component: Some(asked.of.component.clone()),
            ..self.ask.clone()
        };
        let how = How::Asked(&asked.channel);
        rounds(self.seams, self.history, &ask, how, Some(asking)).ok()
    }

    /// The refusal of the start `start`, which is of the installation `of`
    /// and not of the one asked for.
    fn of_another(&self, start: &ActId, of: &AppliedTo) -> SeamError {
        let asked = match &self.ask.component {
            Some(component) => format!("{} of {component}", self.ask.installation),
            None => self.ask.installation.to_string(),
        };
        let words = format!("the start {start} is of {of}, and this apply is of {asked}");
        self.refused(SeamError::refused(&drive_store(), Why::Said, Some(words)))
    }

    /// `not`, the refusal of an apply that began no run, once it is recorded.
    fn refused(&self, not: SeamError) -> SeamError {
        match recorded::<()>(self.seams, Err(not), self.refusing()) {
            Err(refused) => refused,
            Ok(()) => unreachable!("a refusal recorded is answered"),
        }
    }

    /// What this apply names where it is refused.
    fn refusing(&self) -> Refusing {
        Refusing {
            branch: Some(self.ask.branch.clone()),
            component: self.ask.component.clone(),
            installation: Some(self.ask.installation.clone()),
            ..Refusing::of(Act::Apply, self.ask.at)
        }
    }

    /// The apply under the start that the rule makes now, after a person's ask
    /// where they ask for it `again`.
    fn made(&self, again: bool, mut asking: Option<&mut Asking<'_, '_>>) -> SeamResult<Went> {
        let (seams, history, ask) = (self.seams, self.history, self.ask);
        let found = rounds(seams, history, ask, How::Found, asking.as_deref_mut())?;
        let Came::Found(component, channel) = found else {
            unreachable!("an apply asked for its installation answers it")
        };
        let of = AppliedTo {
            component,
            installation: ask.installation.clone(),
        };
        if is_pattern(&channel) {
            if again {
                return Ok(Went::of(Err(no_ask_of_a_pattern())));
            }
            // Each open branch's preview is an apply of its own ([`previews`]).
            return Ok(Went::of(Err(SeamError::absent(
                &Source::new(Seam::Policy, BOUND),
                format!(
                    "one channel that {of} follows: it follows {channel}, and each open branch's \
                     preview has a start of its own"
                ),
            ))));
        }
        let what = format!("the starts of {of}");
        let mut facts = self.settled(Some(&of), &what)?;
        let asked = Asked {
            alone: !self.syncs()?,
            of,
            channel,
        };
        if let Some(lapsed) = self.lapsed(&facts, &asked)? {
            facts = lapsed;
        }

        let mut now = self.host.now();
        let mut judgement = self.judged(&facts, &asked, now);
        let mut wanted = None;
        if again {
            match self.once_more(&facts, &asked, &judgement, now)? {
                Ok(record) => wanted = record,
                Err(idle) => return Ok(*idle),
            }
            judgement = self.with(&facts, &asked, wanted.as_ref(), now);
        }
        // One run of an installation at a time, whichever branch it runs by, and
        // while it goes on nothing else reaches the target.
        if let Some(why) = self.at_work(&facts, &asked) {
            return Ok(Went::nothing(why));
        }
        // The question comes before the start, and the rule is asked again
        // after the yes. A check that fails here asks nothing: the run meets
        // it again and records it.
        let mut agreed: Option<Digest> = None;
        while let (Some(asking), Answer::Start(start)) = (&mut asking, &judgement.answer) {
            if agreed
                .as_ref()
                .is_some_and(|index| index.as_str() == start.index)
            {
                break;
            }
            let Some(came) = self.asks(&asked, asking) else {
                break;
            };
            let index = match came {
                Came::Agreed(index) => index,
                Came::Answered(declined) => return Ok(Went::of(Ok(Some(declined)))),
                _ => unreachable!("an apply that is asked about is agreed to or declined"),
            };
            let same = agreed.replace(index.clone()) == Some(index);
            facts = self.settled(Some(&asked.of), &what)?;
            now = self.host.now();
            judgement = self.with(&facts, &asked, wanted.as_ref(), now);
            if same {
                break;
            }
        }
        if let Some(why) = self.at_work(&facts, &asked) {
            return Ok(Went::nothing(why));
        }
        if let (Some(record), Answer::Start(_)) = (&wanted, &judgement.answer) {
            facts = self.written(record)?;
            now = self.host.now();
            judgement = self.judged(&facts, &asked, now);
        }
        let start = match &judgement.answer {
            Answer::Start(start) => start.clone(),
            Answer::Nothing(NoStart::RunsItsVersion) => {
                let held = judgement.newest.is_some();
                return self.kept(&facts, &asked, held);
            }
            Answer::Nothing(why) => {
                let said = self.why(&facts, &asked, why, judgement.newest.as_ref());
                return Ok(self.idle(said, &judgement.answer, &asked.of));
            }
        };
        let id = self.host.id()?;
        let facts = self.written(&ApplyRecord::Start(ApplyStart {
            of: asked.of.clone(),
            id: id.clone(),
            channel: asked.channel.clone(),
            index: Digest::parse(&start.index).map_err(|why| {
                SeamError::unreadable(
                    &drive_store(),
                    format!("the index of {}", asked.channel),
                    Some(why.to_string()),
                )
            })?,
            try_: start.try_,
            wait_until: seconds(start.wait_until),
            replaces: start.replaces.as_deref().map(id_of).transpose()?,
            asked: start.asked.as_deref().map(id_of).transpose()?,
            at: now,
        }))?;
        self.under(&facts, &asked, &id, asking)
    }

    /// The run under the start `start` of `facts`, where it counts and is out,
    /// and why there is none otherwise.
    fn under(
        &self,
        facts: &Facts,
        asked: &Asked,
        start: &ActId,
        asking: Option<&mut Asking<'_, '_>>,
    ) -> SeamResult<Went> {
        match self.out(facts, asked, start) {
            Ok(own) => self.begun(asked, &own, asking),
            Err(idle) => Ok(*idle),
        }
    }

    /// The start `start` of `facts`, where it counts and waits for its run and no
    /// other run of the installation goes on, and otherwise the apply that
    /// begins no run.
    fn out(&self, facts: &Facts, asked: &Asked, start: &ActId) -> Result<Newest, Box<Went>> {
        let judged = self.judged(facts, asked, self.host.now());
        let counts = facts.place(start.as_str(), &judged.counts).is_some();
        match &judged.newest {
            Some(own)
                if counts
                    && own.id == start.as_str()
                    && own.state == (State::Out { run: None }) =>
            {
                match self.at_work(facts, asked) {
                    Some(why) => Err(Box::new(Went::nothing(why))),
                    None => Ok(own.clone()),
                }
            }
            _ => Err(Box::new(self.no_run(facts, asked, start, &judged))),
        }
    }

    /// The apply under the start `start` that has no run, by how `judged` says
    /// that the installation stands: the same before the run's begin as after a
    /// begin that does not count.
    fn no_run(&self, facts: &Facts, asked: &Asked, start: &ActId, judged: &Judgement) -> Went {
        let counts = facts.place(start.as_str(), &judged.counts).is_some();
        let mut said = self.not_out(facts, asked, start, counts, judged.newest.as_ref());
        said.push_str(&self.next(&judged.answer, &asked.of, judged.newest.as_ref()));
        let idle = self.idle(said, &judged.answer, &asked.of);
        // A run by another branch's policy may be at work, which the rule's
        // answer does not know.
        match idle.answer.is_err().then(|| self.at_work(facts, asked)) {
            Some(Some(why)) => Went::nothing(why),
            _ => idle,
        }
    }

    /// [`Apply::judged`], as it would be once `ask` is written.
    fn with(&self, facts: &Facts, asked: &Asked, ask: Option<&ApplyRecord>, now: u64) -> Judgement {
        let Some(ApplyRecord::Again(again)) = ask else {
            return self.judged(facts, asked, now);
        };
        let mut events = facts.events.clone();
        events.push(Event::ApplyRetryRequested(
            timber_starts::event::ApplyRetryRequested {
                repository: facts.repository.clone(),
                component: again.of.component.to_string(),
                installation: again.of.installation.to_string(),
                start: again.start.to_string(),
                id: again.id.to_string(),
            },
        ));
        let facts = Facts {
            repository: facts.repository.clone(),
            held: facts.held.clone(),
            events,
        };
        self.judged(&facts, asked, now)
    }

    /// The events once the lapse of the installation's start that is due is
    /// written, none where none is. The cloud alone writes a lapse of a store
    /// that it orders (one-apply-of-an-installation-runs-at-a-time).
    fn lapsed(&self, facts: &Facts, asked: &Asked) -> SeamResult<Option<Facts>> {
        if !asked.alone {
            return Ok(None);
        }
        let now = self.host.now();
        let newest = self.judged(facts, asked, now).newest;
        let due = newest.filter(|n| n.lapses().is_some_and(|lapses| lapses <= moment(now)));
        let Some(newest) = due else {
            return Ok(None);
        };
        let run = match &newest.state {
            State::Out { run: Some(run) } => Some(id_of(&run.id)?),
            _ => None,
        };
        self.written(&ApplyRecord::Lapse(ApplyLapse {
            of: asked.of.clone(),
            start: id_of(&newest.id)?,
            run,
            at: now,
        }))
        .map(Some)
    }

    /// The ask for one more deploy as `judged` says that the installation
    /// stands, or why there is none to ask for: an ask is of a start that lapsed
    /// or ended, a converged one too, since what it put there can be gone. With
    /// no start held there is none to ask for again: the rule makes the first one
    /// where it is due, and otherwise the ask is refused
    /// (a-refused-apply-starts-again-only-on-a-new-fact).
    fn once_more(
        &self,
        facts: &Facts,
        asked: &Asked,
        judged: &Judgement,
        now: u64,
    ) -> SeamResult<Result<Option<ApplyRecord>, Box<Went>>> {
        let start = match (&judged.newest, &judged.answer) {
            (Some(newest), _) if matches!(newest.state, State::Out { .. }) => {
                let way = match &newest.state {
                    State::Out { run: None } => runs_now(self.ask, &asked.of, newest),
                    _ => String::new(),
                };
                return Ok(Err(Box::new(Went::nothing(format!(
                    "{}, so there is none to ask for again{way}",
                    self.standing(facts, asked, newest)
                )))));
            }
            (Some(newest), _) => id_of(&newest.id)?,
            // A start is due, or the store's policy says why there can be none.
            (
                None,
                Answer::Start(_)
                | Answer::Nothing(NoStart::NotDeclared | NoStart::FollowsAnother { .. }),
            ) => return Ok(Ok(None)),
            (None, Answer::Nothing(_)) => {
                let idle = match self.at_work(facts, asked) {
                    Some(why) => Went::nothing(why),
                    None => Went::of(Err(SeamError::refused(
                        &drive_store(),
                        Why::Said,
                        Some(self.none_recorded(facts, &asked.of)),
                    ))),
                };
                return Ok(Err(Box::new(idle)));
            }
        };
        Ok(Ok(Some(ApplyRecord::Again(ApplyAgain {
            of: asked.of.clone(),
            id: self.host.id()?,
            start,
            at: now,
        }))))
    }

    /// What a person does where no start of `of` is held, so that there is none
    /// to ask for again: an ask names a start, and under a pattern a start alone
    /// says which channel is meant.
    fn none_recorded(&self, facts: &Facts, of: &AppliedTo) -> String {
        if facts.follows_a_pattern(self.ask.branch.as_str(), of) {
            return OF_A_PATTERN.into();
        }
        format!(
            "No deploy of {} is recorded yet. Move its channel, or wait for the next version.",
            of.installation
        )
    }

    /// The installation that runs its channel's version by the store, kept up
    /// to date with no start and no run. Where its target runs another, the
    /// answer names `--again` only where a start is `held` for it to ask for.
    fn kept(&self, facts: &Facts, asked: &Asked, held: bool) -> SeamResult<Went> {
        // Read again just before the target is handed anything, since a run can
        // begin while the version is judged.
        let still = || {
            let facts = self.settled(Some(&asked.of), &format!("the starts of {}", asked.of))?;
            match self.at_work(&facts, asked) {
                None => Ok(()),
                Some(why) => Err(SeamError::unreadable(
                    &drive_store(),
                    format!("what {} runs", asked.of),
                    Some(why),
                )),
            }
        };
        let came = rounds(
            self.seams,
            self.history,
            self.ask,
            How::Kept(&still, self.host),
            None,
        )?;
        let (of, channel) = (&asked.of, &asked.channel);
        Ok(match came {
            Came::Answered(Answered::Applied(applied)) => Went {
                nothing: Some(format!(
                    "{of} runs {}, the version of {channel}",
                    applied.version
                )),
                ..Went::of(Ok(Some(Answered::Applied(applied))))
            },
            Came::Another(version, runs) => {
                let runs = match &runs {
                    Ok(index) => version_name(self.seams, &of.component, index.as_str()),
                    Err(_) => "nothing".into(),
                };
                let next = if held {
                    format!("To put {version} there again: `{}`", again(self.ask, of))
                } else {
                    self.none_recorded(facts, of)
                };
                let words = format!(
                    "{of} runs {runs}, which timber did not put there: by its store {of} runs \
                     {version}, the version of {channel}. {next}"
                );
                let target = Source::new(Seam::Target, BOUND);
                Went::of(Err(SeamError::refused(&target, Why::Said, Some(words))))
            }
            _ => unreachable!("an apply that asks nothing is kept up to date or not"),
        })
    }

    /// The run under `newest`, a start that counts and that is out: its begin,
    /// and, only where that one counts, the apply and its end.
    fn begun(
        &self,
        asked: &Asked,
        newest: &Newest,
        asking: Option<&mut Asking<'_, '_>>,
    ) -> SeamResult<Went> {
        let (start, run) = (id_of(&newest.id)?, self.host.id()?);
        self.host.begins();
        let under = Under::of(&asked.of, &asked.channel, &start, &run, self.host);
        self.begins(&under)?;
        let what = format!("whether the cloud took {}", under.begin().what());
        let facts = match self.settled(Some(&asked.of), &what) {
            Ok(facts) => facts,
            // The cloud can take the begin later, which would then hold the
            // installation for an hour with no run at work.
            Err(not) => {
                under.stopped(self.seams, &not, self.refusing());
                return Ok(under.went(self.seams, Went::of(Err(not))));
            }
        };
        let judged = self.judged(&facts, asked, self.host.now());
        let holds = judged.newest.as_ref().is_some_and(|now| {
            now.id == newest.id
                && matches!(&now.state, State::Out { run: Some(held) } if held.id == run.as_str())
        });
        if !holds {
            return Ok(self.no_run(&facts, asked, &start, &judged));
        }
        let other = self.at_work(&facts.before(&run), asked);
        // A run by another branch's policy began first. This one's end frees its
        // start, whose next try waits.
        if let Some(why) = other {
            let source = drive_store();
            let what = format!("whether {} is free", asked.of);
            let not = SeamError::unreadable(&source, what, Some(why.clone()));
            let _ = under.end(self.seams, ApplyAnswer::stopped(&not), None);
            return Ok(under.went(self.seams, Went::nothing(why)));
        }
        let ask = ApplyAsk {
            component: Some(asked.of.component.clone()),
            at: under.begun_at,
            ..self.ask.clone()
        };
        let came = rounds(self.seams, self.history, &ask, How::Run(&under), asking);
        let answer = came.map(|came| match came {
            Came::Answered(answered) => Some(answered),
            _ => unreachable!("a run is applied, declined or stopped"),
        });
        Ok(under.went(self.seams, Went::of(answer)))
    }

    /// Why no run begins under the start `start`, which `counts` or not, where
    /// `newest` is the newest that counts.
    fn not_out(
        &self,
        facts: &Facts,
        asked: &Asked,
        start: &ActId,
        counts: bool,
        newest: Option<&Newest>,
    ) -> String {
        let Some(newest) = newest else {
            return format!("the start {start} does not count by timber's rule of when");
        };
        let stands = self.standing(facts, asked, newest);
        if newest.id == start.as_str() {
            stands
        } else if counts {
            format!("a later start replaced the start {start}: {stands}")
        } else {
            format!("the start {start} does not count by timber's rule of when: {stands}")
        }
    }

    /// How `newest` stands, in a person's words.
    fn standing(&self, facts: &Facts, asked: &Asked, newest: &Newest) -> String {
        let version = version_name(self.seams, &asked.of.component, &newest.index);
        let start = format!("the start {} of {version}, try {}", newest.id, newest.try_);
        match &newest.state {
            State::Out { run: None } => format!(
                "{start}, waits for its run until {}",
                utc(seconds(newest.wait_until))
            ),
            State::Out { run: Some(run) } => {
                let since = facts.begins().get(&run.id).copied().map(seconds);
                match since {
                    Some(at) => format!(
                        "{start}, is held by the run {} since {}, and lapses at {} where that run \
                         has not ended",
                        run.id,
                        utc(at),
                        utc(at + HOUR)
                    ),
                    None => format!("{start}, is held by the run {}", run.id),
                }
            }
            State::Lapsed => format!("{start}, lapsed with no end"),
            State::Ended(answer) => match answered(answer) {
                (how, Some(words)) => format!("{start}, ended {how}: {words}"),
                (how, None) => format!("{start}, ended {how}"),
            },
        }
    }

    /// Why the rule makes no start, in a person's words.
    fn why(&self, facts: &Facts, asked: &Asked, why: &NoStart, newest: Option<&Newest>) -> String {
        let Asked { of, channel, .. } = asked;
        let stands = || {
            newest.map_or_else(
                || format!("a start of {of} is out"),
                |newest| self.standing(facts, asked, newest),
            )
        };
        match why {
            NoStart::NotDeclared => format!(
                "a policy of {} in timber's store that declares {of}; the next publish records \
                 the policy",
                self.ask.branch
            ),
            NoStart::FollowsAnother { channel: other } => format!(
                "a policy in timber's store that has {of} follow {channel}, as the landed one \
                 does: the store's has it follow {other}, and the next publish records the policy"
            ),
            NoStart::NoVersion => format!("{channel} of {} names no version yet", of.component),
            NoStart::ChannelClosed => format!("{channel} of {} is closed", of.component),
            NoStart::RunsItsVersion => format!("{of} runs the version of {channel}"),
            NoStart::RunGoesOn => stands(),
            NoStart::RunNotBegun | NoStart::RefusedOrAbsent | NoStart::Waits { .. } => {
                stands() + &self.next(&Answer::Nothing(why.clone()), of, newest)
            }
        }
    }
}

/// What a person does for an installation that follows a pattern, in place of an
/// ask that names no start.
const OF_A_PATTERN: &str =
    "Name the channel's next version by a move, or start its preview from its bolt.";

/// The refusal of an ask for an installation that follows a pattern, which says
/// no channel.
fn no_ask_of_a_pattern() -> SeamError {
    SeamError::refused(&drive_store(), Why::Said, Some(OF_A_PATTERN.into()))
}

/// The command that asks for a deploy of `of` once more.
fn again(ask: &ApplyAsk, of: &AppliedTo) -> String {
    command(ask, of, "--again")
}

/// What a person does who will not wait for the run of `out`, a start of `of` that
/// has none: the first run under it counts, whoever makes it.
fn runs_now(ask: &ApplyAsk, of: &AppliedTo, out: &Newest) -> String {
    let command = command(ask, of, &format!("--start {}", out.id));
    format!(". `{command}` runs it now")
}

/// `timber apply` of `of` as `ask` names it, with `flag`.
fn command(ask: &ApplyAsk, of: &AppliedTo, flag: &str) -> String {
    let component = match &ask.component {
        Some(component) => format!(" --component {component}"),
        None => String::new(),
    };
    let branch = match ask.branch.as_str() {
        "main" => String::new(),
        branch => format!(" --branch {branch}"),
    };
    format!("timber apply {}{component}{branch} {flag}", of.installation)
}

/// The seconds that a run may hold its start.
pub const HOUR: u64 = 3_600;

/// A run whose begin is written: what its steps ask of it, and its one end.
pub(crate) struct Under<'a> {
    of: &'a AppliedTo,
    channel: &'a ChannelName,
    start: &'a ActId,
    run: &'a ActId,
    begun_at: u64,
    host: &'a dyn Host,
    /// Whether the run's end was handed to the store.
    ended: Cell<bool>,
    /// Whether a program of the target may have had a key.
    keyed: Cell<bool>,
    /// What stopped the run after its hour, as it was before
    /// [`Under::beside_the_hour`].
    late: RefCell<Option<SeamError>>,
    unrecorded: RefCell<Option<SeamError>>,
    waiting: RefCell<Option<String>>,
    /// The version that the target was handed.
    handed: RefCell<Option<Version>>,
    /// Whether the target answered that it took that version.
    taken: Cell<bool>,
    /// The index that the target reported.
    live: RefCell<Option<Digest>>,
    /// When the end was first handed to the store, from the run's begin.
    first_tried: Cell<Option<Duration>>,
}

impl<'a> Under<'a> {
    /// The run `run` of the start `start`, which begins now.
    fn of(
        of: &'a AppliedTo,
        channel: &'a ChannelName,
        start: &'a ActId,
        run: &'a ActId,
        host: &'a dyn Host,
    ) -> Under<'a> {
        Under {
            of,
            channel,
            start,
            run,
            begun_at: host.now(),
            host,
            ended: Cell::new(false),
            keyed: Cell::new(false),
            late: RefCell::new(None),
            unrecorded: RefCell::new(None),
            waiting: RefCell::new(None),
            handed: RefCell::new(None),
            taken: Cell::new(false),
            live: RefCell::new(None),
            first_tried: Cell::new(None),
        }
    }

    /// The run's begin.
    fn begin(&self) -> ApplyRecord {
        ApplyRecord::Begin(ApplyBegin {
            of: self.of.clone(),
            start: self.start.clone(),
            run: self.run.clone(),
            at: self.begun_at,
        })
    }

    /// `went` with how the record of the run's end stands. This is the last that a
    /// run does, so its report is beside the index and its tools are told before a
    /// job's long wait for the cloud.
    fn went(&self, seams: &Seams, went: Went) -> Went {
        let (unrecorded, waiting) = (self.unrecorded.take(), self.handed_over(seams));
        let (reached, tried) = match (&unrecorded, &waiting) {
            (None, None) => (Reached::Nothing, Duration::ZERO),
            _ => (self.reached(seams), self.tried()),
        };
        Went {
            unrecorded,
            waiting,
            reached,
            tried,
            ..went
        }
    }

    /// How long ago the end was first handed to the store.
    fn tried(&self) -> Duration {
        let now = self.host.since_begin();
        now.saturating_sub(self.first_tried.get().unwrap_or(now))
    }

    /// How far the run came with its target.
    fn reached(&self, seams: &Seams) -> Reached {
        if let Some(index) = &*self.live.borrow() {
            let version = version_name(seams, &self.of.component, index.as_str());
            return Reached::Live(format!("{version} on {}", self.of));
        }
        match &*self.handed.borrow() {
            Some(version) => {
                let version = format!("{version} on {}", self.of);
                if self.taken.get() {
                    Reached::Taken(version)
                } else {
                    Reached::Handed(version)
                }
            }
            None => Reached::Nothing,
        }
    }

    /// The sync's words where the cloud has not taken the run's end. A computer
    /// that keeps its copy hands the end over later. One that loses it waits here
    /// until the cloud took the end or its host ends the wait, and no longer once
    /// the cloud refused the store's push, which another try does not change
    /// (a-refused-push-waits-on-its-copy-and-is-shown), or the sync's token: the
    /// sync then asks for none for an hour
    /// (a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour).
    fn handed_over(&self, seams: &Seams) -> Option<String> {
        let mut said = self.waiting.take()?;
        let mut waited = 0;
        while self.host.loses_its_copy() {
            if let Ok(StoreSync::Cloud(sync)) = seams.drive_store.sync() {
                if let Some(refusal) = sync.push_refusal {
                    let (event, reason) = (refusal.event, refusal.reason);
                    return Some(format!("the cloud refused the push of {event}: {reason}"));
                }
                if let Some(refusal) = sync.token_refusal {
                    return Some(refusal);
                }
            }
            let reached = self.reached(seams);
            if !self.host.waits_for_its_end(waited, &reached, &said) {
                break;
            }
            waited += 1;
            said = self.not_taken(seams)?;
        }
        Some(said)
    }

    /// The sync's words where the store is not read from its source, so the
    /// cloud has not taken all that this computer wrote.
    fn not_taken(&self, seams: &Seams) -> Option<String> {
        match seams.drive_store.apply_events(Some(self.of)) {
            Ok(events) => events.read.away().map(|(_, words)| words.to_string()),
            Err(not) => Some(not.to_string()),
        }
    }

    /// The target is handed `version` next.
    pub(crate) fn hands(&self, version: &Version) {
        self.handed.replace(Some(version.clone()));
        self.taken.set(false);
        self.live.replace(None);
    }

    /// The target answered that it took the version that it was handed.
    pub(crate) fn takes(&self) {
        self.taken.set(true);
    }

    /// The target reported that it runs `index`, the version of this run.
    pub(crate) fn runs(&self, index: &Digest) {
        self.live.replace(Some(index.clone()));
    }

    /// Absent naming both where the installation follows `channel` at `head`,
    /// and its start names another.
    pub(crate) fn is_of(&self, channel: &ChannelName, head: &Revision) -> SeamResult<()> {
        if channel == self.channel {
            return Ok(());
        }
        Err(SeamError::absent(
            &Source::new(Seam::Policy, BOUND),
            format!(
                "channel {} of the start {} among those that {} follows at {head}, which is \
                 {channel}",
                self.channel, self.start, self.of
            ),
        ))
    }

    /// [`Host::stands`] of the run's computer.
    pub(crate) fn stands(&self) -> SeamResult<()> {
        self.host.stands()
    }

    /// Unreadable naming the hour once the run is over it: a target may still
    /// work then, so nobody knows what it runs.
    pub(crate) fn in_time(&self) -> SeamResult<()> {
        if self.host.is_over() {
            Err(self.hour(None))
        } else {
            Ok(())
        }
    }

    /// `not` as it is within the run's hour, and after it the hour with the words
    /// of `not` beside it: the hour can have ended the program that failed, or
    /// something else did, such as a disk that is full.
    pub(crate) fn beside_the_hour(&self, not: SeamError) -> SeamError {
        if !self.host.is_over() || self.names_the_hour(&not) {
            return not;
        }
        let hour = self.hour(Some(&not));
        self.late.replace(Some(not));
        hour
    }

    /// The hour that is over, `beside` it what stopped the run then.
    fn hour(&self, beside: Option<&SeamError>) -> SeamError {
        let ends = "timber ends a run after one hour, and the programs that it started";
        let said = match beside {
            Some(not) => format!("{ends}. What stopped the run after it: {not}"),
            None => ends.into(),
        };
        SeamError::unreadable(&Source::new(Seam::Host, BOUND), self.unknown(), Some(said))
    }

    /// What nobody knows once the hour is over.
    fn unknown(&self) -> String {
        format!(
            "how the deploy of {} ended within one hour of its begin at {}",
            self.of,
            utc(self.begun_at)
        )
    }

    fn names_the_hour(&self, not: &SeamError) -> bool {
        matches!(not, SeamError::Unreadable(u) if u.what == self.unknown())
    }

    /// `not` as the run's end holds it: with no word of a program of the target
    /// that may have had a key ([`unsaid`]), also where the hour is told beside
    /// it. git's own words where it makes the version's folder are left out too,
    /// since a filter of the person's runs there and can say what it signs in with.
    /// Words beside the hour whose source is not known are left out.
    fn as_recorded(&self, not: &SeamError) -> SeamError {
        let said = |not: &SeamError| {
            let a_programs = match (not.source().seam, not) {
                (_, SeamError::Unreadable(u)) if u.by_the_system => false,
                (Seam::Host, SeamError::Unreadable(u)) => u.ended.is_some(),
                (seam, _) => self.keyed.get() && seam == Seam::Target,
            };
            if a_programs {
                unsaid(not)
            } else {
                not.clone()
            }
        };
        if !self.names_the_hour(not) {
            return said(not);
        }
        match self.late.take() {
            Some(own) if *not == self.hour(Some(&own)) => self.hour(Some(&said(&own))),
            _ => self.hour(None),
        }
    }

    /// The target's programs run from here on, each with the keys that it is
    /// handed or with a sign-in of its surroundings, which timber can't name, so
    /// what they say is recorded no more ([`unsaid`]).
    pub(crate) fn runs_its_programs(&self) {
        self.keyed.set(true);
    }

    /// The end `converged` on `index` recorded, with the `report` that the run
    /// signed, or alone where a report of it is held.
    pub(crate) fn converged(
        &self,
        seams: &Seams,
        index: &Digest,
        report: Option<InstallationReport>,
    ) -> SeamResult<()> {
        let answer = ApplyAnswer::Converged {
            index: index.clone(),
        };
        self.end(seams, answer, report.map(EndsWith::Report))
    }

    /// The end `answer` recorded with what is held beside it. A write that the
    /// store could not make is made again until the end is recorded or the run's
    /// hour is over, each time once the store says that it holds none
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated). One
    /// that is not recorded then, or that the store refused, undoes nothing: its
    /// words are kept for the answer, and the start lapses.
    fn end(&self, seams: &Seams, answer: ApplyAnswer, with: Option<EndsWith>) -> SeamResult<()> {
        self.ended.set(true);
        self.first_tried.set(Some(self.host.since_begin()));
        if let ApplyAnswer::Converged { index } = &answer {
            self.live.replace(Some(index.clone()));
        }
        let record = ApplyRecord::End {
            end: ApplyEnd {
                of: self.of.clone(),
                start: self.start.clone(),
                run: self.run.clone(),
                answer,
                at: self.host.now(),
            },
            with: with.map(Box::new),
        };
        let mut tried = 1;
        let mut wrote = seams.drive_store.record_apply(&record);
        loop {
            let not = match wrote {
                Ok(Stood::Held) => return Ok(()),
                Ok(Stood::Waits(said)) => {
                    self.waits_for_the_cloud(seams, said);
                    return Ok(());
                }
                Err(not) => not,
            };
            let again = matches!(not, SeamError::Unreadable(_));
            if !again || !self.host.tries_again(tried, &self.reached(seams), &not) {
                self.unrecorded.replace(Some(not.clone()));
                return Err(not);
            }
            tried += 1;
            wrote = match self.holds(seams, "v1.ApplyFinished") {
                Ok(Some(stood)) => Ok(stood),
                Ok(None) => seams.drive_store.record_apply(&record),
                Err(not) => Err(not),
            };
        }
    }

    /// How the event `name` of this run stands where the store holds one: it waits
    /// for the cloud where the store is not read from its source, since the event
    /// can then be on this computer's copy alone.
    fn holds(&self, seams: &Seams, name: &str) -> SeamResult<Option<Stood>> {
        let held = seams.drive_store.apply_events(Some(self.of))?;
        let mut events = held.events.iter();
        let is_held =
            events.any(|event| event.name == name && event.args["run"] == self.run.as_str());
        Ok(is_held.then(|| match held.read.away() {
            None => Stood::Held,
            Some((_, said)) => Stood::Waits(said.to_string()),
        }))
    }

    /// Waits as long as for a start until the cloud took the end, and keeps the
    /// sync's words where it did not.
    fn waits_for_the_cloud(&self, seams: &Seams, mut said: String) {
        let mut waited = 0;
        while self.host.waits(waited) {
            waited += 1;
            match self.not_taken(seams) {
                None => return,
                Some(words) => said = words,
            }
        }
        self.waiting.replace(Some(said));
    }

    /// `answer` of a round of the run as it is, the run's one end recorded
    /// where the round is its last and recorded none: a refusal's with what
    /// `refusing` names.
    pub(crate) fn ended(
        &self,
        seams: &Seams,
        answer: SeamResult<Round>,
        refusing: Refusing,
    ) -> SeamResult<Round> {
        if self.ended.get() {
            return answer;
        }
        // A program that the hour ended is told of by the hour, whichever read of
        // the run it was, with its own words beside it.
        let answer = match answer {
            Err(not @ SeamError::Unreadable(_)) => Err(self.beside_the_hour(not)),
            answer => answer,
        };
        let said_no;
        let not = match &answer {
            Ok(Round::Moved(_)) => return answer,
            Ok(Round::Ended(Came::Answered(Answered::Applied(applied)))) => match &applied.report {
                Ok(_) => {
                    if self.converged(seams, &applied.index, None).is_ok() {
                        heads::after(seams);
                    }
                    return answer;
                }
                Err(not) => not,
            },
            Ok(Round::Ended(Came::Answered(Answered::Declined(shown)))) => {
                said_no = SeamError::refused(
                    &Source::new(Seam::Host, BOUND),
                    Why::Said,
                    Some(format!(
                        "a person at the terminal said no to {}",
                        shown.version
                    )),
                );
                &said_no
            }
            Ok(Round::Ended(_)) => unreachable!("a run is applied, declined or stopped"),
            Err(not) => not,
        };
        self.stopped(seams, not, refusing);
        answer
    }

    /// The run's end for `not`, which stopped it, a refusal's with what `refusing`
    /// names.
    fn stopped(&self, seams: &Seams, not: &SeamError, refusing: Refusing) {
        let end = ApplyAnswer::stopped(&self.as_recorded(not));
        let refusal = match &end {
            ApplyAnswer::Refused { source, words } => Some(EndsWith::Refusal(ActRefused {
                act: refusing.act,
                branch: refusing.branch,
                revision: refusing.revision,
                component: refusing.component,
                version: refusing.version,
                channel: refusing.channel,
                installation: refusing.installation,
                index: refusing.index,
                source: source.clone(),
                words: words.clone(),
                at: refusing.at,
            })),
            _ => None,
        };
        if self.end(seams, end, refusal).is_ok() {
            heads::after(seams);
        }
    }
}

/// `not` with how the target's program ended in the place of its words: a
/// program can repeat a key that it was handed or signs in with in any form,
/// and the store and each status page show an end
/// (no-tool-repeats-a-secret-or-a-private-name).
/// The run's own output holds the words.
fn unsaid(not: &SeamError) -> SeamError {
    let how = |ended: Option<Ended>| {
        let how = match ended {
            Some(Ended::Code(code)) => format!("it ended with exit code {code}, and "),
            Some(Ended::Limit(limit)) => {
                format!(
                    "it was ended at its limit of {} seconds, and ",
                    limit.as_secs()
                )
            }
            None => String::new(),
        };
        format!("{how}what it said is in the run's output alone, since it can hold a key")
    };
    match not {
        SeamError::Absent(_) => not.clone(),
        SeamError::Refused(r) => {
            SeamError::refused(&r.source, r.why.clone(), r.said.as_ref().map(|_| how(None)))
        }
        SeamError::Unreadable(u) => {
            SeamError::unreadable(&u.source, u.what.clone(), Some(how(u.ended))).tried(u.tried)
        }
    }
}

/// The newest start that counts of an installation, as status shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StartShown {
    pub start: ActId,
    pub channel: ChannelName,
    /// Its version, none where no publish of its index is recorded.
    pub version: Option<Version>,
    pub index: String,
    #[serde(rename = "try")]
    pub try_: u64,
    pub state: StartState,
}

/// How a start stands, each moment in UTC.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StartState {
    /// No run of it began. It lapses at the moment given.
    Waits {
        until: String,
    },
    /// A run holds it.
    Runs {
        run: ActId,
        since: Option<String>,
    },
    Lapsed {
        next: NextTry,
    },
    Converged {
        at: Option<String>,
    },
    /// Its run ended `refused`, `unreadable` or `absent`, with the source's
    /// words.
    Stopped {
        answer: &'static str,
        words: String,
        at: Option<String>,
        next: NextTry,
    },
}

/// What a deploy that stopped waits for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NextTry {
    /// The next try starts at this moment.
    At(String),
    /// A new fact came since, so the rule makes a start now.
    Due,
    /// A new fact starts it, or a person's ask.
    Asked,
}

/// The events of every installation, read once for one status.
pub(crate) struct Starts {
    facts: SeamResult<Facts>,
}

impl Starts {
    /// The events that `seams`' drive store holds now, as last read included.
    pub(crate) fn read(seams: &Seams) -> Starts {
        let warned = RefCell::new(BTreeSet::new());
        Starts {
            facts: Facts::read(seams, None, None, &warned).map(|(facts, _)| facts),
        }
    }

    /// The newest start that counts of `of` on `channel`, under the policy of
    /// `branch`; none where none was made. Where the installation follows a
    /// pattern, such as `alpha/*`, each channel of it has starts of its own,
    /// and the newest of them all is answered.
    pub(crate) fn newest(
        &self,
        seams: &Seams,
        branch: &str,
        of: &AppliedTo,
        channel: &ChannelName,
    ) -> SeamResult<Option<StartShown>> {
        let facts = self.facts.as_ref().map_err(SeamError::clone)?;
        // How a start stands turns on no time of now, and at the first moment
        // the rule names the end of each wait.
        let channels = facts.channels(of, channel);
        let judged = channels.iter().filter_map(|channel| {
            let judged = facts.judge(branch, of, channel, false, 0);
            let at = facts.place(&judged.newest.as_ref()?.id, &judged.counts)?;
            Some((at, judged))
        });
        let Some((_, judged)) = judged.max_by_key(|(at, _)| *at) else {
            return Ok(None);
        };
        let Some(newest) = judged.newest else {
            return Ok(None);
        };
        let written = |at: Option<Timestamp>| at.map(|at| utc(seconds(at)));
        let next = match judged.answer {
            Answer::Start(_) => NextTry::Due,
            Answer::Nothing(NoStart::Waits { until }) => NextTry::At(utc(seconds(until))),
            Answer::Nothing(_) => NextTry::Asked,
        };
        let state = match &newest.state {
            State::Out { run: None } => StartState::Waits {
                until: utc(seconds(newest.wait_until)),
            },
            State::Out { run: Some(run) } => StartState::Runs {
                run: id_of(&run.id)?,
                since: written(facts.begins().get(&run.id).copied()),
            },
            State::Lapsed => StartState::Lapsed { next },
            State::Ended(answer) => {
                let at = written(facts.ended(&newest.id, &judged.counts));
                match answered(answer) {
                    (_, None) => StartState::Converged { at },
                    (answer, Some(words)) => StartState::Stopped {
                        answer,
                        words: words.to_string(),
                        at,
                        next,
                    },
                }
            }
        };
        Ok(Some(StartShown {
            start: id_of(&newest.id)?,
            channel: ChannelName::new(&newest.channel),
            version: version_at(seams, &of.component, &newest.index),
            index: newest.index,
            try_: newest.try_,
            state,
        }))
    }
}
