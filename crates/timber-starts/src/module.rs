//! The WebAssembly module's one call as plain Rust, so the crate's native
//! tests run it: [`judge`] takes all that the rule reads as one JSON text and
//! answers JSON text, in the form of timber's other answers. Its caller gives
//! the time, and it reads no clock, no file and no network. `wasm.rs` says
//! what each field holds.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};

use crate::event::{moment, Answered};
use crate::{Answer, Event, Newest, Start, State, Subject, Why};

/// What the module is given.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    subject: Subject,
    events: Vec<Stored>,
    #[serde(deserialize_with = "moments")]
    taken: BTreeMap<String, Timestamp>,
    #[serde(deserialize_with = "now")]
    now: Timestamp,
}

/// An event as the store holds it, with its schema's mark where the caller
/// learned it. An event with no mark is critical.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    name: String,
    args: Value,
    #[serde(default)]
    skippable: bool,
}

fn now<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Timestamp, D::Error> {
    moment(deserializer).map_err(|error| D::Error::custom(format!("`now` is no moment: {error}")))
}

fn moments<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Timestamp>, D::Error> {
    BTreeMap::<String, String>::deserialize(deserializer)?
        .into_iter()
        .map(|(run, taken)| match taken.parse() {
            Ok(taken) => Ok((run, taken)),
            Err(error) => Err(D::Error::custom(format!(
                "`taken` of {run} is no moment: {error}"
            ))),
        })
        .collect()
}

/// The rule's answer to the JSON text `given`, as JSON text.
pub fn judge(given: &str) -> String {
    let answer = match serde_json::from_str(given) {
        Ok(given) => json!({ "answer": "ok", "value": judged(given) }),
        Err(error) => json!({
            "answer": "unreadable",
            "error": { "kind": "unreadable", "message": error.to_string() },
        }),
    };
    answer.to_string()
}

fn judged(given: Given) -> Value {
    let mut events = Vec::new();
    let mut left_out = Vec::new();
    let mut stopped = Value::Null;
    for (place, stored) in given.events.iter().enumerate() {
        match Event::read(&stored.name, &stored.args) {
            Ok(event) => events.push(event),
            // It holds its place, so `counts` stands by the events given.
            Err(unread) if unread.unknown && stored.skippable => {
                left_out.push(json!({ "event": place, "name": unread.name }));
                events.push(Event::Other);
            }
            Err(unread) => {
                stopped = json!({ "event": place, "name": unread.name, "words": unread.words });
                break;
            }
        }
    }
    let judgement = crate::judge(&given.subject, &events, &given.taken, given.now);
    // An answer from the events before one that the rule cannot read starts
    // nothing, and says no reason of the rule's either.
    let (start, nothing) = match &judgement.answer {
        _ if !stopped.is_null() => (Value::Null, Value::Null),
        Answer::Start(start) => (start_json(start), Value::Null),
        Answer::Nothing(why) => (Value::Null, why_json(why)),
    };
    json!({
        "start": start,
        "nothing": nothing,
        "stopped": stopped,
        "newest": judgement.newest.as_ref().map(newest_json),
        "counts": judgement.counts,
        "left_out": left_out,
    })
}

fn start_json(start: &Start) -> Value {
    json!({
        "index": start.index,
        "try": start.try_,
        "wait_until": start.wait_until.to_string(),
        "replaces": start.replaces,
        "asked": start.asked,
    })
}

fn why_json(why: &Why) -> Value {
    match why {
        Why::NotDeclared => json!({ "why": "not-declared" }),
        Why::FollowsAnother { channel } => json!({ "why": "follows-another", "channel": channel }),
        Why::NoVersion => json!({ "why": "no-version" }),
        Why::ChannelClosed => json!({ "why": "channel-closed" }),
        Why::RunsItsVersion => json!({ "why": "runs-its-version" }),
        Why::RunNotBegun => json!({ "why": "run-not-begun" }),
        Why::RunGoesOn => json!({ "why": "run-goes-on" }),
        Why::RefusedOrAbsent => json!({ "why": "refused-or-absent" }),
        Why::Waits { until } => json!({ "why": "waits", "until": until.to_string() }),
    }
}

/// `state` is `out`, `lapsed` or `ended`. `run` is there while a run holds the
/// start, `end` once it ended, and `lapses` while it is out and the caller gave
/// the time that says when.
fn newest_json(newest: &Newest) -> Value {
    let (state, run, end) = match &newest.state {
        State::Out { run } => ("out", run.as_ref(), Value::Null),
        State::Lapsed => ("lapsed", None, Value::Null),
        State::Ended(answered) => ("ended", None, end_json(answered)),
    };
    json!({
        "id": newest.id,
        "channel": newest.channel,
        "index": newest.index,
        "try": newest.try_,
        "wait_until": newest.wait_until.to_string(),
        "state": state,
        "run": run.map(|run| json!({
            "id": run.id,
            "taken": run.taken.map(|taken| taken.to_string()),
        })),
        "end": end,
        "lapses": newest.lapses().map(|lapses| lapses.to_string()),
    })
}

/// A run's end, as `v1.ApplyFinished` writes its `answer`, with no source.
fn end_json(answered: &Answered) -> Value {
    match answered {
        Answered::Converged { index } => json!({ "type": "converged", "index": index }),
        Answered::Refused { words } => json!({ "type": "refused", "words": words }),
        Answered::Unreadable { words } => json!({ "type": "unreadable", "words": words }),
        Answered::Absent { words } => json!({ "type": "absent", "words": words }),
    }
}
