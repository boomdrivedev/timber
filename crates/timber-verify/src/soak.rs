//! timber's one reading of a soak, which every check of a move asks
//! (a-soak-counts-the-versions-after-it,
//! a-soak-names-an-installation-and-a-duration-in-timber-and-weir): a
//! soak of a version on an installation holds once the installation has
//! run that version, or a later one, for its soak time, with no failed
//! apply and no move back since, as of the moment judged.
//!
//! It reads, as of that moment:
//!
//! 1. The installation's reports the drive store holds, made by then, by
//!    the moment its apply names, each counted through the signers the
//!    required soak names, which the policy lets claim a report, by the
//!    entry the landed head gives each, or the move that counted the
//!    report already ([`SignerEntries`])
//!    (a-claim-counts-only-through-a-signer-the-policy-names).
//! 2. Its ends by then: each refusal of the act `apply` naming the
//!    installation and its component whose refusing source's seam is the
//!    target, a failed apply; and each promotion of the channel it
//!    follows, its own where it has one, to a version older, by semantic
//!    version, than the one it moves from, a move back
//!    ([`crate::check::back`]). A refusal the check gave, or a binding or
//!    the history, ends nothing, the installation having run nothing
//!    wrong, and an unreadable apply records nothing.
//!
//! The policy's move reads the reports, the refusals and the chain from
//! the drive store's source alone: the reports and the chain by the read
//! each answers, and the refusals, whose answer names no read, by the
//! drive store's own read
//! ([`DriveStore::read`](timber_seams::DriveStore::read)), as the record of a
//! publish asks it. Any of them as last read makes the soak unreadable
//! naming the drive store and what it answered so, since a copy behind
//! may lack a report, a move back or a failed apply another host recorded
//! (nothing-acts-on-a-chain-read-as-last-read). Any other check takes
//! them as last read, as it takes a bound channel's chain.
//! 3. Its start: the first counted report after the last end, by its
//!    apply's moment, naming the version or a later one by semantic
//!    version, timed by the `converged_at` its target told, read with
//!    `jiff`; one that does not parse makes the soak unreadable naming
//!    the report. The apply's moment orders the reports (core.50), and
//!    the target's time only times the soak.
//!
//! It holds where the moment judged is at least the soak time after the
//! start, met by the report that started it; it is wanting otherwise,
//! naming the seconds it ran, none where no report started it. A start
//! after the moment judged, a target's clock ahead of the host's, ran
//! none, and never a negative time. A soak reads and writes nothing else.

use serde::Serialize;
use timber_seams::{
    utc, Act, Chain, ChannelId, Claim, ClaimKind, ComponentName, Digest, InstallationName,
    Promotion, Read, Seam, SeamError, SeamResult, Signer, SoakTime, Source, Version, BOUND,
};

use crate::checking::Chains;
use crate::entries::{Names, SignerEntries};
use crate::names::{tell_for, ReadFor, Repository};
use crate::reports::{acted_reports, kept_reports, ReportClaim};

/// What a soak is judged as of: the installation and its component, the
/// channel it follows, its own where it has one, the signers the required
/// soak counts a report through and the entry each is told by
/// ([`SignerEntries`]), the version judged, the soak time, the
/// moment judged as of, in seconds since the Unix epoch, and whether the
/// policy's move asks, which reads the reports from the drive store's
/// source alone.
#[derive(Clone, Copy, Debug)]
pub struct Soaking<'a> {
    pub installation: &'a InstallationName,
    pub component: &'a ComponentName,
    pub follows: &'a ChannelId,
    pub reporters: Names<'a>,
    pub entries: &'a SignerEntries,
    pub version: &'a Version,
    pub soak_time: &'a SoakTime,
    pub at: u64,
    pub acted: bool,
}

/// What a soak came to as of the moment judged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "soak", rename_all = "snake_case")]
pub enum Soak {
    /// The installation ran the version, or a later one, for the soak
    /// time: met by `report`, the envelope's digest of the report that
    /// started it.
    Holds { report: Digest },
    /// It has not yet: `ran` the seconds since its start, none where no
    /// counted report started it.
    Wanting { ran: Option<u64> },
}

/// The soak `soaking` names, judged as this module says over `chains`,
/// each report told by `signers` and for `repository` and the component.
pub fn judged(
    chains: &dyn Chains,
    signers: &[Box<dyn Signer>],
    repository: &dyn Repository,
    soaking: &Soaking<'_>,
) -> SeamResult<Soak> {
    let Soaking {
        installation,
        component,
        follows,
        reporters,
        entries,
        version,
        soak_time,
        at,
        acted,
    } = *soaking;

    // 1: the installation's reports.
    let reports = if acted {
        acted_reports(chains, installation, component)?
    } else {
        kept_reports(chains, installation, component)?.0
    };

    // 2: its ends, a failed apply the target gave and a move back.
    let refusals = match chains.refusals() {
        Ok(refusals) => refusals,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    if acted {
        if let Read::Kept { at: read_at, said } = chains.read()? {
            return Err(last_read("the refusals".into(), read_at, said));
        }
    }
    let failed = refusals
        .iter()
        .filter(|r| {
            r.act == Act::Apply
                && r.installation.as_ref() == Some(installation)
                && r.component.as_ref() == Some(component)
                && r.source.seam == Seam::Target
                && r.at <= at
        })
        .map(|r| r.at);
    let chain = match chains.chain(follows) {
        Ok(Chain {
            read: Read::Kept { at: read_at, said },
            ..
        }) if acted => {
            return Err(last_read(format!("the chain of {follows}"), read_at, said));
        }
        Ok(chain) => chain.claims,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    let back: Vec<u64> = chain
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|claim| Promotion::of(&claim))
        .filter(|p| p.at <= at && crate::check::back(p.from.as_ref(), &p.to))
        .map(|p| p.at)
        .collect();
    let ended = failed.chain(back).max();

    // 3: its start, the first counted report after the last end naming the
    // version or a later one.
    let mut after: Vec<(usize, &ReportClaim)> = reports
        .attached
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            r.report.at <= at
                && ended.is_none_or(|end| r.report.at > end)
                && crate::check::by_version(&r.report.version, version) != std::cmp::Ordering::Less
        })
        .collect();
    after.sort_by_key(|(order, r)| (r.report.at, *order));
    for (_, started) in after {
        let (told, _) = tell_for(
            signers,
            &entries.of(reporters, &started.envelope),
            &started.index,
            &started.envelope,
            Some(ClaimKind::Report),
            &ReadFor {
                repository,
                component: Some(component),
                version: Some(&started.index),
            },
        )
        .map_err(|not| untold(installation, component, started, not))?;
        if !told.counts {
            continue;
        }
        let start = converged(installation, component, started)?;
        let ran = at.saturating_sub(start);
        return Ok(if ran >= soak_time.seconds() {
            Soak::Holds {
                report: told.envelope,
            }
        } else {
            Soak::Wanting { ran: Some(ran) }
        });
    }
    Ok(Soak::Wanting { ran: None })
}

/// What the drive store answered as last read, at `read_at`, for `said`,
/// which the policy's move does not judge a soak on: unreadable naming the
/// drive store and `what`, with its words
/// (nothing-acts-on-a-chain-read-as-last-read).
fn last_read(what: String, read_at: u64, said: String) -> SeamError {
    SeamError::unreadable(
        &Source::new(Seam::DriveStore, BOUND),
        format!(
            "{what}, which the drive store answers as last read at {}",
            utc(read_at)
        ),
        Some(said),
    )
}

/// The moment `started`'s target says it converged, in seconds since the
/// Unix epoch, none before it; unreadable naming the report where its
/// `converged_at` is no RFC 3339 time.
fn converged(
    installation: &InstallationName,
    component: &ComponentName,
    started: &ReportClaim,
) -> SeamResult<u64> {
    let written = &started.report.converged_at;
    let time: jiff::Timestamp = written.parse().map_err(|e: jiff::Error| {
        SeamError::unreadable(
            &Source::new(Seam::DriveStore, BOUND),
            format!(
                "the report {} of installation {installation} of {component} on {}, whose converged_at {written:?} is no RFC 3339 time",
                started.envelope.digest(),
                started.index
            ),
            Some(e.to_string()),
        )
    })?;
    Ok(u64::try_from(time.as_second()).unwrap_or(0))
}

/// What a signer answered in place of telling `started`, unreadable
/// naming the report, with the signer's source and words
/// (a-listed-signer-that-cannot-be-read-is-unreadable).
fn untold(
    installation: &InstallationName,
    component: &ComponentName,
    started: &ReportClaim,
    not: SeamError,
) -> SeamError {
    let what = format!(
        "the report {} of installation {installation} of {component} on {}",
        started.envelope.digest(),
        started.index
    );
    match not {
        SeamError::Unreadable(u) => {
            SeamError::unreadable(&u.source, format!("{what}: {}", u.what), u.said)
        }
        other => SeamError::unreadable(other.source(), what, Some(other.to_string())),
    }
}
