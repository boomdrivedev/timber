//! The four answers every seam operation gives: what was asked, or
//! absent, refused or unreadable, each naming the source that answered
//! (absent-refused-and-unreadable-are-three-answers); and how an answer
//! was read, from its source or as this host last read it
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).

use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{
    ArtifactMeta, Asker, Branch, BuildId, Cause, ChannelId, Check, ClaimKind, ComponentName,
    Digest, EnvironmentName, Moved, Moves, Outcome, OutputName, Ran, RepositoryName, RequiredClaim,
    Revision, SignerId,
};

/// What every seam operation answers: what was asked, or [`SeamError`].
pub type SeamResult<T> = Result<T, SeamError>;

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
            what: what.into(),
        })
    }

    /// Refused for `why`, with the source's own words where it gave any.
    pub fn refused(source: &Source, why: Why, said: Option<String>) -> Self {
        SeamError::Refused(Refusal {
            source: source.clone(),
            why,
            said,
            unrecorded: None,
        })
    }

    /// `what` could not be read, with the source's own words where it
    /// gave any.
    pub fn unreadable(source: &Source, what: impl Into<String>, said: Option<String>) -> Self {
        SeamError::Unreadable(Unreadable {
            source: source.clone(),
            what: what.into(),
            said,
        })
    }

    /// The seam and profile that answered.
    pub fn source(&self) -> &Source {
        match self {
            SeamError::Absent(a) => &a.source,
            SeamError::Refused(r) => &r.source,
            SeamError::Unreadable(u) => &u.source,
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
    /// The keeper's words where it could not record the refusal, beside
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
    /// the Unix epoch, because the source did not answer, for `said`, its
    /// own words.
    Kept { at: u64, said: String },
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
    /// holds the shared history, or `local` for the repository's own.
    pub fn history(at: impl fmt::Display) -> Self {
        Source::new(Seam::History, format!("git, {at}"))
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
    Ledger,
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

/// The refusals the seams answer, each naming what its seam's contract
/// says it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The name is not at the digest it was expected to be at; `at` is
    /// where it is, `None` when it names nothing.
    NameAt { at: Option<Digest> },
    /// The predecessor given is not the head of the channel's chain;
    /// `head` is the claim at the head, `None` when the chain is empty.
    NotHead { head: Option<Digest> },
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
    /// epoch, because the landing's remote did not answer; asked again
    /// once it answers, it may have, so nothing of the repository is read
    /// at it now.
    NotLandedAsFetched {
        branch: Branch,
        revision: Revision,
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
    /// `output` came from `build`, whose outcome, by the build or by
    /// the landing's verdicts naming it, is `outcome`
    /// (every-outputs-outcome-is-read-before-anything-is-offered).
    NotPassed {
        output: OutputName,
        build: BuildId,
        outcome: Outcome,
    },
    /// `output` came from `build`, which none of the landing's verdicts
    /// names; `carried` is every build identity they name
    /// (publish-offers-only-what-the-verdicts-name-and-moves-nothing).
    Unnamed {
        output: OutputName,
        build: BuildId,
        carried: Vec<BuildId>,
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
    /// The repository declares several components, `declared`, and the
    /// question named none of them
    /// (a-version-belongs-to-a-declared-component).
    WhichComponent { declared: Vec<ComponentName> },
    /// No attestation of `kind`, for a verdict of `check` and for a report
    /// of `environment`, counts under the policy, which lets `signers`
    /// make it (absent-refused-and-unreadable-are-three-answers).
    Wanting {
        kind: ClaimKind,
        check: Option<Check>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        environment: Option<EnvironmentName>,
        signers: Vec<SignerId>,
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
    /// `channel` is bound to `bound_to`, of its component
    /// (a-channel-is-its-component-and-its-name), whose chain never held
    /// the version as the subject of a promotion.
    NeverHeld {
        channel: ChannelId,
        bound_to: ChannelId,
    },
    /// `asker` asked for `channel` to move, and the channel's policy
    /// lets only `approvers` ask (offering-is-never-trusting).
    NotApprover {
        channel: ChannelId,
        asker: SignerId,
        approvers: Vec<SignerId>,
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
    /// it, on those environments' newest reports, and no person's move
    /// may (an-after-channel-moves-only-to-what-every-environment-last-reported,
    /// a-channel-is-its-component-and-its-name).
    MovesOnReports {
        channel: ChannelId,
        after: Vec<EnvironmentName>,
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
    /// none, which does not fit how the channel moves, `moves`: a publish
    /// fits a channel that follows each publish, and reports one an
    /// `after` makes
    /// (a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
    CauseUnfit {
        channel: ChannelId,
        cause: Option<Cause>,
        moves: Moves,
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
    /// A target answered `desired` as what `channel` names, with its
    /// component (a-channel-is-its-component-and-its-name), and the
    /// channel's chain has its head at `head`, so the environment is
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
    /// `signer` signed the policy's move, and the signer seam tells its
    /// signature as made in `ran`, none where it was made in no run, as a
    /// key's is, and not in a run on `branch`, the branch whose landed
    /// head holds the policy
    /// (a-channel-move-is-signed-by-whoever-makes-it,
    /// offering-is-never-trusting).
    MoveRun {
        signer: SignerId,
        branch: Branch,
        ran: Option<Ran>,
    },
    /// `artifact`, the first of a version's index found wanting, carries
    /// no provenance of the version's `revision` made by one of the
    /// channel's promoters in a run on `branch` at that revision, for
    /// `why` (a-channel-move-is-signed-by-whoever-makes-it,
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
    /// The promotion `claim` of `channel`, whose envelope names `signer`,
    /// none where it names no one signer, names no asker's kind, so it
    /// names no maker and counts for no move, whoever signed it
    /// (offering-is-never-trusting,
    /// a-channel-move-is-signed-by-whoever-makes-it).
    NoAskersKind {
        channel: ChannelId,
        claim: Digest,
        signer: Option<SignerId>,
    },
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
    /// kind, none where it names none, and a signed move recorded is a
    /// person's (a-yes-that-moves-a-channel-is-the-members-signed-ask).
    NotAPersonsMove { asker: Option<Asker> },
    /// A signed person's move given to be recorded names `cause`, or
    /// `asked_by` as who asked, or both, and a person's move names
    /// neither: its asker is the member its signature names
    /// (the-asker-of-a-promotion-is-a-signer-the-gate-verified).
    PersonsMoveFilled {
        cause: Option<Cause>,
        asked_by: Option<SignerId>,
    },
    /// No member may sign a person's move of `channel`: its policy names
    /// no approver and lets no member claim a promotion
    /// (a-yes-that-moves-a-channel-is-the-members-signed-ask).
    NoMember { channel: ChannelId },
    /// A refusal that names nothing beyond the source's own words.
    Said,
}

/// Why an artifact's build record is wanting
/// ([`Why::BuildRecord`]): the first provenance that came nearest, by
/// the promoter that made it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unbuilt {
    /// No provenance of the version's revision attached to it counts
    /// through a promoter.
    NoProvenance,
    /// `signer`'s provenance was made in no run, as a key's is.
    NoRun { signer: SignerId },
    /// `signer`'s provenance was made in `ran`, a run on another branch
    /// or on none.
    OtherBranch { signer: SignerId, ran: Ran },
    /// `signer`'s provenance was made in `ran`, a run on the branch at
    /// another revision.
    OtherRevision { signer: SignerId, ran: Ran },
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
            Seam::Ledger => "ledger",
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
            Why::NotHead { head: None } => write!(f, "the chain is empty, so nothing is its head"),
            Why::NotHead { head: Some(head) } => {
                write!(f, "the predecessor is not the head, which is {head}")
            }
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
            Why::NotPassed {
                output,
                build,
                outcome,
            } => write!(
                f,
                "{output} came from build {build}, whose outcome is {}",
                outcome_name(*outcome)
            ),
            Why::Unnamed {
                output,
                build,
                carried,
            } => write!(
                f,
                "{output} came from build {build}, which no verdict names; the verdicts name {}",
                list(carried)
            ),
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
            Why::WhichComponent { declared } => write!(
                f,
                "several components are declared, {}, and none was named",
                list(declared)
            ),
            Why::Wanting {
                kind,
                check,
                environment,
                signers,
            } => {
                write!(f, "no {kind}")?;
                if let Some(check) = check {
                    write!(f, " of {check}")?;
                }
                if let Some(environment) = environment {
                    write!(f, " of {environment}")?;
                }
                write!(
                    f,
                    " counts under the policy, which lets {} make it",
                    list(signers)
                )
            }
            Why::ChannelAt { channel, at: None } => write!(f, "{channel} is empty"),
            Why::ChannelAt {
                channel,
                at: Some(at),
            } => write!(f, "{channel} is at {} ({})", at.version, at.index),
            Why::NeverHeld { channel, bound_to } => write!(
                f,
                "{channel} is bound to {bound_to}, whose chain never held the version"
            ),
            Why::NotApprover {
                channel,
                asker,
                approvers,
            } => write!(
                f,
                "{asker} may not ask for {channel}; ask one of {}: a person's move is signed by a member",
                list(approvers)
            ),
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
                moves,
            } => {
                let how = match moves {
                    Moves::EachPublish { .. } => "follows each publish".to_string(),
                    Moves::Promotion => "follows no publish and moves by a promotion alone".into(),
                    Moves::Bound { to, after } if after.is_empty() => {
                        format!("follows no publish and is bound to {to}")
                    }
                    Moves::Bound { after, .. } => format!("comes after {}", list(after)),
                };
                let cause = match cause {
                    Some(Cause::Publish { revision, index }) => {
                        format!("the publish of {index} at {revision}")
                    }
                    Some(Cause::Reports(reports)) => format!("the reports {}", list(reports)),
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
            } => write!(
                f,
                "the artifact {artifact} has no build record made in a run on {branch} at {revision}: {why}"
            ),
            Why::PersonInRun { signer, ran } => write!(
                f,
                "{signer} signed a person's move in {ran}, and a CI job never signs a person's move"
            ),
            Why::NoAskersKind {
                channel,
                claim,
                signer,
            } => {
                write!(f, "the promotion {claim} of {channel}, signed by ")?;
                match signer {
                    Some(signer) => write!(f, "{signer}")?,
                    None => write!(f, "no one signer")?,
                }
                write!(f, ", names no asker's kind and counts for no move")
            }
            Why::NotAMember { channel, signer } => write!(
                f,
                "{signer} signed a person's move of {channel} and is no member; a person's move is signed by a member"
            ),
            Why::NotAPersonsMove { asker: Some(asker) } => write!(
                f,
                "the signed move names {asker} as its asker's kind; a signed move recorded is a person's"
            ),
            Why::NotAPersonsMove { asker: None } => write!(
                f,
                "the signed move names no asker's kind; a signed move recorded is a person's"
            ),
            Why::PersonsMoveFilled { cause, asked_by } => {
                let mut names = Vec::new();
                match cause {
                    Some(Cause::Publish { revision, index }) => {
                        names.push(format!("the publish of {index} at {revision} as its cause"));
                    }
                    Some(Cause::Reports(reports)) => {
                        names.push(format!("the reports {} as its cause", list(reports)));
                    }
                    None => {}
                }
                if let Some(asked_by) = asked_by {
                    names.push(format!("{asked_by} as who asked"));
                }
                write!(
                    f,
                    "the signed move names {}; a person's move names no cause and no one who asked, its asker the member its signature names",
                    names.join(" and ")
                )
            }
            Why::NoMember { channel } => write!(
                f,
                "no member may sign a person's move of {channel}; its policy names no member as an approver or as a signer that may claim a promotion"
            ),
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
        match self {
            SeamError::Absent(a) => write!(f, "{} holds no {}", a.source, a.what),
            SeamError::Refused(r) => {
                write!(f, "{} refused: {}", r.source, r.why)?;
                said(f, &r.said)
            }
            SeamError::Unreadable(u) => {
                write!(f, "{} could not read {}", u.source, u.what)?;
                said(f, &u.said)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORDS: &str = "denied: tag \"v1\" is immutable\n\t\u{fc} \u{1f6ab} \\0 ";

    fn store() -> Source {
        Source::new(Seam::Store, "fake")
    }

    fn round_trip(not: &SeamError) -> SeamError {
        serde_json::from_str(&serde_json::to_string(not).unwrap()).unwrap()
    }

    #[test]
    fn each_keeps_its_source_and_words_through_json() {
        let at = Digest::of(b"elsewhere");
        let nots = [
            SeamError::absent(&store(), at.to_string()),
            SeamError::refused(
                &store(),
                Why::NameAt {
                    at: Some(at.clone()),
                },
                Some(WORDS.into()),
            ),
            SeamError::unreadable(
                &Source::new(Seam::Target, "a target"),
                "the environment",
                Some(WORDS.into()),
            ),
        ];
        for not in &nots {
            let back = round_trip(not);
            assert_eq!(&back, not);
            assert_eq!(back.source(), not.source());
        }
        let SeamError::Refused(r) = round_trip(&nots[1]) else {
            panic!("refused read back as another answer")
        };
        assert_eq!(r.said.unwrap().as_bytes(), WORDS.as_bytes());
        let SeamError::Unreadable(u) = round_trip(&nots[2]) else {
            panic!("unreadable read back as another answer")
        };
        assert_eq!(u.said.unwrap().as_bytes(), WORDS.as_bytes());
        assert_eq!(u.source, Source::new(Seam::Target, "a target"));
    }

    #[test]
    fn the_three_are_told_apart_in_json() {
        let json = |not: SeamError| serde_json::to_value(not).unwrap();
        assert!(json(SeamError::absent(&store(), "x"))
            .get("absent")
            .is_some());
        assert!(json(SeamError::refused(&store(), Why::Said, None))
            .get("refused")
            .is_some());
        assert!(json(SeamError::unreadable(&store(), "x", None))
            .get("unreadable")
            .is_some());
    }

    #[test]
    fn a_refusal_carries_the_words_beside_the_reason() {
        let at = Digest::of(b"elsewhere");
        let not = SeamError::refused(
            &store(),
            Why::NameAt {
                at: Some(at.clone()),
            },
            Some(WORDS.into()),
        );
        let SeamError::Refused(r) = &not else {
            unreachable!()
        };
        assert_eq!(
            r.why,
            Why::NameAt {
                at: Some(at.clone())
            }
        );
        assert_eq!(r.said.as_deref(), Some(WORDS));
        let text = not.to_string();
        assert!(text.contains(&format!("the name is at {at}")), "{text}");
        assert!(text.ends_with(&format!("it said: {WORDS}")), "{text}");
        assert!(text.starts_with("the store (fake) refused"), "{text}");
    }

    #[test]
    fn each_refusal_names_what_its_clause_says() {
        let head = Digest::of(b"head");
        let cases = [
            (
                Why::NameAt { at: None },
                "the name is at nothing".to_string(),
            ),
            (
                Why::NotHead {
                    head: Some(head.clone()),
                },
                format!("which is {head}"),
            ),
            (Why::NotHead { head: None }, "the chain is empty".into()),
            (
                Why::Unmade {
                    outputs: vec![OutputName::new("site")],
                },
                "could not make site".into(),
            ),
            (
                Why::NoNamedSigner {
                    checked: vec![SignerId::new("gate"), SignerId::new("host")],
                },
                "gate, host".into(),
            ),
            (
                Why::NotLanded {
                    branch: Branch::new("main"),
                    revision: Revision::new("4f2a9c1"),
                },
                "main has not landed 4f2a9c1".into(),
            ),
            (
                Why::DeclaredTwice {
                    first: ComponentName::new("lib"),
                    second: ComponentName::new("web"),
                    what: "prefix \"v\"".into(),
                },
                "lib and web declare one prefix \"v\"".into(),
            ),
            (
                Why::Reserved {
                    component: ComponentName::new("web"),
                    what: "prefix \"artifact/web-v\"".into(),
                    space: "artifact/".into(),
                },
                "the component web declares the prefix \"artifact/web-v\", which enters artifact/"
                    .into(),
            ),
            (
                Why::NameHeld {
                    name: "lib-v1.3.0".into(),
                    revision: Revision::new("4f2a9c1"),
                    other: Revision::new("77b0e3d"),
                },
                "lib-v1.3.0 is held by 77b0e3d, not by 4f2a9c1".into(),
            ),
            (
                Why::Fork {
                    predecessor: Some(head.clone()),
                    claims: vec![Digest::of(b"a"), Digest::of(b"b")],
                },
                format!(
                    "{}, {} each name {head}",
                    Digest::of(b"a"),
                    Digest::of(b"b")
                ),
            ),
        ];
        for (why, names) in cases {
            let text = why.to_string();
            assert!(text.contains(&names), "{text} does not name {names}");
            let not = SeamError::refused(&store(), why.clone(), None);
            assert_eq!(round_trip(&not), not);
        }
    }

    #[test]
    fn not_landed_and_not_landed_as_fetched_are_told_apart_through_json() {
        const GIT: &str = "fatal: unable to access 'https://forge.example/repo.git/': \
                           Could not resolve host: forge.example\n\t\u{fc} ";
        let landing = Source::new(Seam::Landing, "bound");
        let (main, rev) = (Branch::new("main"), Revision::new("4f2a9c1"));
        let remote = SeamError::refused(
            &landing,
            Why::NotLanded {
                branch: main.clone(),
                revision: rev.clone(),
            },
            None,
        );
        let copy = SeamError::refused(
            &landing,
            Why::NotLandedAsFetched {
                branch: main.clone(),
                revision: rev.clone(),
                fetched: 1_793_000_000,
            },
            Some(GIT.into()),
        );
        assert_eq!(round_trip(&remote), remote);
        assert_eq!(round_trip(&copy), copy);
        assert_ne!(remote, copy);

        let SeamError::Refused(r) = round_trip(&copy) else {
            panic!("refused read back as another answer")
        };
        assert_eq!(r.said.unwrap().as_bytes(), GIT.as_bytes());
        let json = serde_json::to_value(&copy).unwrap();
        let why = &json["refused"]["why"]["not_landed_as_fetched"];
        assert_eq!(why["fetched"], 1_793_000_000, "{json}");
        assert_eq!(why["branch"], "main", "{json}");
        assert!(serde_json::to_value(&remote).unwrap()["refused"]["why"]["not_landed"].is_object());

        let text = copy.to_string();
        assert!(
            text.contains(
                "main had not landed 4f2a9c1 as last fetched 2026-10-26T07:33:20Z; \
                 ask again once the landing's remote answers"
            ),
            "{text}"
        );
        assert!(text.ends_with(&format!("it said: {GIT}")), "{text}");
        let text = remote.to_string();
        assert!(text.contains("main has not landed 4f2a9c1"), "{text}");
        assert!(
            !text.contains("fetched") && !text.contains("ask again"),
            "{text}"
        );
    }

    #[test]
    fn a_moment_reads_as_a_time_in_utc() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_709_251_199), "2024-02-29T23:59:59Z");
        assert_eq!(utc(1_709_251_200), "2024-03-01T00:00:00Z");
    }

    #[test]
    fn utc_seconds_reads_back_what_utc_writes() {
        for seconds in [
            0,
            951_782_400,
            1_709_251_199,
            1_709_251_200,
            1_793_000_000,
            4_102_444_800,
        ] {
            assert_eq!(utc_seconds(&utc(seconds)), Some(seconds), "{seconds}");
        }
    }

    #[test]
    fn utc_seconds_reads_nothing_of_another_form() {
        for text in [
            "",
            "2026-11-18",
            "2026-11-18T10:00:00",
            "2026-11-18T10:00:00+00:00",
            "2026-11-18T10:00:00.5Z",
            "2026-11-18 10:00:00Z",
            "2026-11-18t10:00:00z",
            " 2026-11-18T10:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-00-01T00:00:00Z",
            "2026-02-29T00:00:00Z",
            "2026-11-31T00:00:00Z",
            "2026-11-00T00:00:00Z",
            "2026-11-18T24:00:00Z",
            "2026-11-18T10:60:00Z",
            "2026-11-18T10:00:60Z",
            "1969-12-31T23:59:59Z",
            "２026-11-18T10:00:00Z",
            "-026-11-18T10:00:00Z",
        ] {
            assert_eq!(utc_seconds(text), None, "{text:?}");
        }
    }

    #[test]
    fn an_output_whose_entry_the_store_lacks_names_the_output_and_build_through_json() {
        let not = SeamError::refused(
            &Source::new(Seam::Store, "bound"),
            Why::NotInStore {
                output: OutputName::new("site"),
                build: BuildId::new("b7e1"),
            },
            None,
        );
        assert_eq!(round_trip(&not), not);
        let json = serde_json::to_value(&not).unwrap();
        let why = &json["refused"]["why"]["not_in_store"];
        assert_eq!(why["output"], "site", "{json}");
        assert_eq!(why["build"], "b7e1", "{json}");
    }

    #[test]
    fn the_history_answers_as_a_source_with_gits_words() {
        const GIT: &str = " ! [rejected]        lib-v1.3.0 -> lib-v1.3.0 (already exists)\n\
                           error: failed to push some refs to '/srv/shared.git'\n\
                           hint: Updates were rejected because the tag already exists in the remote.\n";
        let origin = Source::history("origin");
        assert_eq!(origin.seam, Seam::History);
        assert_eq!(origin.to_string(), "the history (git, origin)");
        assert_eq!(Source::history("local").profile, "git, local");
        let nots = [
            SeamError::refused(
                &Source::new(Seam::Landing, "fake"),
                Why::NotLanded {
                    branch: Branch::new("main"),
                    revision: Revision::new("4f2a9c1"),
                },
                None,
            ),
            SeamError::refused(
                &Source::history("local"),
                Why::DeclaredTwice {
                    first: ComponentName::new("lib"),
                    second: ComponentName::new("web"),
                    what: "prefix \"v\"".into(),
                },
                None,
            ),
            SeamError::refused(
                &origin,
                Why::NameHeld {
                    name: "lib-v1.3.0".into(),
                    revision: Revision::new("4f2a9c1"),
                    other: Revision::new("77b0e3d"),
                },
                Some(GIT.into()),
            ),
            SeamError::unreadable(&origin, "the tags of origin", Some(GIT.into())),
        ];
        for not in &nots {
            let back = round_trip(not);
            assert_eq!(&back, not);
            assert_eq!(back.source(), not.source());
        }
        let SeamError::Refused(r) = round_trip(&nots[2]) else {
            panic!("refused read back as another answer")
        };
        assert_eq!(r.source, Source::history("origin"));
        assert_eq!(r.said.unwrap().as_bytes(), GIT.as_bytes());
        let SeamError::Unreadable(u) = round_trip(&nots[3]) else {
            panic!("unreadable read back as another answer")
        };
        assert_eq!(u.said.unwrap().as_bytes(), GIT.as_bytes());
        let json = serde_json::to_value(&nots[2]).unwrap();
        assert_eq!(json["refused"]["source"]["seam"], "history", "{json}");
        assert_eq!(json["refused"]["why"]["name_held"]["other"], "77b0e3d");
    }

    #[test]
    fn the_host_answers_as_a_source_of_its_own() {
        let record = Source::host("/srv/repo.git/timber/published");
        assert_eq!(record.seam, Seam::Host);
        assert_eq!(record.profile, "/srv/repo.git/timber/published");
        assert_eq!(
            record.to_string(),
            "the host (/srv/repo.git/timber/published)"
        );
        let json = serde_json::to_value(&record).unwrap();
        assert_eq!(json["seam"], "host");
    }

    #[test]
    fn a_version_wanting_a_claim_names_it_and_the_signers_checked() {
        let version = ArtifactMeta::new(
            crate::Ecosystem::new("eco"),
            crate::EcosystemName::new("pkg"),
            crate::Version::new("1.3.0"),
        )
        .unwrap();
        let index = Digest::of(b"index");
        let named = |id: &str| crate::NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("{id}'s key"),
            kinds: vec![crate::ClaimKind::Verdict],
            checks: vec![crate::Check::new("test")],
            root: None,
        };
        let wanting = RequiredClaim {
            kind: crate::ClaimKind::Verdict,
            check: Some(crate::Check::new("test")),
            environment: None,
            signers: vec![named("landing"), named("gate")],
            asked_of: crate::AskedOf::Every,
        };
        let why = Why::VersionWanting {
            version,
            index: index.clone(),
            wanting,
            checked: vec![SignerId::new("landing"), SignerId::new("gate")],
        };
        assert_eq!(
            why.to_string(),
            format!(
                "eco pkg 1.3.0 at {index} wants a claim of verdict for the check test, \
                 made by none of the signers checked: landing, gate"
            )
        );
        let not = SeamError::refused(&Source::new(Seam::Policy, "bound"), why.clone(), None);
        assert_eq!(round_trip(&not), not);
        let json = serde_json::to_value(&not).unwrap();
        let wanting = &json["refused"]["why"]["version_wanting"];
        assert_eq!(wanting["version"]["version"], "1.3.0", "{json}");
        assert_eq!(wanting["index"], index.to_string(), "{json}");
        assert_eq!(wanting["wanting"]["kind"], "verdict", "{json}");
        assert_eq!(wanting["checked"], serde_json::json!(["landing", "gate"]));

        let Why::VersionWanting { version, .. } = why else {
            unreachable!()
        };
        let none = Why::VersionWanting {
            version,
            index: index.clone(),
            wanting: RequiredClaim {
                kind: crate::ClaimKind::Acceptance,
                check: None,
                environment: None,
                signers: vec![],
                asked_of: crate::AskedOf::Every,
            },
            checked: vec![],
        };
        assert_eq!(
            none.to_string(),
            format!(
                "eco pkg 1.3.0 at {index} wants a claim of acceptance, \
                 made by none of the signers checked: none"
            )
        );
    }

    #[test]
    fn the_refusals_of_publish_verify_and_status_keep_their_words_through_json() {
        let meta = ArtifactMeta::new(
            crate::Ecosystem::new("eco"),
            crate::EcosystemName::new("pkg"),
            crate::Version::new("1.3.0"),
        )
        .unwrap();
        let first = Digest::of(b"first");
        let now = Digest::of(b"now");
        let cases = [
            (
                store(),
                Why::NotPassed {
                    output: OutputName::new("site"),
                    build: BuildId::new("b7e1"),
                    outcome: Outcome::Fail,
                },
                "site came from build b7e1, whose outcome is fail".to_string(),
            ),
            (
                Source::new(Seam::Landing, "fake"),
                Why::Unnamed {
                    output: OutputName::new("site"),
                    build: BuildId::new("b7e1"),
                    carried: vec![BuildId::new("c001"), BuildId::new("c002")],
                },
                "which no verdict names; the verdicts name c001, c002".into(),
            ),
            (
                Source::host("/srv/repo/.config/timber.toml"),
                Why::NoProjection {
                    component: ComponentName::new("lib"),
                    output: OutputName::new("lib-pack"),
                },
                "lib names no projection for lib-pack".into(),
            ),
            (
                store(),
                Why::OtherBytes {
                    expected: first.clone(),
                    answered: now.clone(),
                },
                format!("named the bytes {now}, and their digest is {first}"),
            ),
            (
                Source::new(Seam::Projection, "fake"),
                Why::Differed {
                    artifact: meta.clone(),
                    first: Some(first.clone()),
                    now: now.clone(),
                },
                format!("eco pkg 1.3.0 packs to {now} and the index names {first}"),
            ),
            (
                Source::new(Seam::Projection, "fake"),
                Why::Differed {
                    artifact: meta,
                    first: None,
                    now: now.clone(),
                },
                format!("packs to {now} and the index names nothing"),
            ),
            (
                Source::host("/srv/repo.git/timber/published"),
                Why::KeptOther {
                    path: "/srv/repo.git/timber/published/lib/lib-v1.3.0.json".into(),
                },
                "lib/lib-v1.3.0.json already holds another entry".into(),
            ),
            (
                store(),
                Why::NotInStore {
                    output: OutputName::new("site"),
                    build: BuildId::new("b7e1"),
                },
                "site from b7e1: no cache entry in the store".into(),
            ),
            (
                Source::host("/srv/repo/.config/timber.toml"),
                Why::WhichComponent {
                    declared: vec![ComponentName::new("lib"), ComponentName::new("web")],
                },
                "several components are declared, lib, web, and none was named".into(),
            ),
        ];
        for (source, why, names) in cases {
            let text = why.to_string();
            assert!(text.contains(&names), "{text} does not name {names}");
            let not = SeamError::refused(&source, why, Some(WORDS.into()));
            let back = round_trip(&not);
            assert_eq!(back, not);
            assert_eq!(back.source(), &source);
            let SeamError::Refused(r) = back else {
                panic!("refused read back as another answer")
            };
            assert_eq!(r.said.unwrap().as_bytes(), WORDS.as_bytes());
        }
    }

    /// A channel of the component `lib`, spelled with it
    /// (a-channel-is-its-component-and-its-name).
    fn lib(name: &str) -> ChannelId {
        ChannelId::new(
            Some(ComponentName::new("lib")),
            crate::ChannelName::new(name),
        )
    }

    #[test]
    fn the_refusals_of_a_promotion_name_what_their_clauses_say_through_json() {
        let index = Digest::of(b"0.2.0's index");
        let cases = [
            (
                Why::Wanting {
                    kind: ClaimKind::Acceptance,
                    check: None,
                    environment: None,
                    signers: vec![SignerId::new("gate")],
                },
                "no acceptance counts under the policy, which lets gate make it".to_string(),
            ),
            (
                Why::Wanting {
                    kind: ClaimKind::Verdict,
                    check: Some(Check::new("test")),
                    environment: None,
                    signers: vec![SignerId::new("landing"), SignerId::new("ci")],
                },
                "no verdict of test counts under the policy, which lets landing, ci make it".into(),
            ),
            (
                Why::Wanting {
                    kind: ClaimKind::Report,
                    check: None,
                    environment: Some(EnvironmentName::new("first")),
                    signers: vec![],
                },
                "no report of first counts under the policy, which lets none make it".into(),
            ),
            (
                Why::ChannelAt {
                    channel: lib("stable"),
                    at: Some(Moved {
                        version: crate::Version::new("0.2.0"),
                        index: index.clone(),
                    }),
                },
                format!("lib/stable is at 0.2.0 ({index})"),
            ),
            (
                Why::ChannelAt {
                    channel: ChannelId::new(None, crate::ChannelName::new("stable")),
                    at: None,
                },
                "stable is empty".into(),
            ),
            (
                Why::NeverHeld {
                    channel: lib("stable"),
                    bound_to: lib("beta"),
                },
                "lib/stable is bound to lib/beta, whose chain never held the version".into(),
            ),
            (
                Why::NotApprover {
                    channel: lib("stable"),
                    asker: SignerId::new("laptop"),
                    approvers: vec![SignerId::new("release"), SignerId::new("gate")],
                },
                "laptop may not ask for lib/stable; ask one of release, gate: a person's move is signed by a member".into(),
            ),
            (
                Why::NotPromoter {
                    channel: lib("second"),
                    signer: SignerId::new("laptop"),
                    promoters: vec![SignerId::new("deployer")],
                },
                "laptop may not promote lib/second; its promoters are deployer".into(),
            ),
            (
                Why::MovesOnReports {
                    channel: lib("second"),
                    after: vec![EnvironmentName::new("us"), EnvironmentName::new("asia")],
                },
                "lib/second comes after us, asia, and the policy's move moves it on their reports; no person's move may move it".into(),
            ),
            (
                Why::MovesFrom {
                    channel: lib("stable"),
                    should: Some(Digest::of(b"0.1.0")),
                    names: Some(Digest::of(b"0.3.0")),
                },
                format!(
                    "the move at the head of lib/stable should move from {}, and it names {}",
                    Digest::of(b"0.1.0"),
                    Digest::of(b"0.3.0")
                ),
            ),
            (
                Why::MovesFrom {
                    channel: lib("stable"),
                    should: None,
                    names: Some(Digest::of(b"0.1.0")),
                },
                format!(
                    "the move at the head of lib/stable should move from nothing, and it names {}",
                    Digest::of(b"0.1.0")
                ),
            ),
            (
                Why::CauseUnfit {
                    channel: lib("stable"),
                    cause: Some(Cause::Publish {
                        revision: Revision::new("4f2a9c1"),
                        index: Digest::of(b"index"),
                    }),
                    moves: Moves::Promotion,
                },
                format!(
                    "the policy's move of lib/stable names the publish of {} at 4f2a9c1, and lib/stable follows no publish",
                    Digest::of(b"index")
                ),
            ),
            (
                Why::CauseUnfit {
                    channel: lib("beta"),
                    cause: Some(Cause::Reports(vec![Digest::of(b"report")])),
                    moves: Moves::EachPublish { prereleases: false },
                },
                format!(
                    "the policy's move of lib/beta names the reports {}, and lib/beta follows each publish",
                    Digest::of(b"report")
                ),
            ),
            (
                Why::CauseUnfit {
                    channel: lib("second"),
                    cause: None,
                    moves: Moves::Bound {
                        to: crate::ChannelName::new("first"),
                        after: vec![EnvironmentName::new("first")],
                    },
                },
                "the policy's move of lib/second names no cause, and lib/second comes after first".into(),
            ),
            (
                Why::NoAskersKind {
                    channel: lib("stable"),
                    claim: Digest::of(b"gate's promotion"),
                    signer: Some(SignerId::new("gate")),
                },
                format!(
                    "the promotion {} of lib/stable, signed by gate, names no asker's kind and counts for no move",
                    Digest::of(b"gate's promotion")
                ),
            ),
            (
                Why::NoAskersKind {
                    channel: lib("stable"),
                    claim: Digest::of(b"a promotion two signed"),
                    signer: None,
                },
                format!(
                    "the promotion {} of lib/stable, signed by no one signer, names no asker's kind and counts for no move",
                    Digest::of(b"a promotion two signed")
                ),
            ),
        ];
        for (why, names) in cases {
            let text = why.to_string();
            assert!(text.contains(&names), "{text} does not name {names}");
            let not =
                SeamError::refused(&Source::new(Seam::Ledger, "fake"), why, Some(WORDS.into()));
            let back = round_trip(&not);
            assert_eq!(back, not);
            let SeamError::Refused(r) = back else {
                panic!("refused read back as another answer")
            };
            assert_eq!(r.said.unwrap().as_bytes(), WORDS.as_bytes());
        }
    }

    fn ran(branch: Option<&str>) -> Ran {
        Ran {
            branch: branch.map(Branch::new),
            revision: Revision::new("4f2a9c1"),
        }
    }

    #[test]
    fn the_refusals_of_a_moves_run_and_a_versions_build_record_read_back() {
        let artifact = Digest::of(b"notes");
        let cases = [
            (
                Why::MoveRun {
                    signer: SignerId::new("main"),
                    branch: Branch::new("main"),
                    ran: None,
                },
                "main's move was made in no run, and the policy's move counts only made in a run on main".to_string(),
            ),
            (
                Why::MoveRun {
                    signer: SignerId::new("dev-ci"),
                    branch: Branch::new("main"),
                    ran: Some(ran(Some("dev"))),
                },
                "dev-ci's move was made in a run on dev at 4f2a9c1, and the policy's move counts only made in a run on main".into(),
            ),
            (
                Why::MoveRun {
                    signer: SignerId::new("main"),
                    branch: Branch::new("main"),
                    ran: Some(ran(None)),
                },
                "main's move was made in a run on no branch at 4f2a9c1".into(),
            ),
            (
                Why::BuildRecord {
                    artifact: artifact.clone(),
                    branch: Branch::new("main"),
                    revision: Revision::new("9e0b2d4"),
                    why: Unbuilt::NoProvenance,
                },
                format!("the artifact {artifact} has no build record made in a run on main at 9e0b2d4: no promoter's provenance made in a run is found"),
            ),
            (
                Why::BuildRecord {
                    artifact: artifact.clone(),
                    branch: Branch::new("main"),
                    revision: Revision::new("9e0b2d4"),
                    why: Unbuilt::NoRun {
                        signer: SignerId::new("laptop"),
                    },
                },
                "laptop's provenance was made in no run".into(),
            ),
            (
                Why::BuildRecord {
                    artifact: artifact.clone(),
                    branch: Branch::new("main"),
                    revision: Revision::new("9e0b2d4"),
                    why: Unbuilt::OtherBranch {
                        signer: SignerId::new("main"),
                        ran: ran(Some("dev")),
                    },
                },
                "main's provenance was made in a run on dev at 4f2a9c1".into(),
            ),
            (
                Why::BuildRecord {
                    artifact: artifact.clone(),
                    branch: Branch::new("main"),
                    revision: Revision::new("9e0b2d4"),
                    why: Unbuilt::OtherRevision {
                        signer: SignerId::new("main"),
                        ran: ran(Some("main")),
                    },
                },
                "main's provenance was made in a run on main at 4f2a9c1".into(),
            ),
            (
                Why::PersonInRun {
                    signer: SignerId::new("main"),
                    ran: ran(Some("main")),
                },
                "main signed a person's move in a run on main at 4f2a9c1, and a CI job never signs a person's move".into(),
            ),
        ];
        for (why, names) in cases {
            let text = why.to_string();
            assert!(text.contains(&names), "{text} does not name {names}");
            crate::round_trip(why.clone());
            let not =
                SeamError::refused(&Source::new(Seam::Policy, "fake"), why, Some(WORDS.into()));
            assert_eq!(round_trip(&not), not);
        }
        let json = serde_json::to_value(Why::MoveRun {
            signer: SignerId::new("main"),
            branch: Branch::new("main"),
            ran: None,
        })
        .unwrap();
        assert_eq!(json["move_run"]["ran"], serde_json::Value::Null, "{json}");
    }

    #[test]
    fn the_refusals_of_a_persons_move_and_its_member_read_back() {
        let stable = ChannelId {
            component: None,
            name: crate::ChannelName::new("stable"),
        };
        let cases = [
            (
                Why::NotAMember {
                    channel: stable.clone(),
                    signer: SignerId::new("desk"),
                },
                "desk signed a person's move of stable and is no member; a person's move is signed by a member",
            ),
            (
                Why::NotAPersonsMove {
                    asker: Some(Asker::Ci),
                },
                "the signed move names ci as its asker's kind; a signed move recorded is a person's",
            ),
            (
                Why::NotAPersonsMove { asker: None },
                "the signed move names no asker's kind; a signed move recorded is a person's",
            ),
            (
                Why::PersonsMoveFilled {
                    cause: None,
                    asked_by: Some(SignerId::new("chuck")),
                },
                "the signed move names chuck as who asked; a person's move names no cause and no one who asked",
            ),
            (
                Why::PersonsMoveFilled {
                    cause: Some(Cause::Reports(vec![Digest::of(b"report")])),
                    asked_by: None,
                },
                "as its cause; a person's move names no cause and no one who asked",
            ),
            (
                Why::NoMember {
                    channel: stable.clone(),
                },
                "no member may sign a person's move of stable",
            ),
        ];
        for (why, names) in cases {
            let text = why.to_string();
            assert!(text.contains(names), "{text} does not name {names}");
            crate::round_trip(why.clone());
            let not =
                SeamError::refused(&Source::new(Seam::Policy, "fake"), why, Some(WORDS.into()));
            assert_eq!(round_trip(&not), not);
        }
    }

    #[test]
    fn a_wanting_with_no_environment_writes_none_and_reads_back_with_none() {
        let why = Why::Wanting {
            kind: ClaimKind::Acceptance,
            check: None,
            environment: None,
            signers: vec![SignerId::new("gate")],
        };
        let json = serde_json::to_value(&why).unwrap();
        assert!(json["wanting"].get("environment").is_none(), "{json}");
        let report = Why::Wanting {
            kind: ClaimKind::Report,
            check: None,
            environment: Some(EnvironmentName::new("first")),
            signers: vec![SignerId::new("deployer")],
        };
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["wanting"]["environment"], "first", "{json}");
        crate::round_trip(report);
    }

    #[test]
    fn the_refusal_of_an_apply_names_the_targets_digest_and_the_heads_through_json() {
        let (head, desired) = (Digest::of(b"i2"), Digest::of(b"i1"));
        let why = Why::Desired {
            channel: lib("beta"),
            head: head.clone(),
            desired: desired.clone(),
        };
        let text = why.to_string();
        let names =
            format!("the target answers {desired} for lib/beta, whose chain's head is at {head}");
        assert_eq!(text, names);
        let not = SeamError::refused(&Source::new(Seam::Target, "fake"), why, None);
        assert_eq!(round_trip(&not), not);
    }

    fn moved() -> Why {
        Why::RootMoved {
            from: RepositoryName {
                owner: "acme".into(),
                name: "app".into(),
            },
            to: RepositoryName {
                owner: "acme".into(),
                name: "site".into(),
            },
        }
    }

    #[test]
    fn a_root_moved_reads_where_the_history_went() {
        assert_eq!(moved().to_string(), "acme/app's history moved to acme/site");
        let not = SeamError::refused(&store(), moved(), None);
        assert_eq!(
            not.to_string(),
            "the store (fake) refused: acme/app's history moved to acme/site"
        );
    }

    #[test]
    fn a_root_moved_round_trips_through_json() {
        let not = SeamError::refused(&store(), moved(), Some(WORDS.into()));
        assert_eq!(round_trip(&not), not);
        let json = serde_json::to_value(&not).unwrap();
        let why = &json["refused"]["why"]["root_moved"];
        assert_eq!(why["from"]["owner"], "acme", "{json}");
        assert_eq!(why["from"]["name"], "app", "{json}");
        assert_eq!(why["to"]["name"], "site", "{json}");
        crate::round_trip(moved());
    }
}
