//! The four answers every seam operation gives: what was asked, or
//! absent, refused or unreadable, each naming the source that answered
//! (absent-refused-and-unreadable-are-three-answers); and how an answer
//! was read, from its source or as this host last read it
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).

use std::fmt;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::printed::without_secrets;
use crate::{
    standing, without_keys, ArtifactMeta, Asker, Branch, BuildId, BuildTask, Cause, ChannelId,
    Check, CheckWanting, ClaimKind, ComponentName, Digest, InstallationId, InstallationName,
    MisnamedClaim, Moved, Outcome, OutputName, PolicyDigests, PromotionPolicy, ProvenAt, Ran,
    RepositoryName, RequiredClaim, Revision, SignerId, SoakTime, Suite, Team,
};

/// What every seam operation answers: what was asked, or [`SeamError`].
pub type SeamResult<T> = Result<T, SeamError>;

/// The profile a refusal the core makes from a seam's own answer names:
/// a trait does not name the profile that implements it, so the core
/// names the one bound.
pub const BOUND: &str = "bound";

/// An answer as a program reads it: `answer` `"ok"` with its `value`, or
/// `error`, one object with no `answer` beside it, which names in `kind`
/// which of the three it is, in `message` the reason for a person and in
/// `next` the commands that help, and holds the reason's own members too
/// (every-tool-prints-an-error-in-one-json-form). Every surface renders
/// this one form.
pub fn answer_json<T: Serialize>(answer: &SeamResult<T>) -> Value {
    let not = match answer {
        Ok(value) => return json!({ "answer": "ok", "value": value }),
        Err(not) => not,
    };
    let members = match not {
        SeamError::Absent(a) => json!(a),
        SeamError::Refused(r) => json!(r),
        SeamError::Unreadable(u) => json!(u),
    };
    let mut error = json!({
        "kind": not.kind(),
        "message": not.message(),
        "next": not.next(),
    });
    if let (Value::Object(error), Value::Object(members)) = (&mut error, members) {
        error.extend(members);
    }
    json!({ "error": error })
}

/// Why an operation did not answer what was asked: absent, refused or
/// unreadable, and never anything else
/// (absent-refused-and-unreadable-are-three-answers).
///
/// It does not implement `std::error::Error`, so no `?` folds it into an
/// error of another kind and loses which of the three it was.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeamError {
    Absent(Absent),
    Refused(Refusal),
    Unreadable(Unreadable),
}

impl SeamError {
    /// `what` is not there.
    pub fn absent(source: &Source, what: impl Into<String>) -> Self {
        SeamError::Absent(Absent {
            source: source.clone(),
            what: source.shows(what.into()),
        })
    }

    /// Refused for `why`, with the source's own words where it gave any.
    pub fn refused(source: &Source, why: Why, said: Option<String>) -> Self {
        SeamError::Refused(Refusal {
            source: source.clone(),
            why,
            said: said.map(|said| source.shows(said)),
            unrecorded: None,
        })
    }

    /// `what` could not be read, with the source's own words where it
    /// gave any.
    pub fn unreadable(source: &Source, what: impl Into<String>, said: Option<String>) -> Self {
        SeamError::Unreadable(Unreadable {
            source: source.clone(),
            what: source.shows(what.into()),
            said: said.map(|said| source.shows(said)),
            ended: None,
            by_the_system: false,
            tried: Tried::Read,
        })
    }

    /// This answer, of a program that ran for `tried`, where it is unreadable.
    pub fn tried(mut self, tried: Tried) -> Self {
        if let SeamError::Unreadable(u) = &mut self {
            u.tried = tried;
        }
        self
    }

    /// This answer, whose program ended as `ended` says, where it could not
    /// be read for that.
    pub fn ended(mut self, ended: Option<Ended>) -> Self {
        if let SeamError::Unreadable(u) = &mut self {
            u.ended = ended;
        }
        self
    }

    /// This answer, whose words are the operating system's and none of a program's,
    /// where it could not be read for that.
    pub fn by_the_system(mut self) -> Self {
        if let SeamError::Unreadable(u) = &mut self {
            u.by_the_system = true;
        }
        self
    }

    /// The seam and profile that answered.
    pub fn source(&self) -> &Source {
        match self {
            SeamError::Absent(a) => &a.source,
            SeamError::Refused(r) => &r.source,
            SeamError::Unreadable(u) => &u.source,
        }
    }

    /// The word that names it for a program, one of timber's three.
    pub fn kind(&self) -> &'static str {
        match self {
            SeamError::Absent(_) => "absent",
            SeamError::Refused(_) => "refused",
            SeamError::Unreadable(_) => "unreadable",
        }
    }

    /// Timber's own reason, with none of the source's words.
    fn reason(&self) -> String {
        match self {
            SeamError::Absent(a) => format!("{} holds no {}", a.source, a.what),
            SeamError::Refused(r) => format!("{} refused: {}", r.source, r.why),
            SeamError::Unreadable(u) => match u.tried {
                Tried::Read => format!("{} could not read {}", u.source, u.what),
                Tried::Install => {
                    format!("{} could not install packages with {}", u.source, u.what)
                }
                Tried::Deploy => format!("{} could not deploy with {}", u.source, u.what),
            },
        }
    }

    /// The reason for a person: timber's own words on one line,
    /// [`printable`](crate::printable) since they can name what came from
    /// outside, then on a new line the
    /// source's words, unchanged, where it gave any, and last, where the
    /// drive store could not record a refusal, a line that says so
    /// (absent-refused-and-unreadable-are-three-answers).
    pub fn message(&self) -> String {
        self.message_under("")
    }

    /// [`message`](SeamError::message), each of timber's own lines after
    /// `indent`; the source's words stand as they came.
    pub fn message_under(&self, indent: &str) -> String {
        let (said, unrecorded) = match self {
            SeamError::Absent(_) => (None, None),
            SeamError::Refused(r) => (r.said.as_deref(), r.unrecorded.as_deref()),
            SeamError::Unreadable(u) => (u.said.as_deref(), None),
        };
        let mut message = format!("{indent}{}", crate::printable(&self.reason()));
        let mut line = |text: &str| {
            if !message.ends_with('\n') {
                message.push('\n');
            }
            message.push_str(text);
        };
        if let Some(said) = said.filter(|said| !said.is_empty()) {
            line(said);
        }
        if let Some(words) = unrecorded {
            line(&format!(
                "{indent}the drive store did not record the refusal: {words}"
            ));
        }
        message
    }

    /// The commands that help, each as a person types it, and none where
    /// timber knows none. `timber policy` shows what the policy declares
    /// and who may sign, and `timber status` where each channel is.
    pub fn next(&self) -> Vec<&'static str> {
        match self {
            SeamError::Absent(a) if a.source == Source::new(Seam::Policy, BOUND) => {
                vec!["timber policy"]
            }
            SeamError::Refused(r) => match r.why {
                Why::NotApprover { .. }
                | Why::NoMember { .. }
                | Why::NoTeamMember { .. }
                | Why::CountsForNoChannel { .. }
                | Why::SignedOther { .. } => vec!["timber policy"],
                Why::ChannelAt { .. }
                | Why::NotHead { .. }
                | Why::NeverHeld { .. }
                | Why::Desired { .. } => vec!["timber status"],
                _ => vec![],
            },
            SeamError::Absent(_) | SeamError::Unreadable(_) => vec![],
        }
    }
}

/// What was asked is not there: a digest not held, a name naming nothing,
/// no identity at hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Absent {
    pub source: Source,
    pub what: String,
}

/// A refusal a seam's contract names, with the refusing source's own
/// words verbatim beside it where it gave any
/// (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    pub source: Source,
    pub why: Why,
    pub said: Option<String>,
    /// The drive store's words where it could not record the refusal, beside
    /// the refusal as it is (timbers-records-are-events-of-its-store-for-each-drive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrecorded: Option<String>,
}

/// What could not be read, with the failing source's own words verbatim
/// where it gave any (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unreadable {
    pub source: Source,
    pub what: String,
    pub said: Option<String>,
    /// How the program ended whose failure this is, for who may be told
    /// that and none of its words. No written form holds it.
    #[serde(skip)]
    pub ended: Option<Ended>,
    /// Whether the words are the operating system's, which could not start the
    /// program, as one that is missing, or not follow it, so that they repeat
    /// nothing that the program was handed. No written form holds it.
    #[serde(skip)]
    pub by_the_system: bool,
    /// What the program ran for, which timber's own words name. The answer is
    /// unreadable for each, since nobody knows then what is there. No written form
    /// holds it.
    #[serde(skip)]
    pub tried: Tried,
}

/// What a program that failed ran for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tried {
    #[default]
    Read,
    /// The packages of a target's program.
    Install,
    /// To put a version there.
    Deploy,
}

/// How a program that failed ended: with an exit code, or by timber at the
/// limit of the time it had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    Code(i32),
    Limit(Duration),
}

/// How an answer was read: from its source, or as this host last read
/// or fetched it because the source did not answer
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Read {
    /// From the source itself.
    Source,
    /// As this host last read or fetched it, at `at`, in seconds since
    /// the Unix epoch and `read_at` in its JSON, because the source did not
    /// answer, for `said`, its own words.
    Kept {
        #[serde(rename = "read_at", with = "utc_text")]
        at: u64,
        said: String,
    },
    /// By git's own copy of a landing's remote, as a person's pull or fetch
    /// left it, where the source did not answer, for `said`, its own words, and
    /// timber's own copy lacks it. git keeps no moment of that read, so `at`,
    /// `merged_at` in its JSON, is the date of the commit asked about. Only
    /// [`Landing::landed`](crate::Landing::landed) answers so.
    Merged {
        #[serde(rename = "merged_at", with = "utc_text")]
        at: u64,
        said: String,
    },
}

impl Read {
    /// Where the source did not answer, the moment that proves how new the
    /// answer is, and the source's own words; none where it did.
    pub fn away(&self) -> Option<(ProvenAt, &str)> {
        match self {
            Read::Source => None,
            Read::Kept { at, said } => Some((ProvenAt::Read(*at), said)),
            Read::Merged { at, said } => Some((ProvenAt::Merged(*at), said)),
        }
    }
}

/// `seconds` since the Unix epoch as an RFC 3339 time in UTC, the civil
/// date from the count of days by the proleptic Gregorian calendar.
pub fn utc(seconds: u64) -> String {
    let (days, of_day) = (seconds / 86_400, seconds % 86_400);
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day / 3_600,
        of_day % 3_600 / 60,
        of_day % 60
    )
}

/// [`utc`] read back: `YYYY-MM-DDTHH:MM:SSZ` as seconds since the Unix
/// epoch; none for text of any other form, a date or a time that is no
/// such day or moment, or one before the epoch.
pub fn utc_seconds(text: &str) -> Option<u64> {
    let bytes = text.as_bytes();
    let form = b"dddd-dd-ddTdd:dd:ddZ";
    if bytes.len() != form.len()
        || !bytes.iter().zip(form).all(|(byte, want)| match want {
            b'd' => byte.is_ascii_digit(),
            _ => byte == want,
        })
    {
        return None;
    }
    let number = |from: usize, to: usize| -> i64 {
        text[from..to]
            .bytes()
            .fold(0, |n, digit| n * 10 + i64::from(digit - b'0'))
    };
    let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
    let (hour, minute, second) = (number(11, 13), number(14, 16), number(17, 19));
    if !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let shifted_year = year - i64::from(month <= 2);
    let era = shifted_year.div_euclid(400);
    let year_of_era = shifted_year.rem_euclid(400);
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + of_year;
    let days = era * 146_097 + of_era - 719_468;
    let seconds = u64::try_from(days * 86_400 + hour * 3_600 + minute * 60 + second).ok()?;
    // A day past its month's end counts on into the next; only a text
    // `utc` writes back the same is one.
    (utc(seconds) == text).then_some(seconds)
}

/// A moment counted in seconds since the Unix epoch, as JSON holds it: text
/// in UTC, as [`utc`] writes it and [`utc_seconds`] reads it, in a field
/// whose name ends in `_at`
/// (a-recorded-time-is-rfc-3339-in-a-field-named-at). What is signed or
/// stored keeps the form it has, and does not name this.
pub mod utc_text {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(seconds: &u64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&super::utc(*seconds))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        let text = String::deserialize(deserializer)?;
        super::utc_seconds(&text)
            .ok_or_else(|| serde::de::Error::custom(format!("`{text}` is no time in UTC")))
    }

    /// The same of a moment that may be none, which is null.
    pub mod option {
        use serde::{Deserialize, Deserializer, Serializer};

        pub fn serialize<S: Serializer>(
            seconds: &Option<u64>,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            match seconds {
                Some(seconds) => super::serialize(seconds, serializer),
                None => serializer.serialize_none(),
            }
        }

        pub fn deserialize<'de, D: Deserializer<'de>>(
            deserializer: D,
        ) -> Result<Option<u64>, D::Error> {
            let text = Option::<String>::deserialize(deserializer)?;
            text.map(|text| {
                super::deserialize(serde::de::IntoDeserializer::into_deserializer(text))
            })
            .transpose()
        }
    }
}

/// The seam and the profile bound to it that answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub seam: Seam,
    pub profile: String,
}

impl Source {
    pub fn new(seam: Seam, profile: impl Into<String>) -> Self {
        Source {
            seam,
            profile: profile.into(),
        }
    }

    /// The repository's history, read through git: `at` the remote that
    /// holds the shared history, or `local` for the repository's own; an
    /// address with no secret that it holds.
    pub fn history(at: impl fmt::Display) -> Self {
        let at = without_secrets(&at.to_string());
        Source::new(Seam::History, format!("git, {at}"))
    }

    /// `words` as an answer of this source shows them. The landing and the
    /// history are read from git's remotes, whose addresses can hold a token
    /// that a person wrote there, and both timber's words and git's name the
    /// address: there each is shown with no secret
    /// (timber-keeps-no-credential). No answer shows a key that timber read
    /// ([`without_keys`]).
    fn shows(&self, words: String) -> String {
        let words = without_keys(words);
        match self.seam {
            Seam::Landing | Seam::History if words.contains("://") => without_secrets(&words),
            _ => words,
        }
    }

    /// The host itself, by the file or directory of its own it read: the
    /// record of the versions it published, or its bindings
    /// (the-host-binds-its-seams-in-one-file).
    pub fn host(path: impl AsRef<Path>) -> Self {
        Source::new(Seam::Host, path.as_ref().display().to_string())
    }
}

/// The eight seams, and beside them the repository's history, which the
/// core reads itself through git, and the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Seam {
    Store,
    Build,
    Landing,
    Signer,
    Policy,
    Projection,
    Target,
    DriveStore,
    /// The trust domain's ledger, beside the eight, which the core reaches
    /// through [`crate::domain::Ledger`]
    /// (each-account-has-one-ledger-of-its-keys-and-its-stores-heads).
    Domain,
    /// No seam: the repository's history, local or shared, whose files,
    /// commits and tags the core reads at a landed revision and where it
    /// claims a version's name
    /// (the-version-is-derived-from-history-after-the-landing,
    /// the-version-is-derived-and-claimed-before-anything-is-packed).
    History,
    /// No seam: the host running timber, whose own record of the versions
    /// it published and whose bindings the core reads
    /// (the-host-binds-its-seams-in-one-file).
    Host,
}

/// Why an ask for checks was not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoAsk {
    /// The landing runs no check when asked.
    NoAct,
    /// The landing signs no result with no remote bound, so none could
    /// count.
    Unsigned,
    /// timber runs in a CI job.
    CiJob,
    /// The landing refused the ask, its words in the refusal's `said`.
    Refused,
}

impl fmt::Display for NoAsk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NoAsk::NoAct => "it runs no check when asked",
            NoAsk::Unsigned => {
                "it signs no result with no remote bound, and only a signed result counts"
            }
            NoAsk::CiJob => {
                "this is a CI job, and a check is asked for from a host: run timber qualify there"
            }
            NoAsk::Refused => "it did not take the ask",
        })
    }
}

/// The refusals the seams answer, each naming what its seam's contract
/// says it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The name is not at the digest it was expected to be at; `at` is
    /// where it is, `None` when it names nothing.
    NameAt { at: Option<Digest> },
    /// The cache entry is at the digest given and has another push moment
    /// than the one given: it was pushed again. `at` is the moment that it
    /// has, `None` where it has none
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    PushedAgain {
        #[serde(rename = "pushed_at", with = "crate::utc_text::option")]
        at: Option<u64>,
    },
    /// The predecessor given is not the head of the channel's chain;
    /// `head` is the claim at the head, `None` when the chain is empty,
    /// and `promotion` the digest of the envelope the append was given
    /// (each-promotion-of-one-act-is-appended-after-its-own-predecessor).
    NotHead {
        head: Option<Digest>,
        promotion: Digest,
    },
    /// The build could not make these outputs.
    Unmade { outputs: Vec<OutputName> },
    /// None of the signers checked made the attestation.
    NoNamedSigner { checked: Vec<SignerId> },
    /// The chain holds these claims all naming one predecessor, `None`
    /// when each is the first of its channel
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    Fork {
        predecessor: Option<Digest>,
        claims: Vec<Digest>,
    },
    /// `branch` has not landed `revision`, so nothing of the repository
    /// is read at it (publish-refuses-a-revision-that-has-not-landed,
    /// the-policy-is-read-from-a-landed-revision).
    NotLanded { branch: Branch, revision: Revision },
    /// `branch` had not landed `revision` as the host's copy of the
    /// landing was last fetched, at `fetched`, in seconds since the Unix
    /// epoch and `fetched_at` in its JSON, because the landing's remote did
    /// not answer; asked again
    /// once it answers, it may have, so nothing of the repository is read
    /// at it now.
    NotLandedAsFetched {
        branch: Branch,
        revision: Revision,
        #[serde(rename = "fetched_at", with = "utc_text")]
        fetched: u64,
    },
    /// The components `first` and `second` declare one name or one
    /// prefix, `what` naming which and its text
    /// (a-version-belongs-to-a-declared-component).
    DeclaredTwice {
        first: ComponentName,
        second: ComponentName,
        what: String,
    },
    /// The component `component` declares `what`, its prefix or its name
    /// and the text, which would enter `space`, a space of the store's
    /// own or another component's, so its names would not be its own
    /// (an-artifacts-name-points-at-its-versions-index).
    Reserved {
        component: ComponentName,
        what: String,
        space: String,
    },
    /// The version's name `name` is held by `other`, not by `revision`,
    /// where it was claimed
    /// (the-version-is-derived-and-claimed-before-anything-is-packed).
    NameHeld {
        name: String,
        revision: Revision,
        other: Revision,
    },
    /// The tag `name`, which a landing leaves its component unchanged
    /// since, names `revision`, and the store holds no version of that
    /// name: the publish at `revision` stopped after its claim. The
    /// landing makes no version, and the name is never claimed again at
    /// another revision
    /// (a-components-paths-hold-every-file-its-release-is-built-from,
    /// a-gate-check-fails-what-it-cannot-read).
    Unpublished { name: String, revision: Revision },
    /// `output` came from `build`, whose outcome, by the build or by
    /// the landing's verdicts naming it, is `outcome`
    /// (every-outputs-outcome-is-read-before-anything-is-offered).
    NotPassed {
        output: OutputName,
        build: BuildId,
        outcome: Outcome,
    },
    /// No verdict of the landing is of the check that makes `output`:
    /// `task` the check the policy names for it, none where it names none,
    /// and `checks` every check the verdicts are of
    /// (publish-offers-only-what-the-verdicts-name-and-moves-nothing,
    /// a-publish-with-verdicts-asks-the-build-seam-for-nothing).
    Unchecked {
        output: OutputName,
        task: Option<BuildTask>,
        checks: Vec<Check>,
    },
    /// `component` declares `output` and names no projection to pack
    /// it.
    NoProjection {
        component: ComponentName,
        output: OutputName,
    },
    /// The store named bytes `answered` whose digest is `expected`
    /// (bytes-are-written-only-under-their-own-digest).
    OtherBytes { expected: Digest, answered: Digest },
    /// `artifact` packed again is other bytes or other metadata than the
    /// index holds: `first` the bytes' digest the index names, `None`
    /// when it names no such artifact, and `now` the digest of the bytes
    /// packed now.
    Differed {
        artifact: ArtifactMeta,
        first: Option<Digest>,
        now: Digest,
    },
    /// The record already holds an entry at `path` with other content.
    KeptOther { path: String },
    /// `checks` were asked for at `revision`, and none of them was taken,
    /// for `because`
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    NotAsked {
        revision: Revision,
        checks: Vec<Check>,
        because: NoAsk,
    },
    /// The repository declares several components, `declared`, and the
    /// question named none of them
    /// (a-version-belongs-to-a-declared-component).
    WhichComponent { declared: Vec<ComponentName> },
    /// No attestation of `kind`, for a verdict of `check`, for a test of
    /// `suite` and for a test or a report of `installation`, counts under
    /// the policy, which lets `signers` make it; for a soak, a report
    /// naming `soak_time`, `ran` the seconds its installation has run the
    /// version or a later one, none where no report started it, as a wait
    /// names them (absent-refused-and-unreadable-are-three-answers, 57,
    /// a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
    /// Each of `installation`, `suite`, `soak_time` and `ran` is left out
    /// of its JSON where none.
    Wanting {
        kind: ClaimKind,
        check: Option<Check>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        installation: Option<InstallationName>,
        signers: Vec<SignerId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        suite: Option<Suite>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        soak_time: Option<SoakTime>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ran: Option<u64>,
    },
    /// `version`, whose tag names `revision`, does not meet every check
    /// that `channel`, with its component, requires: each of `checks`, in
    /// the policy's order, missing or failed
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    ChecksWanting {
        channel: ChannelId,
        version: crate::Version,
        revision: Revision,
        checks: Vec<CheckWanting>,
    },
    /// `channel`, with its component
    /// (a-channel-is-its-component-and-its-name), is at `at`, its
    /// head's version and index, `None` when it is empty, and not where
    /// the promotion expected it
    /// (a-channel-moves-only-from-the-version-it-is-at).
    ChannelAt {
        channel: ChannelId,
        at: Option<Moved>,
    },
    /// `channel` is bound to `promotes_from`, of its component
    /// (a-channel-is-its-component-and-its-name), whose chain never held
    /// the version as the subject of a promotion.
    NeverHeld {
        channel: ChannelId,
        promotes_from: ChannelId,
    },
    /// The policy at `revision` withdraws `version`, for `reason`, so
    /// `channel` does not move to it, whoever moves it, forward or back
    /// (a-withdrawn-version-stays-published-and-no-channel-moves-to-it).
    Withdrawn {
        channel: ChannelId,
        version: crate::Version,
        revision: Revision,
        reason: String,
    },
    /// `asker` asked for `channel` to move, and the channel's counted
    /// policy lets only `approvers` ask (offering-is-never-trusting);
    /// where `asker` is an approver of the landed head's policy alone,
    /// `waits` names the head, whose change of the approvers waits for
    /// one of them to sign it. A refusal that names none writes none
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    NotApprover {
        channel: ChannelId,
        asker: SignerId,
        approvers: Vec<SignerId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        waits: Option<Revision>,
    },
    /// `signer` signed the policy's move of `channel`, and the channel's
    /// policy names only `promoters` as the signers that may sign it
    /// (a-channel-move-is-signed-by-whoever-makes-it,
    /// offering-is-never-trusting).
    NotPromoter {
        channel: ChannelId,
        signer: SignerId,
        promoters: Vec<SignerId>,
    },
    /// `channel` comes after `after`, so the policy's move alone moves
    /// it, on those installations' newest reports, and no person's move
    /// may (an-after-channel-moves-only-to-what-every-environment-last-reported,
    /// a-channel-is-its-component-and-its-name).
    MovesOnReports {
        channel: ChannelId,
        after: Vec<InstallationName>,
    },
    /// The move at the head of `channel`'s chain moves from `names`, none
    /// where it names none, and the claim before it moved the channel to
    /// `should`, none where the move is the chain's first
    /// (a-channel-moves-only-from-the-version-it-is-at).
    MovesFrom {
        channel: ChannelId,
        should: Option<Digest>,
        names: Option<Digest>,
    },
    /// The policy's move of `channel` names `cause`, none where it names
    /// none, which does not fit how the channel moves, its promotion
    /// `policy` and the installations it comes `after`: a publish fits
    /// an auto channel, and reports one an `after` makes; a manual
    /// channel moves only by a person's move
    /// (a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause,
    /// every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
    CauseUnfit {
        channel: ChannelId,
        cause: Option<Cause>,
        policy: PromotionPolicy,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        after: Vec<InstallationName>,
    },
    /// `version`, whose index is `index`, lacks `wanting`, the first
    /// claim in the policy's order that no claim attached to the index
    /// or the artifact satisfies; `checked` the signers it was checked
    /// against (a-layout-holds-only-versions-its-policy-satisfies).
    VersionWanting {
        version: ArtifactMeta,
        index: Digest,
        wanting: RequiredClaim,
        checked: Vec<SignerId>,
    },
    /// `output` came from `build`, whose cache entry the store does not
    /// hold, so a publish of a landing with verdicts has no bytes the
    /// landing's checks built to offer for it
    /// (publish-offers-only-what-the-verdicts-name-and-moves-nothing,
    /// every-outputs-outcome-is-read-before-anything-is-offered,
    /// a-host-pushes-only-the-cache-entries-of-its-own-tasks).
    NotInStore { output: OutputName, build: BuildId },
    /// The store lacks the signed `result` that a landing names for
    /// `check`, or, where `file` is given, the file at that digest that the
    /// result names for it; `again` is the landing's whole command that
    /// makes both again
    /// (absent-refused-and-unreadable-are-three-answers).
    ResultNotStored {
        check: Check,
        result: Digest,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<Digest>,
        again: String,
    },
    /// `landing` says nothing of signed results, and `earlier`, a landing
    /// of the branch before it, does, so an older merge queue made it
    /// (absent-refused-and-unreadable-are-three-answers).
    NoResults {
        landing: Revision,
        earlier: Revision,
    },
    /// `landing` and every landing of the branch before it say nothing of
    /// signed results, and no verdict of it can be read, so an older merge
    /// queue made it
    /// (absent-refused-and-unreadable-are-three-answers).
    OlderSluice { landing: Revision },
    /// `landing` landed in one push with entries after it, whose last, `later`
    /// where the repository holds it, names the results of the whole push
    /// (absent-refused-and-unreadable-are-three-answers).
    LaterEntry {
        landing: Revision,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        later: Option<Revision>,
    },
    /// A target answered `desired` as what `channel` names, with its
    /// component (a-channel-is-its-component-and-its-name), and the
    /// channel's chain has its head at `head`, so the installation is
    /// handed nothing (a-channel-moves-only-from-the-version-it-is-at).
    Desired {
        channel: ChannelId,
        head: Digest,
        desired: Digest,
    },
    /// The repository's history, once under the root `from`, moved to the
    /// root `to`, which the mark at `from` names, so nothing of the
    /// repository's own is read or written at `from`.
    RootMoved {
        from: RepositoryName,
        to: RepositoryName,
    },
    /// `signer`, which the policy lists by no key, signed the policy's
    /// move, and the signer seam tells its signature as made in `ran`,
    /// none where it was made in no run, and not in a run on `branch`, the branch whose landed
    /// head holds the policy
    /// (a-channel-move-is-signed-by-whoever-makes-it,
    /// offering-is-never-trusting).
    MoveRun {
        signer: SignerId,
        branch: Branch,
        ran: Option<Ran>,
    },
    /// `signer`, which the policy lists by a key, signed the policy's move.
    /// A key proves no branch, and the check reads no landing on `branch`
    /// that the move could be held to, as in another repository and on a
    /// drive that follows
    /// (a-layout-counts-a-move-on-the-branch-its-sync-runs-for,
    /// a-machine-that-the-policy-names-vouches-for-the-publishers-ledger).
    LandingUnread { signer: SignerId, branch: Branch },
    /// `artifact`, the first of a version's index found wanting, carries
    /// no provenance of the version's `revision`, which landed on
    /// `branch`, that counts as its build record: made by one of the
    /// channel's promoters, a workflow's in a run on `branch` at that
    /// revision, and of the file that the landing's signed result names,
    /// for `why` (a-channel-move-is-signed-by-whoever-makes-it,
    /// a-channels-policy-says-which-executors-it-trusts,
    /// offering-is-never-trusting).
    BuildRecord {
        artifact: Digest,
        branch: Branch,
        revision: Revision,
        why: Unbuilt,
    },
    /// `signer` signed a person's move in `ran`, a CI job's run, and a
    /// CI job never signs a move that waits on a person
    /// (a-channels-line-narrows-who-asks-and-never-widens-who-signs).
    PersonInRun { signer: SignerId, ran: Ran },
    /// `signer` signed a person's move of `channel`, and the signer seam
    /// tells its signature as made by no member: a person's move counts
    /// only through a member's signature under a root the policy names
    /// (only-the-gate-accepts-or-promotes,
    /// a-yes-that-moves-a-channel-is-the-members-signed-ask).
    NotAMember {
        channel: ChannelId,
        signer: SignerId,
    },
    /// A signed move given to be recorded names `asker` as its asker's
    /// kind, and a signed move recorded is a person's (a-yes-that-moves-a-channel-is-the-members-signed-ask).
    NotAPersonsMove { asker: Asker },
    /// A signed person's move given to be recorded names `cause`, and a
    /// person's move names none: its asker is the member its signature names
    /// (the-asker-of-a-promotion-is-a-signer-the-gate-verified).
    PersonsMoveFilled { cause: Cause },
    /// No member may sign a person's move of `channel`: its policy names
    /// no approver and lets no member claim a promotion
    /// (a-yes-that-moves-a-channel-is-the-members-signed-ask).
    NoMember { channel: ChannelId },
    /// No member may sign a person's move of `channel`: its approvers are
    /// `teams`, teams of the account whose members timber does not read,
    /// so none of their members counts
    /// (a-gate-counts-an-approval-only-from-its-teams).
    NoTeamMember {
        channel: ChannelId,
        teams: Vec<Team>,
    },
    /// A signed policy given to be recorded holds a claim of `kind`, and a
    /// signed policy is of the kind `policy_change`
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    NotAPolicyChange { kind: ClaimKind },
    /// A signed policy names `names` at `revision`, and the policy and its
    /// roots at that revision are `is`
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    SignedOther {
        revision: Revision,
        names: PolicyDigests,
        is: PolicyDigests,
    },
    /// `signer`'s signed policy would move no channel's counted policy, or
    /// is over a revision before one that counted as it landed for a
    /// channel it would move: each channel in `waiting` waits on a change
    /// that the counted
    /// approvers it names may sign, and no change waits where it is empty
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    CountsForNoChannel {
        signer: SignerId,
        waiting: Vec<Waiting>,
    },
    /// The account of the drive `drive` names no registry, so nothing of
    /// the drive is written to any
    /// (timber-binds-the-registry-of-the-checkouts-drive).
    NoRegistry { drive: String },
    /// The store `store`, as a version's record names it, serves no
    /// `index`, which the record names
    /// (a-published-version-stays-where-it-was-published).
    Unserved { store: String, index: Digest },
    /// `what`, a person's move by its digest or a soak by its installation,
    /// counts only under a head of the publisher's store and ledger, signed
    /// by a machine that the publisher's policy names, and the records
    /// given hold no such head
    /// (a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record,
    /// a-follower-counts-only-what-a-signature-or-an-anchored-head-proves).
    NoSignedHead { what: String },
    /// The policy record `record` was signed by the timber workflow in
    /// `ran`, none where it was made in no run, and not in a run on
    /// `branch`, the governed branch
    /// (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).
    RecordRun {
        record: Digest,
        branch: Branch,
        ran: Option<Ran>,
    },
    /// The policy record `record` was not signed by `workflow`, the
    /// repository's timber workflow, which alone may sign it
    /// (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).
    RecordSigner { record: Digest, workflow: String },
    /// The policy record `record` and the policy file it names differ on
    /// the root `root`: one names it and the other does not, or each names
    /// it with another path
    /// (another-systems-root-counts-only-where-the-policy-names-it).
    RecordRoots { record: Digest, root: String },
    /// `of`, a move or a policy record, names `missing` as the one before
    /// it, and `missing` is not among the records given
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    NoPredecessor { of: Digest, missing: Digest },
    /// The move `claim`, given among the moves of `asked`, is a move of
    /// `names`, which `asked` is not bound to
    /// (a-channel-is-its-component-and-its-name).
    OtherChannel {
        claim: Digest,
        names: ChannelId,
        asked: ChannelId,
    },
    /// A move's claim names the revision `named`, and its version's is
    /// `revision`, the one its tag names
    /// (every-claim-names-its-revision-and-its-build).
    MoveRevision { named: Revision, revision: Revision },
    /// A move's claim names the policy at `named`, which is neither
    /// `landing`, its version's own, nor a later commit on the branch's
    /// first-parent line (the-policy-is-read-from-a-landed-revision).
    MovePolicy { named: Revision, landing: Revision },
    /// A move's claim names the policy at `named`, which this clone does not
    /// hold or its `branch` has not reached, so the clone cannot say where it
    /// stands on the branch. `remote` is the one that the branch follows, none
    /// where it follows none (the-policy-is-read-from-a-landed-revision).
    CloneBehind {
        named: Revision,
        branch: Branch,
        remote: Option<String>,
    },
    /// The head an append of the trust domain's ledger was given is not
    /// the ledger's head; `head` is its head, `None` where it holds no
    /// entry (each-principals-key-events-form-their-own-chain).
    NotLedgersHead { head: Option<crate::domain::Head> },
    /// `signer`'s act, whose envelope's digest is `act`, waits: no head of
    /// the store `store` of the drive `drive` in the ledger holds it yet,
    /// so nothing is released on it
    /// (a-release-moves-only-on-a-yes-that-counts-for-good).
    ActWaits {
        signer: SignerId,
        act: Digest,
        store: String,
        drive: String,
    },
    /// `signer`'s act counts for nothing: its key, by its fingerprint
    /// `key`, was revoked at the ledger's entry `entry`, before any head
    /// that holds the act
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
    KeyRevoked {
        signer: SignerId,
        key: String,
        entry: u64,
    },
    /// `signer`'s act counts for nothing: the ledger did not hold its key,
    /// by its fingerprint `key`, for them there
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
    KeyNeverHeld { signer: SignerId, key: String },
    /// A claim by a listed signer names another repository or another
    /// component than the one that it is read for, or no repository
    /// (each-claim-that-timber-signs-names-its-repository-and-its-component).
    Misnamed(MisnamedClaim),
    /// A refusal that names nothing beyond the source's own words.
    Said,
}

/// A channel whose change of approvers waits, or an installation whose
/// change waits beside the channel whose approvers may sign it, and the
/// counted approvers who may
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it,
/// a-changed-policy-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    pub channel: ChannelId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation: Option<InstallationName>,
    pub may_sign: Vec<SignerId>,
}

/// Why an artifact's build record is wanting
/// ([`Why::BuildRecord`]): the first provenance that came nearest, by
/// the promoter that made it. The first four are a workflow's, and their
/// words name a run; the rest name none, so a policy that lists a key is
/// told nothing untrue of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unbuilt {
    /// No provenance of the version's revision attached to it counts
    /// through a promoter, and no promoter is listed by a key.
    NoProvenance,
    /// `signer`'s provenance was made in no run, and the policy lists it
    /// by no key.
    NoRun { signer: SignerId },
    /// `signer`'s provenance was made in `ran`, a run on another branch
    /// or on none.
    OtherBranch { signer: SignerId, ran: Ran },
    /// `signer`'s provenance was made in `ran`, a run on the branch at
    /// another revision.
    OtherRevision { signer: SignerId, ran: Ran },
    /// No provenance of the version's revision attached to it counts
    /// through a promoter, and a promoter is listed by a key.
    NoPromotersProvenance,
    /// `signer`'s provenance was made by a key, which proves no branch, and
    /// the check reads no landing of the version's revision.
    LandingUnread { signer: SignerId },
    /// The landing commit names a signed result, and `signer`'s provenance
    /// names no check that made the file, so it names no result either.
    NoResult { signer: SignerId },
    /// `signer`'s provenance names `result` as the signed result of `check`
    /// that its file came from, none where it names none. It is none of
    /// `named`, those that the landing commit names for that check, or,
    /// where it is one of them, the provenance does not carry it. A check
    /// with no landing to read holds a provenance to its own result, the
    /// one of `named` then.
    OtherResult {
        signer: SignerId,
        check: Check,
        named: Vec<Digest>,
        result: Option<Digest>,
    },
    /// `signer`'s provenance names `file` as the file that it came from,
    /// and the signed result of `check` that it carries pushed no such file
    /// for its build.
    OtherFile {
        signer: SignerId,
        check: Check,
        file: Digest,
    },
    /// A promoter's provenance names another repository or another component
    /// than the version's, or no repository.
    Misnamed(MisnamedClaim),
}

impl Unbuilt {
    /// Whether its refusal names a run on the branch, as each did before a
    /// key could make a build record.
    fn names_a_run(&self) -> bool {
        matches!(
            self,
            Unbuilt::NoProvenance
                | Unbuilt::NoRun { .. }
                | Unbuilt::OtherBranch { .. }
                | Unbuilt::OtherRevision { .. }
        )
    }
}

impl fmt::Display for Unbuilt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unbuilt::NoProvenance => {
                write!(f, "no promoter's provenance made in a run is found")
            }
            Unbuilt::NoRun { signer } => write!(f, "{signer}'s provenance was made in no run"),
            Unbuilt::OtherBranch { signer, ran } | Unbuilt::OtherRevision { signer, ran } => {
                write!(f, "{signer}'s provenance was made in {ran}")
            }
            Unbuilt::NoPromotersProvenance => {
                write!(f, "no promoter's provenance of it is found")
            }
            Unbuilt::LandingUnread { signer } => {
                write!(
                    f,
                    "{signer} made its provenance by a key, which proves no branch"
                )
            }
            Unbuilt::NoResult { signer } => {
                write!(f, "{signer}'s provenance names no signed result")
            }
            Unbuilt::OtherResult {
                signer,
                check,
                named,
                result,
            } => {
                let carried = result.as_ref().filter(|result| named.contains(result));
                if let Some(result) = carried {
                    return write!(
                        f,
                        "{signer}'s provenance names the signed result {result} of {check} and \
                         does not carry it"
                    );
                }
                match result {
                    Some(result) => write!(
                        f,
                        "{signer}'s provenance names the signed result {result} of {check}"
                    )?,
                    None => write!(f, "{signer}'s provenance names no signed result of {check}")?,
                }
                let named: Vec<&str> = named.iter().map(Digest::as_str).collect();
                write!(f, ", and the landing commit names {}", named.join(" and "))
            }
            Unbuilt::OtherFile {
                signer,
                check,
                file,
            } => write!(
                f,
                "{signer}'s provenance names the file {file}, which the signed result of {check} \
                 that it carries does not hold"
            ),
            Unbuilt::Misnamed(misnamed) => write!(f, "{misnamed}"),
        }
    }
}

impl fmt::Display for Seam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Seam::Store => "store",
            Seam::Build => "build",
            Seam::Landing => "landing",
            Seam::Signer => "signer",
            Seam::Policy => "policy",
            Seam::Projection => "projection",
            Seam::Target => "target",
            Seam::DriveStore => "drive store",
            Seam::Domain => "trust domain's ledger",
            Seam::History => "history",
            Seam::Host => "host",
        })
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the {} ({})", self.seam, self.profile)
    }
}

/// A channel the policy's move judged and left where it is, since the
/// version it judged wants a requirement that may yet hold: the version
/// and the index it resolved to, the first claim in the policy's order it
/// wants, and, for a soak, the seconds its installation has run the
/// version or a later one since the soak's start, none where no report
/// started it. Where it wants required checks, `checks` holds each one not
/// met, in the policy's order, and `wanting` is the first of them; it is
/// left out of the JSON where empty. Nothing is signed, appended or
/// recorded for it, and its words say what it waits for (57,
/// stable-moves-once-every-requirement-of-its-policy-holds).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waits {
    pub version: crate::Version,
    pub index: Digest,
    pub wanting: RequiredClaim,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<CheckWanting>,
}

impl fmt::Display for Waits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "waits for {} ({}): ", self.version, self.index)?;
        if !self.checks.is_empty() {
            return f.write_str(&standing::checks_words(&self.checks));
        }
        f.write_str(&self.wanting.words())?;
        if self.wanting.soak_time.is_some() {
            match self.ran {
                Some(ran) => write!(f, ", which ran {}", time_run(ran))?,
                None => f.write_str(", which no report started")?,
            }
        }
        Ok(())
    }
}

/// A time run, in whole hours and minutes, as a soak time is written:
/// `20h`, `20h 30m` or `45m`, and seconds under a minute.
pub fn time_run(seconds: u64) -> String {
    let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
    match (hours, minutes) {
        (0, 0) => format!("{seconds}s"),
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

fn list(items: impl IntoIterator<Item = impl fmt::Display>) -> String {
    let items: Vec<String> = items.into_iter().map(|i| i.to_string()).collect();
    if items.is_empty() {
        "none".into()
    } else {
        items.join(", ")
    }
}

fn outcome_name(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Pass => "pass",
        Outcome::Fail => "fail",
    }
}

fn or_nothing(digest: &Option<Digest>) -> String {
    digest
        .as_ref()
        .map_or_else(|| "nothing".into(), Digest::to_string)
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::NameAt { at } => write!(f, "the name is at {}", or_nothing(at)),
            Why::PushedAgain { at: Some(at) } => {
                write!(f, "the entry was pushed again at {}", utc(*at))
            }
            Why::PushedAgain { at: None } => write!(
                f,
                "the entry was pushed again and now has no push moment"
            ),
            Why::NotHead {
                head: None,
                promotion,
            } => write!(
                f,
                "the chain is empty, so nothing is its head, and the promotion {promotion} \
                 names a predecessor"
            ),
            Why::NotHead {
                head: Some(head),
                promotion,
            } => write!(
                f,
                "the promotion {promotion} is not after the head, which is {head}"
            ),
            Why::Unmade { outputs } => write!(f, "the build could not make {}", list(outputs)),
            Why::NoNamedSigner { checked } => {
                write!(
                    f,
                    "no signer it was checked against made it: {}",
                    list(checked)
                )
            }
            Why::Fork {
                predecessor,
                claims,
            } => write!(
                f,
                "the chain forks: {} each name {} as their predecessor",
                list(claims),
                or_nothing(predecessor)
            ),
            Why::NotLanded { branch, revision } => {
                write!(f, "{branch} has not landed {revision}")
            }
            Why::NotLandedAsFetched {
                branch,
                revision,
                fetched,
            } => write!(
                f,
                "{branch} had not landed {revision} as last fetched {}; ask again once the landing's remote answers",
                utc(*fetched)
            ),
            Why::DeclaredTwice {
                first,
                second,
                what,
            } => write!(f, "the components {first} and {second} declare one {what}"),
            Why::Reserved {
                component,
                what,
                space,
            } => write!(
                f,
                "the component {component} declares the {what}, which enters {space}, and no component's names may"
            ),
            Why::NameHeld {
                name,
                revision,
                other,
            } => write!(f, "{name} is held by {other}, not by {revision}"),
            Why::Unpublished { name, revision } => write!(
                f,
                "{name} names {revision}, and the store holds no version {name}; publish {revision} again to finish it"
            ),
            Why::NotPassed {
                output,
                build,
                outcome,
            } => write!(
                f,
                "{output} came from build {build}, whose outcome is {}",
                outcome_name(*outcome)
            ),
            Why::Unchecked {
                output,
                task,
                checks,
            } => {
                match task {
                    Some(task) => write!(f, "{output}'s task {task} is the check of no verdict")?,
                    None => write!(
                        f,
                        "the policy names no task for {output}, so no verdict is of it"
                    )?,
                }
                if checks.is_empty() {
                    return Ok(());
                }
                write!(f, "; the verdicts are of {}", list(checks))
            }
            Why::NoProjection { component, output } => {
                write!(f, "{component} names no projection for {output}")
            }
            Why::OtherBytes { expected, answered } => write!(
                f,
                "the store named the bytes {answered}, and their digest is {expected}"
            ),
            Why::Differed {
                artifact,
                first,
                now,
            } => write!(
                f,
                "{} {} {} packs to {now} and the index names {}",
                artifact.ecosystem(),
                artifact.name(),
                artifact.version(),
                or_nothing(first)
            ),
            Why::KeptOther { path } => write!(f, "{path} already holds another entry"),
            Why::NotAsked {
                revision,
                checks,
                because,
            } => write!(
                f,
                "no check was asked for at {revision} of {}: {because}",
                list(checks)
            ),
            Why::WhichComponent { declared } => write!(
                f,
                "several components are declared, {}, and none was named",
                list(declared)
            ),
            Why::Wanting {
                kind,
                check,
                installation,
                signers,
                suite,
                soak_time,
                ran,
            } => {
                if let Some(soak_time) = soak_time {
                    f.write_str("the soak")?;
                    if let Some(installation) = installation {
                        write!(f, " of {installation}")?;
                    }
                    write!(f, " for {soak_time} has not held")?;
                    match ran {
                        Some(ran) => write!(f, ", which ran {}", time_run(*ran))?,
                        None => f.write_str(", which no report started")?,
                    }
                    return write!(
                        f,
                        "; the policy lets {} make its report",
                        list(signers)
                    );
                }
                write!(f, "no {kind}")?;
                if let Some(check) = check {
                    write!(f, " of {check}")?;
                }
                if let Some(suite) = suite {
                    write!(f, " of {suite}")?;
                }
                if let Some(installation) = installation {
                    let word = if *kind == ClaimKind::Test { "on" } else { "of" };
                    write!(f, " {word} {installation}")?;
                }
                write!(
                    f,
                    " counts under the policy, which lets {} make it",
                    list(signers)
                )
            }
            Why::ChecksWanting {
                channel,
                version,
                revision,
                checks,
            } => write!(
                f,
                "{version} at {revision} does not meet each check that {channel} requires: {}; {}",
                standing::checks_words(checks),
                standing::asks_for(channel, version, checks)
            ),
            Why::ChannelAt { channel, at: None } => write!(f, "{channel} is empty"),
            Why::ChannelAt {
                channel,
                at: Some(at),
            } => write!(f, "{channel} is at {} ({})", at.version, at.index),
            Why::NeverHeld { channel, promotes_from } => write!(
                f,
                "{channel} is bound to {promotes_from}, whose chain never held the version"
            ),
            Why::Withdrawn {
                channel,
                version,
                revision,
                reason,
            } => write!(
                f,
                "{channel} does not move to {version}, which the policy at {revision} withdraws: {reason}"
            ),
            Why::NotApprover {
                channel,
                asker,
                approvers,
                waits,
            } => {
                write!(
                    f,
                    "{asker} may not ask for {channel}; ask one of {}: a person's move is signed by a member",
                    list(approvers)
                )?;
                match waits {
                    Some(head) => write!(
                        f,
                        "; the change of its approvers at {head} waits for one of them to sign it"
                    ),
                    None => Ok(()),
                }
            }
            Why::NotPromoter {
                channel,
                signer,
                promoters,
            } => write!(
                f,
                "{signer} may not promote {channel}; its promoters are {}",
                list(promoters)
            ),
            Why::MovesOnReports { channel, after } => write!(
                f,
                "{channel} comes after {}, and the policy's move moves it on their reports; no person's move may move it",
                list(after)
            ),
            Why::MovesFrom {
                channel,
                should,
                names,
            } => {
                let at = |index: &Option<Digest>| {
                    index
                        .as_ref()
                        .map_or_else(|| "nothing".to_string(), ToString::to_string)
                };
                write!(
                    f,
                    "the move at the head of {channel} should move from {}, and it names {}",
                    at(should),
                    at(names)
                )
            }
            Why::CauseUnfit {
                channel,
                cause,
                policy,
                after,
            } => {
                let how = match policy {
                    _ if !after.is_empty() => format!("comes after {}", list(after)),
                    PromotionPolicy::Auto => "is auto and moves on a publish".to_string(),
                    PromotionPolicy::Manual => {
                        "is manual and moves only by a person's move".to_string()
                    }
                };
                let cause = match cause {
                    Some(Cause::Publish { revision, index }) => {
                        format!("the publish of {index} at {revision}")
                    }
                    Some(Cause::Reports(reports)) => format!("the reports {}", list(reports)),
                    Some(Cause::Requirements(claims)) => {
                        format!("the requirements {}", list(claims))
                    }
                    None => "no cause".to_string(),
                };
                write!(
                    f,
                    "the policy's move of {channel} names {cause}, and {channel} {how}"
                )
            }
            Why::VersionWanting {
                version,
                index,
                wanting,
                checked,
            } => {
                write!(
                    f,
                    "{} {} {} at {index} wants a claim of {}",
                    version.ecosystem(),
                    version.name(),
                    version.version(),
                    wanting.kind
                )?;
                if let Some(check) = &wanting.check {
                    write!(f, " for the check {check}")?;
                }
                write!(
                    f,
                    ", made by none of the signers checked: {}",
                    list(checked)
                )
            }
            Why::NotInStore { output, build } => {
                write!(f, "{output} from {build}: no cache entry in the store")
            }
            Why::ResultNotStored {
                check,
                result,
                file,
                again,
            } => {
                match file {
                    Some(file) => write!(
                        f,
                        "the store lacks the file {file} that the signed result {result} names for {check}"
                    )?,
                    None => write!(f, "the store lacks {check}'s signed result {result}")?,
                }
                write!(
                    f,
                    ". This commit stays without a release. To make its files and its result \
                     again, run `{again}`: the next landing carries this commit's changes, where \
                     it comes within 7 days of that run"
                )
            }
            Why::NoResults { landing, earlier } => write!(
                f,
                "the landing {landing} says nothing of signed results, and the earlier landing \
                 {earlier} does: an older sluice made {landing}"
            ),
            Why::OlderSluice { landing } => write!(
                f,
                "the landing {landing} gives no result that timber can read: an older sluice \
                 made it. timber needs a sluice later than 0.150.1, whose landing commits have a \
                 `Sluice-Signed-Result` line"
            ),
            Why::LaterEntry { landing, later } => {
                write!(
                    f,
                    "a later landing of the same push holds the work of {landing}"
                )?;
                match later {
                    Some(later) => write!(f, ": release {later}"),
                    None => write!(f, ", and this clone does not have it"),
                }
            }
            Why::Desired {
                channel,
                head,
                desired,
            } => write!(
                f,
                "the target answers {desired} for {channel}, whose chain's head is at {head}"
            ),
            Why::RootMoved { from, to } => write!(f, "{from}'s history moved to {to}"),
            Why::MoveRun {
                signer,
                branch,
                ran,
            } => {
                match ran {
                    Some(ran) => write!(f, "{signer}'s move was made in {ran}")?,
                    None => write!(f, "{signer}'s move was made in no run")?,
                }
                write!(
                    f,
                    ", and the policy's move counts only made in a run on {branch}"
                )
            }
            Why::BuildRecord {
                artifact,
                branch,
                revision,
                why,
            } if why.names_a_run() => write!(
                f,
                "the artifact {artifact} has no build record made in a run on {branch} at {revision}: {why}"
            ),
            Why::LandingUnread { signer, branch } => write!(
                f,
                "{signer}'s move was made by a key, which proves no branch, and the landing on \
                 {branch} cannot be read here"
            ),
            Why::BuildRecord {
                artifact,
                branch,
                revision,
                why: why @ Unbuilt::LandingUnread { .. },
            } => write!(
                f,
                "the artifact {artifact} has no build record of {revision} that counts here: \
                 {why}, and the landing on {branch} cannot be read here"
            ),
            Why::BuildRecord {
                artifact,
                branch,
                revision,
                why,
            } => write!(
                f,
                "the artifact {artifact} has no build record of {revision}, which landed on {branch}: {why}"
            ),
            Why::PersonInRun { signer, ran } => write!(
                f,
                "{signer} signed a person's move in {ran}, and a CI job never signs a person's move"
            ),
            Why::NotAMember { channel, signer } => write!(
                f,
                "{signer} signed a person's move of {channel} and is no member; a person's move is signed by a member"
            ),
            Why::NotAPersonsMove { asker } => write!(
                f,
                "the signed move names {asker} as its asker's kind; a signed move recorded is a person's"
            ),
            Why::PersonsMoveFilled { cause } => {
                f.write_str("the signed move names ")?;
                match cause {
                    Cause::Publish { revision, index } => {
                        write!(f, "the publish of {index} at {revision}")?;
                    }
                    Cause::Reports(reports) => write!(f, "the reports {}", list(reports))?,
                    Cause::Requirements(claims) => {
                        write!(f, "the requirements {}", list(claims))?;
                    }
                }
                f.write_str(" as its cause; a person's move names none")
            }
            Why::NoMember { channel } => write!(
                f,
                "no member may sign a person's move of {channel}; its policy names no member as an approver or as a signer that may claim a promotion"
            ),
            Why::NoTeamMember { channel, teams } => write!(
                f,
                "no member may sign a person's move of {channel}; its approvers are the teams {}, and timber reads no team's members, so none of them counts",
                list(teams)
            ),
            Why::NotAPolicyChange { kind } => write!(
                f,
                "the signed claim is of the kind {kind}; a signed policy is of the kind policy_change"
            ),
            Why::SignedOther {
                revision,
                names,
                is,
            } => write!(
                f,
                "the signed policy names {names} at {revision}, and at {revision} they are {is}"
            ),
            Why::CountsForNoChannel { signer, waiting } if waiting.is_empty() => write!(
                f,
                "{signer}'s signed policy counts for no channel: no change waits"
            ),
            Why::CountsForNoChannel { signer, waiting } => write!(
                f,
                "{signer}'s signed policy counts for no channel; {}",
                waiting
                    .iter()
                    .map(|w| {
                        let of = match &w.installation {
                            Some(name) => format!(
                                "the installation {}",
                                InstallationId::of(&w.channel, name)
                            ),
                            None => w.channel.to_string(),
                        };
                        format!(
                            "the change of {of} waits for one of {} to sign it",
                            list(&w.may_sign)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
            Why::NoRegistry { drive } => write!(
                f,
                "the account of the drive {drive} names no registry; an owner names one in the account's settings"
            ),
            Why::Unserved { store, index } => write!(
                f,
                "the store {store} serves no {index}, which the version's record names"
            ),
            Why::NoSignedHead { what } => write!(
                f,
                "{what} counts only under a head of the publisher's store and ledger, signed by a machine that the publisher's policy names, and no such head is given"
            ),
            Why::RecordRun {
                record,
                branch,
                ran,
            } => {
                match ran {
                    Some(ran) => write!(f, "the policy record {record} was made in {ran}")?,
                    None => write!(f, "the policy record {record} was made in no run")?,
                }
                write!(
                    f,
                    ", and a policy record counts only made in a run on {branch}"
                )
            }
            Why::RecordSigner { record, workflow } => write!(
                f,
                "the policy record {record} was not signed by {workflow}, which alone may sign it"
            ),
            Why::RecordRoots { record, root } => write!(
                f,
                "the policy record {record} and the policy file it names differ on the root {root}"
            ),
            Why::NoPredecessor { of, missing } => write!(
                f,
                "{of} names {missing} as the one before it, which is not given"
            ),
            Why::OtherChannel {
                claim,
                names,
                asked,
            } => write!(
                f,
                "the move {claim} is of {names}, and the moves asked are those of {asked}"
            ),
            Why::MoveRevision { named, revision } => write!(
                f,
                "the move names the revision {named}, and its version's is {revision}"
            ),
            Why::MovePolicy { named, landing } => write!(
                f,
                "the move names the policy at {named}, which is neither its version's landing \
                 {landing} nor a later commit of the branch"
            ),
            Why::CloneBehind {
                named,
                branch,
                remote,
            } => {
                write!(
                    f,
                    "the move names the policy at {named}, and this clone is behind it: its \
                     {branch} does not reach that commit. Bring it up to date"
                )?;
                if let Some(remote) = remote {
                    write!(
                        f,
                        " with `git switch {branch} && git pull --ff-only {remote} {branch}`"
                    )?;
                }
                write!(f, ", and ask again")
            }
            Why::NotLedgersHead { head: None } => write!(
                f,
                "the head read is not the ledger's: the ledger holds no entry"
            ),
            Why::NotLedgersHead { head: Some(head) } => write!(
                f,
                "the head read is not the ledger's head, which is {head}"
            ),
            Why::ActWaits {
                signer,
                act,
                store,
                drive,
            } => write!(
                f,
                "{signer}'s act {act} waits for a head of the store {store} of the drive {drive} in the ledger"
            ),
            Why::KeyRevoked { signer, key, entry } => write!(
                f,
                "{signer}'s act counts for nothing: its key {key} was revoked at the ledger's entry {entry}, before any head that holds the act"
            ),
            Why::KeyNeverHeld { signer, key } => write!(
                f,
                "{signer}'s act counts for nothing: the ledger did not hold its key {key} for {signer} there"
            ),
            Why::Misnamed(misnamed) => write!(f, "{misnamed}"),
            Why::Said => write!(f, "it refused"),
        }
    }
}

fn said(f: &mut fmt::Formatter<'_>, said: &Option<String>) -> fmt::Result {
    match said {
        Some(words) => write!(f, "; it said: {words}"),
        None => Ok(()),
    }
}

impl fmt::Display for SeamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason())?;
        match self {
            SeamError::Absent(_) => Ok(()),
            SeamError::Refused(r) => said(f, &r.said),
            SeamError::Unreadable(u) => said(f, &u.said),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{arbitrary, PushRefusal, SyncFailure};

    const WORDS: &str = "denied: tag \"v1\" is immutable\n\t\u{fc} \u{1f6ab} \\0 ";

    #[test]
    fn a_refusal_carries_the_words_beside_the_reason() {
        let at = Digest::of(b"elsewhere");
        let not = SeamError::refused(
            &Source::new(Seam::Store, "fake"),
            Why::NameAt {
                at: Some(at.clone()),
            },
            Some(WORDS.into()),
        );
        assert_eq!(
            not.to_string(),
            format!("the store (fake) refused: the name is at {at}; it said: {WORDS}")
        );
    }

    #[test]
    fn an_entry_pushed_again_names_its_moment() {
        let words = |at| Why::PushedAgain { at }.to_string();
        assert_eq!(
            words(Some(1_800_000_000)),
            "the entry was pushed again at 2027-01-15T08:00:00Z"
        );
        assert_eq!(
            words(None),
            "the entry was pushed again and now has no push moment"
        );
        let whys = [Some(1_800_000_000), None].map(|at| Why::PushedAgain { at });
        let written = whys.clone().map(|why| serde_json::to_value(why).unwrap());
        assert_eq!(
            written,
            [json!("2027-01-15T08:00:00Z"), json!(null)]
                .map(|at| json!({ "pushed_again": { "pushed_at": at } }))
        );
        assert_eq!(
            written.map(|why| serde_json::from_value::<Why>(why).unwrap()),
            whys
        );
    }

    #[test]
    fn an_entry_before_the_last_names_the_last_or_says_that_it_is_not_here() {
        let words = |later: Option<&str>| {
            let landing = Revision::new("4f2a9c1");
            let later = later.map(Revision::new);
            Why::LaterEntry { landing, later }.to_string()
        };
        let holds = "a later landing of the same push holds the work of 4f2a9c1";
        assert_eq!(words(Some("c0ffee1")), format!("{holds}: release c0ffee1"));
        assert_eq!(
            words(None),
            format!("{holds}, and this clone does not have it")
        );
    }

    #[test]
    fn an_output_of_a_check_with_no_verdict_names_the_others_where_there_are_any() {
        let words = |checks: &[&str]| {
            Why::Unchecked {
                output: OutputName::new("site"),
                task: Some(BuildTask::new("site:make")),
                checks: checks.iter().map(|check| Check::new(*check)).collect(),
            }
            .to_string()
        };
        let none = "site's task site:make is the check of no verdict";
        assert_eq!(words(&[]), none);
        assert_eq!(
            words(&["web:docs"]),
            format!("{none}; the verdicts are of web:docs")
        );
    }

    #[test]
    fn a_lost_result_names_the_command_and_the_next_landing() {
        let (result, file) = (Digest::of(b"the result"), Digest::of(b"the file"));
        let again = "sluice check 4f2a9c1 --check web:dist --again";
        let lost = |file: Option<Digest>| Why::ResultNotStored {
            check: Check::new("web:dist"),
            result: result.clone(),
            file,
            again: again.into(),
        };
        let next = format!(
            ". This commit stays without a release. To make its files and its result again, run \
             `{again}`: the next landing carries this commit's changes, where it comes within 7 \
             days of that run"
        );
        assert_eq!(
            lost(None).to_string(),
            format!("the store lacks web:dist's signed result {result}{next}")
        );
        assert_eq!(
            lost(Some(file.clone())).to_string(),
            format!(
                "the store lacks the file {file} that the signed result {result} names for web:dist{next}"
            )
        );
    }

    proptest! {
        /// Each answer that is not one, absent, refused for any of the
        /// seams' reasons, or unreadable, reads back from its JSON as it
        /// was made, told apart by its one key, its source and the
        /// source's words byte for byte; it reads as its source first and
        /// the words verbatim last; and a reason or a refusal that names
        /// no installation or holds no drive store's words writes none
        /// (absent-refused-and-unreadable-are-three-answers).
        #[test]
        fn every_answer_that_is_not_one_keeps_its_kind_its_source_and_its_words(
            not in arbitrary::not(),
        ) {
            let json = serde_json::to_value(&not).unwrap();
            let (kind, said) = match &not {
                SeamError::Absent(_) => ("absent", None),
                SeamError::Refused(r) => ("refused", r.said.as_ref()),
                SeamError::Unreadable(u) => ("unreadable", u.said.as_ref()),
            };
            let keys: Vec<&String> = json.as_object().unwrap().keys().collect();
            prop_assert_eq!(keys, [kind]);
            prop_assert_eq!(serde_json::from_value::<SeamError>(json.clone()).unwrap(), not.clone());
            let text = not.to_string();
            prop_assert!(text.starts_with(&not.source().to_string()), "{}", text);
            if let Some(words) = said {
                prop_assert!(text.ends_with(&format!("it said: {words}")), "{}", text);
            }
            if let SeamError::Refused(r) = &not {
                prop_assert_eq!(json["refused"].get("unrecorded").is_none(), r.unrecorded.is_none());
                if let Why::Wanting { installation, suite, soak_time, ran, .. } = &r.why {
                    let wanting = &json["refused"]["why"]["wanting"];
                    prop_assert_eq!(wanting.get("installation").is_none(), installation.is_none());
                    prop_assert_eq!(wanting.get("suite").is_none(), suite.is_none());
                    prop_assert_eq!(wanting.get("soak_time").is_none(), soak_time.is_none());
                    prop_assert_eq!(wanting.get("ran").is_none(), ran.is_none());
                    if let Some(soak_time) = soak_time {
                        prop_assert!(text.contains(&format!(" for {soak_time} has not held")), "{}", text);
                        let run = ran.map_or_else(|| "which no report started".to_string(), |ran| format!("which ran {}", time_run(ran)));
                        prop_assert!(text.contains(&run), "{}", text);
                    }
                }
            }
        }

        /// An ask that was not taken reads back from its JSON as made, for
        /// each of the four reasons, and its words name the revision, each
        /// check and the reason.
        #[test]
        fn every_ask_not_taken_reads_back_from_its_json(
            why in arbitrary::not_asked(),
            said in proptest::option::of(arbitrary::words()),
        ) {
            let not = SeamError::refused(&Source::new(Seam::Landing, "fake"), why.clone(), said);
            let json = serde_json::to_value(&not).unwrap();
            prop_assert_eq!(serde_json::from_value::<SeamError>(json).unwrap(), not.clone());
            let Why::NotAsked { revision, checks, because } = &why else {
                panic!("{why:?}");
            };
            let text = not.to_string();
            prop_assert!(text.contains(revision.as_str()), "{}", text);
            prop_assert!(text.contains(&because.to_string()), "{}", text);
            for check in checks {
                prop_assert!(text.contains(check.as_str()), "{}", text);
            }
        }

        /// Every answer that a channel waits reads back from its JSON as
        /// made, writing `ran` only where it names one, and its words name
        /// the version, the index and the requirement, and for a soak the
        /// time it ran or that no report started it (57).
        #[test]
        fn every_wait_reads_back_from_its_json(waits in arbitrary::waits()) {
            let json = serde_json::to_value(&waits).unwrap();
            prop_assert_eq!(json.get("ran").is_none(), waits.ran.is_none());
            prop_assert_eq!(json.get("checks").is_none(), waits.checks.is_empty());
            let text = waits.to_string();
            let named = format!("waits for {} ({}): {}", waits.version, waits.index, waits.wanting.words());
            prop_assert!(text.starts_with(&named), "{}", text);
            if !waits.checks.is_empty() {
                for check in &waits.checks {
                    prop_assert!(text.contains(&check.to_string()), "{}", text);
                }
            } else if waits.wanting.soak_time.is_some() {
                prop_assert!(text.contains(", which "), "{}", text);
            } else {
                prop_assert_eq!(&text, &named);
            }
            crate::round_trip(waits);
        }

        /// An answer that is not one, as a program reads it, is one
        /// object `error` with no `answer`: its kind, its message, which
        /// holds the source's words whole, the commands that help, and the
        /// reason's own members as they are written elsewhere
        /// (every-tool-prints-an-error-in-one-json-form).
        #[test]
        fn error_form_json_holds_the_kind_the_message_the_commands_and_the_reason(
            not in arbitrary::not(),
        ) {
            let (kind, said) = match &not {
                SeamError::Absent(_) => ("absent", None),
                SeamError::Refused(r) => ("refused", r.said.as_ref()),
                SeamError::Unreadable(u) => ("unreadable", u.said.as_ref()),
            };
            let json = answer_json(&Err::<&str, _>(not.clone()));
            prop_assert_eq!(json.as_object().unwrap().keys().collect::<Vec<_>>(), ["error"]);
            let mut error = json["error"].as_object().unwrap().clone();
            prop_assert_eq!(error.remove("kind"), Some(json!(kind)));
            let message = error.remove("message").unwrap();
            prop_assert_eq!(&message, &json!(not.message()));
            if let Some(said) = said {
                prop_assert!(message.as_str().unwrap().contains(said.as_str()), "{}", message);
            }
            prop_assert_eq!(error.remove("next"), Some(json!(not.next())));
            let members = serde_json::to_value(&not).unwrap()[kind].clone();
            prop_assert_eq!(Value::Object(error), members);
        }

        /// Each moment of a seam's answer is text in UTC under a name that
        /// ends in `_at`, reads back to the same second, and is read from
        /// no number (a-recorded-time-is-rfc-3339-in-a-field-named-at).
        #[test]
        fn time_form_of_each_seams_answer_is_text_that_reads_back(
            at in arbitrary::moment(),
            words in "\\PC{0,24}",
        ) {
            let kept = Read::Kept { at, said: words.clone() };
            let failure = SyncFailure { words: words.clone(), at };
            let refusal = PushRefusal { event: words.clone(), reason: words.clone(), since: at };
            let fetched = Why::NotLandedAsFetched {
                branch: Branch::new("main"),
                revision: Revision::new("4f2a9c1"),
                fetched: at,
            };
            let written = [
                (serde_json::to_value(&kept).unwrap(), "/kept", "read_at"),
                (serde_json::to_value(&failure).unwrap(), "", "failed_at"),
                (serde_json::to_value(&refusal).unwrap(), "", "refused_at"),
                (serde_json::to_value(&fetched).unwrap(), "/not_landed_as_fetched", "fetched_at"),
            ];
            for (json, holder, name) in written {
                let pointer = format!("{holder}/{name}");
                prop_assert_eq!(json.pointer(&pointer), Some(&json!(utc(at))), "{}", json);
                for before in ["at", "since", "fetched"] {
                    let before = json.pointer(&format!("{holder}/{before}"));
                    prop_assert!(before.is_none(), "{}", json);
                }
                let mut number = json.clone();
                *number.pointer_mut(&pointer).unwrap() = json!(at);
                let unread = match name {
                    "read_at" => serde_json::from_value::<Read>(number).is_err(),
                    "failed_at" => serde_json::from_value::<SyncFailure>(number).is_err(),
                    "refused_at" => serde_json::from_value::<PushRefusal>(number).is_err(),
                    _ => serde_json::from_value::<Why>(number).is_err(),
                };
                prop_assert!(unread, "a number read as {}", name);
            }
            crate::round_trip(kept);
            crate::round_trip(failure);
            crate::round_trip(refusal);
            crate::round_trip(fetched);
        }

        /// A moment reads back from the time in UTC it is written as, and
        /// no text of another form, or naming no such day or moment, reads
        /// as one: each text read is one `utc` writes back the same.
        #[test]
        fn a_moment_reads_back_from_its_time_in_utc_and_nothing_else_reads(
            seconds in 0..253_402_300_800u64,
            text in prop_oneof![
                "[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z",
                "[0-9]{4}-(0[1-9]|1[0-2])-(2[89]|3[01])T(2[0-4]):[0-6][0-9]:[0-6][0-9]Z",
                "[0-9 T:Zz+.-]{0,24}",
                "\\PC{0,24}",
            ],
        ) {
            prop_assert_eq!(utc_seconds(&utc(seconds)), Some(seconds));
            if let Some(read) = utc_seconds(&text) {
                prop_assert_eq!(utc(read), text);
            }
        }
    }

    fn refused_by_store(said: Option<&str>, unrecorded: Option<&str>) -> SeamError {
        SeamError::Refused(Refusal {
            source: Source::new(Seam::Store, "fake"),
            why: Why::Said,
            said: said.map(Into::into),
            unrecorded: unrecorded.map(Into::into),
        })
    }

    /// The message of each kind is timber's reason, then the source's
    /// words as they came on a line of their own.
    #[test]
    fn error_form_reason_is_timbers_words_then_the_sources() {
        let store = Source::new(Seam::Store, "fake");
        let absent = SeamError::absent(&store, "version 0.3.0");
        assert_eq!(
            absent.message(),
            "the store (fake) holds no version 0.3.0",
            "an absence has no words of its source"
        );
        assert_eq!(
            SeamError::unreadable(&store, "the index", None).message(),
            "the store (fake) could not read the index"
        );
        for said in [WORDS, "connection refused", "two\nlines", "ended\n"] {
            assert_eq!(
                SeamError::unreadable(&store, "the index", Some(said.into())).message(),
                format!("the store (fake) could not read the index\n{said}")
            );
            assert_eq!(
                refused_by_store(Some(said), None).message(),
                format!("{}\n{said}", refused_by_store(None, None).message())
            );
        }
    }

    /// A refusal that the drive store could not record says so last, on a
    /// line of its own whether or not the source's words end theirs.
    #[test]
    fn error_form_reason_says_last_that_a_refusal_was_not_recorded() {
        let reason = refused_by_store(None, None).message();
        let line = "the drive store did not record the refusal: disk full";
        for (said, between) in [
            (None, "\n"),
            (Some("no"), "\nno\n"),
            (Some("no\n"), "\nno\n"),
        ] {
            assert_eq!(
                refused_by_store(said, Some("disk full")).message(),
                format!("{reason}{between}{line}")
            );
        }
        assert_eq!(
            refused_by_store(Some("no"), Some("disk full")).message_under("  "),
            format!("  {reason}\nno\n  {line}"),
            "an indent stands before timber's own lines alone"
        );
    }

    /// An error names the commands that help: the policy's where the policy
    /// declares no such thing or says who may sign, status's where a
    /// channel is elsewhere, and none for any other.
    #[test]
    fn error_form_reason_names_the_commands_that_help() {
        let digest = || Digest::of(b"an index");
        let signer = || SignerId::new("alice");
        let policy = Source::new(Seam::Policy, BOUND);
        let store = Source::new(Seam::Store, "fake");
        let refused = |why| SeamError::refused(&policy, why, None);
        for not in [
            SeamError::absent(&policy, "channel stabel of repository at 4f2a9c1"),
            refused(Why::NotApprover {
                channel: stable(),
                asker: signer(),
                approvers: vec![],
                waits: None,
            }),
            refused(Why::NoMember { channel: stable() }),
            refused(Why::NoTeamMember {
                channel: stable(),
                teams: vec![],
            }),
            refused(Why::CountsForNoChannel {
                signer: signer(),
                waiting: vec![],
            }),
            refused(Why::SignedOther {
                revision: Revision::new("4f2a9c1"),
                names: acme(b"one"),
                is: acme(b"another"),
            }),
        ] {
            assert_eq!(not.next(), ["timber policy"], "{not}");
        }
        for why in [
            Why::ChannelAt {
                channel: stable(),
                at: None,
            },
            Why::NotHead {
                head: None,
                promotion: digest(),
            },
            Why::NeverHeld {
                channel: stable(),
                promotes_from: stable(),
            },
            Why::Desired {
                channel: stable(),
                head: digest(),
                desired: digest(),
            },
        ] {
            let not = refused(why);
            assert_eq!(not.next(), ["timber status"], "{not}");
        }
        for not in [
            SeamError::absent(&Source::new(Seam::Policy, "policy file"), "policy"),
            SeamError::absent(&store, "version 0.3.0"),
            SeamError::unreadable(&policy, "the policy", None),
            refused(Why::Said),
            refused(Why::NotLanded {
                branch: Branch::new("main"),
                revision: Revision::new("4f2a9c1"),
            }),
        ] {
            assert!(not.next().is_empty(), "{not}");
        }
    }

    fn stable() -> ChannelId {
        ChannelId::new(None, crate::ChannelName::new("stable"))
    }

    fn acme(digest: &[u8]) -> PolicyDigests {
        PolicyDigests {
            policy: Digest::of(b"[signers.chuck]"),
            roots: vec![crate::RootFile {
                name: "acme".into(),
                path: ".config/timber/roots/acme.json".into(),
                digest: Digest::of(digest),
            }],
        }
    }

    /// Each refusal of a signed policy reads back from its JSON, naming
    /// what it names, and says it in words
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    #[test]
    fn each_refusal_of_a_signed_policy_reads_back_naming_what_it_names() {
        let kind = Why::NotAPolicyChange {
            kind: ClaimKind::Promotion,
        };
        assert_eq!(
            kind.to_string(),
            "the signed claim is of the kind promotion; a signed policy is of the kind policy_change"
        );

        let other = Why::SignedOther {
            revision: Revision::new("4f2a9c1"),
            names: acme(b"another"),
            is: acme(b"acme's root"),
        };
        let words = other.to_string();
        assert!(words.contains("4f2a9c1"), "{words}");
        assert!(
            words.contains(&Digest::of(b"another").to_string()),
            "{words}"
        );
        assert!(
            words.contains(&Digest::of(b"acme's root").to_string()),
            "{words}"
        );
        assert!(words.contains(".config/timber/roots/acme.json"), "{words}");

        let waiting = Why::CountsForNoChannel {
            signer: SignerId::new("alice"),
            waiting: vec![Waiting {
                channel: stable(),
                installation: None,
                may_sign: vec![SignerId::new("chuck")],
            }],
        };
        assert_eq!(
            waiting.to_string(),
            "alice's signed policy counts for no channel; the change of stable waits for one of chuck to sign it"
        );
        let none = Why::CountsForNoChannel {
            signer: SignerId::new("chuck"),
            waiting: vec![],
        };
        assert_eq!(
            none.to_string(),
            "chuck's signed policy counts for no channel: no change waits"
        );
        for why in [kind, other, waiting, none] {
            crate::round_trip(why);
        }
    }

    /// Each refusal of the check of a channel's moves from their records
    /// reads back from its JSON and names, in words, what it names
    /// (a-follower-counts-a-followed-move-only-where-the-publishers-check-would).
    #[test]
    fn each_refusal_of_a_followed_move_reads_back_naming_what_it_names() {
        let (record, before) = (Digest::of(b"a record"), Digest::of(b"the one before"));
        let run = Ran {
            branch: Some(Branch::new("dev")),
            revision: Revision::new("4f2a9c1"),
        };
        for (why, words) in [
            (
                Why::NoSignedHead {
                    what: format!("the person's move {record}"),
                },
                format!("the person's move {record} counts only under a head of the publisher's store and ledger, signed by a machine that the publisher's policy names, and no such head is given"),
            ),
            (
                Why::RecordRun {
                    record: record.clone(),
                    branch: Branch::new("main"),
                    ran: Some(run.clone()),
                },
                format!("the policy record {record} was made in {run}, and a policy record counts only made in a run on main"),
            ),
            (
                Why::RecordRun {
                    record: record.clone(),
                    branch: Branch::new("main"),
                    ran: None,
                },
                format!("the policy record {record} was made in no run, and a policy record counts only made in a run on main"),
            ),
            (
                Why::RecordSigner {
                    record: record.clone(),
                    workflow: "https://github.com/acme/app/.github/workflows/timber.yml@refs/heads/main".into(),
                },
                format!("the policy record {record} was not signed by https://github.com/acme/app/.github/workflows/timber.yml@refs/heads/main, which alone may sign it"),
            ),
            (
                Why::RecordRoots {
                    record: record.clone(),
                    root: "acme".into(),
                },
                format!("the policy record {record} and the policy file it names differ on the root acme"),
            ),
            (
                Why::NoPredecessor {
                    of: record.clone(),
                    missing: before.clone(),
                },
                format!("{record} names {before} as the one before it, which is not given"),
            ),
            (
                Why::OtherChannel {
                    claim: record.clone(),
                    names: ChannelId::new(None, crate::ChannelName::new("edge")),
                    asked: stable(),
                },
                format!("the move {record} is of edge, and the moves asked are those of stable"),
            ),
            (
                Why::MoveRevision {
                    named: Revision::new("7b0e3d9"),
                    revision: Revision::new("4f2a9c1"),
                },
                "the move names the revision 7b0e3d9, and its version's is 4f2a9c1".into(),
            ),
            (
                Why::MovePolicy {
                    named: Revision::new("7b0e3d9"),
                    landing: Revision::new("4f2a9c1"),
                },
                "the move names the policy at 7b0e3d9, which is neither its version's landing \
                 4f2a9c1 nor a later commit of the branch"
                    .into(),
            ),
            (
                Why::CloneBehind {
                    named: Revision::new("7b0e3d9"),
                    branch: Branch::new("main"),
                    remote: Some("origin".into()),
                },
                "the move names the policy at 7b0e3d9, and this clone is behind it: its main \
                 does not reach that commit. Bring it up to date with `git switch main && git \
                 pull --ff-only origin main`, and ask again"
                    .into(),
            ),
            (
                Why::CloneBehind {
                    named: Revision::new("7b0e3d9"),
                    branch: Branch::new("main"),
                    remote: None,
                },
                "the move names the policy at 7b0e3d9, and this clone is behind it: its main \
                 does not reach that commit. Bring it up to date, and ask again"
                    .into(),
            ),
        ] {
            assert_eq!(why.to_string(), words);
            crate::round_trip(why);
        }
    }

    /// Each refusal of a person's act that does not count for good reads
    /// back from its JSON, naming what it names, and says it in words
    /// (seam-contracts: The refusals of an act that does not count for
    /// good).
    #[test]
    fn each_refusal_of_an_act_reads_back_naming_what_it_names() {
        let act = Digest::of(b"chuck's move");
        let waits = Why::ActWaits {
            signer: SignerId::new("chuck"),
            act: act.clone(),
            store: "timber".into(),
            drive: "drv_1".into(),
        };
        assert_eq!(
            waits.to_string(),
            format!("chuck's act {act} waits for a head of the store timber of the drive drv_1 in the ledger")
        );
        let revoked = Why::KeyRevoked {
            signer: SignerId::new("chuck"),
            key: "SHA256:q1Zr".into(),
            entry: 28,
        };
        assert_eq!(
            revoked.to_string(),
            "chuck's act counts for nothing: its key SHA256:q1Zr was revoked at the ledger's entry 28, before any head that holds the act"
        );
        let never = Why::KeyNeverHeld {
            signer: SignerId::new("chuck"),
            key: "SHA256:q1Zr".into(),
        };
        assert_eq!(
            never.to_string(),
            "chuck's act counts for nothing: the ledger did not hold its key SHA256:q1Zr for chuck there"
        );
        for why in [waits, revoked, never] {
            crate::round_trip(why);
        }
    }

    /// A person's refusal names the change that waits where it is set, and
    /// is written with none where it is not (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    #[test]
    fn a_persons_refusal_names_the_change_that_waits_or_none() {
        let waits = Why::NotApprover {
            channel: stable(),
            asker: SignerId::new("alice"),
            approvers: vec![SignerId::new("chuck")],
            waits: Some(Revision::new("4f2a9c1")),
        };
        assert_eq!(
            waits.to_string(),
            "alice may not ask for stable; ask one of chuck: a person's move is signed by a member; the change of its approvers at 4f2a9c1 waits for one of them to sign it"
        );
        crate::round_trip(waits);

        let none = json!({"not_approver": {
            "channel": {"component": null, "name": "stable"},
            "asker": "alice",
            "approvers": ["chuck"],
        }});
        let read: Why = serde_json::from_value(none.clone()).unwrap();
        assert_eq!(
            read,
            Why::NotApprover {
                channel: stable(),
                asker: SignerId::new("alice"),
                approvers: vec![SignerId::new("chuck")],
                waits: None,
            }
        );
        assert_eq!(serde_json::to_value(&read).unwrap(), none);
        assert_eq!(
            read.to_string(),
            "alice may not ask for stable; ask one of chuck: a person's move is signed by a member"
        );
    }

    #[test]
    fn answer_json_names_an_answer_and_its_value() {
        let ok: SeamResult<&str> = Ok("v1.2.3");
        assert_eq!(
            answer_json(&ok),
            json!({ "answer": "ok", "value": "v1.2.3" })
        );
    }

    #[test]
    fn a_moment_reads_as_a_time_in_utc() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_709_251_199), "2024-02-29T23:59:59Z");
        assert_eq!(utc(1_709_251_200), "2024-03-01T00:00:00Z");
    }

    fn soak_of_staging() -> RequiredClaim {
        RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(InstallationName::new("staging")),
            suite: None,
            soak_time: Some(crate::SoakTime::parse("48h").unwrap()),
            signers: vec![],
            asked_of: crate::AskedOf::Every,
        }
    }

    /// `stable` waiting for `1.4.3` on a soak of `staging` for `48h` that
    /// ran `20h` reads back the same, and its words name each; one no
    /// report started says so, and a wait on a test names its suite and
    /// installation (57).
    #[test]
    fn a_wait_reads_back_naming_its_version_its_soak_and_the_time_it_ran() {
        let index = Digest::of(b"1.4.3's index");
        let waits = Waits {
            version: crate::Version::new("1.4.3"),
            index: index.clone(),
            wanting: soak_of_staging(),
            ran: Some(20 * 3600),
            checks: vec![],
        };
        let json = serde_json::to_value(&waits).unwrap();
        assert!(json.get("checks").is_none(), "{json}");
        assert_eq!(json["version"], "1.4.3", "{json}");
        assert_eq!(json["wanting"]["installation"], "staging", "{json}");
        assert_eq!(json["wanting"]["soak_time"], "48h", "{json}");
        assert_eq!(json["ran"], 72000, "{json}");
        crate::round_trip(waits.clone());
        assert_eq!(
            waits.to_string(),
            format!("waits for 1.4.3 ({index}): soak of staging for 48h, which ran 20h")
        );
        let unstarted = Waits {
            ran: None,
            ..waits.clone()
        };
        assert!(serde_json::to_value(&unstarted)
            .unwrap()
            .get("ran")
            .is_none());
        assert_eq!(
            unstarted.to_string(),
            format!("waits for 1.4.3 ({index}): soak of staging for 48h, which no report started")
        );
        let tested = Waits {
            wanting: RequiredClaim {
                kind: ClaimKind::Test,
                suite: Some(crate::Suite::new("smoke")),
                installation: Some(InstallationName::new("us")),
                soak_time: None,
                ..soak_of_staging()
            },
            ran: None,
            ..waits
        };
        assert_eq!(
            tested.to_string(),
            format!("waits for 1.4.3 ({index}): test of smoke on us")
        );
    }

    fn wanting(check: &str, unmet: crate::Unmet) -> CheckWanting {
        CheckWanting {
            check: Check::new(check),
            signers: vec![SignerId::new("forge")],
            unmet,
        }
    }

    fn missing(check: &str) -> CheckWanting {
        wanting(check, crate::Unmet::Missing { expired: None })
    }

    fn failed(check: &str) -> CheckWanting {
        let by = SignerId::new("forge");
        wanting(check, crate::Unmet::Failed { by })
    }

    /// A refusal for checks names the version, its revision, the channel
    /// and each check not met, and reads back the same. Where one is
    /// missing it gives the command that asks for it, of the version alone
    /// where the repository declares no component; where each failed it
    /// gives none and says that the version cannot meet them
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    #[test]
    fn a_refusal_for_checks_names_each_and_the_command() {
        let refusal = |component: Option<&str>, checks: Vec<CheckWanting>| Why::ChecksWanting {
            channel: ChannelId::new(
                component.map(ComponentName::new),
                crate::ChannelName::new("stable"),
            ),
            version: crate::Version::new("0.42.0"),
            revision: Revision::new("4f2a9c1"),
            checks,
        };
        let declared = refusal(
            Some("cli"),
            vec![missing("cli:test-e2e"), failed("cli:test-perf")],
        );
        let words = declared.to_string();
        for named in [
            "0.42.0 at 4f2a9c1",
            &stable_of("cli").to_string(),
            "check cli:test-e2e missing (counted from forge), check cli:test-perf failed by forge",
            "`timber qualify 0.42.0 --for stable --component cli`",
        ] {
            assert!(words.contains(named), "{named}: {words}");
        }
        let json = serde_json::to_value(&declared).unwrap();
        assert_eq!(
            json["checks_wanting"]["checks"],
            json!([
                { "check": "cli:test-e2e", "signers": ["forge"], "standing": "missing" },
                { "check": "cli:test-perf", "signers": ["forge"], "standing": "failed", "by": "forge" },
            ])
        );
        crate::round_trip(declared);

        let undeclared = refusal(None, vec![missing("cli:test-tools")]);
        let words = undeclared.to_string();
        assert!(
            words.contains("`timber qualify 0.42.0 --for stable`"),
            "{words}"
        );
        crate::round_trip(undeclared);

        let failed_alone = refusal(Some("cli"), vec![failed("cli:test-tools")]);
        let words = failed_alone.to_string();
        assert!(words.contains("cli:test-tools failed by forge"), "{words}");
        assert!(!words.contains("timber qualify"), "{words}");
        assert!(
            words.ends_with("a later version starts with no check passed"),
            "{words}"
        );
        crate::round_trip(failed_alone);

        let expired = refusal(
            None,
            vec![wanting(
                "cli:test-tools",
                crate::Unmet::Missing {
                    expired: Some(SignerId::new("forge")),
                },
            )],
        );
        let words = expired.to_string();
        assert!(
            words.contains("forge passed it, and its identity has expired"),
            "{words}"
        );
        crate::round_trip(expired);
    }

    fn stable_of(component: &str) -> ChannelId {
        ChannelId::new(
            Some(ComponentName::new(component)),
            crate::ChannelName::new("stable"),
        )
    }

    /// `stable` waiting for `1.4.3` on two checks names both, in its words
    /// and in its JSON, and reads back the same (57).
    #[test]
    fn a_wait_for_checks_names_each() {
        let index = Digest::of(b"1.4.3's index");
        let waits = Waits {
            version: crate::Version::new("1.4.3"),
            index: index.clone(),
            wanting: RequiredClaim {
                kind: ClaimKind::Check,
                check: Some(Check::new("cli:test-tools")),
                installation: None,
                soak_time: None,
                asked_of: crate::AskedOf::Version,
                ..soak_of_staging()
            },
            ran: None,
            checks: vec![missing("cli:test-tools"), missing("cli:test-e2e")],
        };
        assert_eq!(
            waits.to_string(),
            format!(
                "waits for 1.4.3 ({index}): check cli:test-tools missing (counted from forge), \
                 check cli:test-e2e missing (counted from forge)"
            )
        );
        let json = serde_json::to_value(&waits).unwrap();
        assert_eq!(json["checks"][0]["check"], "cli:test-tools", "{json}");
        assert_eq!(json["checks"][1]["check"], "cli:test-e2e", "{json}");
        assert_eq!(json["checks"][1]["standing"], "missing", "{json}");
        crate::round_trip(waits);
    }

    #[test]
    fn a_time_run_is_written_in_hours_and_minutes() {
        for (seconds, words) in [
            (72_000, "20h"),
            (73_800, "20h 30m"),
            (2_700, "45m"),
            (59, "59s"),
            (0, "0s"),
            (180_000, "50h"),
        ] {
            assert_eq!(time_run(seconds), words);
        }
    }

    /// The policy's move on requirements of a channel that moves on a
    /// publish is refused naming the requirements, their digests and that
    /// the channel moves on a publish.
    #[test]
    fn a_cause_of_requirements_is_worded_with_its_digests() {
        let beta = ChannelId::new(None, crate::ChannelName::new("beta"));
        let claims = vec![Digest::of(b"promotion"), Digest::of(b"report")];
        let why = Why::CauseUnfit {
            channel: beta,
            cause: Some(Cause::Requirements(claims.clone())),
            policy: PromotionPolicy::Auto,
            after: vec![],
        };
        assert_eq!(
            why.to_string(),
            format!(
                "the policy's move of beta names the requirements {}, {}, and beta is auto and moves on a publish",
                claims[0], claims[1]
            )
        );
    }

    /// The words of a build record that is wanting: those of a run for a
    /// workflow's, and no run in any of the rest, each naming what
    /// it names (a-channels-policy-says-which-executors-it-trusts).
    #[test]
    fn a_build_records_words_name_a_run_only_for_a_workflow() {
        let artifact = Digest::of(b"the site");
        let [one, two, file] = [
            Digest::of(b"one result"),
            Digest::of(b"another result"),
            Digest::of(b"a file"),
        ];
        let words = |why: Unbuilt| {
            crate::round_trip(why.clone());
            Why::BuildRecord {
                artifact: artifact.clone(),
                branch: Branch::new("main"),
                revision: Revision::new("7b0e3d9"),
                why,
            }
            .to_string()
        };
        let on = |branch: &str, revision: &str| Ran {
            branch: Some(Branch::new(branch)),
            revision: Revision::new(revision),
        };
        let main = || SignerId::new("main");
        for (why, said) in [
            (
                Unbuilt::NoProvenance,
                "no promoter's provenance made in a run is found",
            ),
            (
                Unbuilt::NoRun { signer: main() },
                "main's provenance was made in no run",
            ),
            (
                Unbuilt::OtherBranch {
                    signer: main(),
                    ran: on("dev", "7b0e3d9"),
                },
                "main's provenance was made in a run on dev at 7b0e3d9",
            ),
            (
                Unbuilt::OtherRevision {
                    signer: main(),
                    ran: on("main", "4f2a9c1"),
                },
                "main's provenance was made in a run on main at 4f2a9c1",
            ),
        ] {
            assert_eq!(
                words(why),
                format!(
                    "the artifact {artifact} has no build record made in a run on main at \
                     7b0e3d9: {said}"
                )
            );
        }

        let studio = || SignerId::new("studio");
        assert_eq!(
            words(Unbuilt::LandingUnread { signer: studio() }),
            format!(
                "the artifact {artifact} has no build record of 7b0e3d9 that counts here: studio \
                 made its provenance by a key, which proves no branch, and the landing on main \
                 cannot be read here"
            )
        );
        let release = || Check::new("site:release");
        let of = |named: &[&Digest], result: Option<&Digest>| Unbuilt::OtherResult {
            signer: studio(),
            check: release(),
            named: named.iter().map(|digest| (*digest).clone()).collect(),
            result: result.cloned(),
        };
        for (why, said) in [
            (
                Unbuilt::NoPromotersProvenance,
                "no promoter's provenance of it is found".to_string(),
            ),
            (
                Unbuilt::NoResult { signer: studio() },
                "studio's provenance names no signed result".to_string(),
            ),
            (
                of(&[&one, &two], None),
                format!(
                    "studio's provenance names no signed result of site:release, and the \
                     landing commit names {one} and {two}"
                ),
            ),
            (
                of(&[&one], Some(&two)),
                format!(
                    "studio's provenance names the signed result {two} of site:release, and \
                     the landing commit names {one}"
                ),
            ),
            (
                of(&[&one], Some(&one)),
                format!(
                    "studio's provenance names the signed result {one} of site:release and \
                     does not carry it"
                ),
            ),
            (
                Unbuilt::OtherFile {
                    signer: studio(),
                    check: release(),
                    file: file.clone(),
                },
                format!(
                    "studio's provenance names the file {file}, which the signed result of \
                     site:release that it carries does not hold"
                ),
            ),
        ] {
            assert_eq!(
                words(why),
                format!(
                    "the artifact {artifact} has no build record of 7b0e3d9, which landed on \
                     main: {said}"
                )
            );
        }
    }
}
