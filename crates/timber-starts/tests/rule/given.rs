//! The words that a case is written in: each event, held to its published
//! form, and what the rule is asked and answers.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde_json::{json, Value};
use timber_starts::{judge, module, Answer, Event, Judgement, Start, Subject, Why};
use timber_verify::events;

/// An event of a case. `counts` says of a start, a begin, an end, a lapse
/// and an ask whether the rule must count it, and is false for the others.
#[derive(Clone)]
pub struct Given {
    name: &'static str,
    args: Value,
    counts: bool,
    /// The mark of the event's schema, where the caller learned it.
    skippable: Option<bool>,
}

/// One ask of the rule through the module: the JSON text that it is given, as
/// JSON where it is that, and the JSON of its answer.
pub struct Asked {
    pub given: Value,
    pub answer: Value,
}

/// What the module answers to `given`.
fn told(given: &str) -> Value {
    serde_json::from_str(&module::judge(given)).unwrap()
}

/// The module says that `given` does not read, with `words` in its own.
pub fn unreadable(given: &str, words: &str) -> Unreadable {
    let answer = told(given);
    assert_eq!(answer["answer"], "unreadable", "{given}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(message.contains(words), "{message}");
    Unreadable(Asked {
        given: json!(given),
        answer,
    })
}

/// A text that the module cannot read, and its answer.
pub struct Unreadable(Asked);

impl Unreadable {
    pub fn asked(self) -> Vec<Asked> {
        vec![self.0]
    }
}

impl Given {
    /// The event with its schema's mark `x-skippable`.
    pub fn skippable(mut self, skippable: bool) -> Given {
        self.skippable = Some(skippable);
        self
    }

    /// The event as the store holds it.
    fn stored(&self) -> Value {
        let mut stored = json!({ "name": self.name, "args": self.args });
        if let Some(skippable) = self.skippable {
            stored["skippable"] = json!(skippable);
        }
        stored
    }

    /// The same event with the field `key` holding `value`.
    pub fn with(mut self, key: &str, value: Value) -> Given {
        self.args[key] = value;
        self
    }

    /// The event as the rule reads it, once it holds to its published form.
    pub fn event(&self) -> Event {
        if let Err(refused) = events::Event::write(self.name, self.args.clone()) {
            panic!("{} is not as its form asks: {refused:?}", self.name);
        }
        Event::read(self.name, &self.args).unwrap()
    }
}

/// The moment `HH:MM` of the one day that the cases are of.
pub fn time(hour_and_minute: &str) -> String {
    format!("2026-12-07T{hour_and_minute}:00Z")
}

pub fn moment(hour_and_minute: &str) -> Timestamp {
    time(hour_and_minute).parse().unwrap()
}

/// The digest of the version `letter`, one of A to F.
pub fn index(letter: &str) -> String {
    format!("sha256:{}", letter.to_lowercase().repeat(64))
}

fn start_id(n: u32) -> String {
    format!("019b3e2a-0000-7000-8000-{n:012}")
}

fn run_id(n: u32) -> String {
    format!("019b3e2b-0000-7000-8000-{n:012}")
}

pub fn ask_id(n: u32) -> String {
    format!("019b3e2c-0000-7000-8000-{n:012}")
}

/// An installation's entry of a policy, on its channel, run by `runs`.
pub fn entry(installation: &str, channel: &str, runs: Option<Value>) -> Value {
    let mut entry = json!({
        "component": "app",
        "installation": installation,
        "channel": channel,
        "agents": { "policy": "auto", "approvers": [] },
    });
    if let Some(runs) = runs {
        entry["runs"] = runs;
    }
    entry
}

fn policy_of(branch: &str, installations: Vec<Value>, channels: Vec<Value>) -> Given {
    Given {
        name: "v1.Declared",
        args: json!({
            "repository": "acme/app",
            "branch": branch,
            "revision": "9c3e1b7a5d2f4e6a8b0c1d3e5f7a9b2c4d6e8f0a",
            "installations": installations,
            "channels": channels,
            "at": time("09:00"),
        }),
        counts: false,
        skippable: None,
    }
}

/// main's policy of `installations`, each entry whole, with `beta` and
/// `stable` as they are by default.
pub fn policy_with(installations: Vec<Value>) -> Given {
    let channel = |name: &str| json!({ "component": "app", "channel": name, "after": [] });
    policy_of(
        "main",
        installations,
        vec![channel("beta"), channel("stable")],
    )
}

/// main's policy of each installation on its channel.
pub fn policy(installations: &[(&str, &str)]) -> Given {
    policy_with(
        installations
            .iter()
            .map(|(installation, channel)| {
                entry(
                    installation,
                    channel,
                    Some(json!({ "ci": "github-actions" })),
                )
            })
            .collect(),
    )
}

/// A bolt's policy of each installation on its channel.
pub fn policy_of_a_bolt(installations: &[(&str, &str)]) -> Given {
    policy(installations).with("branch", json!("bolt/a"))
}

/// `channel` moves to the version `letter`.
pub fn moves(channel: &str, letter: &str) -> Given {
    Given {
        name: "v1.Promoted",
        args: json!({
            "repository": "acme/app",
            "component": "app",
            "channel": channel,
            "index": index(letter),
            "digest": index("F"),
            "predecessor": null,
            "envelope": "e30=",
        }),
        counts: false,
        skippable: None,
    }
}

pub fn closes(channel: &str) -> Given {
    Given {
        name: "v1.ChannelClosed",
        args: json!({
            "repository": "acme/app",
            "component": "app",
            "channel": channel,
            "branch": "bolt/a",
            "at": time("10:12"),
        }),
        counts: false,
        skippable: None,
    }
}

/// `installation` reports, on `channel`, that it runs `letter`.
pub fn reports_on(installation: &str, channel: &str, letter: &str) -> Given {
    Given {
        name: "v1.Reported",
        args: json!({
            "repository": "acme/app",
            "component": "app",
            "installation": installation,
            "channel": channel,
            "index": index(letter),
            "digest": index("F"),
            "envelope": "e30=",
        }),
        counts: false,
        skippable: None,
    }
}

/// staging reports that it runs `letter`.
pub fn reports(letter: &str) -> Given {
    reports_on("staging", "beta", letter)
}

/// staging's start `n` on `beta` of `letter` at try `try_`, made at `at`,
/// its wait ending at `until`. It replaces none and carries no ask.
pub fn start(n: u32, letter: &str, try_: u32, at: &str, until: &str) -> Given {
    Given {
        name: "v1.ApplyStarted",
        args: json!({
            "id": start_id(n),
            "repository": "acme/app",
            "component": "app",
            "installation": "staging",
            "channel": "beta",
            "index": index(letter),
            "try": try_,
            "wait_until": time(until),
            "at": time(at),
            "by": "cloud",
            "replaces": null,
            "asked": null,
        }),
        counts: true,
        skippable: None,
    }
}

impl Given {
    /// The start, in place of the start `n`.
    pub fn replacing(self, n: u32) -> Given {
        self.with("replaces", json!(start_id(n)))
    }

    /// The start, carrying the ask `n`.
    pub fn asked(self, n: u32) -> Given {
        self.with("asked", json!(ask_id(n)))
    }
}

fn of_a_start(name: &'static str, n: u32, more: Value) -> Given {
    let mut args = json!({
        "repository": "acme/app",
        "component": "app",
        "installation": "staging",
        "start": start_id(n),
        "at": time("10:01"),
    });
    for (key, value) in more.as_object().unwrap() {
        args[key] = value.clone();
    }
    Given {
        name,
        args,
        counts: true,
        skippable: None,
    }
}

/// The begin of the run `run` under the start `n`.
pub fn begin(run: u32, n: u32) -> Given {
    of_a_start("v1.ApplyJobStarted", n, json!({ "run": run_id(run) }))
}

/// The run `run` under the start `n` ends converged on `letter`.
pub fn converged(run: u32, n: u32, letter: &str) -> Given {
    let answer = json!({ "type": "converged", "index": index(letter) });
    of_a_start(
        "v1.ApplyFinished",
        n,
        json!({ "run": run_id(run), "answer": answer }),
    )
}

/// The run `run` under the start `n` ends `answer`: refused, unreadable or
/// absent.
pub fn ends(run: u32, n: u32, answer: &str) -> Given {
    let answer = json!({
        "type": answer,
        "source": { "seam": "target", "profile": "cloudflare_workers" },
        "words": "the target's own words",
    });
    of_a_start(
        "v1.ApplyFinished",
        n,
        json!({ "run": run_id(run), "answer": answer }),
    )
}

/// The start `n` lapses, with the run whose begin counts or none.
pub fn lapses(n: u32, run: Option<u32>) -> Given {
    of_a_start("v1.ApplyTimedOut", n, json!({ "run": run.map(run_id) }))
}

/// A member's ask `ask` to try the start `n` again.
pub fn ask(ask: u32, n: u32) -> Given {
    of_a_start(
        "v1.ApplyRetryRequested",
        n,
        json!({ "id": ask_id(ask), "member": "mbr-1" }),
    )
}

/// The event, which must not count.
pub fn void(given: Given) -> Given {
    Given {
        counts: false,
        ..given
    }
}

/// An example of an event that holds no fact of the rule.
pub fn no_fact(name: &'static str, args: Value) -> Given {
    Given {
        name,
        args,
        counts: false,
        skippable: None,
    }
}

/// An event of a later version of the store, which the crate does not know.
pub fn unknown() -> Given {
    no_fact("v2.ApplyHeld", json!({ "repository": "acme/app" }))
}

/// What the rule must answer.
pub enum Want {
    Nothing(Why),
    Start(Start),
}

/// A start of `letter` at `try_` whose wait ends at `until`.
pub fn starts(letter: &str, try_: u64, until: &str) -> Want {
    Want::Start(Start {
        index: index(letter),
        try_,
        wait_until: moment(until),
        replaces: None,
        asked: None,
    })
}

impl Want {
    pub fn replacing(self, n: u32) -> Want {
        match self {
            Want::Start(start) => Want::Start(Start {
                replaces: Some(start_id(n)),
                ..start
            }),
            nothing => nothing,
        }
    }

    pub fn carrying(self, ask: u32) -> Want {
        match self {
            Want::Start(start) => Want::Start(Start {
                asked: Some(ask_id(ask)),
                ..start
            }),
            nothing => nothing,
        }
    }
}

pub fn nothing(why: Why) -> Want {
    Want::Nothing(why)
}

pub fn waits(until: &str) -> Want {
    nothing(Why::Waits {
        until: moment(until),
    })
}

/// A case: events in the store's order, and what the rule answers.
pub struct Case {
    subject: Subject,
    events: Vec<Given>,
    taken: BTreeMap<String, Timestamp>,
    asked: Vec<Asked>,
}

/// The case of `events`, asked of staging on `beta`. It holds that each
/// start, begin, end, lapse and ask counts, but for the void ones.
pub fn given<const N: usize>(events: [Given; N]) -> Case {
    Case {
        subject: Subject {
            repository: "acme/app".into(),
            branch: "main".into(),
            component: "app".into(),
            installation: "staging".into(),
            channel: "beta".into(),
        },
        events: events.into(),
        taken: BTreeMap::new(),
        asked: Vec::new(),
    }
}

impl Case {
    /// The case with `more` after its events.
    pub fn then<const N: usize>(mut self, more: [Given; N]) -> Case {
        self.events.extend(more);
        self
    }

    /// The store took the begin of the run `run` at `at`.
    pub fn taken(mut self, run: u32, at: &str) -> Case {
        self.taken.insert(run_id(run), moment(at));
        self
    }

    /// The case asked of another installation and channel. What counts is
    /// then judged for that one.
    pub fn of(mut self, installation: &str, channel: &str) -> Case {
        self.subject.installation = installation.into();
        self.subject.channel = channel.into();
        self
    }

    fn judged(&self, at: &str) -> Judgement {
        let events: Vec<Event> = self.events.iter().map(Given::event).collect();
        judge(&self.subject, &events, &self.taken, moment(at))
    }

    /// At `at`, the rule answers `want`, and counts what the case says.
    pub fn at(mut self, at: &str, want: Want) -> Case {
        let judged = self.judged(at);
        let want = match want {
            Want::Nothing(why) => Answer::Nothing(why),
            Want::Start(start) => Answer::Start(start),
        };
        assert_eq!(judged.answer, want, "the answer at {at}");
        let counts: Vec<bool> = self.events.iter().map(|given| given.counts).collect();
        assert_eq!(judged.counts, counts, "which events count");
        self.ask(at);
        self
    }

    /// Every ask of the case through the module, with its answer.
    pub fn asked(self) -> Vec<Asked> {
        self.asked
    }

    /// Asks the module at `at`, and gives its answer.
    fn ask(&mut self, at: &str) -> Value {
        let taken: BTreeMap<&str, String> = self
            .taken
            .iter()
            .map(|(run, taken)| (run.as_str(), taken.to_string()))
            .collect();
        let given = json!({
            "subject": {
                "repository": self.subject.repository,
                "branch": self.subject.branch,
                "component": self.subject.component,
                "installation": self.subject.installation,
                "channel": self.subject.channel,
            },
            "events": self.events.iter().map(Given::stored).collect::<Vec<_>>(),
            "taken": taken,
            "now": time(at),
        });
        let answer = told(&given.to_string());
        assert_eq!(answer["answer"], "ok", "{answer}");
        let value = answer["value"].clone();
        self.asked.push(Asked { given, answer });
        value
    }

    /// At `at`, the module stops just before the event `event`, counted from
    /// 0, names it `name`, and makes no start.
    pub fn stops(mut self, at: &str, event: usize, name: &str) -> Case {
        let value = self.ask(at);
        assert_eq!(value["stopped"]["event"], json!(event));
        assert_eq!(value["stopped"]["name"], json!(name));
        assert_eq!(value["start"], Value::Null);
        assert_eq!(value["nothing"], Value::Null);
        let counts: Vec<bool> = self.events[..event]
            .iter()
            .map(|given| given.counts)
            .collect();
        assert_eq!(value["counts"], json!(counts), "which events count");
        self
    }

    /// At `at`, the module leaves out the event `event`, counted from 0, names
    /// it `name`, and answers the start `want`.
    pub fn leaves_out(mut self, at: &str, event: usize, name: &str, want: Want) -> Case {
        let value = self.ask(at);
        assert_eq!(value["left_out"], json!([{ "event": event, "name": name }]));
        assert_eq!(value["stopped"], Value::Null);
        let Want::Start(start) = want else {
            panic!("the case names a start");
        };
        assert_eq!(value["start"]["index"], json!(start.index));
        assert_eq!(value["start"]["try"], json!(start.try_));
        assert_eq!(
            value["start"]["wait_until"],
            json!(start.wait_until.to_string())
        );
        assert_eq!(value["counts"].as_array().unwrap().len(), self.events.len());
        self
    }

    /// The newest start that counts is `n`, and is out until `lapses`.
    pub fn out(self, n: u32, lapses: &str) -> Case {
        let newest = self.judged("10:00").newest.expect("a start that counts");
        assert_eq!(newest.id, start_id(n), "the newest start");
        assert_eq!(newest.lapses(), Some(moment(lapses)), "when it lapses");
        self
    }
}
