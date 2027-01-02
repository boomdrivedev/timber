//! `timber status`: where each channel the policy declares is and the
//! chain of promotions that put it there, read from the drive store, each
//! promotion with the notes of the version it moved to; every
//! installation the policy declares with its state, what it runs, read
//! from its reports in the store, what it should run, what it waits on
//! and, beside one that is behind, the notes of every version between;
//! and the versions this host published, from its own record, each with
//! its notes; every version's notes rendered from the repository's own
//! history, on any machine, one that never published included
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! every-surface-renders-the-one-cores-answer,
//! absent-refused-and-unreadable-are-three-answers,
//! a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
//! status-reads-what-an-environment-runs-from-its-reports,
//! a-versions-notes-are-rendered-by-the-version-rules-tool). It is bound to
//! the landing, the policy, the drive store and the store, opened and never made,
//! reaches no signer or target, and writes nothing but the host's copy of a
//! chain or of the reports. It reads the asker's time from the clock and
//! hands it to the core, which reads none.
//!
//! `--page` asks another question: where the repository's own page is.
//! It names the checkout's repository to the host, by its landing's
//! remote's owner and name, finds the host's serving process or starts one
//! where none answers, and answers the page's address
//! (one-serving-process-answers-a-host).

use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::Path;

use clap::Args;
use serde_json::Value;
use timber_core::runs::{is_pattern, NextTry, StartState};
use timber_core::{
    overview, overview_kept, overview_unbound, unanswered, AskedMove, Between, Channel,
    ChannelStatus, Channels, Direction, HeadAt, History, InstallationCounts, InstallationStatus,
    Installations, Logged, MovesOn, Overview, OverviewAsk, State, Status, Unversioned,
};
use timber_seams::{
    printable, AppliedBy, Branch, ChannelName, CloudSync, ComponentName, Digest, InstallationName,
    Promotion, ProvenAt, Read, SeamError, SeamResult, Standing, StoreSync,
};

use crate::commands::now;
use crate::commands::serve::{self, host, host::Host};
use crate::profiles::drive_store::drive::client::detached;
use crate::profiles::drive_store::drive::open;
use crate::profiles::drive_store::drive::reach::Reaching;
use crate::{render, Binding};
use weir_resident::store::DriveId;

#[derive(Debug, Args)]
pub struct StatusArgs {
    /// The branch whose landed head holds the policy that declares the
    /// channels; of another than the default one, its own channel and preview.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// Only the channels and versions of this component.
    #[arg(long)]
    pub component: Option<String>,
    /// Only the versions this revision became, any name git reads for a
    /// commit.
    #[arg(long)]
    pub revision: Option<String>,
    /// Print the address of the repository's own page on the host's
    /// serving process, starting the process where none answers.
    #[arg(long)]
    pub page: bool,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else the one that keeps
    /// this repository, else this computer's default drive.
    #[arg(long)]
    pub drive: Option<String>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// Status asked over `binding` in the repository at `at`: exit 0
/// whenever an overview is made, each part carrying its own answer, and
/// the answer's own code only where the repository cannot be read at
/// all. With `--page`, the page's address, with its answer's code.
pub fn run(
    args: &StatusArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    if args.page {
        let answer = Host::of_environment().and_then(|host| {
            let drive = crate::bindings::command_drive(at, args.drive.as_deref())?.id;
            let reaching = Reaching::new(&host.state, detached(host.state.clone()));
            page(at, &host, &drive, serve::address(), &reaching)
        });
        let _ = match (&answer, args.json) {
            (_, true) => render::json(out, &answer),
            (Ok(address), false) => writeln!(out, "{address}"),
            (Err(not), false) => render::not(out, "", not),
        };
        return render::exit(&answer);
    }
    let (answer, drive) = ask(args, binding, at);
    let drive = drive.as_ref();
    let mut warnings = render::warnings_of(binding);
    // Where another has the address of this home's pages and packages, status
    // says so, as no command that needs no address does.
    let state = binding.as_ref().ok().and_then(|b| b.state.as_deref());
    warnings.extend(state.and_then(host::address_warning));
    let _ = match (&answer, args.json) {
        (_, true) => {
            let mut value = document(&answer, drive);
            render::with_warnings(&mut value, &warnings);
            render::document(out, &value)
        }
        (Ok(overview), false) => {
            text(out, overview, drive).and_then(|()| render::warning_lines(out, &warnings))
        }
        (Err(not), false) => render::not(out, "", not),
    };
    render::exit(&answer)
}

/// Status's answer as one JSON document, in the core's one form, with the
/// drive it read as its member `drive` and that drive's store as its
/// member `store`, where its binding was made or, the binding failing, a
/// drive store was bound alone: what `timber status --json` prints and the
/// serving process serves
/// (every-surface-renders-the-one-cores-answer,
/// timber-takes-the-named-drive-else-its-repositorys-else-the-default).
pub(crate) fn document(answer: &SeamResult<Overview>, drive: Option<&DriveId>) -> Value {
    let mut value = timber_core::answer_json(answer);
    render::in_drive(&mut value, drive);
    if let Some(drive) = drive {
        value["store"] = Value::String(open::store_id(drive));
    }
    value
}

/// The drive status read and its store, as a person reads them.
pub(crate) fn kept_in(drive: Option<&DriveId>) -> String {
    match drive {
        Some(drive) => format!("drive {}, store {}", drive.as_str(), open::store_id(drive)),
        None => "the drive's store".to_string(),
    }
}

/// The drive status read, its store, and the store's sync as the drive store
/// gives it, beside the channels: no backend; or whether it is
/// connected and how many events wait to go, with its last failure, the
/// cloud's refusal of its token and of a push, each with when and its own
/// words, unchanged, on lines of their own; or the sync's own answer
/// (a-refused-push-waits-on-its-copy-and-is-shown).
fn store(
    out: &mut dyn Write,
    drive: Option<&DriveId>,
    sync: &SeamResult<StoreSync>,
) -> io::Result<()> {
    let named = kept_in(drive);
    match sync {
        Ok(StoreSync::NoBackend) => writeln!(out, "{named}: no backend"),
        Ok(StoreSync::Cloud(cloud)) => {
            writeln!(out, "{named}: {}", synced(cloud))?;
            if let Some(failure) = &cloud.last_error {
                writeln!(out, "  last failed {}", render::utc(failure.at))?;
                words(out, &failure.words)?;
            }
            if let Some(refusal) = &cloud.token_refusal {
                writeln!(out, "  the cloud refuses the token")?;
                words(out, refusal)?;
            }
            if let Some(refusal) = &cloud.push_refusal {
                writeln!(
                    out,
                    "  the cloud refuses a push of {}, since {}",
                    refusal.event,
                    render::utc(refusal.since)
                )?;
                words(out, &refusal.reason)?;
            }
            Ok(())
        }
        Err(not) => {
            writeln!(out, "{named}")?;
            render::not(out, "  ", not)
        }
    }
}

/// Whether a synced store is connected, and how many events wait to go.
pub(crate) fn synced(cloud: &CloudSync) -> String {
    let connected = if cloud.connected {
        "connected"
    } else {
        "not connected"
    };
    match cloud.waiting {
        1 => format!("{connected}, 1 event waiting to go"),
        n => format!("{connected}, {n} events waiting to go"),
    }
}

/// Status's answer over `binding`, and the drive whose store it read: the
/// binding's, or, where the binding failed, the drive of the drive store bound
/// alone, none where none was bound.
fn ask(
    args: &StatusArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
) -> (SeamResult<Overview>, Option<DriveId>) {
    // Where the binding failed, the drive store bound alone still answers the
    // record and the store's sync, and status names its drive
    // (every-record-is-readable-with-no-timber-process-running).
    let (alone, drive) = match binding {
        Ok(binding) => (None, Some(binding.drive.clone())),
        Err(failed) => match crate::bindings::command_drive(at, args.drive.as_deref()) {
            Ok(taken) => match crate::bindings::drive_store_alone(at, &taken.id) {
                Ok(drive_store) => (Some(drive_store), Some(taken.id)),
                Err(_) => (None, None),
            },
            // The drive itself was refused, so there is no store to read.
            Err(not) if *failed == not => return (Err(not), None),
            Err(_) => (None, None),
        },
    };
    let answer = overview_in(
        binding,
        at,
        &args.branch,
        args.component.as_deref(),
        args.revision.as_deref(),
        alone
            .as_ref()
            .map(|drive_store| drive_store as &dyn timber_seams::DriveStore),
    );
    (answer, drive)
}

/// The whole of status in the repository at `at` over `binding`, or,
/// where the binding failed, over the drive store `alone` where one was bound
/// apart from it, or over none, for `branch`, of `component` and
/// `revision` where they are named, as of now: what the command line
/// prints and the serving process serves
/// (every-surface-renders-the-one-cores-answer,
/// a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
pub(crate) fn overview_in(
    binding: &SeamResult<Binding>,
    at: &Path,
    branch: &str,
    component: Option<&str>,
    revision: Option<&str>,
    alone: Option<&dyn timber_seams::DriveStore>,
) -> SeamResult<Overview> {
    let history = crate::history_of(binding, at)?;
    let ask = OverviewAsk {
        branch: Branch::new(branch),
        component: component.map(ComponentName::new),
        revision: match revision {
            Some(text) => Some(history.resolve(text)?),
            None => None,
        },
        at: now(),
    };
    Ok(match (binding, alone) {
        (Ok(binding), _) => overview(&binding.seams, &history, &ask),
        (Err(not), Some(drive_store)) => overview_kept(not.clone(), drive_store, &history, &ask),
        (Err(not), None) => overview_unbound(not.clone(), &ask),
    })
}

/// The address of the page of the repository whose checkout is at
/// `checkout`, on the host's serving process at `address`: the
/// repository its landing's remote names ([`host::repository_of`]) named
/// to `host` with `drive`, whose store its page is read from, then the
/// process found at `address`, or started, as `reaching` does
/// ([`host::reached`], one-serving-process-answers-a-host). Where the
/// remote names no repository, that answer, writing nothing.
pub fn page(
    checkout: &Path,
    host: &Host,
    drive: &DriveId,
    address: SocketAddr,
    reaching: &Reaching,
) -> SeamResult<String> {
    let repository = host::repository_of(host, checkout)?;
    let history = History::open(checkout)?;
    let root = history.workdir().unwrap_or_else(|| history.common_dir());
    host::name(host, &repository, &root, drive)?;
    host::reached(address, &repository, reaching)?;
    Ok(format!("http://{address}{}/status", repository.path()))
}

fn text(out: &mut dyn Write, overview: &Overview, drive: Option<&DriveId>) -> io::Result<()> {
    let asked = render::utc(overview.asked_at);
    match &overview.channels {
        Ok(channels) => {
            writeln!(
                out,
                "{} at {}, as of {asked}",
                overview.branch, channels.revision
            )?;
            landing(out, &channels.landing)?;
            self::channels(out, channels, &overview.waiting)?;
        }
        Err(not) => {
            writeln!(out, "{}, as of {asked}", overview.branch)?;
            writeln!(out)?;
            render::not(out, "", not)?;
        }
    }
    writeln!(out)?;
    store(out, drive, &overview.sync)?;
    writeln!(out)?;
    writeln!(out, "installations")?;
    installations(out, &overview.installations)?;
    writeln!(out)?;
    writeln!(out, "published from this host")?;
    published(out, &overview.published)?;
    if !overview.unknown_keys.is_empty() {
        writeln!(out)?;
        render::left_out(out, "", &overview.unknown_keys)?;
    }
    // The drive status read, last, as each command that records or reads
    // answers it (timber-takes-the-named-drive-else-its-repositorys-else-the-default).
    writeln!(out)?;
    render::drive_line(out, drive)
}

/// How the landing read the branch's head, under the branch and the
/// revision: nothing where it read itself, and where it read the host's
/// copy, when that was fetched, or by git's own copy when the revision
/// merged ([`landing_read`]), and the remote's words, unchanged, on
/// lines of their own beneath, as a chain read as last read is printed
/// (absent-refused-and-unreadable-are-three-answers).
fn landing(out: &mut dyn Write, read: &Read) -> io::Result<()> {
    match read.away() {
        None => Ok(()),
        Some((when, said)) => {
            writeln!(out, "  landing: {}", landing_read(when))?;
            words(out, said)
        }
    }
}

/// The moment that proves how new a landing read from a copy is, as the
/// command line and the page say it.
pub(super) fn landing_read(when: ProvenAt) -> String {
    match when {
        ProvenAt::Read(at) => format!("as last fetched {}", render::utc(at)),
        ProvenAt::Merged(at) => format!("merged {}", render::utc(at)),
    }
}

/// Each component's channels in a block of its own, in the order the
/// policy declares them.
fn channels(out: &mut dyn Write, channels: &Channels, waiting: &[Unversioned]) -> io::Result<()> {
    let mut components: Vec<(ComponentName, Vec<&ChannelStatus>)> = Vec::new();
    for channel in &channels.channels {
        let component = channel.declared.channel.component_name();
        match components.iter_mut().find(|(c, _)| *c == component) {
            Some((_, of)) => of.push(channel),
            None => components.push((component, vec![channel])),
        }
    }
    for waits in waiting {
        if !components.iter().any(|(c, _)| *c == waits.component) {
            components.push((waits.component.clone(), Vec::new()));
        }
    }
    for (component, of) in components {
        writeln!(out)?;
        writeln!(out, "{component}")?;
        let width = of
            .iter()
            .map(|c| c.name().as_str().len())
            .max()
            .unwrap_or(0);
        for channel in of {
            self::channel(out, channel, width)?;
        }
        for waits in waiting.iter().filter(|w| w.component == component) {
            match &waits.merges {
                Ok(merges) => writeln!(out, "  {}", render::merges_waiting(merges, ""))?,
                Err(not) => render::not(out, "  ", not)?,
            }
        }
    }
    Ok(())
}

/// One channel's line, its version or empty and then its policy, its
/// binding, its prereleases and the installations its followers see, as
/// `stable  empty, manual, bound to beta, followers see production`
/// (a-follow-carries-where-the-publisher-runs-each-version); then the
/// checks its policy requires of a version, where it requires any
/// ([`checks`]); then its chain newest first, each promotion with
/// the notes of the version it moved to beneath it, or its own answer
/// with the source's words on a line of their own
/// (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn channel(out: &mut dyn Write, channel: &ChannelStatus, width: usize) -> io::Result<()> {
    write!(out, "  {:<width$}  ", channel.name().as_str())?;
    // How it moves, in the gate's words: its policy, then its binding,
    // then its prereleases
    // (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
    let declared = &channel.declared;
    let mut bound = format!(", {}", declared.policy);
    if let Some(to) = &declared.promotes_from {
        bound.push_str(&format!(", bound to {to}"));
    }
    if declared.prereleases {
        bound.push_str(", prereleases too");
    }
    if !declared.followers_see.is_empty() {
        let seen: Vec<&str> = declared
            .followers_see
            .iter()
            .map(InstallationName::as_str)
            .collect();
        bound.push_str(&format!(", followers see {}", seen.join(" and ")));
    }
    let indent = " ".repeat(width + 6);
    match &channel.at {
        Ok(Channel::Empty { read }) => {
            write!(out, "empty{bound}")?;
            if let Read::Kept { at, .. } = read {
                write!(out, ", as last read {}", render::utc(*at))?;
            }
            writeln!(out)?;
            if let Read::Kept { said, .. } = read {
                words(out, said)?;
            }
            checks(out, &indent, channel)
        }
        Ok(Channel::At { head, chain, read }) => {
            let version = printable(head.to.version.as_str());
            write!(out, "{version} ({}){bound}", head.to.index)?;
            if let Read::Kept { at, .. } = read {
                write!(out, ", as last read {}", render::utc(*at))?;
            }
            writeln!(out)?;
            if let Read::Kept { said, .. } = read {
                words(out, said)?;
            }
            checks(out, &indent, channel)?;
            for (claim, promotion) in chain.iter().rev() {
                promoted(out, &indent, claim, promotion)?;
                logged(out, &format!("{indent}  "), &channel.notes, promotion)?;
            }
            Ok(())
        }
        Err(not) => {
            render::not(out, "", not)?;
            checks(out, &indent, channel)
        }
    }
}

/// How each check a channel requires stands, under its line: the newest
/// version it can take and the revision, with when the landing's results
/// were fetched and its words beneath where it answered as last fetched;
/// then a line for each check, passed, failed or missing, with its signer,
/// a missing one's ending in the command that asks for it; or the checks'
/// own answer. Nothing where the channel requires none
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
fn checks(out: &mut dyn Write, indent: &str, channel: &ChannelStatus) -> io::Result<()> {
    let checks = match &channel.checks {
        None => return Ok(()),
        Some(Ok(checks)) => checks,
        Some(Err(not)) => {
            writeln!(out, "{indent}checks required of a version:")?;
            return render::not(out, &format!("{indent}  "), not);
        }
    };
    write!(
        out,
        "{indent}checks required of {} at {}",
        checks.version, checks.revision
    )?;
    match &checks.landing {
        Read::Source => writeln!(out, ":")?,
        Read::Kept { at, said } | Read::Merged { at, said } => {
            writeln!(out, ", as last fetched {}:", render::utc(*at))?;
            words(out, said)?;
        }
    }
    for check in &checks.checks {
        write!(out, "{indent}  {check}")?;
        if let (Standing::Missing { .. }, Some(ask)) = (&check.standing, &checks.ask) {
            write!(out, ": {ask}")?;
        }
        writeln!(out)?;
    }
    Ok(())
}

/// One promotion of a chain: where it moved the channel from, who
/// asked, the policy revision it was judged under with the claims that
/// satisfied it, when, and its claim and its predecessor's
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn promoted(
    out: &mut dyn Write,
    indent: &str,
    claim: &Digest,
    promotion: &AskedMove,
) -> io::Result<()> {
    let from = promotion.from.as_ref().map_or_else(
        || ", the first".to_string(),
        |f| format!(" from {}", printable(f.version.as_str())),
    );
    let after = promotion
        .predecessor
        .as_ref()
        .map(|p| format!(" after {p}"))
        .unwrap_or_default();
    writeln!(
        out,
        "{indent}{}{from}, asked by {}, under the policy at {} satisfied by {}, {}, claim \
         {claim}{after}",
        printable(promotion.to.version.as_str()),
        promotion
            .asked_by
            .as_ref()
            .map_or_else(|| "no one".to_string(), ToString::to_string),
        promotion.policy.revision,
        satisfied(promotion.policy.claims.iter().map(Digest::to_string)),
        render::utc(promotion.at)
    )
}

/// The notes of the version `promotion` moved its channel to, as
/// `notes` answers them, each line at `indent` with trailing spaces
/// trimmed, as a published version's notes are printed, or why they
/// cannot be read (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn logged(
    out: &mut dyn Write,
    indent: &str,
    notes: &[Logged],
    promotion: &Promotion,
) -> io::Result<()> {
    let to = &promotion.to;
    let Some(logged) = notes
        .iter()
        .find(|l| l.version == to.version && l.index == to.index)
    else {
        return Ok(());
    };
    match &logged.notes {
        Ok(text) => {
            for line in text.lines() {
                writeln!(out, "{}", format!("{indent}{line}").trim_end())?;
            }
            Ok(())
        }
        Err(not) => render::not(out, indent, not),
    }
}

/// The claims that satisfied a promotion's policy, or `no claim` where
/// it required none.
pub(crate) fn satisfied(claims: impl Iterator<Item = String>) -> String {
    let claims: Vec<String> = claims.collect();
    if claims.is_empty() {
        "no claim".to_string()
    } else {
        claims.join(" and ")
    }
}

/// A source's own words, unchanged, on a line of their own
/// (absent-refused-and-unreadable-are-three-answers).
fn words(out: &mut dyn Write, said: &str) -> io::Result<()> {
    out.write_all(said.as_bytes())?;
    if !said.ends_with('\n') {
        writeln!(out)?;
    }
    Ok(())
}

/// How many installations run what they should, are behind, wait or
/// cannot be read, then each installation on a line of its own, or the
/// part's own answer
/// (status-reads-what-an-environment-runs-from-its-reports).
fn installations(out: &mut dyn Write, answer: &SeamResult<Installations>) -> io::Result<()> {
    let part = match answer {
        Ok(part) => part,
        Err(not) => return render::not(out, "  ", not),
    };
    counts(out, &part.counts)?;
    let width = part
        .installations
        .iter()
        .map(|e| e.installation.as_str().len())
        .max()
        .unwrap_or(0);
    for installation in &part.installations {
        self::installation(out, installation, width)?;
    }
    Ok(())
}

/// The four counts on one line.
fn counts(out: &mut dyn Write, counts: &InstallationCounts) -> io::Result<()> {
    writeln!(
        out,
        "  {} running what they should, {} behind, {} waiting, {} unreadable",
        counts.converged, counts.behind, counts.waiting, counts.unreadable
    )
}

/// One installation's line: its state and the channel it follows, what it
/// runs with when it converged, what it should run, what its channel
/// moves on, what runs its apply where it names one, `applied by` then
/// `ci`, `kind`, `schedule` or `preview` and the name
/// (an-apply-runs-wherever-the-operator-binds-it), its setup where it
/// names one, `setup` then the names in the order of their install joined
/// by `, `, and nothing of it where it names none
/// (an-installation-applied-in-ci-names-its-setup), and where its reports
/// were read from the host's copy, when they were fetched; then, beneath, the store's words, each answer given
/// in place of one of those with its source's words, once where several
/// are one answer, and the notes of every version between
/// (absent-refused-and-unreadable-are-three-answers,
/// a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// an-environment-that-waits-converges-only-by-a-promotion,
/// status-reads-what-an-environment-runs-from-its-reports,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn installation(
    out: &mut dyn Write,
    installation: &InstallationStatus,
    width: usize,
) -> io::Result<()> {
    let state = match &installation.state {
        Ok(State::Converged) => "running what it should",
        Ok(State::Behind) => "behind",
        Ok(State::Waiting) => "waiting",
        Err(not) => unanswered(not),
    };
    let mut parts = Vec::new();
    let mut reasons: Vec<&SeamError> = Vec::new();
    match &installation.runs {
        Ok(runs) => parts.push(format!(
            "runs {} ({}) since {}",
            printable(runs.version.as_str()),
            runs.index,
            runs.converged_at
        )),
        Err(not) => reasons.push(not),
    }
    match &installation.should {
        Ok(at) => parts.push(format!("should run {}", head(at, &installation.channel))),
        Err(not) => reasons.push(not),
    }
    match &installation.moves_on {
        Some(MovesOn::Asking { promotes_from, at }) => {
            let approvers: Vec<&str> = installation.approvers.iter().map(|a| a.as_str()).collect();
            let whom = if approvers.is_empty() {
                "any member that may claim a promotion".to_string()
            } else {
                approvers.join(" or ")
            };
            match at {
                Ok(at) => parts.push(format!(
                    "waits on {whom} for {promotes_from} at {}",
                    head(at, promotes_from)
                )),
                Err(not) => {
                    parts.push(format!("waits on {whom} for {promotes_from}"));
                    reasons.push(not);
                }
            }
        }
        Some(MovesOn::Reports { after }) => {
            let after: Vec<&str> = after.iter().map(|a| a.as_str()).collect();
            parts.push(format!("after {}", after.join(" and ")));
        }
        None => {}
    }
    if let Some(applied_by) = &installation.applied_by {
        parts.push(match applied_by {
            AppliedBy::Ci(name) => format!("applied by ci {name}"),
            AppliedBy::Kind(name) => format!("applied by kind {name}"),
            AppliedBy::Schedule(name) => format!("applied by schedule {name}"),
            AppliedBy::Preview(name) => format!("applied by preview {name}"),
        });
    }
    if !installation.setup.is_empty() {
        let names: Vec<&str> = installation.setup.iter().map(|s| s.as_str()).collect();
        parts.push(format!("setup {}", names.join(", ")));
    }
    let kept = match &installation.runs {
        Ok(runs) => match &runs.read {
            Read::Kept { at, said } | Read::Merged { at, said } => {
                parts.push(format!("reports as last read {}", render::utc(*at)));
                Some(said)
            }
            Read::Source => None,
        },
        Err(_) => None,
    };
    if let Err(not) = &installation.state {
        reasons.push(not);
    }
    if let Err(not) = &installation.start {
        reasons.push(not);
    }
    // One reason said once: a chain that cannot be read is what the
    // installation should run, what it runs and its state alike.
    let mut once: Vec<&SeamError> = Vec::new();
    for not in reasons {
        if !once.contains(&not) {
            once.push(not);
        }
    }
    write!(
        out,
        "  {:<width$}  {state} on {}/{}",
        installation.installation.as_str(),
        installation.component,
        installation.channel
    )?;
    if parts.is_empty() {
        writeln!(out)?;
    } else {
        writeln!(out, ": {}", parts.join("; "))?;
    }
    if let Some(said) = kept {
        words(out, said)?;
    }
    let indent = " ".repeat(width + 4);
    if let Some(line) = start(installation) {
        writeln!(out, "{indent}{line}")?;
    }
    for not in once {
        render::not(out, &indent, not)?;
    }
    match &installation.between {
        Some(between) => self::between(out, &indent, between),
        None => Ok(()),
    }
}

/// The newest start of `installation`, on one line: its version, its try, how
/// it stands, and, where it stopped, its source's words and what its next try
/// waits for. None where there is none, and where it converged on the version
/// that runs, which the line above gives
/// (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).
fn start(installation: &InstallationStatus) -> Option<String> {
    let start = installation.start.as_ref().ok()?.as_ref()?;
    let patterned = is_pattern(&installation.channel);
    let next = |next: &NextTry| match next {
        NextTry::At(at) => format!("; the next try at {at}"),
        NextTry::Due => "; the next try is due now".into(),
        // No computer asks for a deploy of a channel of a pattern.
        NextTry::Asked if patterned => format!(
            "; the next move of {} starts it",
            printable(start.channel.as_str())
        ),
        NextTry::Asked => format!(
            "; `timber apply {} --again` tries it once more",
            printable(installation.installation.as_str())
        ),
    };
    let at = |at: &Option<String>| match at {
        Some(at) => format!(" at {at}"),
        None => String::new(),
    };
    let stands = match &start.state {
        StartState::Waits { until } => format!("waits for its run until {until}"),
        StartState::Runs { since, .. } => match since {
            Some(since) => format!("runs since {since}"),
            None => "runs".into(),
        },
        StartState::Lapsed { next: then } => format!("lapsed{}", next(then)),
        StartState::Converged { at: ended } => {
            let runs = installation.runs.as_ref().ok();
            if runs.is_some_and(|runs| runs.index.as_str() == start.index) {
                return None;
            }
            format!("converged{}", at(ended))
        }
        StartState::Stopped {
            answer,
            words,
            at: ended,
            next: then,
        } => format!("{answer}{}: {}{}", at(ended), printable(words), next(then)),
    };
    let version = match &start.version {
        Some(version) => printable(version.as_str()),
        None => start.index.clone(),
    };
    let of = match patterned {
        true => format!(" of {}", printable(start.channel.as_str())),
        false => String::new(),
    };
    Some(format!("start {version}{of}, try {}: {stands}", start.try_))
}

/// Where a channel's head puts an installation: a version and its index,
/// or nothing where `channel` is empty.
fn head(at: &HeadAt, channel: &ChannelName) -> String {
    match at {
        HeadAt::At { version, index } => {
            format!("{} ({index})", printable(version.as_str()))
        }
        HeadAt::Empty => format!("nothing, {channel} is empty"),
    }
}

/// The versions between what an installation that is behind runs and what
/// it should, each by its version and its tag's revision with its notes
/// beneath it, as the changelog's are printed, or why they cannot be
/// read (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn between(out: &mut dyn Write, indent: &str, answer: &SeamResult<Between>) -> io::Result<()> {
    let between = match answer {
        Ok(between) => between,
        Err(not) => return render::not(out, indent, not),
    };
    let which = match between.direction {
        Direction::Ahead => "ahead, the versions between",
        Direction::Back => "back, the versions whose changes it leaves",
    };
    if between.versions.is_empty() {
        return writeln!(out, "{indent}{which}: none");
    }
    writeln!(out, "{indent}{which}:")?;
    let notes_at = format!("{indent}    ");
    for version in &between.versions {
        writeln!(out, "{indent}  {} at {}", version.version, version.revision)?;
        match &version.notes {
            Ok(text) => {
                for line in text.lines() {
                    writeln!(out, "{}", format!("{notes_at}{line}").trim_end())?;
                }
            }
            Err(not) => render::not(out, &notes_at, not)?,
        }
    }
    Ok(())
}

/// The versions published, each on its line; beneath it, one line for
/// each installation that runs it, `runs on <installation> since
/// <converged_at>`, nothing where none does or where it is not answered,
/// since the installations part prints its own reason once
/// (a-follow-carries-where-the-publisher-runs-each-version); then its
/// notes.
fn published(out: &mut dyn Write, answer: &SeamResult<Status>) -> io::Result<()> {
    let status = match answer {
        Ok(status) => status,
        Err(not) => return render::not(out, "  ", not),
    };
    for component in &status.components {
        for shown in &component.versions {
            let entry = &shown.entry;
            writeln!(
                out,
                "  {} {} ({}) from {} on {}: index {} in {}",
                component.component,
                printable(entry.version.as_str()),
                printable(&entry.tag),
                entry.revision,
                entry.branch,
                entry.index,
                entry.store
            )?;
            if let Some(Ok(runs)) = &shown.runs {
                for on in runs {
                    writeln!(
                        out,
                        "    runs on {} since {}",
                        on.installation, on.converged_at
                    )?;
                }
            }
            match &shown.notes {
                Some(Ok(notes)) => {
                    for line in notes.lines() {
                        writeln!(out, "{}", format!("    {line}").trim_end())?;
                    }
                }
                Some(Err(not)) => render::not(out, "    ", not)?,
                None => {}
            }
        }
    }
    Ok(())
}

/// Each version that a move or a report names, which is from outside, on the
/// one line that names it.
#[cfg(test)]
mod versions_printed {
    use serde_json::json;
    use timber_core::runs::StartShown;
    use timber_core::Runs;
    use timber_seams::{
        ChannelId, DeclaredChannel, Moved, PromotionPolicy, Revision, Satisfied, Seam, SignerId,
        Source, Version,
    };

    use super::*;

    /// A version that would end its line and begin a CI job's command.
    const BREAKS: &str = "1.0.0\n::error::x";
    /// It as status prints it.
    const PRINTED: &str = "1.0.0\\n::error::x";

    fn moved(version: &str) -> Moved {
        Moved {
            version: Version::new(version),
            index: Digest::of(version.as_bytes()),
        }
    }

    /// What `write` writes, as its lines.
    fn lines(write: impl FnOnce(&mut Vec<u8>) -> io::Result<()>) -> Vec<String> {
        let mut out = Vec::new();
        write(&mut out).unwrap();
        let said = String::from_utf8(out).unwrap();
        said.lines().map(str::to_string).collect()
    }

    /// `beta`'s lines, whose one promotion moved it to `to` from `from`.
    fn of_channel(to: &str, from: Option<&str>) -> Vec<String> {
        let promotion = Promotion {
            channel: ChannelName::new("beta"),
            component: ComponentName::new("cli"),
            to: moved(to),
            from: from.map(moved),
            predecessor: None,
            asker: timber_seams::Asker::Ci,
            cause: None,
            executor: None,
            policy: Satisfied {
                revision: Revision::new("c0ffee"),
                claims: vec![],
            },
            at: 0,
        };
        let head = timber_core::AskedMove {
            promotion,
            asked_by: Some(SignerId::new("host")),
        };
        let status = ChannelStatus {
            declared: DeclaredChannel {
                channel: ChannelId::new(None, ChannelName::new("beta")),
                policy: PromotionPolicy::Auto,
                promotes_from: None,
                after: vec![],
                soak_time: None,
                prereleases: false,
                followers_see: vec![],
            },
            at: Ok(Channel::At {
                chain: vec![(Digest::of(b"claim"), head.clone())],
                head,
                read: Read::Source,
            }),
            checks: None,
            notes: vec![],
        };
        lines(|out| channel(out, &status, 4))
    }

    /// The lines of `srv`, which runs `version` and should run it.
    fn of_installation(version: &str) -> Vec<String> {
        lines(|out| installation(out, &srv(version), 3))
    }

    /// The state that a line of `srv` shows where the store holds no `what`.
    fn state_without(what: &str) -> String {
        let not = SeamError::absent(&Source::new(Seam::Store, "bound"), what);
        let status = InstallationStatus {
            runs: Err(not.clone()),
            state: Err(not),
            ..srv("1.0.0")
        };
        let lines = lines(|out| installation(out, &status, 3));
        assert_eq!(lines.len(), 2, "{lines:?}");
        let (state, _) = lines[0].split_once(" on cli/beta").expect("its state");
        state.trim_start_matches("  srv  ").to_string()
    }

    // Requirement: An installation that has not reported is shown as no fault

    #[test]
    fn an_installation_that_has_not_reported_is_not_unreadable() {
        for (what, state) in [
            (
                "report yet of what installation srv of cli runs",
                "no report yet",
            ),
            (
                "version of installation srv of cli: nothing is live yet, its channel beta is empty",
                "nothing is live yet",
            ),
            (
                "a counted report of installation srv of cli: the policy lets no signer claim one",
                "unreadable",
            ),
        ] {
            assert_eq!(state_without(what), state);
        }
    }

    /// `srv`, which runs `version` and should run it, and never had a start.
    fn srv(version: &str) -> InstallationStatus {
        let at = moved(version);
        InstallationStatus {
            installation: InstallationName::new("srv"),
            component: ComponentName::new("cli"),
            channel: ChannelName::new("beta"),
            waits: false,
            approvers: vec![],
            moves_on: None,
            applied_by: None,
            setup: vec![],
            should: Ok(HeadAt::At {
                version: at.version.clone(),
                index: at.index.clone(),
            }),
            runs: Ok(Runs {
                version: at.version,
                index: at.index,
                converged_at: "2026-12-01T00:00:00Z".into(),
                at: 0,
                claim: Digest::of(b"report"),
                signer: SignerId::new("deployer"),
                machine: None,
                read: Read::Source,
            }),
            state: Ok(State::Converged),
            between: None,
            start: Ok(None),
        }
    }

    // Requirement: Status shows an installation's newest start

    /// Each state of a start of 1.0.2 at `srv`, which runs 1.0.1: one line
    /// under the installation's, and the same start in the JSON. One that
    /// converged on what runs has no line.
    #[test]
    fn the_status_shows_an_installations_newest_start() {
        let id = |n: u32| {
            let id = format!("019b2f1e-7c40-7a11-9e2d-{n:012x}");
            timber_seams::ActId::parse(&id).unwrap()
        };
        let (at, then) = ("2026-12-29T14:05:00Z", "2026-12-29T14:20:00Z");
        let next = || NextTry::At(then.into());
        let stopped = |answer, words: &str, next| StartState::Stopped {
            answer,
            words: words.into(),
            at: Some(at.into()),
            next,
        };
        for (state, line, form) in [
            (
                StartState::Waits { until: then.into() },
                format!("waits for its run until {then}"),
                json!({ "type": "waits", "until": then }),
            ),
            (
                StartState::Runs {
                    run: id(2),
                    since: Some(at.into()),
                },
                format!("runs since {at}"),
                json!({ "type": "runs", "run": id(2), "since": at }),
            ),
            (
                StartState::Lapsed { next: next() },
                format!("lapsed; the next try at {then}"),
                json!({ "type": "lapsed", "next": { "at": then } }),
            ),
            (
                stopped("unreadable", "the keys'\nstore is locked", next()),
                format!("unreadable at {at}: the keys'\\nstore is locked; the next try at {then}"),
                json!({ "type": "stopped",
                    "answer": "unreadable", "words": "the keys'\nstore is locked",
                    "at": at, "next": { "at": then },
                }),
            ),
            (
                StartState::Lapsed { next: NextTry::Due },
                "lapsed; the next try is due now".into(),
                json!({ "type": "lapsed", "next": "due" }),
            ),
            (
                stopped("refused", "no rebuild", NextTry::Asked),
                format!(
                    "refused at {at}: no rebuild; `timber apply srv --again` tries it once more"
                ),
                json!({ "type": "stopped",
                    "answer": "refused", "words": "no rebuild", "at": at, "next": "asked",
                }),
            ),
        ] {
            let mut live = srv("1.0.1");
            live.start = Ok(Some(StartShown {
                start: id(1),
                channel: ChannelName::new("beta"),
                version: Some(Version::new("1.0.2")),
                index: Digest::of(b"1.0.2's index").to_string(),
                try_: 2,
                state,
            }));
            let shown = lines(|out| installation(out, &live, 3));
            assert_eq!(shown.len(), 2, "{shown:?}");
            assert_eq!(shown[1], format!("       start 1.0.2, try 2: {line}"));
            let written = serde_json::to_value(&live).unwrap();
            let start = &written["start"];
            assert_eq!(start["start"], id(1).as_str(), "{written}");
            assert_eq!(start["try"], 2, "{written}");
            assert_eq!(start["state"], form, "{written}");
        }

        let mut live = srv("1.0.1");
        assert_eq!(serde_json::to_value(&live).unwrap()["start"], json!(null));
        let runs = live.runs.as_ref().unwrap();
        live.start = Ok(Some(StartShown {
            start: id(1),
            channel: ChannelName::new("beta"),
            version: Some(runs.version.clone()),
            index: runs.index.to_string(),
            try_: 1,
            state: StartState::Converged {
                at: Some(at.into()),
            },
        }));
        assert_eq!(lines(|out| installation(out, &live, 3)).len(), 1);

        // Each channel of a pattern has its own starts, which no computer asks
        // for once more.
        let mut patterned = srv("1.0.1");
        patterned.channel = ChannelName::new("alpha/*");
        patterned.start = Ok(Some(StartShown {
            start: id(1),
            channel: ChannelName::new("alpha/x"),
            version: Some(Version::new("1.0.2")),
            index: Digest::of(b"1.0.2's index").to_string(),
            try_: 1,
            state: stopped("refused", "no rebuild", NextTry::Asked),
        }));
        let shown = lines(|out| installation(out, &patterned, 3));
        let line = format!(
            "       start 1.0.2 of alpha/x, try 1: refused at {at}: no rebuild; the next move of \
             alpha/x starts it"
        );
        assert_eq!(shown[1], line);

        let events = Source::new(timber_seams::Seam::DriveStore, "stores/timber");
        live.start = Err(SeamError::unreadable(&events, "v9.Later", None));
        let shown = lines(|out| installation(out, &live, 3)).join("\n");
        assert!(shown.contains("v9.Later"), "{shown}");
    }

    /// No one of `lines` begins as a CI job's command.
    fn begins_no_command(lines: &[String]) {
        let begins = |line: &String| line.trim_start().starts_with("::");
        assert!(!lines.iter().any(begins), "{lines:?}");
    }

    #[test]
    fn a_channels_version_that_breaks_a_line_is_on_one() {
        let lines = of_channel(BREAKS, None);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(
            lines[0].contains(&format!("beta  {PRINTED} (")),
            "{lines:?}"
        );
        assert!(
            lines[1].contains(&format!("{PRINTED}, the first")),
            "{lines:?}"
        );
        begins_no_command(&lines);
    }

    #[test]
    fn a_version_moved_from_that_breaks_a_line_is_on_one() {
        let lines = of_channel("1.0.1", Some(BREAKS));
        assert_eq!(lines.len(), 2, "{lines:?}");
        let moved = format!("1.0.1 from {PRINTED}, asked by");
        assert!(lines[1].contains(&moved), "{lines:?}");
        begins_no_command(&lines);
    }

    #[test]
    fn an_installations_versions_that_break_a_line_are_on_one() {
        let lines = of_installation(BREAKS);
        assert_eq!(lines.len(), 1, "{lines:?}");
        for named in ["runs", "should run"] {
            let named = format!(" {named} {PRINTED} (");
            assert!(lines[0].contains(&named), "{lines:?}");
        }
        begins_no_command(&lines);
    }

    #[test]
    fn a_version_with_nothing_to_escape_is_printed_as_it_is() {
        let version = "0.61.0-rc.1+build.5";
        let of_channel = of_channel(version, Some(version));
        assert!(of_channel[0].contains(&format!("beta  {version} (")));
        assert!(of_channel[1].contains(&format!("{version} from {version}, asked by")));
        let of_installation = of_installation(version);
        for named in ["runs", "should run"] {
            let named = format!(" {named} {version} (");
            assert!(of_installation[0].contains(&named), "{of_installation:?}");
        }
    }
}

/// `--page` with the process that answers, of another version.
#[cfg(test)]
mod page_asked {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use serde_json::json;
    use tempfile::TempDir;

    use super::*;
    use crate::profiles::drive_store::drive::client::Starter;
    use crate::profiles::drive_store::drive::open::local;
    use crate::profiles::drive_store::drive::protocol::PROTOCOL;
    use crate::profiles::drive_store::drive::reach::cannot_end;
    use crate::profiles::drive_store::drive::stand_in::{
        hearing, hello, refusal, waiting, StandIn,
    };
    use crate::profiles::loopback::Loopback;

    /// A checkout of `acme/app` on a host of its own, whose address is
    /// answered by a stand-in.
    struct Asked {
        _dir: TempDir,
        host: Host,
        checkout: PathBuf,
        address: Loopback,
        starts: Arc<AtomicUsize>,
        started: Arc<Mutex<Vec<StandIn>>>,
        said: Arc<Mutex<Vec<String>>>,
    }

    impl Asked {
        fn new() -> Asked {
            let dir = TempDir::new().unwrap();
            let host = Host::of_state(&dir.path().join("state/timber"));
            std::fs::create_dir_all(&host.state).unwrap();
            let checkout = dir.path().join("app");
            let repository = git2::Repository::init(&checkout).unwrap();
            repository
                .remote("origin", "https://example.com/acme/app.git")
                .unwrap();
            let config = host.config.parent().unwrap();
            std::fs::create_dir_all(config).unwrap();
            std::fs::write(
                &host.config,
                "[landing]\nbranch = { remote = \"origin\" }\n",
            )
            .unwrap();
            let address = Loopback::start(|_| {
                let serving = json!({ "serving": "timber", "revision": "4f2a9c1", "pid": 7 });
                (200, serving.to_string())
            });
            Asked {
                _dir: dir,
                host,
                checkout,
                address,
                starts: Arc::default(),
                started: Arc::default(),
                said: Arc::default(),
            }
        }

        fn address(&self) -> SocketAddr {
            let address = self.address.address();
            address.trim_start_matches("http://").parse().unwrap()
        }

        /// `timber status --page` of the timber `version`, at `address`,
        /// whose start is a process of its version.
        fn page(&mut self, version: &'static str, address: SocketAddr) -> SeamResult<String> {
            let (starts, started) = (Arc::clone(&self.starts), Arc::clone(&self.started));
            let state = self.host.state.clone();
            let start: Starter = Arc::new(move || {
                starts.fetch_add(1, Ordering::SeqCst);
                let next = StandIn::start(&state, hello(PROTOCOL, version, false), None, |_| {
                    refusal("it is asked nothing")
                });
                started.lock().unwrap().push(next);
                Ok(())
            });
            let (say, said) = hearing();
            self.said = said;
            let reaching = Reaching::new(&self.host.state, start)
                .of_version(version)
                .waiting(Duration::from_secs(20))
                .saying(say);
            let _git = crate::profiles::landing::checkout::git();
            page(&self.checkout, &self.host, &local(), address, &reaching)
        }

        fn starts(&self) -> usize {
            self.starts.load(Ordering::SeqCst)
        }

        fn answers(&self) -> SeamResult<String> {
            Ok(format!("http://{}/acme/app/status", self.address()))
        }
    }

    #[test]
    fn by_a_newer_timber_is_answered_by_a_process_of_its_own() {
        let mut asked = Asked::new();
        let old = StandIn::start(
            &asked.host.state,
            hello(PROTOCOL, "0.50.0", false),
            None,
            |_| waiting(&[]),
        );
        let address = asked.address();
        assert_eq!(asked.page("0.51.0", address), asked.answers());
        assert!(old.is_gone());
        assert_eq!(asked.starts(), 1);
    }

    #[test]
    fn by_an_older_timber_uses_the_process_as_it_is() {
        let mut asked = Asked::new();
        let newer = StandIn::start(
            &asked.host.state,
            hello(PROTOCOL, "0.51.0", false),
            None,
            |_| refusal("it runs on"),
        );
        let address = asked.address();
        assert_eq!(asked.page("0.50.0", address), asked.answers());
        assert_eq!(newer.heard(), Vec::<String>::new());
        assert_eq!(asked.starts(), 0);
        assert_eq!(*asked.said.lock().unwrap(), Vec::<String>::new());
    }

    #[test]
    fn of_a_process_that_cannot_be_asked_to_end_is_named_with_the_words() {
        let mut asked = Asked::new();
        let old = StandIn::start(&asked.host.state, hello(8, "", false), None, |_| {
            refusal("it reads no such ask")
        });
        let address = asked.address();
        assert_eq!(asked.page("0.51.0", address), asked.answers());
        assert_eq!(old.heard(), Vec::<String>::new());
        assert_eq!(asked.starts(), 0);
        assert_eq!(*asked.said.lock().unwrap(), [cannot_end()]);
    }

    #[test]
    fn by_a_timber_that_may_start_none_is_unreadable_where_none_answers() {
        let mut asked = Asked::new();
        weir_resident::version::Newest {
            version: weir_resident::version::Version::new(0, 51, 0),
            program: None,
        }
        .raise(&asked.host.state)
        .unwrap();
        // A port that was bound and let go, where nothing answers.
        let nothing = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = nothing.local_addr().unwrap();
        drop(nothing);
        match asked.page("0.50.0", address) {
            Err(SeamError::Unreadable(u)) => {
                let said = u.said.unwrap();
                assert!(said.contains("0.51.0") && said.contains("newest"), "{said}");
            }
            other => panic!("the page was answered {other:?}"),
        }
        assert_eq!(asked.starts(), 0);
    }
}
