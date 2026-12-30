//! The start under which an apply of the built binary works where nothing on
//! this computer writes one: a CI job's, which the cloud's dispatch names, and
//! a kind's launch's (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start). A test
//! writes it into the drive's store as the cloud does, before the binary runs.

use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use timber_command::profiles::drive_store::drive::client::Client;
use timber_command::profiles::drive_store::drive::open;
use timber_seams::{
    ActId, AppliedTo, ApplyAgain, ApplyRecord, ApplyStart, ChannelName, ComponentName, Digest,
    DriveStore, InstallationName, Stood, StoreEvent,
};

/// The store of `drive`, `local` where it names none, in `state`, a state
/// folder of timber's, bound to the repository at `repo`. It holds the store
/// until it is dropped.
pub fn store(state: &Path, drive: Option<&str>, repo: &Path) -> Client {
    let drive = match drive {
        Some(_) => open::drive(drive, None).unwrap(),
        None => open::local(),
    };
    Client::of(
        state,
        &drive,
        timber_command::bindings::repository_named(repo, Some("origin")),
        &[],
        None,
        None,
        Arc::new(|| panic!("a test's read started a serving process")),
    )
}

fn id() -> ActId {
    ActId::parse(&uuid::Uuid::now_v7().to_string()).unwrap()
}

/// The arguments of the newest event `name` of `events`.
fn newest<'e>(events: &'e [StoreEvent], name: &str, is: impl Fn(&Value) -> bool) -> &'e Value {
    let mut named = events.iter().rev().filter(|event| event.name == name);
    let found = named.find(|event| is(&event.args));
    &found
        .unwrap_or_else(|| panic!("no {name}: {events:?}"))
        .args
}

/// A start of `installation` of `component`, on its channel's version by what
/// `store` holds, written into it; its id. Where the installation had a start
/// before, which must have ended, a person's ask for one more comes first.
pub fn started(store: &dyn DriveStore, component: &str, installation: &str) -> String {
    let of = AppliedTo {
        component: ComponentName::new(component),
        installation: InstallationName::new(installation),
    };
    let events = store.apply_events(Some(&of)).unwrap().events;
    let policy = newest(&events, "v1.Declared", |_| true);
    let installations = policy["installations"].as_array().unwrap();
    let declared = installations
        .iter()
        .find(|i| i["component"] == component && i["installation"] == installation)
        .unwrap_or_else(|| panic!("no {of} in {policy}"));
    let channel = declared["channel"].as_str().unwrap();
    let head = newest(&events, "v1.Promoted", |moved| moved["channel"] == channel);
    let before = events.iter().rev().find(|e| e.name == "v1.ApplyStarted");
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let at = since.as_secs();
    let records = |record: &ApplyRecord| {
        assert_eq!(store.record_apply(record).unwrap(), Stood::Held);
    };
    let asked = before.map(|before| {
        let ask = ApplyAgain {
            of: of.clone(),
            id: id(),
            start: ActId::parse(before.args["id"].as_str().unwrap()).unwrap(),
            at,
        };
        records(&ApplyRecord::Again(ask.clone()));
        ask.id
    });
    let start = ApplyStart {
        id: id(),
        channel: ChannelName::new(channel),
        index: Digest::parse(head["index"].as_str().unwrap()).unwrap(),
        try_: 1,
        wait_until: at + 15 * 60,
        replaces: None,
        asked,
        at,
        of,
    };
    records(&ApplyRecord::Start(start.clone()));
    start.id.to_string()
}
