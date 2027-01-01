//! The runs of an apply: `cache` of `lib` converged under a start of
//! timber's rule of when over the fakes, what each way out records, and what
//! is recorded and changed where no run begins
//! (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde_json::json;
use timber_core::release::AsOf;
use timber_core::runs::{
    preview_started, run, Goes, Host, NextTry, RanUnder, Reached, StartShown, StartState, Went,
    HOUR,
};
use timber_core::{
    overview, Answered, ApplyAsk, ApplyShown, History, OverviewAsk, Question, To, Yes,
};
use timber_fakes::{FakeTreeMerge, Fault, Recording, SignerOp, TargetOp, Times};
use timber_seams::{
    utc, ActId, AppliedBy, AppliedTo, ApplyAnswer, ApplyBegin, ApplyEnd, ApplyLapse, ApplyRecord,
    ApplyStart, Audience, ChannelName, CloudSync, ComponentName, Digest, DriveStore, Ended,
    EndsWith, PushedRef, Seam, SeamError, SeamResult, SharedHistory, Source, StoreEvent, StoreSync,
    Version, Why,
};
use timber_starts::{Answer, Event, Subject, Why as NoStart};

use crate::apply::{
    applied_over, applying, ask, bolt, cache, cache_on, keyed, of, ops, promote_to, ran_the_first,
    reports_on, runs_the_head, stable, stable_policy, Applying, APPLIED_AT, AT,
};

/// The `n`th id that a test or its host makes.
fn id(n: u64) -> ActId {
    ActId::parse(&format!("019b2f1e-7c40-7a11-9e2d-{n:012x}")).unwrap()
}

/// What a test has happen as the run begins.
type AtBegin = Box<dyn FnOnce()>;

/// The computer that a test's run is on: its ids from 1, its clock, whether
/// the hour is over, and how many waits it gives the cloud.
struct Computer {
    made: Cell<u64>,
    now: Cell<u64>,
    over: Cell<bool>,
    /// The hour is over too once this says so.
    over_once: RefCell<Option<Box<dyn Fn() -> bool>>>,
    waits: Cell<u32>,
    /// What happens as the next id is made, which is just before a start is
    /// written.
    at_id: RefCell<Option<AtBegin>>,
    /// What happens at the next wait for the cloud.
    at_wait: RefCell<Option<AtBegin>>,
    /// How many times more it tries to write an end.
    tries: Cell<u32>,
    /// How far the run was said to have come as an end was tried again.
    reached: RefCell<Option<Reached>>,
    /// Whether its copy of the store goes with it, and what happens at each wait
    /// for its end: false at the last.
    job: RefCell<Option<Box<dyn Fn(u32, &Reached, &str) -> bool>>>,
    /// What happens before the next write of an end is tried again.
    at_try: RefCell<Option<AtBegin>>,
    at_begin: RefCell<Option<AtBegin>>,
    /// What making the version's folder answers, by what the store holds then.
    folder: RefCell<Option<Box<dyn Fn() -> SeamResult<()>>>>,
}

impl Computer {
    fn new() -> Computer {
        Computer {
            made: Cell::new(0),
            now: Cell::new(APPLIED_AT),
            over: Cell::new(false),
            over_once: RefCell::new(None),
            waits: Cell::new(0),
            at_id: RefCell::new(None),
            at_wait: RefCell::new(None),
            tries: Cell::new(0),
            reached: RefCell::new(None),
            job: RefCell::new(None),
            at_try: RefCell::new(None),
            at_begin: RefCell::new(None),
            folder: RefCell::new(None),
        }
    }

    fn at(now: u64) -> Computer {
        let computer = Computer::new();
        computer.now.set(now);
        // Its ids are none of another test computer's.
        computer.made.set(now);
        computer
    }
}

impl Host for Computer {
    fn id(&self) -> SeamResult<ActId> {
        if let Some(happens) = self.at_id.take() {
            happens();
        }
        self.made.set(self.made.get() + 1);
        Ok(id(self.made.get()))
    }

    fn now(&self) -> u64 {
        self.now.get()
    }

    fn waits(&self, _: u32) -> bool {
        if let Some(happens) = self.at_wait.take() {
            happens();
        }
        let left = self.waits.get();
        self.waits.set(left.saturating_sub(1));
        left > 0
    }

    fn tries_again(&self, _: u32, reached: &Reached, _: &SeamError) -> bool {
        self.reached.replace(Some(reached.clone()));
        if let Some(happens) = self.at_try.take() {
            happens();
        }
        let left = self.tries.get();
        self.tries.set(left.saturating_sub(1));
        left > 0
    }

    fn loses_its_copy(&self) -> bool {
        self.job.borrow().is_some()
    }

    fn waits_for_its_end(&self, waited: u32, reached: &Reached, said: &str) -> bool {
        let job = self.job.borrow();
        job.as_ref().expect("a job")(waited, reached, said)
    }

    fn begins(&self) {
        if let Some(happens) = self.at_begin.take() {
            happens();
        }
    }

    fn stands(&self) -> SeamResult<()> {
        self.folder.borrow().as_ref().map_or(Ok(()), |made| made())
    }

    fn is_over(&self) -> bool {
        self.over.get() || self.over_once.borrow().as_ref().is_some_and(|over| over())
    }

    fn since_begin(&self) -> std::time::Duration {
        std::time::Duration::ZERO
    }

    fn version(&self) -> Option<String> {
        Some("0.9.0".into())
    }
}

/// [`applying`], the store holding the policy that has `cache` follow
/// `stable`.
fn declared() -> Applying {
    let it = applying();
    let (lib, stable) = (ComponentName::new("lib"), stable().name);
    let follows = [(&lib, &cache(), &stable)];
    it.world.fakes.drive_store.declares(&follows);
    it
}

fn went(it: &Applying, goes: Goes<'_>, on: &Computer) -> Went {
    let (seams, history) = (it.world.fakes.seams(), it.world.history());
    run(&seams, &history, &ask(), goes, None, on)
}

/// A sync that is connected, with nothing waiting.
fn connected() -> StoreSync {
    StoreSync::Cloud(CloudSync {
        connected: true,
        waiting: 0,
        last_error: None,
        token_refusal: None,
        push_refusal: None,
    })
}

/// [`went`] before a person who answers `question`.
fn before(it: &Applying, goes: Goes<'_>, on: &Computer, question: &mut Question<'_>) -> Went {
    let (seams, history) = (it.world.fakes.seams(), it.world.history());
    let mut as_of: Option<AsOf> = None;
    let person = Some((Yes::Typed, &mut as_of, question));
    run(&seams, &history, &ask(), goes, person, on)
}

/// What the core recorded, each in a word or two.
fn recorded(it: &Applying) -> Vec<String> {
    let records = it.world.fakes.drive_store.applies_recorded();
    let said = records.iter().map(|record| match record {
        ApplyRecord::Start(start) => format!("start, try {}", start.try_),
        ApplyRecord::Begin(_) => "begin".into(),
        ApplyRecord::Lapse(_) => "lapse".into(),
        ApplyRecord::Again(_) => "ask".into(),
        ApplyRecord::End { end, with } => {
            let answer = match &end.answer {
                ApplyAnswer::Converged { .. } => "converged",
                ApplyAnswer::Refused { .. } => "refused",
                ApplyAnswer::Unreadable { .. } => "unreadable",
                ApplyAnswer::Absent { .. } => "absent",
            };
            match with.as_deref() {
                Some(EndsWith::Report(_)) => format!("{answer} with its report"),
                Some(EndsWith::Refusal(_)) => format!("{answer} with its refusal"),
                None => answer.into(),
            }
        }
    });
    said.collect()
}

/// The rule's answer for `cache` on `channel` by the policy of `branch` at `now`,
/// as the cloud asks it.
fn rules_answer(it: &Applying, branch: &str, channel: &str, now: u64) -> Answer {
    let held = it.world.fakes.drive_store.apply_events(None).unwrap();
    let events = held.events.iter();
    let events: Vec<Event> = events
        .map(|event| Event::read(&event.name, &event.args).unwrap())
        .collect();
    let subject = Subject {
        repository: held.repository,
        branch: branch.into(),
        component: "lib".into(),
        installation: cache().to_string(),
        channel: channel.into(),
    };
    let now = utc(now).parse().unwrap();
    timber_starts::judge(&subject, &events, &BTreeMap::new(), now).answer
}

/// The start of 0.2.0 that the rule makes at `at`, as another writer's.
fn start(it: &Applying, id: &ActId, at: u64) -> ApplyStart {
    ApplyStart {
        of: AppliedTo {
            component: ComponentName::new("lib"),
            installation: cache(),
        },
        id: id.clone(),
        channel: stable().name,
        index: it.second.clone(),
        try_: 1,
        wait_until: at + 15 * 60,
        replaces: None,
        asked: None,
        at,
    }
}

fn begin(start: &ApplyStart, run: &ActId, at: u64) -> ApplyBegin {
    ApplyBegin {
        of: start.of.clone(),
        start: start.id.clone(),
        run: run.clone(),
        at,
    }
}

/// The target was handed nothing.
#[track_caller]
fn unchanged(it: &Applying) {
    assert!(!ops(&it.target).contains(&TargetOp::Apply));
    assert_eq!(reports_on(&it.world, &it.second), []);
}

#[track_caller]
fn nothing(went: &Went) -> &str {
    let why = went.nothing.as_deref();
    why.unwrap_or_else(|| panic!("a run applied, or it failed: {went:?}"))
}

/// Why an apply that applied nothing is an error, of the kind `code`: 1, 3 or 4.
#[track_caller]
fn stopped_short(went: &Went, code: u8) -> String {
    let Err(not) = &went.answer else {
        panic!("answered {went:?}")
    };
    let of = match not {
        SeamError::Refused(_) => 1,
        SeamError::Unreadable(_) => 3,
        SeamError::Absent(_) => 4,
    };
    assert_eq!(of, code, "{not}");
    not.to_string()
}

#[track_caller]
fn converged(went: &Went) -> &RanUnder {
    let Ok(Some(Answered::Applied(applied))) = &went.answer else {
        panic!("not applied: {went:?}")
    };
    assert!(applied.applied && applied.report.is_ok(), "{applied:?}");
    went.under.as_ref().expect("the run is named")
}

// Requirement: The rule is handed each event as the store holds it

/// The crate reads each of the five events of a run as timber's own types
/// write it, and passes over none.
#[test]
fn the_rule_takes_each_event_of_a_run() {
    use timber_verify::events::v1;
    let digest = Digest::of(b"0.4.0's index").to_string();
    let of = || {
        (
            v1::Repository("acme/app".into()),
            v1::Component("site".into()),
            v1::Installation("live".into()),
            v1::Start(id(1).to_string()),
        )
    };
    let at = || utc(AT);
    let (repository, component, installation, made) = of();
    let started = v1::ApplyStarted {
        asked: None,
        at: at(),
        by: v1::ApplyStartedBy::CommandLine,
        channel: v1::Channel("beta".into()),
        component,
        id: made,
        index: v1::Digest(digest.clone()),
        installation,
        replaces: None,
        repository,
        try_: 1,
        wait_until: utc(AT + 900),
    };
    let (repository, component, installation, start) = of();
    let begun = v1::ApplyJobStarted {
        at: at(),
        component,
        installation,
        repository,
        run: v1::Run(id(2).to_string()),
        start,
    };
    let (repository, component, installation, start) = of();
    let ended = v1::ApplyFinished {
        answer: v1::ApplyFinishedAnswer::Converged {
            index: v1::Digest(digest),
        },
        at: at(),
        component,
        installation,
        repository,
        run: v1::Run(id(2).to_string()),
        start,
    };
    let (repository, component, installation, start) = of();
    let lapsed = v1::ApplyTimedOut {
        at: at(),
        component,
        installation,
        repository,
        run: None,
        start,
    };
    let (repository, component, installation, start) = of();
    let asked = v1::ApplyRetryRequested {
        at: at(),
        component,
        id: id(3).to_string(),
        installation,
        member: None,
        repository,
        start,
    };
    let read = |name: &str, args: serde_json::Result<serde_json::Value>| {
        Event::read(name, &args.unwrap()).unwrap()
    };
    let Event::ApplyStarted(start) = read("v1.ApplyStarted", serde_json::to_value(started)) else {
        panic!("a start is read as another event")
    };
    assert_eq!((start.id.as_str(), start.try_), (id(1).as_str(), 1));
    let Event::ApplyJobStarted(begin) = read("v1.ApplyJobStarted", serde_json::to_value(begun))
    else {
        panic!("a begin is read as another event")
    };
    assert_eq!(begin.run, id(2).as_str());
    let Event::ApplyFinished(end) = read("v1.ApplyFinished", serde_json::to_value(ended)) else {
        panic!("an end is read as another event")
    };
    assert_eq!(end.start, id(1).as_str());
    let Event::ApplyTimedOut(lapse) = read("v1.ApplyTimedOut", serde_json::to_value(lapsed)) else {
        panic!("a lapse is read as another event")
    };
    assert_eq!(lapse.run, None);
    let Event::ApplyRetryRequested(ask) =
        read("v1.ApplyRetryRequested", serde_json::to_value(asked))
    else {
        panic!("an ask is read as another event")
    };
    assert_eq!(ask.id, id(3).as_str());
}

// Requirement: A host's apply writes its own start

#[test]
fn a_hosts_apply_writes_the_start_that_the_rule_makes() {
    let it = declared();
    let went = went(&it, Goes::ByTheRule, &Computer::new());
    let under = converged(&went);
    assert_eq!((under.version.as_str(), under.try_), ("0.2.0", 1));
    assert_eq!(
        recorded(&it),
        ["start, try 1", "begin", "converged with its report"]
    );
    let records = it.world.fakes.drive_store.applies_recorded();
    let [ApplyRecord::Start(start), ApplyRecord::Begin(begin), ApplyRecord::End { end, .. }] =
        records.as_slice()
    else {
        panic!("recorded {records:?}")
    };
    assert_eq!((&start.index, &start.channel), (&it.second, &stable().name));
    assert_eq!((&begin.start, &end.start), (&start.id, &start.id));
    assert_eq!(under.run.as_ref(), Some(&begin.run));
    assert_eq!(end.run, begin.run);
    assert_eq!(under.start, start.id);
}

/// A run whose computer went away left a begin two hours old: a store with no
/// cloud holds its lapse first, and then the next try.
#[test]
fn a_computer_with_no_cloud_writes_the_lapse_that_is_due() {
    let it = declared();
    let store = &it.world.fakes.drive_store;
    let then = APPLIED_AT - 2 * HOUR;
    let left = start(&it, &id(90), then);
    store.place_apply(&ApplyRecord::Start(left.clone()));
    store.place_apply(&ApplyRecord::Begin(begin(&left, &id(91), then)));
    let went = went(&it, Goes::ByTheRule, &Computer::new());
    assert_eq!(converged(&went).try_, 2);
    let records = store.applies_recorded();
    let Some(ApplyRecord::Lapse(lapse)) = records.first() else {
        panic!("recorded {records:?}")
    };
    assert_eq!((&lapse.start, &lapse.run), (&id(90), &Some(id(91))));
    assert_eq!(
        recorded(&it)[1..],
        ["start, try 2", "begin", "converged with its report"]
    );
}

/// The cloud alone writes a lapse of a store that it orders.
#[test]
fn on_a_drive_with_the_cloud_no_lapse_is_written() {
    let it = declared();
    let store = &it.world.fakes.drive_store;
    let then = APPLIED_AT - 2 * HOUR;
    let left = start(&it, &id(90), then);
    store.place_apply(&ApplyRecord::Start(left.clone()));
    store.place_apply(&ApplyRecord::Begin(begin(&left, &id(91), then)));
    store.set_sync(connected());
    let went = went(&it, Goes::ByTheRule, &Computer::new());
    let why = nothing(&went);
    assert!(why.contains(id(91).as_str()), "{why}");
    assert_eq!(recorded(&it), Vec::<String>::new());
    unchanged(&it);
}

/// A start that the cloud does not take within the wait stops the apply with
/// the sync's words, and no run begins.
#[test]
fn a_host_goes_on_only_once_the_cloud_took_its_start() {
    let it = declared();
    let store = &it.world.fakes.drive_store;
    store.set_sync(connected());
    store.cloud_away("the drive's service did not answer");
    let went = went(&it, Goes::ByTheRule, &Computer::new());
    let Err(SeamError::Unreadable(not)) = &went.answer else {
        panic!("answered {went:?}")
    };
    let said = not.said.as_deref();
    assert_eq!(said, Some("the drive's service did not answer"));
    assert_eq!(recorded(&it), Vec::<String>::new());
    unchanged(&it);
}

/// The cloud goes away as the start is written and takes it while the host
/// waits: the run then goes on.
#[test]
fn a_host_waits_for_the_cloud_to_take_its_start() {
    let away_from_the_start = |waits: u32| {
        let it = std::rc::Rc::new(declared());
        let store = &it.world.fakes.drive_store;
        store.set_sync(connected());
        let on = Computer::new();
        on.waits.set(waits);
        let away = std::rc::Rc::clone(&it);
        on.at_id.replace(Some(Box::new(move || {
            let store = &away.world.fakes.drive_store;
            store.cloud_away("the drive's service did not answer");
        })));
        let back = std::rc::Rc::clone(&it);
        on.at_wait.replace(Some(Box::new(move || {
            back.world.fakes.drive_store.cloud_back();
        })));
        (went(&it, Goes::ByTheRule, &on), it)
    };
    let (taken, it) = away_from_the_start(1);
    converged(&taken);
    assert_eq!(
        recorded(&it),
        ["start, try 1", "begin", "converged with its report"]
    );
    // With no wait left the apply stops, though the cloud comes back at once.
    let (stopped, it) = away_from_the_start(0);
    stopped_short(&stopped, 3);
    unchanged(&it);
}

/// The cloud launched this run before this computer's copy had its start.
#[test]
fn a_launch_waits_for_its_start() {
    let it = std::rc::Rc::new(declared());
    let store = &it.world.fakes.drive_store;
    store.set_sync(connected());
    let on = Computer::new();
    on.waits.set(1);
    let given = start(&it, &id(90), APPLIED_AT);
    let (late, made) = (std::rc::Rc::clone(&it), given.clone());
    on.at_wait.replace(Some(Box::new(move || {
        let store = &late.world.fakes.drive_store;
        store.place_apply(&ApplyRecord::Start(made));
    })));
    let went = went(&it, Goes::Under(&given.id), &on);
    assert_eq!(converged(&went).start, given.id);
}

/// The cloud's start of the same version stands before the host's.
#[test]
fn a_start_that_the_cloud_made_first_is_out_and_the_hosts_is_none() {
    let it = declared();
    let store = &it.world.fakes.drive_store;
    let theirs = start(&it, &id(90), APPLIED_AT);
    store.place_apply_before(Recording::Start, &ApplyRecord::Start(theirs));
    let went = went(&it, Goes::ByTheRule, &Computer::new());
    let why = nothing(&went);
    assert!(why.contains(id(90).as_str()), "{why}");
    assert_eq!(recorded(&it), ["start, try 1"]);
    let own = went.under.as_ref().expect("the host's start is named");
    assert!(own.start != id(90) && own.run.is_none(), "{own:?}");
    unchanged(&it);
}

/// A later timber's event stops the apply just before it, and one whose
/// schema lets a reader pass over it is one warning.
#[test]
fn an_event_that_this_timber_does_not_know_stops_the_apply() {
    let unknown = |skippable: bool| StoreEvent {
        name: "v1.ApplyHeld".into(),
        args: json!({ "repository": "acme/app" }),
        skippable,
    };
    let it = declared();
    it.world.fakes.drive_store.place_event(unknown(false));
    let stopped = went(&it, Goes::ByTheRule, &Computer::new());
    let Err(SeamError::Unreadable(not)) = &stopped.answer else {
        panic!("answered {stopped:?}")
    };
    assert!(not.what.contains("v1.ApplyHeld"), "{not:?}");
    let said = not.said.as_deref().unwrap();
    assert!(said.contains("timber 0.9.0"), "{said}");
    assert_eq!(recorded(&it), Vec::<String>::new());
    unchanged(&it);

    let it = declared();
    it.world.fakes.drive_store.place_event(unknown(true));
    let passed = went(&it, Goes::ByTheRule, &Computer::new());
    converged(&passed);
    let [warning] = passed.warnings.as_slice() else {
        panic!("warned {:?}", passed.warnings)
    };
    assert!(warning.contains("v1.ApplyHeld"), "{warning}");
}

// Requirement: A run records its begin before anything is changed

/// Another run's begin stands first under the start that both were given.
#[test]
fn a_run_whose_begin_does_not_count_changes_nothing() {
    let it = declared();
    let store = &it.world.fakes.drive_store;
    let given = start(&it, &id(90), APPLIED_AT);
    store.place_apply(&ApplyRecord::Start(given.clone()));
    let theirs = begin(&given, &id(91), APPLIED_AT);
    store.place_apply_before(Recording::Begin, &ApplyRecord::Begin(theirs));
    let went = went(&it, Goes::Under(&given.id), &Computer::new());
    let why = nothing(&went);
    assert!(why.contains(id(91).as_str()), "{why}");
    assert_eq!(recorded(&it), ["begin"]);
    unchanged(&it);
    assert!(it.world.fakes.credentials.reads().is_empty());
}

#[test]
fn a_begin_that_the_store_does_not_take_changes_nothing() {
    let it = declared();
    it.world.fakes.drive_store.fault_recording(
        Recording::Begin,
        Fault::Unreadable("disk full".into()),
        Times::Once,
    );
    let went = went(&it, Goes::ByTheRule, &Computer::new());
    let Err(SeamError::Unreadable(not)) = &went.answer else {
        panic!("answered {went:?}")
    };
    assert_eq!(not.said.as_deref(), Some("disk full"));
    assert_eq!(recorded(&it), ["start, try 1"]);
    unchanged(&it);
    let records = it.world.fakes.drive_store.applies_recorded();
    let [ApplyRecord::Start(start)] = records.as_slice() else {
        panic!("recorded {records:?}")
    };
    let under = went.under.as_ref().expect("the start is named");
    assert_eq!((&under.start, &under.run), (&start.id, &None));
}

/// The cloud goes away once the run wrote its begin: the answer is an error
/// that names the start and the run. The begin can reach the cloud later, so its end
/// is written beside it, and the installation is not held.
#[test]
fn a_begin_that_the_cloud_does_not_take_is_named_with_its_start() {
    let it = std::rc::Rc::new(declared());
    let store = &it.world.fakes.drive_store;
    store.set_sync(connected());
    let given = start(&it, &id(90), APPLIED_AT);
    store.place_apply(&ApplyRecord::Start(given.clone()));
    let on = Computer::new();
    let away = std::rc::Rc::clone(&it);
    on.at_begin.replace(Some(Box::new(move || {
        away.world
            .fakes
            .drive_store
            .cloud_away("the drive's service did not answer");
    })));
    let went = went(&it, Goes::Under(&given.id), &on);
    assert!(
        matches!(went.answer, Err(SeamError::Unreadable(_))),
        "{went:?}"
    );
    let under = went.under.as_ref().expect("the start is named");
    assert_eq!((&under.start, &under.run), (&given.id, &Some(id(1))));
    assert_eq!((under.version.as_str(), under.try_), ("0.2.0", 1));
    let words = "the drive's service did not answer";
    assert_eq!(went.waiting.as_deref(), Some(words));
    assert_eq!(recorded(&it), ["begin", "unreadable"]);
    let Some(ApplyRecord::End { end, .. }) = store.applies_recorded().pop() else {
        panic!("the last record is no end")
    };
    assert_eq!((&end.start, &end.run), (&given.id, &id(1)));
    let ApplyAnswer::Unreadable { words: said, .. } = &end.answer else {
        panic!("ended {end:?}")
    };
    assert!(said.contains(words), "{said}");
    unchanged(&it);

    store.cloud_back();
    let next = self::went(&it, Goes::ByTheRule, &Computer::at(APPLIED_AT + 60));
    let why = stopped_short(&next, 3);
    assert!(why.contains(&utc(APPLIED_AT + 15 * 60)), "{why}");
    let next = Computer::at(APPLIED_AT + 15 * 60);
    assert_eq!(converged(&self::went(&it, Goes::ByTheRule, &next)).try_, 2);
}

/// The store took the begin and its answer was lost: the run looks, finds it and
/// goes on, since a begin left with no end holds the installation.
#[test]
fn a_begin_whose_answer_was_lost_is_the_runs_own() {
    let it = std::rc::Rc::new(declared());
    let store = &it.world.fakes.drive_store;
    let given = start(&it, &id(90), APPLIED_AT);
    store.place_apply(&ApplyRecord::Start(given.clone()));
    let lost = Fault::Unreadable("the answer was lost".into());
    store.fault_recording(Recording::Begin, lost, Times::Once);
    let on = Computer::new();
    let (held, own) = (std::rc::Rc::clone(&it), begin(&given, &id(1), APPLIED_AT));
    on.at_begin.replace(Some(Box::new(move || {
        let store = &held.world.fakes.drive_store;
        store.place_apply(&ApplyRecord::Begin(own));
    })));
    let went = went(&it, Goes::Under(&given.id), &on);
    assert_eq!(converged(&went).run, Some(id(1)));
    assert_eq!(recorded(&it), ["converged with its report"]);
}

/// The channel moves back to 0.1.0 as the run of a start of 0.2.0 begins: the
/// run applies what it reads then, under the start that it has.
#[test]
fn a_run_puts_live_the_head_as_it_reads_it_after_its_begin() {
    let it = std::rc::Rc::new(declared());
    it.target.runs_nothing(&cache());
    let given = start(&it, &id(90), APPLIED_AT);
    let store = &it.world.fakes.drive_store;
    store.place_apply(&ApplyRecord::Start(given.clone()));
    let on = Computer::new();
    let moving = std::rc::Rc::clone(&it);
    on.at_begin.replace(Some(Box::new(move || {
        promote_to(&moving.world, To::Version(Version::new("0.1.0")), AT + 1);
    })));
    let went = went(&it, Goes::Under(&given.id), &on);
    assert_eq!(converged(&went).start, given.id);
    let records = store.applies_recorded();
    let Some(ApplyRecord::End { end, .. }) = records.last() else {
        panic!("recorded {records:?}")
    };
    let index = it.first.clone();
    assert_eq!(end.answer, ApplyAnswer::Converged { index });
    assert_eq!(end.start, given.id);
}

// Requirement: An apply runs only under a start that counts

#[test]
fn a_start_that_is_not_held_or_is_of_another_installation_begins_no_run() {
    let it = declared();
    let store = &it.world.fakes.drive_store;
    let none = went(&it, Goes::Under(&id(90)), &Computer::new());
    assert!(matches!(none.answer, Err(SeamError::Absent(_))), "{none:?}");

    let mut other = start(&it, &id(91), APPLIED_AT);
    other.of.component = ComponentName::new("web");
    store.place_apply(&ApplyRecord::Start(other));
    let refused = went(&it, Goes::Under(&id(91)), &Computer::new());
    let Err(SeamError::Refused(not)) = &refused.answer else {
        panic!("answered {refused:?}")
    };
    let said = not.said.as_deref().unwrap();
    assert!(said.contains("cache of web") && said.contains("cache of lib"));
    assert_eq!(recorded(&it), Vec::<String>::new());
    unchanged(&it);
}

// Requirement: A job leaves a start to the computer that the policy names

/// Whoever starts the workflow by hand can name the start of an installation that
/// a computer deploys. The job has no address of its keys, and a refusal would end
/// the start, so the job writes nothing and the computer's own run goes on.
#[test]
fn a_job_leaves_a_start_to_the_computer_that_the_policy_names() {
    let given_to = |applied_by: Option<AppliedBy>| {
        let it = declared();
        let cache = timber_seams::DeclaredInstallation {
            applied_by,
            ..cache_on(stable(), Some("fake"))
        };
        it.world.fakes.policy.declares_at(&it.world.head, cache);
        let given = ApplyRecord::Start(start(&it, &id(91), APPLIED_AT));
        it.world.fakes.drive_store.place_apply(&given);
        it
    };
    let in_a_job = || {
        let job = Computer::new();
        job.job.replace(Some(Box::new(|_, _, _| false)));
        job
    };
    for (applied_by, named) in [
        (AppliedBy::Kind("timber/apply".into()), "timber/apply"),
        (AppliedBy::Schedule("dagu".into()), "dagu"),
        (AppliedBy::Preview("sluice".into()), "sluice"),
    ] {
        let it = given_to(Some(applied_by));
        let left = went(&it, Goes::Under(&id(91)), &in_a_job());
        let why = nothing(&left);
        let runs_it = format!("`timber apply cache --component lib --start {}`", id(91));
        for part in ["cache of lib", named, "on a computer", &runs_it] {
            assert!(why.contains(part), "no {part} in {why}");
        }
        assert!(matches!(left.answer, Ok(None)), "{left:?}");
        assert_eq!(left.under.unwrap().start, id(91));
        assert_eq!(recorded(&it), Vec::<String>::new());
        unchanged(&it);

        let on_the_computer = went(&it, Goes::Under(&id(91)), &Computer::new());
        converged(&on_the_computer);
    }
    // GitHub's own, and one that the policy gives to nobody, go out as ever.
    for applied_by in [Some(AppliedBy::Ci("github-actions".into())), None] {
        converged(&went(
            &given_to(applied_by),
            Goes::Under(&id(91)),
            &in_a_job(),
        ));
    }
}

// Requirement: A given start that is refused before its run ends with the refusal

/// The cloud started `cache` by a policy that this computer does not go by, so the
/// start counts for the cloud alone. The apply ends it as absent, or it would lapse
/// and be tried for ever. One that another run holds, or that is over, is left.
#[test]
fn a_given_start_that_does_not_count_here_ends_with_why() {
    let given_by_the_bolt = || {
        let it = applying();
        declared_by(&it, "bolt/x");
        let [ApplyRecord::Start(given), ApplyRecord::Begin(theirs)] =
            run_of_the_bolt(&it, APPLIED_AT)
        else {
            unreachable!("a start and its begin")
        };
        let store = &it.world.fakes.drive_store;
        store.place_apply(&ApplyRecord::Start(given.clone()));
        (it, given, theirs)
    };
    let (it, given, _) = given_by_the_bolt();
    let ended = went(&it, Goes::Under(&given.id), &Computer::new());
    let why = stopped_short(&ended, 4);
    assert!(why.contains("does not count"), "{why}");
    assert_eq!(recorded(&it), ["begin", "absent"]);
    let records = it.world.fakes.drive_store.applies_recorded();
    let [ApplyRecord::Begin(begin), ApplyRecord::End { end, .. }] = records.as_slice() else {
        panic!("recorded {records:?}")
    };
    assert_eq!((&begin.start, &end.start), (&given.id, &given.id));
    assert_eq!(begin.run, end.run);
    let ApplyAnswer::Absent { words, .. } = &end.answer else {
        panic!("ended {end:?}")
    };
    assert_eq!(*words, why);
    assert_eq!(
        rules_answer(&it, "bolt/x", "beta", APPLIED_AT + 5 * HOUR),
        Answer::Nothing(NoStart::RefusedOrAbsent)
    );
    unchanged(&it);

    let (it, given, theirs) = given_by_the_bolt();
    let store = &it.world.fakes.drive_store;
    store.place_apply(&ApplyRecord::Begin(theirs));
    went(&it, Goes::Under(&given.id), &Computer::new());
    assert_eq!(recorded(&it), Vec::<String>::new());
}

// Requirement: A run records one end on each way out

#[test]
fn each_way_out_of_a_run_records_one_end() {
    let ends = |it: &Applying, on: &Computer, end: &str| {
        let went = went(it, Goes::ByTheRule, on);
        assert_eq!(recorded(it), ["start, try 1", "begin", end], "{went:?}");
        assert!(went.under.is_some() && went.unrecorded.is_none());
        went
    };
    let last = |it: &Applying| match it.world.fakes.drive_store.applies_recorded().pop() {
        Some(ApplyRecord::End { end, .. }) => end.answer,
        other => panic!("the last record is {other:?}"),
    };

    let it = declared();
    converged(&ends(&it, &Computer::new(), "converged with its report"));
    assert_eq!(reports_on(&it.world, &it.second).len(), 1);

    // A move that its policy refuses.
    let it = declared();
    let policy = &it.world.fakes.policy;
    policy.require(Audience::Channel(stable()), stable_policy("box"));
    ends(&it, &Computer::new(), "refused with its refusal");
    let refusals = it.world.fakes.drive_store.refusals_recorded();
    let ApplyAnswer::Refused { words, .. } = last(&it) else {
        panic!("ended {:?}", last(&it))
    };
    assert_eq!(refusals.last().unwrap().words, words);
    unchanged(&it);

    // A key that cannot be read.
    let it = declared();
    keyed(&it.world, &it.target, &["CF_PRODUCTION"], &[]);
    ends(&it, &Computer::new(), "unreadable");
    let ApplyAnswer::Unreadable { words, .. } = last(&it) else {
        panic!("ended {:?}", last(&it))
    };
    assert!(words.contains("CF_PRODUCTION"), "{words}");
    unchanged(&it);

    // A target that fails.
    let it = declared();
    let fault = Fault::Unreadable("the service is down".into());
    it.target.fault(TargetOp::Apply, fault, Times::Once);
    ends(&it, &Computer::new(), "unreadable");
    assert_eq!(reports_on(&it.world, &it.second), []);

    // Its words stay out of the store, though it was handed no key: it can sign in
    // by its surroundings.
    let ApplyAnswer::Unreadable { words, .. } = last(&it) else {
        panic!("ended {:?}", last(&it))
    };
    assert!(!words.contains("the service is down"), "{words}");

    // One that was handed a key, whose words can hold it.
    let it = declared();
    let names = ["CF_PRODUCTION"];
    keyed(&it.world, &it.target, &names, &names);
    let fault = Fault::Unreadable("denied for the-key-itself".into());
    it.target.fault(TargetOp::Apply, fault, Times::Once);
    let went = ends(&it, &Computer::new(), "unreadable");
    let answer = went.answer.unwrap_err().to_string();
    assert!(answer.contains("the-key-itself"), "{answer}");
    let ApplyAnswer::Unreadable { words, .. } = last(&it) else {
        panic!("ended {:?}", last(&it))
    };
    assert!(!words.contains("the-key-itself"), "{words}");
    assert!(words.contains("the run's output"), "{words}");

    // The hour, over before the target is handed anything.
    let it = declared();
    let on = Computer::new();
    on.over.set(true);
    let went = ends(&it, &on, "unreadable");
    let not = went.answer.unwrap_err().to_string();
    assert!(not.contains("one hour"), "{not}");
    unchanged(&it);

    // A channel that the installation follows no more.
    let it = declared();
    let given = start(&it, &id(90), APPLIED_AT);
    let store = &it.world.fakes.drive_store;
    store.place_apply(&ApplyRecord::Start(given.clone()));
    let later = it.world.next("chore: follow beta");
    let (policy, beta) = (&it.world.fakes.policy, of("lib", "beta"));
    policy.require(Audience::Channel(beta.clone()), stable_policy("rebuild"));
    policy.declares_at(&later, cache_on(beta, Some("fake")));
    let went = self::went(&it, Goes::Under(&given.id), &Computer::new());
    let Err(SeamError::Absent(not)) = &went.answer else {
        panic!("answered {went:?}")
    };
    assert!(not.what.contains("channel stable of the start"), "{not:?}");
    assert_eq!(recorded(&it), ["begin", "absent"]);
    unchanged(&it);
}

/// The hour ends the target's program while it says what runs, and the program
/// that reads a key: each end names the hour, and no report is signed. The answer
/// keeps the program's own words beside the hour, and the store none that a
/// program of the target said.
#[test]
fn a_program_that_the_hour_ends_beside_the_apply_is_told_of_by_the_hour() {
    let ended = || Fault::Unreadable("it had not ended when its time was over".into());
    let ends = |it: &Applying, on: &Computer| {
        let went = went(it, Goes::ByTheRule, on);
        assert_eq!(recorded(it), ["start, try 1", "begin", "unreadable"]);
        assert_eq!(reports_on(&it.world, &it.second), []);
        let records = it.world.fakes.drive_store.applies_recorded();
        let Some(ApplyRecord::End { end, .. }) = records.last() else {
            panic!("recorded {records:?}")
        };
        let ApplyAnswer::Unreadable { words, .. } = &end.answer else {
            panic!("ended {:?}", end.answer)
        };
        assert!(words.contains("one hour"), "{words}");
        (went, words.clone())
    };

    let it = std::rc::Rc::new(declared());
    it.target.fault(TargetOp::Report, ended(), Times::Once);
    let (on, asked) = (Computer::new(), std::rc::Rc::clone(&it));
    on.over_once.replace(Some(Box::new(move || {
        ops(&asked.target).contains(&TargetOp::Report)
    })));
    let (went, words) = ends(&it, &on);
    let Ok(Some(Answered::Applied(applied))) = &went.answer else {
        panic!("answered {went:?}")
    };
    let own = "it had not ended when its time was over";
    let not = applied.report.as_ref().unwrap_err().to_string();
    assert!(not.contains("one hour") && not.contains(own), "{not}");
    assert_eq!(not.matches("one hour of its begin").count(), 1, "{not}");
    assert!(!words.contains(own), "{words}");
    assert!(words.contains("the run's output"), "{words}");

    // The program that puts the version there, whose words can hold its key.
    let it = std::rc::Rc::new(declared());
    let names = ["CF_PRODUCTION"];
    keyed(&it.world, &it.target, &names, &names);
    let fault = Fault::Unreadable("denied for the-key-itself".into());
    it.target.fault(TargetOp::Apply, fault, Times::Once);
    let (on, asked) = (Computer::new(), std::rc::Rc::clone(&it));
    on.over_once.replace(Some(Box::new(move || {
        ops(&asked.target).contains(&TargetOp::Apply)
    })));
    let (went, words) = ends(&it, &on);
    let not = went.answer.unwrap_err().to_string();
    assert!(not.contains("the-key-itself"), "{not}");
    assert!(!words.contains("the-key-itself"), "{words}");

    let it = std::rc::Rc::new(declared());
    keyed(&it.world, &it.target, &["CF_PRODUCTION"], &[]);
    let (on, asked) = (Computer::new(), std::rc::Rc::clone(&it));
    on.over_once.replace(Some(Box::new(move || {
        !asked.world.fakes.credentials.reads().is_empty()
    })));
    let (went, words) = ends(&it, &on);
    let not = went.answer.unwrap_err().to_string();
    for said in [&not, &words] {
        assert!(said.contains("one hour"), "{said}");
        assert!(said.contains("What stopped the run after it: "), "{said}");
    }
    unchanged(&it);
}

/// A shared history that holds no ref, and whose remote answers no more once
/// the run began.
struct Silent(Arc<AtomicBool>);

impl Silent {
    fn answers<T>(&self, answer: T, what: &str) -> SeamResult<T> {
        if !self.0.load(Ordering::Relaxed) {
            return Ok(answer);
        }
        let said = "it had not ended when its time was over".to_string();
        Err(SeamError::unreadable(
            &Source::history("origin"),
            what,
            Some(said),
        ))
    }
}

impl SharedHistory for Silent {
    fn list(&self, _: &Path, _: &str, _: &str, what: &str) -> SeamResult<Vec<(String, String)>> {
        self.answers(Vec::new(), what)
    }

    fn push(&self, _: &Path, _: &str, _: &str, _: &str, what: &str) -> SeamResult<PushedRef> {
        self.answers(PushedRef::Held, what)
    }

    fn fetch(&self, _: &Path, _: &str, _: &str, what: &str) -> SeamResult<()> {
        self.answers((), what)
    }
}

/// The hour ends the core's own git, which asks the remote for the repository's
/// roots after the begin: the end names the hour, and the target is handed
/// nothing.
#[test]
fn a_git_that_the_hour_ends_is_told_of_by_the_hour() {
    let it = declared();
    let began = Arc::new(AtomicBool::new(false));
    let history = History::reaching(
        &it.world.repo.path,
        Arc::new(Silent(began.clone())),
        Arc::new(FakeTreeMerge::default()),
    )
    .unwrap()
    .landing_at(Some("origin".into()));
    let on = Computer::new();
    let (begins, over) = (began.clone(), began);
    on.at_begin.replace(Some(Box::new(move || {
        begins.store(true, Ordering::Relaxed);
    })));
    on.over_once
        .replace(Some(Box::new(move || over.load(Ordering::Relaxed))));
    let seams = it.world.fakes.seams();
    let went = run(&seams, &history, &ask(), Goes::ByTheRule, None, &on);
    assert_eq!(recorded(&it), ["start, try 1", "begin", "unreadable"]);
    let own = "it had not ended when its time was over";
    let not = went.answer.unwrap_err().to_string();
    assert!(not.contains("one hour") && not.contains(own), "{not}");
    let records = it.world.fakes.drive_store.applies_recorded();
    let Some(ApplyRecord::End { end, .. }) = records.last() else {
        panic!("recorded {records:?}")
    };
    let ApplyAnswer::Unreadable { words, .. } = &end.answer else {
        panic!("ended {:?}", end.answer)
    };
    assert!(words.contains("one hour") && words.contains(own), "{words}");
    unchanged(&it);
}

// Requirement: The version's folder is made after the begin

/// The folder of a bolt's version is made once the begin is written, so one that
/// can't be made ends the run with why, and the target is handed nothing. What git
/// said can be a filter's words, so it stays in the run's own answer. A program
/// that never started said nothing, so the end says what the system answered.
#[test]
fn a_folder_that_cannot_be_made_ends_the_run_with_why() {
    let (host, target) = (
        Source::new(Seam::Host, "git"),
        Source::new(Seam::Target, "bun"),
    );
    let unread = |of: &Source, what: &str, said: &str| {
        SeamError::unreadable(of, what, Some(said.to_string()))
    };
    let (filter, own) = ("the filter said the-key-itself", "the run's output");
    let missing = "No such file or directory (os error 2)";
    for (not, end, holds, lacks) in [
        (
            unread(&host, "a folder for r2", "No space left on device"),
            "unreadable",
            vec!["a folder for r2", "No space left on device"],
            own,
        ),
        (
            unread(&host, "git worktree add", filter).ended(Some(Ended::Code(128))),
            "unreadable",
            vec!["git worktree add", "exit code 128", own],
            "the-key-itself",
        ),
        (
            SeamError::refused(&host, Why::Said, Some("it holds the submodule lib".into())),
            "refused with its refusal",
            vec!["the submodule lib"],
            own,
        ),
        (
            unread(&target, "bun install", missing).by_the_system(),
            "unreadable",
            vec!["bun install", missing],
            own,
        ),
        (
            unread(&target, "bun install", filter),
            "unreadable",
            vec!["bun install", own],
            "the-key-itself",
        ),
    ] {
        let it = std::rc::Rc::new(declared());
        let on = Computer::new();
        let (at_folder, answers) = (std::rc::Rc::clone(&it), not.clone());
        on.folder.replace(Some(Box::new(move || {
            assert_eq!(recorded(&at_folder), ["start, try 1", "begin"]);
            Err(answers.clone())
        })));
        let went = went(&it, Goes::ByTheRule, &on);
        assert_eq!(recorded(&it), ["start, try 1", "begin", end], "{went:?}");
        assert_eq!(went.answer.unwrap_err().to_string(), not.to_string());
        let records = it.world.fakes.drive_store.applies_recorded();
        let Some(ApplyRecord::End { end, .. }) = records.last() else {
            panic!("recorded {records:?}")
        };
        let (ApplyAnswer::Unreadable { words, .. } | ApplyAnswer::Refused { words, .. }) =
            &end.answer
        else {
            panic!("ended {:?}", end.answer)
        };
        for part in holds {
            assert!(words.contains(part), "{part} is not in {words}");
        }
        assert!(!words.contains(lacks), "{words}");
        unchanged(&it);
    }
}

// Requirement: A start of one bolt's preview puts out that one

/// A kind's launch names no branch, so its apply goes by `main`, and its start says
/// which bolt's preview is meant: that one goes out, under that start, from its
/// version's revision. With no start `main` has no one channel to put out.
#[test]
fn a_start_of_a_bolts_channel_given_to_main_is_of_that_bolts_preview() {
    let bolt = bolt();
    let (it, fakes) = (&bolt.it, &bolt.it.world.fakes);
    fakes.drive_store.place_event(StoreEvent {
        name: "v1.Declared".into(),
        args: json!({
            "repository": "acme/app", "branch": "bolt/x", "revision": "b0172a",
            "installations": [
                { "component": "lib", "installation": "preview", "channel": "alpha/*" },
            ],
            "channels": [],
        }),
        skippable: false,
    });
    let (seams, history, on) = (fakes.seams(), it.world.history(), Computer::new());
    let of_main = ApplyAsk {
        branch: it.world.main.clone(),
        ..bolt.ask.clone()
    };
    let none = run(&seams, &history, &of_main, Goes::ByTheRule, None, &on);
    assert!(stopped_short(&none, 4).contains("alpha/*"));

    let moved = fakes.drive_store.published(None).unwrap();
    let index = moved.iter().find(|p| p.version.as_str().contains("-bolt."));
    let given = ApplyStart {
        of: AppliedTo {
            component: ComponentName::new("lib"),
            installation: bolt.ask.installation.clone(),
        },
        channel: ChannelName::new("alpha/x"),
        index: index.expect("the bolt published").index.clone(),
        ..start(it, &id(90), APPLIED_AT)
    };
    let started = |ask: &ApplyAsk| {
        let (seams, history) = (fakes.seams(), it.world.history());
        preview_started(&seams, &history, ask, &given.id, &Computer::new())
    };
    assert!(matches!(started(&of_main), Err(SeamError::Absent(_))));
    let store = &fakes.drive_store;
    store.place_apply(&ApplyRecord::Start(given.clone()));
    assert_eq!(started(&bolt.ask), Ok(None));
    let of_cache = ApplyAsk {
        installation: cache(),
        ..of_main.clone()
    };
    assert_eq!(started(&of_cache), Ok(None));
    let preview = started(&of_main).unwrap().expect("the bolt's preview");
    assert_eq!(preview.branch, bolt.ask.branch);
    assert_eq!(preview.channel, of("lib", "alpha/x"));
    assert!(preview.revision.is_some());

    let own = ApplyAsk {
        branch: preview.branch,
        ..of_main
    };
    let went = run(&seams, &history, &own, Goes::Under(&given.id), None, &on);
    assert_eq!(converged(&went).start, given.id);
    assert_eq!(recorded(it), ["begin", "converged with its report"]);
}

/// A store that could not take the end takes it later: the write is made again
/// until it holds one, and never where it holds one already.
#[test]
fn an_end_that_could_not_be_written_is_written_again() {
    let ends = |times: Times| {
        let it = declared();
        let fault = Fault::Unreadable("disk full".into());
        let store = &it.world.fakes.drive_store;
        store.fault_recording(Recording::End, fault, times);
        let on = Computer::new();
        on.tries.set(3);
        let went = went(&it, Goes::ByTheRule, &on);
        let live = Reached::Live("0.2.0 on cache of lib".into());
        assert_eq!(on.reached.take(), Some(live));
        (went, it, on.tries.get())
    };
    let (went, it, left) = ends(Times::Once);
    converged(&went);
    assert!(went.unrecorded.is_none(), "{went:?}");
    assert_eq!(left, 2);
    assert_eq!(
        recorded(&it),
        ["start, try 1", "begin", "converged with its report"]
    );
    let (went, _, left) = ends(Times::UntilHealed);
    assert!(went.unrecorded.is_some(), "{went:?}");
    assert_eq!(left, 0);
}

/// How far a run came is what the target itself answered, also where the run ends
/// with no report: it took the version, it runs it, or neither is known.
#[test]
fn how_far_a_run_came_is_what_its_target_answered() {
    let reached = |faults: &dyn Fn(&Applying, Fault)| {
        let it = declared();
        let full = Fault::Unreadable("disk full".into());
        let store = &it.world.fakes.drive_store;
        store.fault_recording(Recording::End, full, Times::UntilHealed);
        faults(&it, Fault::Unreadable("no net".into()));
        let went = went(&it, Goes::ByTheRule, &Computer::new());
        assert!(went.unrecorded.is_some(), "{went:?}");
        went.reached
    };
    let version = || "0.2.0 on cache of lib".to_string();
    let of_the_target =
        |op: TargetOp| reached(&|it, no_net| it.target.fault(op, no_net, Times::Once));
    assert_eq!(of_the_target(TargetOp::Apply), Reached::Handed(version()));
    assert_eq!(of_the_target(TargetOp::Report), Reached::Taken(version()));
    let unsigned = reached(&|it, no_net| {
        let signer = &it.world.fakes.signer;
        signer.fault(SignerOp::Sign, no_net, Times::Once);
    });
    assert_eq!(unsigned, Reached::Live(version()));
}

/// The cloud goes away before the end, which waits on this computer's copy: the
/// answer says so.
#[test]
fn an_end_that_waits_for_the_cloud_is_said() {
    let it = std::rc::Rc::new(declared());
    let store = &it.world.fakes.drive_store;
    store.set_sync(connected());
    let (on, away) = (Computer::new(), std::rc::Rc::clone(&it));
    // Asked just before the target is handed the version.
    on.over_once.replace(Some(Box::new(move || {
        let store = &away.world.fakes.drive_store;
        store.cloud_away("the drive's service did not answer");
        false
    })));
    let went = went(&it, Goes::ByTheRule, &on);
    converged(&went);
    let said = went.waiting.as_deref();
    assert_eq!(said, Some("the drive's service did not answer"));
}

/// A job waits for the cloud as the last act of its run: the report is beside the
/// index by then, so a cloud that is away for long keeps it from no reader of the
/// registry.
#[test]
fn a_job_waits_for_its_end_once_its_report_is_beside_the_index() {
    let waits = |more: u32| {
        let it = std::rc::Rc::new(declared());
        it.world.fakes.drive_store.set_sync(connected());
        let on = Computer::new();
        let away = std::rc::Rc::clone(&it);
        on.over_once.replace(Some(Box::new(move || {
            away.world.fakes.drive_store.cloud_away("no net");
            false
        })));
        let held = std::rc::Rc::clone(&it);
        on.job.replace(Some(Box::new(move |waited, reached, said| {
            let live = Reached::Live("0.2.0 on cache of lib".into());
            assert_eq!((reached, said), (&live, "no net"));
            assert_eq!(reports_on(&held.world, &held.second).len(), 1);
            if more > 0 && waited == more {
                held.world.fakes.drive_store.cloud_back();
            }
            more > 0
        })));
        let went = went(&it, Goes::ByTheRule, &on);
        converged(&went);
        (went.waiting, went.reached)
    };
    let live = Reached::Live("0.2.0 on cache of lib".into());
    assert_eq!(waits(0), (Some("no net".into()), live));
    assert_eq!(waits(3), (None, Reached::Nothing));
}

/// The store took the end and its answer was lost, and the cloud is away when
/// timber looks again: the end on this computer's copy is waited for and said,
/// and never written twice.
#[test]
fn an_end_found_at_a_second_look_is_said_to_wait_for_the_cloud() {
    let looked = |waits: u32| {
        let it = std::rc::Rc::new(declared());
        let store = &it.world.fakes.drive_store;
        store.set_sync(connected());
        store.fault_recording(
            Recording::End,
            Fault::Unreadable("the answer was lost".into()),
            Times::Once,
        );
        let on = Computer::new();
        on.tries.set(1);
        on.waits.set(waits);
        let held = std::rc::Rc::clone(&it);
        on.at_try.replace(Some(Box::new(move || {
            let store = &held.world.fakes.drive_store;
            let records = store.applies_recorded();
            let Some(ApplyRecord::Begin(begin)) = records.last() else {
                panic!("recorded {records:?}")
            };
            store.place_apply(&ApplyRecord::End {
                end: ApplyEnd {
                    of: begin.of.clone(),
                    start: begin.start.clone(),
                    run: begin.run.clone(),
                    answer: ApplyAnswer::Converged {
                        index: held.second.clone(),
                    },
                    at: APPLIED_AT,
                },
                with: None,
            });
            store.cloud_away("the drive's service did not answer");
        })));
        let back = std::rc::Rc::clone(&it);
        on.at_wait.replace(Some(Box::new(move || {
            if waits > 0 {
                back.world.fakes.drive_store.cloud_back();
            }
        })));
        let went = went(&it, Goes::ByTheRule, &on);
        converged(&went);
        assert!(went.unrecorded.is_none(), "{went:?}");
        assert_eq!(recorded(&it), ["start, try 1", "begin"]);
        went.waiting
    };
    let said = looked(0);
    assert_eq!(said.as_deref(), Some("the drive's service did not answer"));
    // The cloud takes it while timber waits, so nothing is said.
    assert_eq!(looked(1), None);
}

/// The target converged, and the store does not take the end: the answer
/// stands, and says that the end is not recorded.
#[test]
fn an_end_that_the_store_does_not_take_undoes_nothing() {
    let it = declared();
    it.world.fakes.drive_store.fault_recording(
        Recording::End,
        Fault::Unreadable("disk full".into()),
        Times::Once,
    );
    let went = went(&it, Goes::ByTheRule, &Computer::new());
    let Ok(Some(Answered::Applied(applied))) = &went.answer else {
        panic!("answered {went:?}")
    };
    assert_eq!(applied.running.as_ref().unwrap().digest, it.second);
    let Some(SeamError::Unreadable(not)) = &went.unrecorded else {
        panic!("answered {went:?}")
    };
    assert_eq!(not.said.as_deref(), Some("disk full"));
    assert_eq!(recorded(&it), ["start, try 1", "begin"]);
}

// Requirement: The question of an apply comes before its start

#[test]
fn a_no_writes_no_event() {
    let it = declared();
    let mut asked = 0;
    let went = before(
        &it,
        Goes::ByTheRule,
        &Computer::new(),
        &mut |_: &ApplyShown| {
            asked += 1;
            None
        },
    );
    assert_eq!(asked, 1);
    assert!(
        matches!(went.answer, Ok(Some(Answered::Declined(_)))),
        "{went:?}"
    );
    assert_eq!(recorded(&it), Vec::<String>::new());
    unchanged(&it);
}

/// A given start is asked about before its begin: a no leaves it as it is, for
/// the next run of it, and a yes is asked for once.
#[test]
fn a_no_to_a_given_start_writes_no_begin() {
    let it = declared();
    let store = &it.world.fakes.drive_store;
    keyed(
        &it.world,
        &it.target,
        &["CF_PRODUCTION"],
        &["CF_PRODUCTION"],
    );
    let given = start(&it, &id(90), APPLIED_AT);
    store.place_apply(&ApplyRecord::Start(given.clone()));
    let mut asked = 0;
    let no = before(&it, Goes::Under(&given.id), &Computer::new(), &mut |_| {
        asked += 1;
        None
    });
    assert!(
        matches!(no.answer, Ok(Some(Answered::Declined(_)))),
        "{no:?}"
    );
    let under = no.under.as_ref().expect("the start is named");
    assert_eq!((&under.start, &under.run), (&given.id, &None));
    assert_eq!(recorded(&it), Vec::<String>::new());
    assert!(it.world.fakes.credentials.reads().is_empty());
    assert!(!ops(&it.target).contains(&TargetOp::Current));
    unchanged(&it);

    let yes = before(&it, Goes::Under(&given.id), &Computer::new(), &mut |_| {
        assert_eq!(recorded(&it), Vec::<String>::new());
        asked += 1;
        Some(APPLIED_AT)
    });
    assert_eq!(converged(&yes).start, given.id);
    assert_eq!(asked, 2);
    assert_eq!(recorded(&it), ["begin", "converged with its report"]);
}

/// A move after the yes is asked about, and what was shown first is not put
/// live. No start is out while a person thinks.
#[test]
fn a_move_after_the_yes_is_asked_about_before_any_start() {
    let it = declared();
    it.target.runs_nothing(&cache());
    let mut shown = Vec::new();
    let went = before(&it, Goes::ByTheRule, &Computer::new(), &mut |now| {
        assert_eq!(recorded(&it), Vec::<String>::new());
        if shown.is_empty() {
            promote_to(&it.world, To::Version(Version::new("0.1.0")), AT + 1);
        }
        shown.push(now.version.to_string());
        Some(APPLIED_AT)
    });
    assert_eq!(shown, ["0.2.0", "0.1.0"]);
    assert_eq!(converged(&went).version, "0.1.0");
    assert_eq!(reports_on(&it.world, &it.second), []);
}

#[test]
fn a_refusal_at_a_terminal_asks_nothing_and_is_the_runs_end() {
    let it = declared();
    let policy = &it.world.fakes.policy;
    policy.require(Audience::Channel(stable()), stable_policy("box"));
    let went = before(&it, Goes::ByTheRule, &Computer::new(), &mut |_| {
        panic!("a question was asked")
    });
    assert!(
        matches!(went.answer, Err(SeamError::Refused(_))),
        "{went:?}"
    );
    assert_eq!(
        recorded(&it),
        ["start, try 1", "begin", "refused with its refusal"]
    );
}

// Requirement: An installation that runs its version is only kept up to date

#[test]
fn an_installation_that_runs_its_version_starts_no_run() {
    // Its report, which the registry did not take, is attached byte for byte.
    let it = declared();
    it.world.fakes.store.fault(
        timber_fakes::StoreOp::Attach,
        Fault::Refused("read-only".into()),
        Times::Once,
    );
    let first = went(&it, Goes::ByTheRule, &Computer::new());
    let Ok(Some(Answered::Applied(applied))) = &first.answer else {
        panic!("answered {first:?}")
    };
    assert!(
        applied.report.is_ok() && applied.unattached.is_some(),
        "{applied:?}"
    );
    assert_eq!(reports_on(&it.world, &it.second), []);
    let (held, handed) = (recorded(&it), ops(&it.target).len());
    let kept = went(&it, Goes::ByTheRule, &Computer::at(APPLIED_AT + 60));
    assert!(nothing(&kept).contains("0.2.0"), "{kept:?}");
    let Ok(Some(Answered::Applied(applied))) = &kept.answer else {
        panic!("answered {kept:?}")
    };
    assert!(!applied.applied);
    let reports = it.world.fakes.drive_store.reports_recorded();
    let theirs: Vec<_> = reports.iter().map(|r| r.envelope.clone()).collect();
    assert_eq!(reports_on(&it.world, &it.second), theirs);
    assert_eq!(recorded(&it), held);
    assert!(!ops(&it.target)[handed..].contains(&TargetOp::Apply));

    // A target changed by hand is left as it is: both versions are named, and the
    // command that puts the channel's there again.
    ran_by_hand(&it);
    let handed = ops(&it.target).len();
    let by_hand = went(&it, Goes::ByTheRule, &Computer::at(APPLIED_AT + 120));
    let why = stopped_short(&by_hand, 1);
    assert!(why.contains("0.2.0") && why.contains("0.1.0"), "{why}");
    let command = "`timber apply cache --component lib --again`";
    assert!(why.contains(command), "{why}");
    assert_eq!(recorded(&it), held);
    assert!(!ops(&it.target)[handed..].contains(&TargetOp::Apply));

    // One that does not say what it runs cannot be read, and refused nothing.
    let fault = Fault::Refused("not signed in".into());
    it.target.fault(TargetOp::Current, fault, Times::Once);
    let unread = went(&it, Goes::ByTheRule, &Computer::at(APPLIED_AT + 180));
    stopped_short(&unread, 3);

    // The ask puts the channel's version there again, though its start converged.
    let again = went(&it, Goes::Again, &Computer::at(APPLIED_AT + 240));
    assert_eq!(converged(&again).version, "0.2.0");
    assert_eq!(
        recorded(&it)[held.len()..],
        ["ask", "start, try 1", "begin", "converged with its report"]
    );
}

/// `it`'s policy recorded for `branch` too, by which `cache` follows `beta`.
fn declared_by(it: &Applying, branch: &str) {
    it.world.fakes.drive_store.place_event(StoreEvent {
        name: "v1.Declared".into(),
        args: json!({
            "repository": "acme/app", "branch": branch, "revision": "b0172a",
            "installations": [
                { "component": "lib", "installation": "cache", "channel": "beta" }
            ],
            "channels": [],
        }),
        skippable: false,
    });
    it.world.fakes.drive_store.place_event(StoreEvent {
        name: "v1.Promoted".into(),
        args: json!({
            "repository": "acme/app", "component": "lib", "channel": "beta",
            "index": it.first,
        }),
        skippable: false,
    });
}

/// A run of `cache` that counts by the policy of `bolt/x` alone, at `at`.
fn run_of_the_bolt(it: &Applying, at: u64) -> [ApplyRecord; 2] {
    let start = ApplyStart {
        channel: ChannelName::new("beta"),
        index: it.first.clone(),
        ..start(it, &id(90), at)
    };
    let begin = begin(&start, &id(91), at);
    [ApplyRecord::Start(start), ApplyRecord::Begin(begin)]
}

// Requirement: One run of an installation goes on, whichever branch it runs by

#[test]
fn a_run_by_another_branchs_policy_holds_the_installation() {
    // It began before: no start is written.
    let it = declared();
    let store = &it.world.fakes.drive_store;
    declared_by(&it, "bolt/x");
    for record in run_of_the_bolt(&it, APPLIED_AT) {
        store.place_apply(&record);
    }
    let held = went(&it, Goes::ByTheRule, &Computer::new());
    assert!(nothing(&held).contains(id(91).as_str()), "{held:?}");
    assert_eq!(recorded(&it), Vec::<String>::new());
    // A start that another wrote waits too.
    let given = start(&it, &id(95), APPLIED_AT);
    store.place_apply(&ApplyRecord::Start(given.clone()));
    let waits = went(&it, Goes::Under(&given.id), &Computer::new());
    assert!(nothing(&waits).contains(id(91).as_str()), "{waits:?}");
    assert_eq!(recorded(&it), Vec::<String>::new());
    unchanged(&it);
    // It holds the installation for one hour at most.
    let later = Computer::at(APPLIED_AT + HOUR);
    converged(&went(&it, Goes::ByTheRule, &later));

    // It began just before this run did: the begin is ended, and the target is
    // handed nothing.
    let it = declared();
    let store = &it.world.fakes.drive_store;
    declared_by(&it, "bolt/x");
    for record in run_of_the_bolt(&it, APPLIED_AT) {
        store.place_apply_before(Recording::Begin, &record);
    }
    let second = went(&it, Goes::ByTheRule, &Computer::new());
    assert!(nothing(&second).contains(id(91).as_str()), "{second:?}");
    assert_eq!(recorded(&it), ["start, try 1", "begin", "unreadable"]);
    unchanged(&it);
}

/// The store's newest report names the head while a run of the installation goes
/// on, as where the channel moved away and back: the target is asked nothing.
#[test]
fn an_installation_is_not_kept_up_to_date_beside_a_run() {
    let it = declared();
    converged(&went(&it, Goes::ByTheRule, &Computer::new()));
    let store = &it.world.fakes.drive_store;
    declared_by(&it, "bolt/x");
    for record in run_of_the_bolt(&it, APPLIED_AT + 60) {
        store.place_apply(&record);
    }
    let handed = ops(&it.target).len();
    let kept = went(&it, Goes::ByTheRule, &Computer::at(APPLIED_AT + 120));
    assert!(nothing(&kept).contains(id(91).as_str()), "{kept:?}");
    assert!(matches!(kept.answer, Ok(None)), "{kept:?}");
    assert_eq!(ops(&it.target).len(), handed);
}

/// The policy and the move were recorded under the name that the repository had
/// before: the rule reads them as its own.
#[test]
fn a_renamed_repository_goes_on_deploying() {
    let it = applying();
    let store = &it.world.fakes.drive_store;
    let events = store.apply_events(None).unwrap().events;
    let moves = events.iter().filter(|event| event.name == "v1.Promoted");
    assert!(moves.count() > 0, "the world moved no channel");
    store.renamed_from("acme/old");
    store.place_event(StoreEvent {
        name: "v1.Declared".into(),
        args: json!({
            "repository": "acme/old", "branch": "main", "revision": "4f2a9c1",
            "installations": [
                { "component": "lib", "installation": "cache", "channel": "stable" }
            ],
            "channels": [],
        }),
        skippable: false,
    });
    // The repository's own record names its roots, which the apply hands on.
    let (world, landing) = (&it.world, &it.world.fakes.landing);
    let history = world.history();
    let head = history.head(&world.main).unwrap();
    let landed = timber_core::Landed::check(landing, &world.main, &head).unwrap();
    for name in ["old", "app"] {
        let root = timber_seams::RepositoryName {
            owner: "acme".into(),
            name: name.into(),
        };
        history.record_root(&landed, &root).unwrap();
    }
    converged(&went(&it, Goes::ByTheRule, &Computer::new()));
}

/// `it`'s target running 0.1.0, by no apply of timber's.
fn ran_by_hand(it: &Applying) {
    let running = timber_seams::Running {
        digest: it.first.clone(),
        converged_at: "2026-11-05T10:00:00Z".into(),
        note: None,
    };
    it.target.runs(&cache(), running);
}

/// The target runs the head already, by no report of the store's: the run
/// under the start changes nothing and records the report with its end.
#[test]
fn a_target_that_runs_the_head_with_no_report_ends_converged() {
    let it = declared();
    ran_the_first(&it, "stable", "gate");
    runs_the_head(&it);
    let went = went(&it, Goes::ByTheRule, &Computer::new());
    assert!(went.under.is_some(), "{went:?}");
    assert!(!ops(&it.target).contains(&TargetOp::Apply));
    assert_eq!(
        recorded(&it),
        ["start, try 1", "begin", "converged with its report"]
    );
}

// Requirement: A person asks for a deploy once more

#[test]
fn an_ask_is_written_only_where_a_start_follows_it() {
    let it = declared();
    let policy = &it.world.fakes.policy;
    policy.require(Audience::Channel(stable()), stable_policy("box"));
    went(&it, Goes::ByTheRule, &Computer::new());
    let held = recorded(&it).len();
    let waits = went(&it, Goes::ByTheRule, &Computer::at(APPLIED_AT + 60));
    let why = stopped_short(&waits, 1);
    assert!(
        why.contains("timber apply cache --component lib --again"),
        "{why}"
    );
    assert_eq!(recorded(&it).len(), held);

    policy.require(Audience::Channel(stable()), stable_policy("rebuild"));
    let again = went(&it, Goes::Again, &Computer::at(APPLIED_AT + 120));
    converged(&again);
    assert_eq!(
        recorded(&it)[held..],
        ["ask", "start, try 1", "begin", "converged with its report"]
    );
    let records = it.world.fakes.drive_store.applies_recorded();
    let (ApplyRecord::Again(ask), ApplyRecord::Start(made)) = (&records[held], &records[held + 1])
    else {
        panic!("recorded {records:?}")
    };
    assert_eq!(made.asked.as_ref(), Some(&ask.id));

    // While a start is out there is nothing to ask for.
    let it = declared();
    let store = &it.world.fakes.drive_store;
    store.place_apply(&ApplyRecord::Start(start(&it, &id(90), APPLIED_AT)));
    let out = went(&it, Goes::Again, &Computer::new());
    let by_hand = went(&it, Goes::ByTheRule, &Computer::new());
    // Each says until when the start waits, and how a person runs it now.
    let way = format!("`timber apply cache --component lib --start {}`", id(90));
    for turned_away in [&out, &by_hand] {
        let why = nothing(turned_away);
        assert!(why.contains(&way), "{why}");
        assert!(why.contains(&utc(APPLIED_AT + 15 * 60)), "{why}");
    }
    assert_eq!(recorded(&it), Vec::<String>::new());
    // With no start before it, the rule's own start is what is asked for.
    let it = declared();
    converged(&went(&it, Goes::Again, &Computer::new()));
    assert_eq!(
        recorded(&it),
        ["start, try 1", "begin", "converged with its report"]
    );
}

/// The version was deployed before timber recorded a start, so the store holds
/// its report alone, and the target lost it since: `--again` has no start to
/// name, so it is refused, says what to do and records nothing.
#[test]
fn an_ask_with_no_start_held_is_refused_and_records_nothing() {
    let words = "No deploy of cache is recorded yet. Move its channel, or wait for the next \
                 version.";
    let it = declared();
    applied_over(&it.world, &it.world.fakes.seams(), &ask()).unwrap();
    it.target.runs_nothing(&cache());
    // The plain apply names no command that would be refused.
    let plain = went(&it, Goes::ByTheRule, &Computer::at(APPLIED_AT + 60));
    let why = stopped_short(&plain, 1);
    assert!(why.contains(words) && !why.contains("--again"), "{why}");
    let handed = ops(&it.target).len();
    let refused = went(&it, Goes::Again, &Computer::at(APPLIED_AT + 60));
    let why = stopped_short(&refused, 1);
    assert!(why.contains(words), "{why}");
    assert!(refused.nothing.is_none(), "{refused:?}");
    assert_eq!(recorded(&it), Vec::<String>::new());
    assert_eq!(it.world.fakes.drive_store.refusals_recorded(), []);
    assert_eq!(ops(&it.target).len(), handed);

    // A policy that the store lacks is the answer, with or without an ask.
    let undeclared = went(&applying(), Goes::Again, &Computer::new());
    assert!(stopped_short(&undeclared, 4).contains("next publish"));

    // A run by another branch's policy is at work on it.
    let store = &it.world.fakes.drive_store;
    declared_by(&it, "bolt/x");
    for record in run_of_the_bolt(&it, APPLIED_AT + 60) {
        store.place_apply(&record);
    }
    let held = went(&it, Goes::Again, &Computer::at(APPLIED_AT + 120));
    assert!(nothing(&held).contains(id(91).as_str()), "{held:?}");
}

/// Under a pattern a start alone says which channel is meant, so an ask for one
/// more says what to do in its place: for the default branch, whose policy names
/// no channel, and for a bolt's preview that ran before starts were recorded.
#[test]
fn an_ask_under_a_pattern_with_no_start_held_is_refused() {
    let words = "Name the channel's next version by a move, or start its preview from its bolt.";
    let bolt = bolt();
    let (it, fakes) = (&bolt.it, &bolt.it.world.fakes);
    fakes.drive_store.place_event(StoreEvent {
        name: "v1.Declared".into(),
        args: json!({
            "repository": "acme/app", "branch": "bolt/x", "revision": "b0172a",
            "installations": [
                { "component": "lib", "installation": "preview", "channel": "alpha/*" },
            ],
            "channels": [],
        }),
        skippable: false,
    });
    applied_over(&it.world, &fakes.seams(), &bolt.ask).unwrap();
    it.target.runs_nothing(&bolt.ask.installation);
    let (seams, history) = (fakes.seams(), it.world.history());
    let on = Computer::new();
    let plain = run(&seams, &history, &bolt.ask, Goes::ByTheRule, None, &on);
    let why = stopped_short(&plain, 1);
    assert!(why.contains(words) && !why.contains("--again"), "{why}");
    let handed = ops(&it.target).len();
    let of_main = ApplyAsk {
        branch: it.world.main.clone(),
        ..bolt.ask.clone()
    };
    for asked in [&bolt.ask, &of_main] {
        let (seams, history) = (fakes.seams(), it.world.history());
        let refused = run(&seams, &history, asked, Goes::Again, None, &Computer::new());
        let why = stopped_short(&refused, 1);
        assert!(why.contains(words), "{why}");
    }
    assert_eq!(recorded(it), Vec::<String>::new());
    assert_eq!(ops(&it.target).len(), handed);
}

/// A person ended timber while it wrote the end, so the begin stands alone: the
/// next call, and one with `--again`, says until when the installation is held.
#[test]
fn a_run_left_open_says_until_when_it_holds_the_installation() {
    for goes in [Goes::ByTheRule, Goes::Again] {
        let it = declared();
        let store = &it.world.fakes.drive_store;
        let given = start(&it, &id(90), APPLIED_AT);
        store.place_apply(&ApplyRecord::Start(given.clone()));
        let left = begin(&given, &id(91), APPLIED_AT);
        store.place_apply(&ApplyRecord::Begin(left));
        let next = went(&it, goes, &Computer::at(APPLIED_AT + 60));
        let why = nothing(&next);
        assert!(why.contains(&utc(APPLIED_AT + HOUR)), "{why}");
        // A start that has a run takes no other.
        assert!(!why.contains("--start"), "{why}");
        assert_eq!(recorded(&it), Vec::<String>::new());
    }
}

/// A bolt's preview runs under a start by the bolt's policy, and goes to the
/// target that `main`'s policy names. `main`'s own installation takes no start
/// from a bolt, whether a computer makes it or it was given.
#[test]
fn a_bolts_run_goes_to_the_target_that_mains_policy_names() {
    let bolt = bolt();
    let (it, fakes) = (&bolt.it, &bolt.it.world.fakes);
    fakes.drive_store.place_event(StoreEvent {
        name: "v1.Declared".into(),
        args: json!({
            "repository": "acme/app", "branch": "bolt/x", "revision": "b0172a",
            "installations": [
                { "component": "lib", "installation": "preview", "channel": "alpha/*" },
                { "component": "lib", "installation": "cache", "channel": "alpha/x" },
            ],
            "channels": [],
        }),
        skippable: false,
    });
    let runs = |ask: &ApplyAsk, goes: Goes<'_>| {
        let (seams, history) = (fakes.seams(), it.world.history());
        run(&seams, &history, ask, goes, None, &Computer::new())
    };
    let published = fakes.drive_store.published(None).unwrap();
    let of_the_bolt = published
        .iter()
        .find(|p| p.version.as_str().contains("-bolt."));
    let given = ApplyStart {
        channel: ChannelName::new("alpha/x"),
        index: of_the_bolt.expect("the bolt published").index.clone(),
        ..start(it, &id(90), APPLIED_AT)
    };
    fakes
        .drive_store
        .place_apply(&ApplyRecord::Start(given.clone()));
    let of_main = ApplyAsk {
        installation: cache(),
        ..bolt.ask.clone()
    };
    for goes in [Goes::ByTheRule, Goes::Again] {
        let refused = runs(&of_main, goes);
        assert!(stopped_short(&refused, 1).contains("its own preview"));
    }
    assert_eq!(recorded(it), Vec::<String>::new());

    // The start that the cloud made ends with the refusal, once, so the rule that
    // made it makes no other.
    let refusals = fakes.drive_store.refusals_recorded().len();
    let refused = runs(&of_main, Goes::Under(&given.id));
    let why = stopped_short(&refused, 1);
    assert!(why.contains("its own preview"), "{why}");
    assert_eq!(recorded(it), ["begin", "refused with its refusal"]);
    let under = refused.under.as_ref().expect("the start is named");
    assert_eq!((&under.start, under.run.is_some()), (&given.id, true));
    let recorded_now = fakes.drive_store.refusals_recorded();
    assert_eq!(recorded_now.len(), refusals + 1);
    assert_eq!(recorded_now.last().unwrap().words, why);
    assert_eq!(
        rules_answer(it, "bolt/x", "alpha/x", APPLIED_AT + 5 * HOUR),
        Answer::Nothing(NoStart::RefusedOrAbsent)
    );
    let once_more = runs(&of_main, Goes::Under(&given.id));
    assert!(stopped_short(&once_more, 1).contains("its own preview"));
    assert_eq!(recorded(it), ["begin", "refused with its refusal"]);
    assert!(!ops(&it.target).contains(&TargetOp::Apply));

    converged(&runs(&bolt.ask, Goes::ByTheRule));
    assert!(ops(&it.target).contains(&TargetOp::Apply));
    assert_eq!(ops(&bolt.others), [], "the bolt's target was asked");
}

/// An apply that applies nothing says whether the version is there: a try that
/// waits is unreadable and names when, and an installation that the store's
/// policy does not declare is absent.
#[test]
fn an_apply_that_applies_nothing_says_what_the_installation_waits_for() {
    let it = declared();
    keyed(&it.world, &it.target, &["CF_PRODUCTION"], &[]);
    went(&it, Goes::ByTheRule, &Computer::new());
    let waits = went(&it, Goes::ByTheRule, &Computer::at(APPLIED_AT + 60));
    let why = stopped_short(&waits, 3);
    assert!(why.contains(&utc(APPLIED_AT + 15 * 60)), "{why}");
    let of_the_start = went(&it, Goes::Under(&id(1)), &Computer::at(APPLIED_AT + 60));
    assert!(stopped_short(&of_the_start, 3).contains("--again"));
    // Under a start that is over, with the next one due and not written.
    let due = went(
        &it,
        Goes::Under(&id(1)),
        &Computer::at(APPLIED_AT + 15 * 60),
    );
    assert!(stopped_short(&due, 3).contains("due now"));

    let it = applying();
    let undeclared = went(&it, Goes::ByTheRule, &Computer::new());
    let why = stopped_short(&undeclared, 4);
    assert!(why.contains("next publish"), "{why}");
}

/// The cloud lapsed the start between the host's read of it and the run's begin,
/// which does not count then: the version is not there and no run is at work, so
/// the answer is the rule's own, as it is before a begin.
#[test]
fn a_begin_after_its_starts_lapse_says_what_the_installation_waits_for() {
    let lapsed = |at: u64, of_the_bolt: bool| {
        let it = declared();
        let store = &it.world.fakes.drive_store;
        let given = start(&it, &id(80), APPLIED_AT);
        store.place_apply(&ApplyRecord::Start(given.clone()));
        let lapse = ApplyLapse {
            of: given.of.clone(),
            start: given.id.clone(),
            run: None,
            at,
        };
        store.place_apply_before(Recording::Begin, &ApplyRecord::Lapse(lapse));
        if of_the_bolt {
            declared_by(&it, "bolt/x");
            for record in run_of_the_bolt(&it, at) {
                store.place_apply_before(Recording::Begin, &record);
            }
        }
        let went = went(&it, Goes::Under(&given.id), &Computer::at(at));
        assert_eq!(recorded(&it), ["begin"]);
        unchanged(&it);
        went
    };
    let why = stopped_short(&lapsed(APPLIED_AT + 60, false), 3);
    assert!(why.contains(&utc(APPLIED_AT + 15 * 60)), "{why}");
    assert!(why.contains("--again"), "{why}");
    let why = stopped_short(&lapsed(APPLIED_AT + 15 * 60, false), 3);
    assert!(why.contains("due now"), "{why}");
    // Another branch's run is at work on the installation.
    let held = lapsed(APPLIED_AT + 60, true);
    assert!(nothing(&held).contains(id(91).as_str()), "{held:?}");
    assert!(matches!(held.answer, Ok(None)), "{held:?}");
}

// Requirement: The status shows each installation's newest start

/// The newest start of `cache`, as status shows it.
fn shown(it: &Applying) -> StartShown {
    let (seams, history) = (it.world.fakes.seams(), it.world.history());
    let ask = OverviewAsk {
        branch: it.world.main.clone(),
        component: None,
        revision: None,
        at: APPLIED_AT,
    };
    let answer = overview(&seams, &history, &ask);
    let mut installations = answer.installations.unwrap().installations.into_iter();
    let of_cache = installations.find(|i| i.installation == cache()).unwrap();
    of_cache.start.unwrap().expect("a start is shown")
}

#[track_caller]
fn stopped(shown: &StartShown) -> (&str, &NextTry) {
    match &shown.state {
        StartState::Stopped { answer, next, .. } => (answer, next),
        other => panic!("the start stands {other:?}"),
    }
}

/// What a stopped deploy waits for is the rule's own word: the end of its
/// wait, a new fact, and, once that fact came, nothing.
#[test]
fn the_status_asks_the_rule_what_a_stopped_deploy_waits_for() {
    let it = declared();
    keyed(&it.world, &it.target, &["CF_PRODUCTION"], &[]);
    went(&it, Goes::ByTheRule, &Computer::new());
    let until = NextTry::At(utc(APPLIED_AT + 15 * 60));
    assert_eq!(stopped(&shown(&it)), ("unreadable", &until));
    promote_to(&it.world, To::Version(Version::new("0.1.0")), AT + 1);
    assert_eq!(stopped(&shown(&it)), ("unreadable", &NextTry::Due));

    let it = declared();
    let policy = &it.world.fakes.policy;
    policy.require(Audience::Channel(stable()), stable_policy("box"));
    went(&it, Goes::ByTheRule, &Computer::new());
    assert_eq!(stopped(&shown(&it)), ("refused", &NextTry::Asked));
    policy.require(Audience::Channel(stable()), stable_policy("rebuild"));
    promote_to(&it.world, To::Version(Version::new("0.1.0")), AT + 1);
    assert_eq!(stopped(&shown(&it)), ("refused", &NextTry::Due));
}

/// Each channel of a pattern has starts of its own, and the newest that
/// counts of them all is shown, with its channel.
#[test]
fn the_status_shows_the_newest_start_of_an_installation_that_follows_a_pattern() {
    let it = applying();
    let (lib, pattern) = (ComponentName::new("lib"), of("lib", "alpha/*"));
    let head = it.world.history().head(&it.world.main).unwrap();
    let follows = cache_on(pattern.clone(), Some("fake"));
    it.world.fakes.policy.declares_at(&head, follows);
    let store = &it.world.fakes.drive_store;
    store.declares(&[(&lib, &cache(), &pattern.name)]);
    let repository = store.apply_events(None).unwrap().repository;
    let started = |n: u64, channel: &str| {
        let made = ApplyStart {
            channel: ChannelName::new(channel),
            ..start(&it, &id(n), APPLIED_AT)
        };
        store.place_apply(&ApplyRecord::Start(made.clone()));
        made
    };
    for channel in ["alpha/x", "alpha/y"] {
        store.place_event(StoreEvent {
            name: "v1.Promoted".into(),
            args: json!({
                "repository": repository, "component": "lib", "channel": channel,
                "index": it.second,
            }),
            skippable: false,
        });
    }
    started(90, "alpha/y");
    let newest = started(91, "alpha/x");
    // One of the same version while that one is out does not count.
    started(92, "alpha/y");
    let first = shown(&it);
    assert_eq!(
        (&first.start, &first.channel),
        (&newest.id, &newest.channel)
    );
    assert!(matches!(first.state, StartState::Waits { .. }), "{first:?}");

    store.place_apply(&ApplyRecord::Begin(begin(&newest, &id(93), APPLIED_AT)));
    store.place_apply(&ApplyRecord::End {
        end: ApplyEnd {
            of: newest.of.clone(),
            start: newest.id.clone(),
            run: id(93),
            answer: ApplyAnswer::Refused {
                source: Source::new(Seam::Policy, "policy"),
                words: "no rebuild".into(),
            },
            at: APPLIED_AT,
        },
        with: None,
    });
    let ended = shown(&it);
    assert_eq!(ended.start, newest.id);
    assert_eq!(stopped(&ended), ("refused", &NextTry::Asked));
}
