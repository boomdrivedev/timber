//! `timber status`: where each channel the policy declares is and the
//! chain of promotions that put it there, read from the drive store on any
//! machine, with the notes of every version the chain moved it to, its
//! changelog, rendered again from the repository's own history as a
//! rebuild recovers them; beside which versions of which components this
//! host published, from which revisions, at which index, answered from
//! the drive store alone, each with its notes rendered again from the
//! repository's own history
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! every-surface-renders-the-one-cores-answer,
//! absent-refused-and-unreadable-are-three-answers,
//! a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
//! every-record-is-readable-with-no-timber-process-running,
//! a-channel-is-its-component-and-its-name,
//! a-versions-notes-are-rendered-by-the-version-rules-tool).
//!
//! Status asks the landing, the policy and the drive store, which holds the
//! chains, the record and the installations' reports in timber's store
//! for the drive, and the history its notes are rendered from; it asks
//! the bound store nothing, and records nothing through the drive store
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
//! status-reads-what-an-environment-runs-from-its-reports). It asks
//! no target and no projection, and tells each report through the signer
//! profiles bound, which status binds to verify reaching no service
//! (the-key-service-signer-takes-a-p-256-key-by-its-arn). Every reader of
//! one drive store, one store and one history is answered one version per
//! channel, and the same notes for each version its chain moved it to, as
//! of when it asked, and a chain or reports read as last read say
//! when. Each part, each channel, each installation and each version's
//! notes carries its own answer, so absent, refused and unreadable are
//! kept apart at every depth
//! (absent-refused-and-unreadable-are-three-answers), and every surface
//! renders the one answer made here
//! (every-surface-renders-the-one-cores-answer).
//!
//! Beside the channels and the record, the installations are a part of
//! their own: every installation the policy declares at the landed head,
//! with what it should run, its channel's head as the channels part reads
//! it, what it runs, its newest counted report, its state and what its
//! channel moves on, beside one that is behind the notes of every version
//! between what it runs and what it should, rendered once per ask with
//! the channels' changelogs, and four counts beside them
//! (status-reads-what-an-environment-runs-from-its-reports,
//! a-versions-notes-are-rendered-by-the-version-rules-tool). The landed
//! head, the policy and each chain are read once, and both parts are made
//! from them, so they never disagree on a head
//! (a-channels-head-is-read-from-its-chain). One repository's row of
//! every channel's head and its installations' counts is made from its
//! status answer alone, so the host's serving process shows every
//! repository it knows together from the one core.
//!
//! A channel whose policy requires checks of a version carries how each
//! stands for the newest version it can take, judged by the code that
//! judges a move ([`crate::checks`]) at the revision the record names, so
//! no store is asked
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//! Status decides nothing, so results the landing answers as last fetched
//! are shown, with when and its words.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize, Serializer};
use serde_json::json;
use timber_seams::{
    qualify_command, AppliedBy, AppliedTo, Audience, Branch, ChannelId, ChannelName, CheckStanding,
    ClaimKind, Component, ComponentName, DeclaredChannel, DeclaredInstallation, Digest, DriveStore,
    InstallationName, NamedSigner, Publish, Read, RequiredClaim, Revision, Satisfied, Seam,
    SeamError, SeamResult, Seams, SetupName, SignerId, Source, Standing, StoreSync, Team,
    UnknownKey, Version,
};

use crate::check::{self, by_precedence, by_version, Chained, Found, Placing};
use crate::checks::{self, Requiring};
use crate::counted::move_counts;
use crate::moves::Counting;
use crate::promotion::{channel_and_head, HeadMove};
use crate::runs::{StartShown, Starts};
use crate::waiting::{self, Unversioned};
use crate::{
    also, answer_json, channels_at, declared, kept_reports, names, newest_of, notes, policy_at,
    reporters, Channel, Governed, History, Landed, Noted, RepositoryName, SignerEntries, Tag,
    VersionsOf, BOUND, LOCAL,
};

/// What status is asked: every version this host published, or those of
/// one component, of one revision, or both.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusAsk {
    pub component: Option<ComponentName>,
    pub revision: Option<Revision>,
}

/// Per component, the versions the drive store holds the publishes of,
/// ordered by the version rules
/// (timbers-records-are-events-of-its-store-for-each-drive).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Status {
    pub components: Vec<Versions>,
}

/// One component's versions this host published.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Versions {
    pub component: ComponentName,
    pub versions: Vec<Shown>,
}

/// A version as status shows it: its entry, and, where the entry names
/// the commits its notes were rendered from, those notes rendered
/// again, or why they cannot be
/// (a-versions-notes-are-rendered-by-the-version-rules-tool); and, where
/// status read the installations beside it, each installation that runs
/// it, or the installations part's answer where that part is not
/// answered (a-follow-carries-where-the-publisher-runs-each-version).
/// [`status`], which reads the drive's store alone, leaves `runs` none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub entry: Publish,
    pub notes: Option<SeamResult<String>>,
    pub runs: Option<SeamResult<Vec<RunsOn>>>,
}

/// One installation that runs a version: its name, the time its target
/// says it converged, which status shows as since when, and the moment of
/// the apply that reported it, `reported_at` in its JSON, which orders the
/// reports; each copied from
/// the installation's newest counted report, as the installations part
/// reads it (a-follow-carries-where-the-publisher-runs-each-version).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RunsOn {
    pub installation: InstallationName,
    pub converged_at: String,
    #[serde(rename = "reported_at", with = "timber_seams::utc_text")]
    pub at: u64,
}

/// The entry's fields, with `notes` the notes in the one answer form
/// where the entry names any, and `runs` where each installation that
/// runs it in the one answer form where status read it; the commits the
/// notes were rendered from are the record's file's to tell.
impl Serialize for Shown {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut value = json!(self.entry);
        if let Some(notes) = &self.notes {
            value["notes"] = answer_json(notes);
        }
        if let Some(runs) = &self.runs {
            value["runs"] = answer_json(runs);
        }
        value.serialize(serializer)
    }
}

/// The versions `ask` names, read from the drive store's publishes and
/// nothing else, ordered by component and then by the version rules, each
/// with its notes rendered from `history`'s commits; absent when the
/// drive store holds none of them, its own answer where it cannot read them
/// (absent-refused-and-unreadable-are-three-answers,
/// a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// timbers-records-are-events-of-its-store-for-each-drive). One version's
/// notes that cannot be read leave every version answered.
pub fn status(
    drive_store: &dyn DriveStore,
    history: &History,
    ask: &StatusAsk,
) -> SeamResult<Status> {
    versions_held(drive_store, ask, |entry, noted| {
        notes_of(history, entry, noted)
    })
}

/// The versions `ask` names, as [`status`] orders and answers them, the
/// notes of each whose publish names any as `notes_of` gives them.
pub(crate) fn versions_held(
    drive_store: &dyn DriveStore,
    ask: &StatusAsk,
    notes_of: impl Fn(&Publish, &Noted) -> SeamResult<String>,
) -> SeamResult<Status> {
    let mut entries: Vec<Publish> = drive_store
        .published(ask.component.as_ref())?
        .into_iter()
        .filter(|p| ask.revision.as_ref().is_none_or(|r| *r == p.revision))
        .collect();
    if entries.is_empty() {
        let mut what = String::from("version it published");
        if let Some(component) = &ask.component {
            what.push_str(&format!(" of {component}"));
        }
        if let Some(revision) = &ask.revision {
            what.push_str(&format!(" at {revision}"));
        }
        return Err(SeamError::absent(
            &Source::new(Seam::DriveStore, BOUND),
            what,
        ));
    }
    entries.sort_by(|a, b| {
        a.component
            .cmp(&b.component)
            .then_with(|| by_version(&a.version, &b.version))
    });
    let mut components: Vec<Versions> = Vec::new();
    for entry in entries {
        let shown = Shown {
            notes: entry
                .notes
                .as_ref()
                .map(|notes| notes_of(&entry, &notes.from)),
            runs: None,
            entry,
        };
        match components.last_mut() {
            Some(last) if last.component == shown.entry.component => last.versions.push(shown),
            _ => components.push(Versions {
                component: shown.entry.component.clone(),
                versions: vec![shown],
            }),
        }
    }
    Ok(Status { components })
}

/// `entry`'s notes, the commits `noted` names read from the local history
/// and rendered as a publish renders them, under the template its revision
/// holds (a-versions-notes-are-rendered-by-the-version-rules-tool);
/// unreadable naming a commit the history no longer holds
/// (absent-refused-and-unreadable-are-three-answers).
fn notes_of(history: &History, entry: &Publish, noted: &Noted) -> SeamResult<String> {
    let rendered = notes::render(
        history,
        &entry.component,
        &entry.version,
        &entry.tag,
        &entry.revision,
        noted,
    )?;
    Ok(rendered.text)
}

/// What the whole of status is asked: the branch whose landed head holds
/// the policy, one component for both parts or every one, one revision
/// for the record's part or every one, and the asker's moment, in
/// seconds since the Unix epoch, so the core reads no clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OverviewAsk {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub revision: Option<Revision>,
    pub at: u64,
}

/// The whole of status, as of `asked_at`: the channels, read from the
/// drive store, and beside them the drive store's sync; the installations,
/// read from their channels' chains and the drive store's reports; and the
/// versions published, from the drive store's publishes; each part its own
/// answer (timbers-records-are-events-of-its-store-for-each-drive,
/// a-refused-push-waits-on-its-copy-and-is-shown).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Overview {
    pub branch: Branch,
    #[serde(with = "timber_seams::utc_text")]
    pub asked_at: u64,
    #[serde(serialize_with = "one_answer")]
    pub channels: SeamResult<Channels>,
    #[serde(serialize_with = "one_answer")]
    pub sync: SeamResult<StoreSync>,
    #[serde(serialize_with = "one_answer")]
    pub installations: SeamResult<Installations>,
    #[serde(serialize_with = "one_answer")]
    pub published: SeamResult<Status>,
    /// The merges that changed each component the policy at the head declares
    /// since its newest version, each component with one or more; empty too
    /// where the channels are not answered, whose answer says why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<Unversioned>,
    /// Each key that timber does not know and that an older policy was read
    /// without: at a version's own revision, for its notes, or at the one a
    /// channel's move names, for the check results that move counted
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_keys: Vec<UnknownKey>,
}

/// The channels the policy declares at `revision`, the branch's landed
/// head, in the policy seam's order, and how the landing read the head
/// as landed: from itself, or from the host's copy as last fetched
/// (a-channel-is-its-component-and-its-name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Channels {
    pub revision: Revision,
    pub landing: Read,
    pub channels: Vec<ChannelStatus>,
}

/// One channel as the policy declares it, where its chain in the drive store
/// puts it, its own answer
/// (absent-refused-and-unreadable-are-three-answers), and its changelog:
/// the notes of every version its chain moved it to, by version and
/// index, oldest first as the chain is held, none where the channel is
/// empty or its chain is not answered
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// a-versions-notes-are-rendered-by-the-version-rules-tool); and how each
/// check its policy requires of a version stands, an answer of its own,
/// `None` and left out where the policy requires none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChannelStatus {
    #[serde(flatten)]
    pub declared: DeclaredChannel,
    #[serde(serialize_with = "one_answer")]
    pub at: SeamResult<Channel>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "some_answer"
    )]
    pub checks: Option<SeamResult<ChannelChecks>>,
    pub notes: Vec<Logged>,
}

/// How each check a channel requires stands for the newest version it can
/// take: that version, the revision its record names, each check in the
/// policy's order, how the landing read the results, from itself or
/// from the host's copy as last fetched, and, where one is missing, the
/// command that asks for it
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChannelChecks {
    pub version: Version,
    pub revision: Revision,
    pub landing: Read,
    pub checks: Vec<CheckStanding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
}

/// The notes of one version a channel's chain moved it to, each
/// promotion to it shown with them: rendered again from the history, or
/// why they cannot be, never absent, since the version's index carries
/// them (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Logged {
    pub version: Version,
    pub index: Digest,
    #[serde(serialize_with = "one_answer")]
    pub notes: SeamResult<String>,
}

impl ChannelStatus {
    pub fn name(&self) -> &ChannelName {
        &self.declared.channel.name
    }
}

/// An inner answer in the one form every surface renders.
fn one_answer<T: Serialize, S: Serializer>(
    answer: &SeamResult<T>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    answer_json(answer).serialize(serializer)
}

fn record_ask(ask: &OverviewAsk) -> StatusAsk {
    StatusAsk {
        component: ask.component.clone(),
        revision: ask.revision.clone(),
    }
}

/// What one ask reads once, which both the channels and the installations
/// are made from: the branch's head, landed, and the channels the policy
/// lists at it of the component asked, each with its chain as the drive store
/// answers it.
pub(crate) struct Heads {
    head: Revision,
    landed: Landed,
    /// What the branch may reach.
    governed: Governed,
    listed: Vec<Listed>,
}

/// One channel the policy lists, its chain as the drive store answers it,
/// and the move at that chain's head as its signer made it, from the same
/// read, none where the chain is empty or is not answered.
pub(crate) struct Listed {
    declared: DeclaredChannel,
    at: SeamResult<Channel>,
    head: Option<HeadMove>,
}

impl Heads {
    /// `channel` as this ask read it, `None` where the policy lists no such
    /// channel.
    pub(crate) fn of(&self, channel: &ChannelId) -> Option<&Listed> {
        self.listed.iter().find(|l| l.declared.channel == *channel)
    }

    /// Whose versions the channels read here take: the default branch's, or
    /// the bolt's whose own they are.
    fn versions(&self) -> VersionsOf {
        match self.governed.is_the_default() {
            true => VersionsOf::Default,
            false => VersionsOf::bolt(self.landed.branch()),
        }
    }
}

/// The branch's head, landed, and every channel the policy at it declares,
/// of `ask.component` where it names one, each with its chain as the
/// drive store answers it, read once (a-channel-is-its-component-and-its-name).
/// The head not landed is refused before the policy is read
/// (the-policy-is-read-from-a-landed-revision), and refused as not landed
/// as last fetched where the landing read that from its copy; a head
/// landed as last fetched is answered as one landed on the remote, saying
/// so. A channel's absent, refused or unreadable chain is that channel's
/// answer, never the whole one's
/// (absent-refused-and-unreadable-are-three-answers,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn heads(seams: &Seams, history: &History, ask: &OverviewAsk) -> SeamResult<Heads> {
    let head = history.head(&ask.branch)?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    listing(seams, history, landed, ask.component.as_ref())
}

/// The channels that the policy at the branch's head, `landed`, declares,
/// of `component` where it names one, each with its chain ([`heads`]); of
/// another branch than the default one, its own channel alone ([`Governed`]).
pub(crate) fn listing(
    seams: &Seams,
    history: &History,
    landed: Landed,
    component: Option<&ComponentName>,
) -> SeamResult<Heads> {
    // The drive store reads each chain across the roots the record of claimed
    // versions names; a record that cannot be read leaves it reading the
    // bound root alone, and status answers what it reads.
    let _ = crate::carry::hand_roots(seams, history, &landed);
    let governed = Governed::of(seams, landed.branch())?;
    let listed = channels_at(seams.policy.as_ref(), &landed)?
        .into_iter()
        .filter(|c| governed.governs(&c.channel))
        .filter(|c| component.is_none_or(|named| c.channel.component_name() == *named))
        .map(|declared| {
            let read = channel_and_head(seams.drive_store.as_ref(), &declared.channel);
            let (at, head) = match read {
                Ok((at, head)) => (Ok(at), head),
                Err(not) => (Err(not), None),
            };
            Listed { declared, at, head }
        })
        .collect();
    Ok(Heads {
        head: landed.revision().clone(),
        landed,
        governed,
        listed,
    })
}

/// Every channel `heads` read, each with its chain and the notes of
/// every version the chain moved it to, oldest first and each version
/// once; a version's notes that cannot be rendered are that version's
/// answer, never the channel's
/// (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn channels_part(
    seams: &Seams,
    history: &History,
    heads: &Heads,
    changelog: &mut Changelog<'_>,
) -> Channels {
    Channels {
        revision: heads.head.clone(),
        landing: heads.landed.read().clone(),
        channels: heads
            .listed
            .iter()
            .map(|listed| {
                let Listed { declared, at, .. } = listed;
                let notes = match at {
                    Ok(Channel::At { chain, .. }) => {
                        let component = declared.channel.component_name();
                        let mut logged: Vec<Logged> = Vec::new();
                        for (_, promotion) in chain {
                            let to = &promotion.to;
                            if logged
                                .iter()
                                .any(|l| l.version == to.version && l.index == to.index)
                            {
                                continue;
                            }
                            logged.push(Logged {
                                version: to.version.clone(),
                                index: to.index.clone(),
                                notes: changelog.notes(&component, &to.version),
                            });
                        }
                        logged
                    }
                    Ok(Channel::Empty { .. }) | Err(_) => Vec::new(),
                };
                ChannelStatus {
                    declared: declared.clone(),
                    at: at.clone(),
                    checks: channel_checks(
                        seams,
                        history,
                        heads,
                        listed,
                        &mut changelog.unknown_keys,
                    )
                    .transpose(),
                    notes,
                }
            })
            .collect(),
    }
}

/// How each check that the policy at the landed head requires for
/// `listed` stands for the newest version it can take ([`newest_for`],
/// [`standings`]); `None`, with nothing of the record or the landing asked,
/// where it requires none.
fn channel_checks(
    seams: &Seams,
    history: &History,
    heads: &Heads,
    listed: &Listed,
    unknown_keys: &mut Vec<UnknownKey>,
) -> SeamResult<Option<ChannelChecks>> {
    let required = policy_at(
        seams.policy.as_ref(),
        &heads.landed,
        &Audience::Channel(listed.declared.channel.clone()),
    )?;
    let required = required.claims();
    if !required.iter().any(|claim| claim.kind == ClaimKind::Check) {
        return Ok(None);
    }
    let newest = newest_for(seams.drive_store.as_ref(), heads, &listed.declared)?;
    let of = Judged {
        listed,
        required,
        publish: &newest,
    };
    let stand = standings(seams, history, heads, &of, unknown_keys)?;
    let lacks = |stand: &Stand| {
        let missing = |check: &CheckStanding| matches!(check.standing, Standing::Missing { .. });
        stand.checks.standings.iter().any(missing)
    };
    Ok(stand.map(|stand| ChannelChecks {
        ask: lacks(&stand).then(|| qualify_command(&listed.declared.channel, &newest.version)),
        version: newest.version,
        revision: newest.revision,
        landing: stand.checks.read,
        checks: stand.checks.standings,
    }))
}

/// Whose checks are judged: the channel `listed`, what its policy at the
/// landed head `required` of a version, and the version's record.
#[derive(Clone, Copy)]
pub(crate) struct Judged<'a> {
    pub listed: &'a Listed,
    pub required: &'a [RequiredClaim],
    pub publish: &'a Publish,
}

/// How each check required stands, and the claims that the channel's head
/// counted for that version, which an act judges beside them
/// ([`checks::Checks::acted_on`]).
pub(crate) struct Stand {
    pub checks: checks::Checks,
    pub counted: Vec<Digest>,
}

/// How each check that a channel requires stands for the version recorded,
/// judged as a move judges it ([`checks::judged`]) at the revision the
/// record names, what the chain's head counted counting where the head is
/// that version and counts ([`counted_at_head`]), through its signer's
/// entry at the revision that move names. Status and `timber qualify` both
/// ask it, so the two and an apply agree; `None`, with nothing of the
/// landing asked, where none is required.
pub(crate) fn standings(
    seams: &Seams,
    history: &History,
    heads: &Heads,
    of: &Judged<'_>,
    unknown_keys: &mut Vec<UnknownKey>,
) -> SeamResult<Option<Stand>> {
    if !of
        .required
        .iter()
        .any(|claim| claim.kind == ClaimKind::Check)
    {
        return Ok(None);
    }
    let policy = seams.policy.as_ref();
    let counted = counted_at_head(seams, history, heads, of.listed, of.publish, unknown_keys)?;
    let mut entries = SignerEntries::at_head(policy, &heads.head, &heads.head)?;
    if let Some(satisfied) = counted {
        let branch = heads.landed.branch();
        let landed = Landed::check(seams.landing.as_ref(), branch, &satisfied.revision)?;
        entries.counted_by(policy, &landed, &satisfied.claims)?;
        also(unknown_keys, entries.unknown_keys().to_vec());
    }
    // A head that counts is judged by the results of the address that it
    // names, as an apply of it judges them.
    let own = names::own(seams);
    let head = counted.and(of.listed.head.as_ref());
    let beside = head.map(|head| names::Beside::claim(&own, &head.envelope));
    let counted = counted.map_or(&[][..], |satisfied| satisfied.claims.as_slice());
    let revision = &of.publish.revision;
    let requiring = Requiring {
        signers: &seams.signers,
        entries: &entries,
        policy,
        repository: match &beside {
            Some(beside) => beside,
            None => &own,
        },
        required: of.required,
        read_at: &heads.head,
        revision,
        counted,
    };
    let judged = checks::judged(&requiring, |_| seams.landing.checks_at(revision))?;
    Ok(judged.map(|checks| Stand {
        checks,
        counted: counted.to_vec(),
    }))
}

/// What the move at the head of `listed`'s chain counted, where it is a move
/// to `publish`'s version and counts; none otherwise, a head that an apply
/// would refuse among them, since a chain can hold a forged move, and the
/// results that one names prove nothing (offering-is-never-trusting). The
/// move passes each step of an apply's check that reads no version's store:
/// its signature and its run ([`move_counts`]), the policy that it names
/// ([`check::policy_of_move`]) and its place in the chain, a bound channel's
/// told by that policy ([`check::placed`], [`Counting::read_at`]). The steps that status leaves out read the version's
/// store, which status asks nothing
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target); they can
/// refuse a move for what its artifacts lack, and say nothing of who made
/// it. A step that cannot be read is the answer.
fn counted_at_head<'l>(
    seams: &Seams,
    history: &History,
    heads: &Heads,
    listed: &'l Listed,
    publish: &Publish,
    unknown_keys: &mut Vec<UnknownKey>,
) -> SeamResult<Option<&'l Satisfied>> {
    let head = match &listed.head {
        Some(head) if head.promotion.to.index == publish.index => head,
        _ => return Ok(None),
    };
    let (declared, promotion) = (&listed.declared, &head.promotion);
    let counts = move_counts(
        seams,
        history,
        &heads.landed,
        declared,
        &head.envelope,
        promotion,
    )
    .and_then(|left_out| {
        let moved = Placing {
            listed: declared,
            promotion,
            revision: &head.revision,
            before: head.before.as_ref(),
        };
        let found = || {
            Ok(Found {
                revision: publish.revision.clone(),
                results: None,
                store: publish.store.clone(),
            })
        };
        let (named, landing) = (&promotion.policy.revision, &publish.revision);
        let named = check::policy_of_move(seams, history, &heads.landed, named, landing)?;
        let bound = Counting::of(seams, history, &heads.landed)
            .last_read()
            .read_at(&named);
        check::placed(&bound, &moved, &found)?;
        Ok(left_out)
    });
    match counts {
        Ok(left_out) => {
            also(unknown_keys, left_out);
            Ok(Some(&promotion.policy))
        }
        Err(SeamError::Refused(_)) => Ok(None),
        Err(not) => Err(not),
    }
}

/// The publish of the newest version, by semantic version, that `declared`
/// can take: of those the chain of the channel it is bound to moved to, or
/// for a channel bound to none, of those its component's record holds. A
/// channel of the default branch reads its versions alone, and a bolt's own
/// that bolt's, so no version of a bolt stands for one of main's
/// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count). Absent naming the channel followed where its chain is empty, the
/// component where its record holds no version, and the version where the
/// record holds no publish of it, which names its revision
/// (absent-refused-and-unreadable-are-three-answers).
pub(crate) fn newest_for(
    drive_store: &dyn DriveStore,
    heads: &Heads,
    declared: &DeclaredChannel,
) -> SeamResult<Publish> {
    let component = declared.channel.component_name();
    let of = heads.versions();
    let absent = |what: String| SeamError::absent(&Source::new(Seam::DriveStore, BOUND), what);
    let newest = match declared.bound_channel() {
        None => None,
        Some(bound) => {
            let listed = heads.of(&bound).ok_or_else(|| unlisted(heads, &bound))?;
            let chain = match listed.at.as_ref().map_err(SeamError::clone)? {
                Channel::At { chain, .. } => chain.as_slice(),
                Channel::Empty { .. } => &[],
            };
            let newest = chain
                .iter()
                .map(|(_, promotion)| &promotion.to)
                .filter(|to| of.names(&to.version))
                .max_by(|a, b| by_version(&a.version, &b.version))
                .ok_or_else(|| absent(format!("version {} of {component} holds", bound.name)))?;
            Some(newest)
        }
    };
    let published = drive_store.published(Some(&component))?;
    match newest {
        Some(to) => published
            .into_iter()
            .find(|p| p.version == to.version && p.index == to.index)
            .ok_or_else(|| {
                absent(format!(
                    "publish of {component} {} at {}",
                    to.version, to.index
                ))
            }),
        None => published
            .into_iter()
            .filter(|p| of.names(&p.version))
            .max_by(|a, b| by_version(&a.version, &b.version))
            .ok_or_else(|| absent(format!("version published of {component}"))),
    }
}

/// What one ask of the channels reads toward their notes: the
/// components the policy at the landed head declares, read once, each
/// component's tags that head reaches, read once, and each component's
/// version's notes, rendered once and shared by every channel that
/// moved to it, with each key that the policy at a version's own revision
/// was read without
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
struct Changelog<'a> {
    seams: &'a Seams,
    history: &'a History,
    head: &'a Landed,
    components: SeamResult<Vec<Component>>,
    tags: BTreeMap<ComponentName, SeamResult<Vec<Tag>>>,
    rendered: BTreeMap<(ComponentName, Version), SeamResult<String>>,
    unknown_keys: Vec<UnknownKey>,
}

impl<'a> Changelog<'a> {
    /// What one ask renders its notes with, nothing read yet but the
    /// components the policy at the landed `head` declares.
    fn new(seams: &'a Seams, history: &'a History, head: &'a Landed) -> Changelog<'a> {
        Changelog {
            seams,
            history,
            head,
            components: declared(seams.policy.as_ref(), head).map(|d| d.components),
            tags: BTreeMap::new(),
            rendered: BTreeMap::new(),
            unknown_keys: Vec::new(),
        }
    }

    /// The notes of `component` at `version`, rendered on the first ask
    /// and the same answer on every ask after; unreadable naming them
    /// where the policy at the landed head declares no such component,
    /// one renamed since, and the policy's own answer where it cannot be
    /// read.
    fn notes(&mut self, component: &ComponentName, version: &Version) -> SeamResult<String> {
        let key = (component.clone(), version.clone());
        if let Some(rendered) = self.rendered.get(&key) {
            return rendered.clone();
        }
        let what = format!("the notes of {component} {version}");
        let rendered = self
            .declared(component, &what)
            .and_then(|declared| {
                let tags = self.tags_of(&declared);
                tagged(
                    self.seams,
                    self.history,
                    self.head,
                    &tags,
                    &declared,
                    version,
                    &mut self.unknown_keys,
                )
            })
            .map_err(|not| never_absent(&what, not));
        self.rendered.insert(key, rendered.clone());
        rendered
    }

    /// `component` as the policy at the landed head declares it;
    /// unreadable naming `what` where it declares none of that name, and
    /// the policy's own answer where it cannot be read.
    fn declared(&self, component: &ComponentName, what: &str) -> SeamResult<Component> {
        match &self.components {
            Err(not) => Err(not.clone()),
            Ok(components) => components
                .iter()
                .find(|c| c.name == *component)
                .cloned()
                .ok_or_else(|| {
                    SeamError::unreadable(
                        &Source::history(LOCAL),
                        what,
                        Some(format!(
                            "the policy at {} declares no component {component}",
                            self.head.revision()
                        )),
                    )
                }),
        }
    }

    /// The tags of `component` the landed head reaches, read on the
    /// first ask and the same answer on every ask after.
    fn tags_of(&mut self, component: &Component) -> SeamResult<Vec<Tag>> {
        self.tags
            .entry(component.name.clone())
            .or_insert_with(|| self.history.tags(self.head, &component.prefix))
            .clone()
    }
}

/// The notes of `component` at `version`, rendered again from git as a
/// rebuild recovers the commits they were rendered from: its tag among
/// `tags`, those the landed `head` reaches, its revision landed on
/// `head`'s branch, the commits the version rule derives there under the
/// declarations its publish read, rendered by the rule's tool under the template there
/// (the-version-is-derived-from-history-after-the-landing,
/// every-record-is-readable-with-no-timber-process-running,
/// a-versions-notes-are-rendered-by-the-version-rules-tool). A tag the
/// history does not hold is unreadable naming it; a revision not landed,
/// a commit the history no longer holds and the tool's words on the
/// template are as the landing, [`notes::noted`] and [`notes::render`]
/// answer them (absent-refused-and-unreadable-are-three-answers).
fn tagged(
    seams: &Seams,
    history: &History,
    head: &Landed,
    tags: &SeamResult<Vec<Tag>>,
    component: &Component,
    version: &Version,
    unknown_keys: &mut Vec<UnknownKey>,
) -> SeamResult<String> {
    let name = format!("{}{version}", component.prefix);
    let tag = tags
        .as_ref()
        .map_err(SeamError::clone)?
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| {
            SeamError::unreadable(
                &Source::history(LOCAL),
                format!("the notes of {} {version}", component.name),
                Some(format!(
                    "the history holds no tag {name} reached from {}",
                    head.revision()
                )),
            )
        })?;
    let at = Landed::check(seams.landing.as_ref(), head.branch(), &tag.revision)?;
    let noted = notes::noted(
        seams,
        history,
        &at,
        &component.name,
        &tag.name,
        unknown_keys,
    )?;
    let rendered = notes::render(
        history,
        &component.name,
        version,
        &tag.name,
        &tag.revision,
        &noted,
    )?;
    Ok(rendered.text)
}

/// A version's notes never answered absent: the version is in a chain,
/// so its index carries them, and only this host's history cannot render
/// them; an absent answer on the way is unreadable naming the notes,
/// with what was absent
/// (absent-refused-and-unreadable-are-three-answers).
pub(crate) fn never_absent(what: &str, not: SeamError) -> SeamError {
    match not {
        SeamError::Absent(a) => {
            let source = a.source.clone();
            SeamError::unreadable(&source, what, Some(SeamError::Absent(a).to_string()))
        }
        not => not,
    }
}

/// The whole of status, each part its own answer: the channels and the
/// installations over `seams`, made from one read of the landed head, the
/// policy and each chain, the installations' reports read from the drive store,
/// as last read included, the versions published from the drive store's
/// publishes, and the drive store's sync
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). Where the
/// landed head or the policy's channels cannot be read, both parts are that
/// answer.
pub fn overview(seams: &Seams, history: &History, ask: &OverviewAsk) -> Overview {
    let (channels, installations, waiting, unknown_keys) = match heads(seams, history, ask) {
        Err(not) => (Err(not.clone()), Err(not), Vec::new(), Vec::new()),
        Ok(heads) => {
            let mut changelog = Changelog::new(seams, history, &heads.landed);
            let channels = channels_part(seams, history, &heads, &mut changelog);
            let installations = installations(seams, ask, &heads, &mut changelog);
            let waiting = unversioned(seams, history, ask, &heads.landed);
            (Ok(channels), installations, waiting, changelog.unknown_keys)
        }
    };
    let published = published_beside(seams.drive_store.as_ref(), history, ask, &installations);
    Overview {
        branch: ask.branch.clone(),
        asked_at: ask.at,
        channels,
        sync: seams.drive_store.sync(),
        installations,
        published,
        waiting,
        unknown_keys,
    }
}

/// The merges that wait for the next version of each component, of the one
/// `ask` names or of every one, that the policy at `landed`, the branch's head,
/// declares; a component that none waits for is left out, and one whose merges
/// cannot be read is there with why
/// (a-stopped-publish-is-finished-by-its-own-run-or-passed-by-the-next-version).
/// Declarations that cannot be read name no component: that answer is the one
/// for the component asked about, or for the repository.
fn unversioned(
    seams: &Seams,
    history: &History,
    ask: &OverviewAsk,
    landed: &Landed,
) -> Vec<Unversioned> {
    let declared = match crate::declared(seams.policy.as_ref(), landed) {
        Ok(declared) => declared,
        Err(not) => {
            let named = ask.component.clone();
            return vec![Unversioned {
                component: named.unwrap_or_else(|| ComponentName::new(crate::REPOSITORY)),
                merges: Err(not),
            }];
        }
    };
    let asked = |c: &&Component| ask.component.as_ref().is_none_or(|name| c.name == *name);
    let components = declared.components.iter().filter(asked);
    let of = VersionsOf::branch(seams.landing.as_ref(), landed.branch());
    let waits = |component| {
        let of = of.as_ref().map_err(SeamError::clone)?;
        Ok(waiting::line(history, landed, of, component)?.merges())
    };
    components
        .map(|component| Unversioned {
            component: component.name.clone(),
            merges: waits(component),
        })
        .filter(|waits| waits.merges != Ok(Vec::new()))
        .collect()
}

/// The versions part of [`overview`] alone: the versions the drive store
/// holds the publishes of, each with its notes and with each installation
/// that runs it, or with the landing's or the policy's answer in place of
/// that list where the installations cannot be read
/// (a-follow-carries-where-the-publisher-runs-each-version). A version's
/// notes come from here for every reader.
pub fn published_versions(
    seams: &Seams,
    history: &History,
    ask: &OverviewAsk,
) -> SeamResult<Status> {
    let installations = heads(seams, history, ask).and_then(|heads| {
        let mut changelog = Changelog::new(seams, history, &heads.landed);
        installations(seams, ask, &heads, &mut changelog)
    });
    published_beside(seams.drive_store.as_ref(), history, ask, &installations)
}

/// The versions `ask` names, each with what runs it as `installations`
/// answers it.
fn published_beside(
    drive_store: &dyn DriveStore,
    history: &History,
    ask: &OverviewAsk,
    installations: &SeamResult<Installations>,
) -> SeamResult<Status> {
    let mut published = status(drive_store, history, &record_ask(ask));
    where_each_runs(&mut published, installations);
    published
}

/// Each version of `published`, where it is answered, given the
/// installations of its component that run it: those whose newest counted
/// report, as `installations` answers what each runs, names the version's
/// index, in the installations part's order, each copied from that answer.
/// An installation whose report is absent or cannot be read runs no
/// version here, and shows its own answer in the installations part.
/// Where the installations part is not answered, each version carries
/// that answer in place of its list. The list is read from the counted
/// reports the installations part reads, and from nothing else, so status
/// never says that an installation runs one version on its line and
/// another beside the version
/// (a-follow-carries-where-the-publisher-runs-each-version).
fn where_each_runs(published: &mut SeamResult<Status>, installations: &SeamResult<Installations>) {
    let Ok(published) = published else {
        return;
    };
    for versions in &mut published.components {
        for shown in &mut versions.versions {
            let runs = match installations {
                Err(not) => Err(not.clone()),
                Ok(part) => Ok(part
                    .installations
                    .iter()
                    .filter(|i| i.component == shown.entry.component)
                    .filter_map(|i| match &i.runs {
                        Ok(runs) if runs.index == shown.entry.index => Some(RunsOn {
                            installation: i.installation.clone(),
                            converged_at: runs.converged_at.clone(),
                            at: runs.at,
                        }),
                        _ => None,
                    })
                    .collect()),
            };
            shown.runs = Some(runs);
        }
    }
}

/// The whole of status where no binding could be made, for `not`, over
/// `drive_store`, bound alone: the channels and the installations
/// that answer, since with no binding there is no landing or policy to
/// read; the versions published and the store's sync the drive store's, which
/// no bindings file binds
/// (every-record-is-readable-with-no-timber-process-running).
pub fn overview_kept(
    not: SeamError,
    drive_store: &dyn DriveStore,
    history: &History,
    ask: &OverviewAsk,
) -> Overview {
    let installations = Err(not.clone());
    let published = published_beside(drive_store, history, ask, &installations);
    Overview {
        branch: ask.branch.clone(),
        asked_at: ask.at,
        channels: Err(not),
        sync: drive_store.sync(),
        installations,
        published,
        waiting: Vec::new(),
        unknown_keys: Vec::new(),
    }
}

/// The whole of status where no binding and no drive store could be made, for
/// `not`: each part that answer.
pub fn overview_unbound(not: SeamError, ask: &OverviewAsk) -> Overview {
    Overview {
        branch: ask.branch.clone(),
        asked_at: ask.at,
        channels: Err(not.clone()),
        sync: Err(not.clone()),
        installations: Err(not.clone()),
        published: Err(not),
        waiting: Vec::new(),
        unknown_keys: Vec::new(),
    }
}

/// Of a repository's installations, how many run what they should, how
/// many are behind, how many wait on a person and how many cannot be
/// read, each installation in exactly one
/// (status-reads-what-an-environment-runs-from-its-reports).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct InstallationCounts {
    pub converged: usize,
    pub behind: usize,
    pub waiting: usize,
    pub unreadable: usize,
}

/// Every installation the policy declares at the landed head, of the
/// component asked, in the policy seam's order, with the four counts of
/// them flattened beside the list, so the part and a repository's row read
/// the same keys (status-reads-what-an-environment-runs-from-its-reports).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Installations {
    #[serde(flatten)]
    pub counts: InstallationCounts,
    pub installations: Vec<InstallationStatus>,
}

/// One installation as status shows it: its name, its component, the
/// channel it follows, whether it waits and on whom, what its channel
/// moves on, what runs its apply, its setup, what it should run, what it runs, its
/// state and, where it is behind, the versions between, each its own
/// answer (an-environment-that-waits-converges-only-by-a-promotion,
/// status-reads-what-an-environment-runs-from-its-reports,
/// a-versions-notes-are-rendered-by-the-version-rules-tool). What runs
/// its apply is copied from the policy's declared installation and read
/// from nothing else, none where it names none; status reaches nothing it
/// names (an-apply-runs-wherever-the-operator-binds-it). Its setup, the
/// names in the order of their install, is read from the policy alone,
/// none where it names none; status installs and reaches nothing it names
/// (an-installation-applied-in-ci-names-its-setup).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InstallationStatus {
    pub installation: InstallationName,
    pub component: ComponentName,
    pub channel: ChannelName,
    pub waits: bool,
    pub approvers: Vec<Team>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moves_on: Option<MovesOn>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_by: Option<AppliedBy>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub setup: Vec<SetupName>,
    #[serde(serialize_with = "one_answer")]
    pub should: SeamResult<HeadAt>,
    #[serde(serialize_with = "one_answer")]
    pub runs: SeamResult<Runs>,
    #[serde(serialize_with = "one_answer")]
    pub state: SeamResult<State>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "some_answer"
    )]
    pub between: Option<SeamResult<Between>>,
    /// Its newest start that counts, and how it stands; none where no deploy
    /// of it was started
    /// (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).
    #[serde(serialize_with = "some_start")]
    pub start: SeamResult<Option<StartShown>>,
}

/// What an installation's channel moves on, where it does not move on
/// its own (a-channel-is-its-component-and-its-name,
/// an-environment-that-waits-converges-only-by-a-promotion).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum MovesOn {
    /// It waits: its channel moves to what `promotes_from` is at only when one
    /// of its approvers asks
    /// (an-environment-that-waits-converges-only-by-a-promotion); `at` is
    /// that channel's head as this status read it.
    Asking {
        promotes_from: ChannelName,
        #[serde(serialize_with = "one_answer")]
        at: SeamResult<HeadAt>,
    },
    /// It comes after `after`: its channel moves on their reports
    /// (a-channel-is-its-component-and-its-name).
    Reports { after: Vec<InstallationName> },
}

/// What an installation runs, its newest counted report: the version and
/// index it reports, the time the target says it converged, the moment of
/// the apply that reported it, the report claim's digest, the signer that
/// made it, and beside it the machine whose key made it where that
/// signer is every machine of a pinned domain, and how its reports were
/// read, from the store or from the host's copy as last fetched
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// status-reads-what-an-environment-runs-from-its-reports,
/// a-policy-signer-names-every-machine-of-its-domain-for-reports).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Runs {
    pub version: Version,
    pub index: Digest,
    pub converged_at: String,
    #[serde(rename = "reported_at", with = "timber_seams::utc_text")]
    pub at: u64,
    pub claim: Digest,
    pub signer: SignerId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine: Option<crate::CountedMachine>,
    pub read: Read,
}

/// An installation's state where what it should run and what it runs are
/// answered: running what it should, behind its channel's head, or
/// waiting on a person
/// (status-reads-what-an-environment-runs-from-its-reports). One that
/// cannot be read is the unreadable answer in its place, carrying the
/// reason (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Converged,
    Behind,
    Waiting,
}

/// The versions between what an installation that is behind runs and what
/// it should, `ahead` where what it should run is higher by semantic
/// precedence and `back` where it is lower: the component's releases the
/// landed head reaches above the lower and at or below the higher, with
/// the higher where it is a prerelease, ascending, each with its notes
/// (a-versions-notes-are-rendered-by-the-version-rules-tool). One behind
/// on the same version at another index is `ahead` with none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Between {
    pub direction: Direction,
    pub versions: Vec<VersionBetween>,
}

/// Which way an installation that is behind moves to what it should run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Ahead,
    Back,
}

/// One version between, by its version and its tag's revision, since
/// status resolves no name in the store
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target), with
/// its notes rendered from the landed history as the channels'
/// changelog renders them, or why they cannot be
/// (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VersionBetween {
    pub version: Version,
    pub revision: Revision,
    #[serde(serialize_with = "one_answer")]
    pub notes: SeamResult<String>,
}

/// An answer given only where there is one, in the one form.
fn some_answer<T: Serialize, S: Serializer>(
    answer: &Option<SeamResult<T>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match answer {
        Some(answer) => answer_json(answer).serialize(serializer),
        None => serializer.serialize_none(),
    }
}

/// The newest start, null where there is none, and the answer in its place
/// where the starts cannot be read.
fn some_start<S: Serializer>(
    start: &SeamResult<Option<StartShown>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match start {
        Ok(None) => serializer.serialize_none(),
        Ok(Some(start)) => start.serialize(serializer),
        Err(not) => answer_json::<StartShown>(&Err(not.clone())).serialize(serializer),
    }
}

/// Where `channel`'s head puts it.
fn head_at(channel: &Channel) -> HeadAt {
    match channel {
        Channel::Empty { .. } => HeadAt::Empty,
        Channel::At { head, .. } => HeadAt::At {
            version: head.to.version.clone(),
            index: head.to.index.clone(),
        },
    }
}

fn store() -> Source {
    Source::new(Seam::Store, BOUND)
}

/// The installations' part: every installation the policy declares at the
/// landed head `heads` read, of `ask.component` where it names one, each
/// answered from the chains `heads` holds and its reports as the drive store
/// holds them, as last read included, counted through the signers the
/// policy lets claim a report
/// (a-claim-counts-only-through-a-signer-the-policy-names); the policy's
/// own answer where it cannot list its installations, and an empty list
/// with four counts of none where it declares none
/// (absent-refused-and-unreadable-are-three-answers,
/// status-reads-what-an-environment-runs-from-its-reports).
fn installations(
    seams: &Seams,
    ask: &OverviewAsk,
    heads: &Heads,
    changelog: &mut Changelog<'_>,
) -> SeamResult<Installations> {
    let declared: Vec<DeclaredInstallation> = heads
        .governed
        .installations(seams.policy.as_ref(), &heads.landed)?
        .into_iter()
        .filter(|e| {
            ask.component
                .as_ref()
                .is_none_or(|named| e.channel.component_name() == *named)
        })
        .collect();
    let reporters = if declared.is_empty() {
        Ok(Vec::new())
    } else {
        reporters(seams, &heads.landed)
    };
    let starts = (!declared.is_empty()).then(|| Starts::read(seams));
    let start_of = |declared: &DeclaredInstallation| match &starts {
        None => Ok(None),
        Some(starts) => {
            let of = AppliedTo {
                component: declared.channel.component_name(),
                installation: declared.name.clone(),
            };
            starts.newest(seams, ask.branch.as_str(), &of, &declared.channel.name)
        }
    };
    let installations: Vec<InstallationStatus> = declared
        .iter()
        .map(|declared| InstallationStatus {
            start: start_of(declared),
            ..installation(seams, heads, &reporters, changelog, declared)
        })
        .collect();
    let mut counts = InstallationCounts::default();
    for installation in &installations {
        match installation.state {
            Ok(State::Converged) => counts.converged += 1,
            Ok(State::Behind) => counts.behind += 1,
            Ok(State::Waiting) => counts.waiting += 1,
            Err(_) => counts.unreadable += 1,
        }
    }
    Ok(Installations {
        counts,
        installations,
    })
}

/// One installation `declared`: what it should run, its channel's head
/// as `heads` read it (a-channels-head-is-read-from-its-chain); what it
/// runs, its newest counted report across that chain's indexes, as last
/// read included; what its channel moves on; its state from them; and,
/// where it is behind, the versions between with their notes from
/// `changelog` (a-channel-moves-only-from-the-version-it-is-at,
/// an-environment-that-waits-converges-only-by-a-promotion,
/// status-reads-what-an-environment-runs-from-its-reports,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn installation(
    seams: &Seams,
    heads: &Heads,
    reporters: &SeamResult<Vec<NamedSigner>>,
    changelog: &mut Changelog<'_>,
    declared: &DeclaredInstallation,
) -> InstallationStatus {
    let channel = &declared.channel;
    let listed = heads.of(channel);
    let should = match listed {
        None => Err(unlisted(heads, channel)),
        Some(listed) => listed.at.as_ref().map(head_at).map_err(SeamError::clone),
    };
    let runs = match listed.map(|listed| &listed.at) {
        None => Err(unlisted(heads, channel)),
        Some(Err(not)) => Err(not.clone()),
        Some(Ok(Channel::Empty { .. })) => {
            // One that followed another channel before may run a version still.
            let runs = runs(seams, &heads.governed, reporters, declared, &should);
            Err(match runs {
                Err(not) if unanswered(&not) == NOTHING_LIVE => not,
                _ => empty(declared),
            })
        }
        Some(Ok(Channel::At { .. })) => runs(seams, &heads.governed, reporters, declared, &should),
    };
    let moves_on = moves_on(heads, declared, listed.map(|listed| &listed.declared));
    let state = state(declared, &should, &runs, moves_on.as_ref());
    let between = match (&state, &should, &runs) {
        (Ok(State::Behind), Ok(HeadAt::At { version, .. }), Ok(runs)) => Some(between(
            changelog,
            &channel.component_name(),
            version,
            &runs.version,
        )),
        _ => None,
    };
    InstallationStatus {
        installation: declared.name.clone(),
        component: channel.component_name(),
        channel: channel.name.clone(),
        waits: declared.waits,
        approvers: declared.approvers.clone(),
        moves_on,
        applied_by: declared.applied_by.clone(),
        setup: declared.setup.clone(),
        should,
        runs,
        state,
        between,
        start: Ok(None),
    }
}

/// The versions between `runs` and `should` of `component`: which way it
/// moves, and the releases of the component the landed head reaches above
/// the lower of the two and at or below the higher by semantic
/// precedence, with the higher where it is a prerelease, ascending, so
/// their notes cover every commit between and none twice; each with its
/// notes from `changelog`, rendered once per status and shared with the
/// channels' changelogs, a version's notes that cannot be rendered its
/// own answer (absent-refused-and-unreadable-are-three-answers,
/// the-version-is-derived-from-history-after-the-landing,
/// a-versions-notes-are-rendered-by-the-version-rules-tool). Unreadable,
/// never empty, naming what stopped it, where the component's tags cannot
/// be read or either end is no semantic version.
fn between(
    changelog: &mut Changelog<'_>,
    component: &ComponentName,
    should: &Version,
    runs: &Version,
) -> SeamResult<Between> {
    let what = format!("the versions of {component} between {runs} and {should}");
    let parse = |version: &Version| {
        semver::Version::parse(version.as_str()).map_err(|e| {
            SeamError::unreadable(
                &Source::history(LOCAL),
                &what,
                Some(format!("{version} is no semantic version: {e}")),
            )
        })
    };
    let (higher, lower, direction) = match (parse(should)?, parse(runs)?) {
        (should, runs) if by_precedence(&should, &runs) == Ordering::Less => {
            (runs, should, Direction::Back)
        }
        (should, runs) => (should, runs, Direction::Ahead),
    };
    let declared = changelog
        .declared(component, &what)
        .map_err(|not| never_absent(&what, not))?;
    let tags = changelog
        .tags_of(&declared)
        .map_err(|not| never_absent(&what, not))?;
    let mut tags: Vec<&Tag> = tags
        .iter()
        .filter(|t| {
            by_precedence(&t.version, &lower) == Ordering::Greater
                && by_precedence(&t.version, &higher) != Ordering::Greater
                && (t.version.pre.is_empty()
                    || by_precedence(&t.version, &higher) == Ordering::Equal)
        })
        .collect();
    tags.sort_by(|a, b| by_precedence(&a.version, &b.version));
    tags.dedup_by(|a, b| by_precedence(&a.version, &b.version) == Ordering::Equal);
    let versions = tags
        .into_iter()
        .map(|tag| {
            let version = Version::new(&tag.name[declared.prefix.len()..]);
            VersionBetween {
                notes: changelog.notes(component, &version),
                version,
                revision: tag.revision.clone(),
            }
        })
        .collect();
    Ok(Between {
        direction,
        versions,
    })
}

/// A channel an installation follows that the policy does not list,
/// absent naming it at the landed head
/// (a-channel-is-its-component-and-its-name).
fn unlisted(heads: &Heads, channel: &ChannelId) -> SeamError {
    SeamError::absent(
        &Source::new(Seam::Policy, BOUND),
        format!(
            "channel {} of {} at {}",
            channel.name,
            channel.component_name(),
            heads.landed.revision()
        ),
    )
}

/// What an installation whose channel is empty runs, where a report of it is
/// held or cannot be read: no version of that channel
/// (status-reads-what-an-environment-runs-from-its-reports).
fn empty(declared: &DeclaredInstallation) -> SeamError {
    SeamError::absent(
        &store(),
        format!(
            "a counted report of installation {} of {}: its channel {} is empty",
            declared.name,
            declared.channel.component_name(),
            declared.channel
        ),
    )
}

/// How the answer in place of what an installation runs says that nothing is
/// live there.
const NOTHING_LIVE: &str = "nothing is live yet";

/// How it begins where no report says what is.
const NO_REPORT: &str = "report yet of what ";

/// What `declared` runs where the drive store, read from its source, holds no
/// report of it. Nothing is live where its channel never held a version. Where
/// it holds one, a deploy with no report may have put it live, so only the
/// report is said to be missing
/// (absent-refused-and-unreadable-are-three-answers).
fn unreported(declared: &DeclaredInstallation, should: &SeamResult<HeadAt>) -> SeamError {
    let component = declared.channel.component_name();
    let installation = format!("installation {} of {component}", declared.name);
    let what = match should {
        Ok(HeadAt::Empty) => format!(
            "version of {installation}: {NOTHING_LIVE}, its channel {} is empty",
            declared.channel.name
        ),
        _ => format!("{NO_REPORT}{installation} runs"),
    };
    SeamError::absent(&store(), what)
}

/// The words of an installation's state where `not` stands in its place:
/// `unreadable`, but for one that has reported nothing yet, which is no fault.
pub fn unanswered(not: &SeamError) -> &'static str {
    match not {
        SeamError::Absent(a) if a.what.contains(NOTHING_LIVE) => NOTHING_LIVE,
        SeamError::Absent(a) if a.what.starts_with(NO_REPORT) => "no report yet",
        _ => "unreadable",
    }
}

/// What `declared` runs, its newest report of the reports the drive store
/// holds of it, as last read included, counted through `reporters`
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// status-reads-what-an-environment-runs-from-its-reports).
fn runs(
    seams: &Seams,
    governed: &Governed,
    reporters: &SeamResult<Vec<NamedSigner>>,
    declared: &DeclaredInstallation,
    should: &SeamResult<HeadAt>,
) -> SeamResult<Runs> {
    let reporters = reporters.as_ref().map_err(SeamError::clone)?;
    let (mut reports, read) = kept_reports(
        &Chained(seams.drive_store.as_ref()),
        &declared.name,
        &declared.channel.component_name(),
    )?;
    governed.of_its_place(&mut reports, &declared.channel.name);
    let component = declared.channel.component_name();
    let may_report = |s: &NamedSigner| s.may_report(&component, &declared.name);
    if reports.attached.is_empty() && read == Read::Source && reporters.iter().any(may_report) {
        return Err(unreported(declared, should));
    }
    // No target answers a roster, so the installation is no machine's
    // instance (126).
    let counted = newest_of(seams, reporters, &reports, None)?;
    let report = counted.newest.report;
    Ok(Runs {
        version: report.version,
        index: report.index,
        converged_at: report.converged_at,
        at: report.at,
        claim: counted.newest.claim,
        signer: counted.signer,
        machine: counted.machine,
        read,
    })
}

/// What the channel `listed` of `declared` moves on: the installations
/// it comes after, where an `after` made it; for one that waits, the
/// channel its own is bound to with that channel's head as `heads` read
/// it; nothing otherwise (a-channel-is-its-component-and-its-name,
/// an-environment-that-waits-converges-only-by-a-promotion).
fn moves_on(
    heads: &Heads,
    declared: &DeclaredInstallation,
    listed: Option<&DeclaredChannel>,
) -> Option<MovesOn> {
    let listed = listed?;
    match &listed.promotes_from {
        Some(_) if !listed.after.is_empty() => Some(MovesOn::Reports {
            after: listed.after.clone(),
        }),
        Some(to) if declared.waits => {
            let bound = ChannelId::new(declared.channel.component.clone(), to.clone());
            let at = match heads.of(&bound) {
                None => Err(unlisted(heads, &bound)),
                Some(listed) => listed.at.as_ref().map(head_at).map_err(SeamError::clone),
            };
            Some(MovesOn::Asking {
                promotes_from: to.clone(),
                at,
            })
        }
        _ => None,
    }
}

/// An installation's state, in this order: unread where what it should
/// run or what it runs is not answered, naming the answer in its place;
/// behind where its newest counted report names another index than its
/// channel's head; waiting where it waits and the channel its own is
/// bound to is at another index than its own, unread naming that
/// channel's answer where its head is not answered; and running what it
/// should otherwise
/// (status-reads-what-an-environment-runs-from-its-reports,
/// every-act-resolves-a-name-to-a-digest-first). One that comes after
/// others moves on reports and never waits on a person.
fn state(
    declared: &DeclaredInstallation,
    should: &SeamResult<HeadAt>,
    runs: &SeamResult<Runs>,
    moves_on: Option<&MovesOn>,
) -> SeamResult<State> {
    let should = should.as_ref().map_err(SeamError::clone)?;
    let runs = runs.as_ref().map_err(SeamError::clone)?;
    let HeadAt::At { index, .. } = should else {
        return Err(empty(declared));
    };
    if runs.index != *index {
        return Ok(State::Behind);
    }
    match moves_on {
        Some(MovesOn::Asking { at, .. }) => match at {
            Ok(HeadAt::At { index: bound, .. }) if bound != index => Ok(State::Waiting),
            Ok(_) => Ok(State::Converged),
            Err(not) => Err(not.clone()),
        },
        Some(MovesOn::Reports { .. }) | None => Ok(State::Converged),
    }
}

/// One repository's row: every channel's head, or the channels' part's
/// own answer where it gives none, and its installations' four counts,
/// or the installations' part's own answer in their place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Row {
    pub repository: RepositoryName,
    #[serde(serialize_with = "one_answer")]
    pub heads: SeamResult<Vec<Head>>,
    #[serde(serialize_with = "one_answer")]
    pub installations: SeamResult<InstallationCounts>,
}

/// One channel's head in a row: its component, its name, and the version
/// it is at, empty, or its chain's own answer
/// (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Head {
    pub component: ComponentName,
    pub channel: ChannelName,
    #[serde(serialize_with = "one_answer")]
    pub at: SeamResult<HeadAt>,
}

/// Where a channel's head puts it: empty, or at a version and its
/// index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum HeadAt {
    Empty,
    At { version: Version, index: Digest },
}

/// Every repository the host knows, as of `asked_at`, each row its own
/// answer, ordered by owner and name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Repositories {
    #[serde(with = "timber_seams::utc_text")]
    pub asked_at: u64,
    #[serde(serialize_with = "every_answer")]
    pub repositories: Vec<SeamResult<Row>>,
}

/// A list of answers, each in the one form every surface renders.
fn every_answer<S: Serializer>(
    answers: &[SeamResult<Row>],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(answers.iter().map(answer_json))
}

/// `repository`'s row, made from `overview` alone: each channel's head,
/// its absent, refused or unreadable chain that head's own answer, or
/// the channels' part's answer in place of the heads; and the
/// installations' part's counts, or its answer where it gives none
/// (absent-refused-and-unreadable-are-three-answers).
pub fn row(repository: &RepositoryName, overview: &Overview) -> Row {
    Row {
        repository: repository.clone(),
        heads: overview
            .channels
            .as_ref()
            .map_err(SeamError::clone)
            .map(|c| {
                c.channels
                    .iter()
                    .map(|channel| Head {
                        component: channel.declared.channel.component_name(),
                        channel: channel.declared.channel.name.clone(),
                        at: channel.at.as_ref().map_err(SeamError::clone).map(head_at),
                    })
                    .collect()
            }),
        installations: overview
            .installations
            .as_ref()
            .map(|e| e.counts.clone())
            .map_err(SeamError::clone),
    }
}
