//! The events of timber's store as the rule reads them: of each, the fields
//! that decide something, and no other. An event comes as the store holds
//! it, its name and its arguments in JSON, so a host, the cloud and the page
//! hand over the same text, and the crate takes no generated type of the
//! store. The tests hold each event that they read to its published form.

use std::fmt;

use jiff::Timestamp;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

/// An event of timber's store.
#[derive(Clone, Debug)]
pub enum Event {
    /// A policy that a landing declares.
    Declared(Declared),
    /// A channel's move.
    Promoted(Promoted),
    /// A channel's close.
    ChannelClosed(ChannelClosed),
    /// What an installation runs.
    Reported(Reported),
    /// A start.
    ApplyStarted(ApplyStarted),
    /// A run's begin.
    ApplyJobStarted(ApplyJobStarted),
    /// A run's end.
    ApplyFinished(ApplyFinished),
    /// A start's lapse.
    ApplyTimedOut(ApplyTimedOut),
    /// A person's ask to try again.
    ApplyRetryRequested(ApplyRetryRequested),
    /// An event that holds no fact of the rule.
    Other,
}

/// An event that the rule cannot read: one of a name that this version of
/// the crate does not know, or one whose arguments lack what its name
/// promises. The rule passes over neither, since a reader that does would
/// count other starts than the next one. What the caller does at an unknown
/// one is in the crate's own words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// The event's name.
    pub name: String,
    /// Whether the crate does not know the name. Such an event alone may be
    /// left out, where its schema marks it skippable.
    pub unknown: bool,
    /// Why it does not read.
    pub words: String,
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.name, self.words)
    }
}

impl std::error::Error for Unread {}

impl Event {
    /// The event of `name`, `v<N>.<Name>`, from its arguments.
    pub fn read(name: &str, args: &Value) -> Result<Event, Unread> {
        match name {
            "v1.Declared" => typed(name, args).map(Event::Declared),
            "v1.Promoted" => typed(name, args).map(Event::Promoted),
            "v1.ChannelClosed" => typed(name, args).map(Event::ChannelClosed),
            "v1.Reported" => typed(name, args).map(Event::Reported),
            "v1.ApplyStarted" => typed(name, args).map(Event::ApplyStarted),
            "v1.ApplyJobStarted" => typed(name, args).map(Event::ApplyJobStarted),
            "v1.ApplyFinished" => typed(name, args).map(Event::ApplyFinished),
            "v1.ApplyTimedOut" => typed(name, args).map(Event::ApplyTimedOut),
            "v1.ApplyRetryRequested" => typed(name, args).map(Event::ApplyRetryRequested),
            "v1.PolicyLanded"
            | "v1.PolicySigned"
            | "v1.Published"
            | "v1.Refused"
            | "v1.RunCarried"
            | "v1.SignedPolicyOffered" => Ok(Event::Other),
            _ => Err(Unread {
                name: name.to_owned(),
                unknown: true,
                words: "this version of timber's rule does not know the event".to_owned(),
            }),
        }
    }
}

fn typed<T: DeserializeOwned>(name: &str, args: &Value) -> Result<T, Unread> {
    T::deserialize(args).map_err(|error| Unread {
        name: name.to_owned(),
        unknown: false,
        words: error.to_string(),
    })
}

pub(crate) fn moment<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Timestamp, D::Error> {
    String::deserialize(deserializer)?
        .parse()
        .map_err(D::Error::custom)
}

/// `v1.Declared`.
#[derive(Clone, Debug, Deserialize)]
pub struct Declared {
    pub repository: String,
    /// The branch that landed the policy.
    pub branch: String,
    pub installations: Vec<InstallationEntry>,
    pub channels: Vec<ChannelEntry>,
}

/// An installation's entry in a policy, whole: two entries are equal where
/// nothing of the installation changed.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct InstallationEntry {
    pub component: String,
    pub installation: String,
    /// The channel that it follows, or a pattern such as `alpha/*`.
    pub channel: String,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

/// A channel's entry in a policy, whole, as an installation's is.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ChannelEntry {
    pub component: String,
    /// The channel, or a pattern such as `alpha/*`.
    pub channel: String,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

/// `v1.Promoted`.
#[derive(Clone, Debug, Deserialize)]
pub struct Promoted {
    pub repository: String,
    pub component: String,
    pub channel: String,
    pub index: String,
}

/// `v1.ChannelClosed`.
#[derive(Clone, Debug, Deserialize)]
pub struct ChannelClosed {
    pub repository: String,
    pub component: String,
    pub channel: String,
}

/// `v1.Reported`.
#[derive(Clone, Debug, Deserialize)]
pub struct Reported {
    pub repository: String,
    pub component: String,
    pub installation: String,
    pub channel: String,
    pub index: String,
}

/// `v1.ApplyStarted`.
#[derive(Clone, Debug, Deserialize)]
pub struct ApplyStarted {
    pub id: String,
    pub repository: String,
    pub component: String,
    pub installation: String,
    pub channel: String,
    pub index: String,
    #[serde(rename = "try")]
    pub try_: u64,
    #[serde(deserialize_with = "moment")]
    pub wait_until: Timestamp,
    #[serde(deserialize_with = "moment")]
    pub at: Timestamp,
    #[serde(deserialize_with = "Option::deserialize")]
    pub replaces: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub asked: Option<String>,
}

/// `v1.ApplyJobStarted`. Its `at` is the run's own clock, which decides
/// nothing.
#[derive(Clone, Debug, Deserialize)]
pub struct ApplyJobStarted {
    pub repository: String,
    pub component: String,
    pub installation: String,
    pub start: String,
    pub run: String,
}

/// `v1.ApplyFinished`.
#[derive(Clone, Debug, Deserialize)]
pub struct ApplyFinished {
    pub repository: String,
    pub component: String,
    pub installation: String,
    pub start: String,
    pub run: String,
    pub answer: Answered,
}

/// timber's answer of a run.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Answered {
    /// The installation runs the index.
    Converged { index: String },
    /// The apply was refused, in its source's words.
    Refused { words: String },
    /// A source could not be read, in its words.
    Unreadable { words: String },
    /// A source lacks what the apply needs, in its words.
    Absent { words: String },
}

/// `v1.ApplyTimedOut`.
#[derive(Clone, Debug, Deserialize)]
pub struct ApplyTimedOut {
    pub repository: String,
    pub component: String,
    pub installation: String,
    pub start: String,
    /// The run whose begin counts, or none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub run: Option<String>,
}

/// `v1.ApplyRetryRequested`.
#[derive(Clone, Debug, Deserialize)]
pub struct ApplyRetryRequested {
    pub repository: String,
    pub component: String,
    pub installation: String,
    pub start: String,
    pub id: String,
}
