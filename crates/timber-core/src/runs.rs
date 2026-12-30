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
//! (one-apply-of-an-installation-runs-at-a-time).
//!
//! An event that the rule does not know stops the apply just before it, unless
//! its schema lets a reader pass over it
//! (each-event-is-critical-unless-its-schema-marks-it-skippable).
//!
//! The core reads no clock and makes no id: a [`Host`] does.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde::Serialize;
use timber_seams::{
    utc, Act, ActId, ActRefused, AppliedTo, ApplyAgain, ApplyAnswer, ApplyBegin, ApplyEnd,
    ApplyLapse, ApplyRecord, ApplyStart, ChannelName, ComponentName, Digest, Ended, EndsWith,
    InstallationName, InstallationReport, Revision, Seam, SeamError, SeamResult, Seams, Source,
    StoreEvent, StoreSync, Version, Why, BOUND,
};
use timber_starts::{Answer, Event, Judgement, Newest, State, Subject, Why as NoStart};

use crate::apply::{rounds, Asking, Came, How, Round};
use crate::release::AsOf;
use crate::{heads, recorded, Answered, ApplyAsk, History, Question, Refusing, Yes};

/// What a run needs of the computer that it runs on.
pub trait Host {
    /// A new id: a UUID version 7.
    fn id(&self) -> SeamResult<ActId>;
    /// The present moment, in seconds since the Unix epoch.
    fn now(&self) -> u64;
    /// Waits a moment for the cloud, `waited` times before this one, and says
    /// whether to look again: false once the 30 seconds of a wait are over.
    fn waits(&self, waited: u32) -> bool;
    /// The run begins now: its hour counts from here.
    fn begins(&self);
    /// Whether the hour since the begin is over, by a clock that counts the
    /// time that the computer sleeps.
    fn is_over(&self) -> bool;
    /// The version of this timber, where its installer wrote one, which an
    /// answer names where a later one knows an event that it does not.
    fn version(&self) -> Option<String>;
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
    let apply = Apply {
        seams,
        history,
        ask,
        host,
        warned: RefCell::new(BTreeSet::new()),
        had: RefCell::new(None),
    };
    let mut asking = person.map(|(yes, as_of, question)| Asking::new(yes, as_of, question));
    let went = match goes {
        Goes::Under(start) => apply.given(start, asking.as_mut()),
        Goes::ByTheRule => apply.made(false, asking.as_mut()),
        Goes::Again => apply.made(true, asking.as_mut()),
    };
    let mut went = went.unwrap_or_else(|not| Went::of(Err(not)));
    went.warnings = apply.warned.take().into_iter().collect();
    went.under = apply.had.take().map(|had| RanUnder {
        version: version_name(seams, &had.of.component, &had.index),
        start: had.start,
        run: had.run,
        try_: had.try_,
    });
    went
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
        for held in answered.events {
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

impl Apply<'_> {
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
        match record {
            ApplyRecord::Start(start) => {
                self.had.replace(Some(Had {
                    of: start.of.clone(),
                    start: start.id.clone(),
                    run: None,
                    index: start.index.to_string(),
                    try_: start.try_,
                }));
            }
            ApplyRecord::Begin(begin) => {
                if let Some(had) = self.had.borrow_mut().as_mut() {
                    had.run = Some(begin.run.clone());
                }
            }
            _ => {}
        }
        let what = format!("whether the cloud took {}", record.what());
        self.settled(Some(record.of()), &what)
    }

    fn judged(&self, facts: &Facts, asked: &Asked, now: u64) -> Judgement {
        let branch = self.ask.branch.as_str();
        facts.judge(branch, &asked.of, asked.channel.as_str(), asked.alone, now)
    }

    /// The apply under the start `start`, which something else wrote. A person
    /// is asked before its run begins, so a no leaves the start as it is.
    fn given(&self, start: &ActId, mut asking: Option<&mut Asking<'_, '_>>) -> SeamResult<Went> {
        let mut facts = self.settled(None, &format!("the start {start}"))?;
        let started = facts.events.iter().find_map(|event| match event {
            Event::ApplyStarted(started) if started.id == start.as_str() => Some(started),
            _ => None,
        });
        let Some(started) = started else {
            return Err(SeamError::absent(&drive_store(), format!("start {start}")));
        };
        let of = AppliedTo {
            component: ComponentName::new(&started.component),
            installation: InstallationName::new(&started.installation),
        };
        let other = self
            .ask
            .component
            .as_ref()
            .is_some_and(|c| *c != of.component);
        if other || self.ask.installation != of.installation {
            return Err(self.of_another(start, &of));
        }
        let asked = Asked {
            of,
            channel: ChannelName::new(&started.channel),
            alone: !self.syncs()?,
        };
        self.had.replace(Some(Had {
            of: asked.of.clone(),
            start: start.clone(),
            run: None,
            index: started.index.clone(),
            try_: started.try_,
        }));
        if let Some(asking) = &mut asking {
            if let Err(why) = self.out(&facts, &asked, start) {
                return Ok(Went::nothing(why));
            }
            match self.asks(&asked, asking) {
                Some(Came::Answered(declined)) => return Ok(Went::of(Ok(Some(declined)))),
                Some(_) => {
                    facts = self.settled(Some(&asked.of), &format!("the start {start}"))?;
                }
                None => {}
            }
        }
        self.under(&facts, &asked, start, asking)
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
        let refused = SeamError::refused(&drive_store(), Why::Said, Some(words));
        let refusing = Refusing {
            branch: Some(self.ask.branch.clone()),
            component: self.ask.component.clone(),
            installation: Some(self.ask.installation.clone()),
            ..Refusing::of(Act::Apply, self.ask.at)
        };
        match recorded::<()>(self.seams, Err(refused), refusing) {
            Err(refused) => refused,
            Ok(()) => unreachable!("a refusal recorded is answered"),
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
            return Ok(Went::nothing(format!(
                "{of} follows the channels {channel}, and the cloud starts each deploy of it"
            )));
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
            match self.once_more(&facts, &asked, judgement.newest.as_ref(), now)? {
                Ok(record) => wanted = Some(record),
                Err(why) => return Ok(Went::nothing(why)),
            }
            judgement = self.with(&facts, &asked, wanted.as_ref(), now);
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
        if let (Some(record), Answer::Start(_)) = (&wanted, &judgement.answer) {
            facts = self.written(record)?;
            now = self.host.now();
            judgement = self.judged(&facts, &asked, now);
        }
        let start = match judgement.answer {
            Answer::Start(start) => start,
            Answer::Nothing(NoStart::RunsItsVersion) => return self.kept(&asked),
            Answer::Nothing(why) => {
                let newest = judgement.newest.as_ref();
                return Ok(Went::nothing(self.why(&facts, &asked, &why, newest)));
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
            Err(why) => Ok(Went::nothing(why)),
        }
    }

    /// The start `start` of `facts`, where it counts and waits for its run, and
    /// otherwise why no run of it begins.
    fn out(&self, facts: &Facts, asked: &Asked, start: &ActId) -> Result<Newest, String> {
        let judged = self.judged(facts, asked, self.host.now());
        let counts = facts.place(start.as_str(), &judged.counts).is_some();
        match judged.newest {
            Some(own)
                if counts
                    && own.id == start.as_str()
                    && own.state == (State::Out { run: None }) =>
            {
                Ok(own)
            }
            newest => Err(self.not_out(facts, asked, start, counts, newest.as_ref())),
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

    /// The ask for one more deploy after `newest`, or why there is none to ask
    /// for: an ask is of a start that lapsed or ended other than converged.
    fn once_more(
        &self,
        facts: &Facts,
        asked: &Asked,
        newest: Option<&Newest>,
        now: u64,
    ) -> SeamResult<Result<ApplyRecord, String>> {
        let Some(newest) = newest else {
            return Ok(Err(format!(
                "no deploy of {} was started, so there is none to ask for again",
                asked.of
            )));
        };
        match &newest.state {
            State::Out { .. } => Ok(Err(format!(
                "{}, so there is none to ask for again",
                self.standing(facts, asked, newest)
            ))),
            State::Ended(timber_starts::Answered::Converged { .. }) => Ok(Err(format!(
                "the newest deploy of {} converged on {}, so there is none to ask for again",
                asked.of,
                version_name(self.seams, &asked.of.component, &newest.index)
            ))),
            State::Lapsed | State::Ended(_) => Ok(Ok(ApplyRecord::Again(ApplyAgain {
                of: asked.of.clone(),
                id: self.host.id()?,
                start: id_of(&newest.id)?,
                at: now,
            }))),
        }
    }

    /// The installation that runs its channel's version by the store, kept up
    /// to date with no start and no run.
    fn kept(&self, asked: &Asked) -> SeamResult<Went> {
        let came = rounds(self.seams, self.history, self.ask, How::Kept, None)?;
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
                Went::nothing(format!(
                    "timber's store says that {of} runs {version}, the version of {channel}, and \
                     its target says that it runs {runs}, so something else changed it. The next \
                     move of {channel} starts a deploy"
                ))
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
        let begun_at = self.host.now();
        let facts = self.written(&ApplyRecord::Begin(ApplyBegin {
            of: asked.of.clone(),
            start: start.clone(),
            run: run.clone(),
            at: begun_at,
        }))?;
        let judged = self.judged(&facts, asked, self.host.now()).newest;
        let holds = judged.as_ref().is_some_and(|now| {
            now.id == newest.id
                && matches!(&now.state, State::Out { run: Some(held) } if held.id == run.as_str())
        });
        if !holds {
            return Ok(Went::nothing(self.not_out(
                &facts,
                asked,
                &start,
                true,
                judged.as_ref(),
            )));
        }
        let under = Under {
            of: &asked.of,
            channel: &asked.channel,
            start: &start,
            run: &run,
            begun_at,
            host: self.host,
            ended: Cell::new(false),
            keyed: Cell::new(false),
            unrecorded: RefCell::new(None),
        };
        let ask = ApplyAsk {
            component: Some(asked.of.component.clone()),
            at: begun_at,
            ..self.ask.clone()
        };
        let came = rounds(self.seams, self.history, &ask, How::Run(&under), asking);
        let answer = came.map(|came| match came {
            Came::Answered(answered) => Some(answered),
            _ => unreachable!("a run is applied, declined or stopped"),
        });
        Ok(Went {
            unrecorded: under.unrecorded.take(),
            ..Went::of(answer)
        })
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
        let again = again(self.ask, of);
        match why {
            NoStart::NotDeclared => format!(
                "timber's store holds no policy of {} that declares {of}; its next publish records \
                 the policy",
                self.ask.branch
            ),
            NoStart::FollowsAnother { channel: other } => format!(
                "{of} follows {channel} in the landed policy and {other} in the one that timber's \
                 store holds; the next publish records the policy"
            ),
            NoStart::NoVersion => format!("{channel} of {} names no version yet", of.component),
            NoStart::ChannelClosed => format!("{channel} of {} is closed", of.component),
            NoStart::RunsItsVersion => format!("{of} runs the version of {channel}"),
            NoStart::RunNotBegun | NoStart::RunGoesOn => stands(),
            NoStart::RefusedOrAbsent => format!("{}. `{again}` asks for it once more", stands()),
            NoStart::Waits { until } => format!(
                "{}. Its next try starts at {}, and `{again}` asks for it sooner",
                stands(),
                utc(seconds(*until))
            ),
        }
    }
}

/// The command that asks for a deploy of `of` once more.
fn again(ask: &ApplyAsk, of: &AppliedTo) -> String {
    let component = match &ask.component {
        Some(component) => format!(" --component {component}"),
        None => String::new(),
    };
    format!("timber apply {}{component} --again", of.installation)
}

/// The seconds that a run may hold its start.
pub const HOUR: u64 = 3_600;

/// A run whose begin counts: what its steps ask of it, and its one end.
pub(crate) struct Under<'a> {
    of: &'a AppliedTo,
    channel: &'a ChannelName,
    start: &'a ActId,
    run: &'a ActId,
    begun_at: u64,
    host: &'a dyn Host,
    /// Whether the run's end was handed to the store.
    ended: Cell<bool>,
    /// Whether the target was handed a key.
    keyed: Cell<bool>,
    unrecorded: RefCell<Option<SeamError>>,
}

impl Under<'_> {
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

    /// Unreadable naming the hour once the run is over it: a target may still
    /// work then, so nobody knows what it runs.
    pub(crate) fn in_time(&self) -> SeamResult<()> {
        if !self.host.is_over() {
            return Ok(());
        }
        Err(SeamError::unreadable(
            &Source::new(Seam::Host, BOUND),
            format!(
                "how the deploy of {} ended within one hour of its begin at {}",
                self.of,
                utc(self.begun_at)
            ),
            Some("timber ends a run after one hour, and the programs that it started".into()),
        ))
    }

    /// The target is handed a key from here on, so what its programs say is
    /// recorded no more ([`unsaid`]).
    pub(crate) fn hands_a_key(&self) {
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

    /// The end `answer` recorded with what is held beside it. One that the
    /// store does not take undoes nothing and is tried no more: its words are
    /// kept for the answer, and the start lapses
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    fn end(&self, seams: &Seams, answer: ApplyAnswer, with: Option<EndsWith>) -> SeamResult<()> {
        self.ended.set(true);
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
        match seams.drive_store.record_apply(&record) {
            Ok(_) => Ok(()),
            Err(not) => {
                self.unrecorded.replace(Some(not.clone()));
                Err(not)
            }
        }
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
        let kept;
        let not = if self.keyed.get() && not.source().seam == Seam::Target {
            kept = unsaid(not);
            &kept
        } else {
            not
        };
        let end = ApplyAnswer::stopped(not);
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
        answer
    }
}

/// `not` with how the target's program ended in the place of its words: a
/// program that was handed a key can repeat it in any form, and the store and
/// each status page show an end (no-tool-repeats-a-secret-or-a-private-name).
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
        format!("{how}what it said is in the run's output alone, since it was handed a key")
    };
    match not {
        SeamError::Absent(_) => not.clone(),
        SeamError::Refused(r) => {
            SeamError::refused(&r.source, r.why.clone(), r.said.as_ref().map(|_| how(None)))
        }
        SeamError::Unreadable(u) => {
            SeamError::unreadable(&u.source, u.what.clone(), Some(how(u.ended)))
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
