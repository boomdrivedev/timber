//! What the drive store keeps of when an installation's apply starts and of
//! how each run of it went: a start, a run's begin and its end, a start's
//! lapse and a person's ask
//! (timber-records-each-apply-start-in-its-own-store,
//! each-run-of-an-apply-records-its-begin-and-its-end-under-its-start). None
//! of them says that it counts: timber's rule of when alone says that, from
//! every event before it in the store's one order
//! (a-start-counts-only-where-timbers-rule-makes-it).

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    ActRefused, ChannelName, ComponentName, Digest, InstallationName, InstallationReport, Read,
    SeamError, Source,
};

/// The id of a start, a run or an ask: a UUID version 7, hyphenated and in
/// lower case, which its writer makes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct ActId(String);

impl ActId {
    /// `text` as an id, or the words why it is none.
    pub fn parse(text: &str) -> Result<ActId, String> {
        let bytes = text.as_bytes();
        let written = bytes.len() == 36
            && bytes.iter().enumerate().all(|(at, byte)| match at {
                8 | 13 | 18 | 23 => *byte == b'-',
                14 => *byte == b'7',
                19 => matches!(byte, b'8' | b'9' | b'a' | b'b'),
                _ => matches!(byte, b'0'..=b'9' | b'a'..=b'f'),
            });
        if written {
            return Ok(ActId(text.to_owned()));
        }
        Err(
            "an id is a UUID version 7, hyphenated and in lower case, as \
             019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90"
                .into(),
        )
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ActId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::str::FromStr for ActId {
    type Err = String;

    fn from_str(text: &str) -> Result<ActId, String> {
        ActId::parse(text)
    }
}

impl<'de> Deserialize<'de> for ActId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<ActId, D::Error> {
        let text = String::deserialize(deserializer)?;
        ActId::parse(&text).map_err(serde::de::Error::custom)
    }
}

/// The installation that an event of an apply is of, with its component.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AppliedTo {
    pub component: ComponentName,
    pub installation: InstallationName,
}

impl fmt::Display for AppliedTo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of {}", self.installation, self.component)
    }
}

/// A start that timber's command line made by the rule of when: each field
/// that the rule decides, its id and its moment. Each moment is in seconds
/// since the Unix epoch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyStart {
    #[serde(flatten)]
    pub of: AppliedTo,
    pub id: ActId,
    pub channel: ChannelName,
    pub index: Digest,
    #[serde(rename = "try")]
    pub try_: u64,
    pub wait_until: u64,
    pub replaces: Option<ActId>,
    pub asked: Option<ActId>,
    pub at: u64,
}

/// A run's begin under a start, recorded before the run changes anything.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyBegin {
    #[serde(flatten)]
    pub of: AppliedTo,
    pub start: ActId,
    pub run: ActId,
    pub at: u64,
}

/// A run's end under its start, with timber's answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyEnd {
    #[serde(flatten)]
    pub of: AppliedTo,
    pub start: ActId,
    pub run: ActId,
    pub answer: ApplyAnswer,
    pub at: u64,
}

/// How a run ended: the index that it put live, or the source that stopped
/// it with that source's words, each of the three answers apart
/// (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ApplyAnswer {
    Converged { index: Digest },
    Refused { source: Source, words: String },
    Unreadable { source: Source, words: String },
    Absent { source: Source, words: String },
}

impl ApplyAnswer {
    /// The end of a run that `not` stopped.
    pub fn stopped(not: &SeamError) -> ApplyAnswer {
        let words = not.to_string();
        match not {
            SeamError::Refused(r) => ApplyAnswer::Refused {
                source: r.source.clone(),
                words,
            },
            SeamError::Unreadable(u) => ApplyAnswer::Unreadable {
                source: u.source.clone(),
                words,
            },
            SeamError::Absent(a) => ApplyAnswer::Absent {
                source: a.source.clone(),
                words,
            },
        }
    }
}

/// What a run's end is held with, both or neither: the report of a run that
/// converged, or the refusal of one that was refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndsWith {
    Report(InstallationReport),
    Refusal(ActRefused),
}

/// A start's lapse, which only a drive with no cloud has a computer write
/// (one-apply-of-an-installation-runs-at-a-time).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyLapse {
    #[serde(flatten)]
    pub of: AppliedTo,
    pub start: ActId,
    /// The run whose begin counts, none where none began.
    pub run: Option<ActId>,
    pub at: u64,
}

/// A person's ask, at a computer, for a deploy once more: the start that
/// lapsed or ended, and the ask's own id, which is the `start` too where no
/// start of the installation is held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyAgain {
    #[serde(flatten)]
    pub of: AppliedTo,
    pub id: ActId,
    pub start: ActId,
    pub at: u64,
}

/// What the drive store records of when an apply starts and how it went.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum ApplyRecord {
    Start(ApplyStart),
    Begin(ApplyBegin),
    End {
        end: ApplyEnd,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        with: Option<Box<EndsWith>>,
    },
    Lapse(ApplyLapse),
    Again(ApplyAgain),
}

impl ApplyRecord {
    /// The installation that it is of.
    pub fn of(&self) -> &AppliedTo {
        match self {
            ApplyRecord::Start(start) => &start.of,
            ApplyRecord::Begin(begin) => &begin.of,
            ApplyRecord::End { end, .. } => &end.of,
            ApplyRecord::Lapse(lapse) => &lapse.of,
            ApplyRecord::Again(ask) => &ask.of,
        }
    }

    /// What it is, as an answer names what could not be recorded.
    pub fn what(&self) -> String {
        match self {
            ApplyRecord::Start(start) => format!("the start {}", start.id),
            ApplyRecord::Begin(begin) => format!("the begin of the run {}", begin.run),
            ApplyRecord::End { end, .. } => format!("the end of the run {}", end.run),
            ApplyRecord::Lapse(lapse) => format!("the lapse of the start {}", lapse.start),
            ApplyRecord::Again(ask) => format!("the ask {}", ask.id),
        }
    }
}

/// Where a recorded event stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stood {
    /// In the store's one order: the cloud took it, or the store has none.
    Held,
    /// On this computer's copy, waiting for the cloud, in the sync's words.
    Waits(String),
}

/// An event of the store as the store holds it, its name and its arguments,
/// which timber's rule of when reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreEvent {
    /// Its name, `v<N>.<Name>`.
    pub name: String,
    pub args: Value,
    /// Whether its schema lets a reader that does not know it pass over it
    /// (each-event-is-critical-unless-its-schema-marks-it-skippable). One
    /// whose schema the drive store does not hold is not.
    #[serde(default)]
    pub skippable: bool,
}

/// The events that timber's rule of when reads, in the store's one order,
/// those that wait for the cloud last, and how they were read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyEvents {
    /// The repository that the drive store records under, as its events
    /// name it.
    pub repository: String,
    /// The names that the repository had before, oldest first, under which its
    /// older events stand.
    #[serde(default)]
    pub before: Vec<String>,
    pub events: Vec<StoreEvent>,
    pub read: Read,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{round_trip, Seam};

    #[test]
    fn an_id_is_a_uuid_version_7_hyphenated_and_in_lower_case() {
        let id = "019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90";
        assert_eq!(ActId::parse(id).unwrap().as_str(), id);
        for wrong in [
            "",
            "latest",
            "019B2F1E-7C40-7A11-9E2D-3B5F6A7C8D90",
            "019b2f1e-7c40-4a11-9e2d-3b5f6a7c8d90",
            "019b2f1e-7c40-7a11-1e2d-3b5f6a7c8d90",
            "019b2f1e7c407a119e2d3b5f6a7c8d90",
            "019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d9g",
        ] {
            assert!(ActId::parse(wrong).is_err(), "{wrong}");
        }
    }

    /// Each record crosses the serving process's socket whole, an end with
    /// what it is held with.
    #[test]
    fn each_record_of_an_apply_reads_back_from_its_json() {
        let id = |last: char| ActId::parse(&format!("019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d9{last}"));
        let (start, run, ask) = (id('0').unwrap(), id('1').unwrap(), id('2').unwrap());
        let of = AppliedTo {
            component: ComponentName::new("site"),
            installation: InstallationName::new("live"),
        };
        let source = Source::new(Seam::Policy, "policy file");
        round_trip(ApplyRecord::Start(ApplyStart {
            of: of.clone(),
            id: start.clone(),
            channel: ChannelName::new("beta"),
            index: Digest::of(b"0.4.0"),
            try_: 2,
            wait_until: 1_793_001_800,
            replaces: Some(run.clone()),
            asked: None,
            at: 1_793_000_000,
        }));
        round_trip(ApplyRecord::Begin(ApplyBegin {
            of: of.clone(),
            start: start.clone(),
            run: run.clone(),
            at: 1_793_000_001,
        }));
        round_trip(ApplyRecord::Lapse(ApplyLapse {
            of: of.clone(),
            start: start.clone(),
            run: None,
            at: 1_793_000_900,
        }));
        round_trip(ApplyRecord::Again(ApplyAgain {
            of: of.clone(),
            id: ask,
            start: start.clone(),
            at: 1_793_000_900,
        }));
        let refused = SeamError::refused(&source, crate::Why::Said, Some("not today".into()));
        round_trip(ApplyRecord::End {
            end: ApplyEnd {
                of,
                start,
                run,
                answer: ApplyAnswer::stopped(&refused),
                at: 1_793_000_100,
            },
            with: Some(Box::new(EndsWith::Refusal(ActRefused {
                act: crate::Act::Apply,
                branch: None,
                revision: None,
                component: None,
                version: None,
                channel: None,
                installation: None,
                index: None,
                source,
                words: "not today".into(),
                at: 1_793_000_100,
            }))),
        });
    }
}
